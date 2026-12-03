//! Retry-loop-without-budget hypothesis checker (heaven-fxh).
//!
//! Pure static analysis over a parsed [`NetDoc`] — no exploration, no
//! marking simulation. Soundness sketch: under `TOKEN_CEILING` every loop
//! is bounded, so this is not about non-termination. It detects a net whose
//! only loop control is the implicit per-place ceiling instead of a declared
//! one: a `capacity` on a loop place, or a wired retry-budget (drain) place
//! consumed by a loop transition. Each uncontrolled loop is one class-6
//! finding (`UnreachableTerminal` family, exit 6, label `hypothesis`); the
//! witness names the cycle.
//!
//! Disclosure follows the kernel's hypothesis discipline: call sites surface
//! these findings only when `check` explores to exhaustion — withheld on
//! `outcome: unknown` (a bounded run that did not decide claims nothing) and
//! on malformed documents (any `DanglingArc`), exactly like `reach`'s own
//! `UnreachableTerminal` hypotheses.

use crate::checks::{Finding, FindingKind, Label};
use crate::model::NetDoc;
use std::collections::{BTreeMap, BTreeSet};

/// One re-consumption edge: `producer` produces `place`, `consumer` consumes it.
type Edge<'a> = (&'a str, &'a str, &'a str);

/// Static retry-loop hypotheses for `doc`; deterministic in content and order.
pub fn retry_loop_checks(doc: &NetDoc) -> Vec<Finding> {
    let succ = consumption_graph(doc);
    let sccs = strongly_connected_components(doc, &succ);
    sccs.iter()
        .filter(|scc| is_cyclic(scc, &succ))
        .filter(|scc| !is_controlled(doc, scc, &loop_places(doc, scc)))
        .filter_map(|scc| loop_finding(scc, &succ))
        .collect()
}

/// Re-consumption graph: `t1 -> t2` via a declared place `p` when `t1`
/// produces `p` and `t2` consumes `p` (self-loop when `t1 == t2`).
/// Undeclared places are skipped — they are DanglingArc findings (class 4),
/// and ghost places never enter markings.
fn consumption_graph(doc: &NetDoc) -> BTreeMap<&str, Vec<Edge<'_>>> {
    let mut succ: BTreeMap<&str, Vec<Edge>> = BTreeMap::new();
    for (tname, t) in &doc.transition {
        for edge in producer_edges(doc, tname, &t.to) {
            succ.entry(tname.as_str()).or_default().push(edge);
        }
    }
    for edges in succ.values_mut() {
        edges.sort_unstable();
        edges.dedup();
    }
    succ
}

/// All re-consumption edges produced by transition `tname`: one per
/// transition consuming one of its declared output places.
fn producer_edges<'a>(doc: &'a NetDoc, tname: &'a str, to: &'a [String]) -> Vec<Edge<'a>> {
    to.iter()
        .filter(|p| doc.place.contains_key(p.as_str()))
        .flat_map(move |p| {
            doc.transition
                .iter()
                .filter(move |(_, u)| u.from.iter().any(|q| q == p))
                .map(move |(uname, _)| (tname, p.as_str(), uname.as_str()))
        })
        .collect()
}

/// Tarjan's SCC over the re-consumption graph. Iterating sorted transition
/// keys keeps components and their order deterministic.
fn strongly_connected_components<'a>(
    doc: &'a NetDoc,
    succ: &BTreeMap<&'a str, Vec<Edge<'a>>>,
) -> Vec<Vec<&'a str>> {
    let mut st = TarjanState::default();
    for v in doc.transition.keys() {
        if !st.index.contains_key(v.as_str()) {
            strongconnect(v.as_str(), succ, &mut st);
        }
    }
    st.sccs
}

/// Tarjan mutable bookkeeping, bundled so `strongconnect` stays at three
/// parameters.
#[derive(Default)]
struct TarjanState<'a> {
    index: BTreeMap<&'a str, usize>,
    low: BTreeMap<&'a str, usize>,
    stack: Vec<&'a str>,
    on_stack: BTreeSet<&'a str>,
    next: usize,
    sccs: Vec<Vec<&'a str>>,
}

/// Tarjan's strongconnect for one root. Recursion depth is bounded by the
/// transition count — skill nets are tiny, so the simple form wins.
fn strongconnect<'a>(
    v: &'a str,
    succ: &BTreeMap<&'a str, Vec<Edge<'a>>>,
    st: &mut TarjanState<'a>,
) {
    st.visit(v);
    for &(_, _, w) in succ.get(v).into_iter().flatten() {
        if !st.index.contains_key(w) {
            strongconnect(w, succ, st);
            st.min_low(v, st.low[w]);
        } else if st.on_stack.contains(w) {
            st.min_low(v, st.index[w]);
        }
    }
    if st.low[v] == st.index[v] {
        st.emit_component(v);
    }
}

/// First cycle within `members` that starts and ends at `start`, found by DFS
/// over sorted edges; returns the closing path of edges. Strong connectivity
/// guarantees one exists; the simple-path search is exhaustive, which is fine
/// for the tiny SCCs of skill nets.
fn find_cycle<'a>(
    start: &'a str,
    members: &BTreeSet<&'a str>,
    succ: &BTreeMap<&'a str, Vec<Edge<'a>>>,
) -> Option<Vec<Edge<'a>>> {
    let mut search = CycleSearch {
        start,
        members,
        succ,
        on_path: BTreeSet::from([start]),
        path: Vec::new(),
    };
    search.dfs(start)
}

/// Mutable bookkeeping for the simple-path cycle search: the root, the SCC
/// members the path may traverse, sorted successor edges, and the path so far.
struct CycleSearch<'a, 'g> {
    start: &'a str,
    members: &'g BTreeSet<&'a str>,
    succ: &'g BTreeMap<&'a str, Vec<Edge<'a>>>,
    on_path: BTreeSet<&'a str>,
    path: Vec<Edge<'a>>,
}

impl<'a, 'g> CycleSearch<'a, 'g> {
    /// DFS from `cur` over sorted edges: the first cycle closing at `start`.
    fn dfs(&mut self, cur: &'a str) -> Option<Vec<Edge<'a>>> {
        let succ = self.succ;
        for &edge in succ.get(cur)? {
            if let Some(cycle) = self.extend(edge) {
                return Some(cycle);
            }
        }
        None
    }

    /// Follow one member edge: close the cycle, recurse deeper, or skip it.
    fn extend(&mut self, (from, place, to): Edge<'a>) -> Option<Vec<Edge<'a>>> {
        if !self.members.contains(to) {
            return None;
        }
        if to == self.start {
            return Some(self.closing_cycle((from, place, to)));
        }
        self.descend((from, place, to))
    }

    /// Push the edge onto the path and recurse, backtracking on failure.
    fn descend(&mut self, edge: Edge<'a>) -> Option<Vec<Edge<'a>>> {
        if !self.on_path.insert(edge.2) {
            return None;
        }
        self.path.push(edge);
        let found = self.dfs(edge.2);
        if found.is_none() {
            self.path.pop();
            self.on_path.remove(edge.2);
        }
        found
    }

    /// The current path plus the closing edge, as the witness cycle.
    fn closing_cycle(&self, edge: Edge<'a>) -> Vec<Edge<'a>> {
        self.path.iter().copied().chain(Some(edge)).collect()
    }
}
