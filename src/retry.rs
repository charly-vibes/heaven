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
    // Re-consumption graph: t1 -> t2 via a declared place p when t1 produces
    // p and t2 consumes p (self-loop when t1 == t2). Undeclared places are
    // skipped — they are DanglingArc findings (class 4), and ghost places
    // never enter markings.
    let mut succ: BTreeMap<&str, Vec<Edge>> = BTreeMap::new();
    for (tname, t) in &doc.transition {
        for p in &t.to {
            if !doc.place.contains_key(p.as_str()) {
                continue;
            }
            for (uname, u) in &doc.transition {
                if u.from.iter().any(|q| q == p) {
                    succ.entry(tname.as_str()).or_default().push((
                        tname.as_str(),
                        p.as_str(),
                        uname.as_str(),
                    ));
                }
            }
        }
    }
    for edges in succ.values_mut() {
        edges.sort_unstable();
        edges.dedup();
    }

    // Tarjan's SCC over the re-consumption graph (sorted nodes: deterministic
    // components and order).
    let mut st = TarjanState {
        index: BTreeMap::new(),
        low: BTreeMap::new(),
        stack: Vec::new(),
        on_stack: BTreeSet::new(),
        next: 0,
        sccs: Vec::new(),
    };
    for v in doc.transition.keys() {
        if !st.index.contains_key(v.as_str()) {
            strongconnect(v.as_str(), &succ, &mut st);
        }
    }

    let mut findings = Vec::new();
    for scc in &st.sccs {
        // A single-transition SCC loops only via a self-edge; a larger SCC is
        // strongly connected, so it always contains a cycle.
        let has_cycle = scc.len() > 1
            || succ
                .get(scc[0])
                .is_some_and(|edges| edges.iter().any(|&(from, _, to)| from == to));
        if !has_cycle {
            continue;
        }

        // Loop places: declared places produced by one member and consumed by
        // another member of the same SCC — the re-consumable places.
        let members: BTreeSet<&str> = scc.iter().copied().collect();
        let mut loop_places: BTreeSet<&str> = BTreeSet::new();
        for t in scc {
            for p in &doc.transition[*t].to {
                if !doc.place.contains_key(p.as_str()) {
                    continue;
                }
                let consumed_in_loop = scc
                    .iter()
                    .any(|u| doc.transition[*u].from.iter().any(|q| q == p));
                if consumed_in_loop {
                    loop_places.insert(p.as_str());
                }
            }
        }
        // Declared capacity on a loop place is explicit loop control.
        let capacity_controlled = loop_places.iter().any(|p| doc.place[*p].capacity.is_some());
        // A wired retry budget: a loop transition consumes a drain place — a
        // declared place no transition produces into ("spent budget leaves
        // the net"). A drain no loop transition consumes is decoration, not
        // control: the ceiling remains the only bound.
        let drain_controlled = scc
            .iter()
            .any(|t| doc.transition[*t].from.iter().any(|p| is_drain(doc, p)));
        if capacity_controlled || drain_controlled {
            continue;
        }

        // Deterministic witness: the first cycle found by DFS from the
        // smallest-named member over sorted edges.
        let start = *members.iter().next().expect("non-empty SCC");
        let Some(cycle) = find_cycle(start, &members, &succ) else {
            continue; // unreachable for a cycle-bearing SCC
        };
        let mut names: Vec<&str> = Vec::with_capacity(cycle.len() * 2 + 1);
        for (i, (from, place, to)) in cycle.iter().enumerate() {
            names.push(from);
            names.push(place);
            if i + 1 == cycle.len() {
                names.push(to);
            }
        }
        findings.push(Finding {
            kind: FindingKind::UnreachableTerminal,
            label: Label::Hypothesis,
            witness: format!(
                "retry loop `{}` has no declared capacity or drain place; \
                 the implicit token ceiling is its only loop control",
                names.join(" -> ")
            ),
        });
    }
    findings
}

/// A drain place: declared, and no transition produces into it — tokens only
/// leave. The retry-budget idiom ("spent budget leaves the net").
fn is_drain(doc: &NetDoc, place: &str) -> bool {
    doc.place.contains_key(place)
        && !doc
            .transition
            .values()
            .any(|t| t.to.iter().any(|q| q.as_str() == place))
}

/// Tarjan mutable bookkeeping, bundled so `strongconnect` stays at two
/// parameters.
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
    st.index.insert(v, st.next);
    st.low.insert(v, st.next);
    st.next += 1;
    st.stack.push(v);
    st.on_stack.insert(v);
    if let Some(edges) = succ.get(v) {
        for &(_, _, w) in edges {
            if !st.index.contains_key(w) {
                strongconnect(w, succ, st);
                let low_w = st.low[w];
                if low_w < st.low[v] {
                    st.low.insert(v, low_w);
                }
            } else if st.on_stack.contains(w) {
                let index_w = st.index[w];
                if index_w < st.low[v] {
                    st.low.insert(v, index_w);
                }
            }
        }
    }
    if st.low[v] == st.index[v] {
        let mut component = Vec::new();
        while let Some(w) = st.stack.pop() {
            st.on_stack.remove(w);
            component.push(w);
            if w == v {
                break;
            }
        }
        st.sccs.push(component);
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
    fn dfs<'a>(
        cur: &'a str,
        start: &'a str,
        members: &BTreeSet<&'a str>,
        succ: &BTreeMap<&'a str, Vec<Edge<'a>>>,
        on_path: &mut BTreeSet<&'a str>,
        path: &mut Vec<Edge<'a>>,
    ) -> Option<Vec<Edge<'a>>> {
        let edges = succ.get(cur)?;
        for &(from, place, to) in edges {
            if !members.contains(to) {
                continue;
            }
            if to == start {
                let mut cycle = path.clone();
                cycle.push((from, place, to));
                return Some(cycle);
            }
            if on_path.insert(to) {
                path.push((from, place, to));
                if let Some(cycle) = dfs(to, start, members, succ, on_path, path) {
                    return Some(cycle);
                }
                path.pop();
                on_path.remove(to);
            }
        }
        None
    }
    let mut on_path = BTreeSet::new();
    on_path.insert(start);
    let mut path = Vec::new();
    dfs(start, start, members, succ, &mut on_path, &mut path)
}
