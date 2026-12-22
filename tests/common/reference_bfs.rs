//! Independent reference BFS over small capacity-bounded det nets.
//!
//! Purpose: an oracle for `reach::explore`'s state count that shares no code
//! with `semantics`.
//!
//! Responsibilities: a four-place marking model, the enabled/firing rule, and
//! a layered reachability count — each function tiny and branch-free.
//!
//! Rationale: the property test must compare the kernel against a second
//! implementation, so the rule is restated here from the spec, not imported.

use std::collections::{BTreeSet, HashSet};

/// Per-place capacity of the generated nets.
pub const CAP: usize = 2;
pub type Spec = Vec<(Vec<usize>, Vec<usize>)>;
pub type Marks = [usize; 4];

/// Sorted, duplicate-free arc list.
pub fn arcs(v: &[usize]) -> Vec<usize> {
    let unique: BTreeSet<usize> = v.iter().copied().collect();
    unique.into_iter().collect()
}

/// A transition's (inputs, outputs), deduplicated.
type Arcs<'a> = (&'a [usize], &'a [usize]);

fn inputs_marked(m: Marks, (from, _): Arcs) -> bool {
    from.iter().all(|p| m[*p] > 0)
}

fn has_room(m: Marks, (from, to): Arcs) -> bool {
    to.iter().all(|p| m[*p] < CAP || from.contains(p))
}

fn enabled(m: Marks, arcs: Arcs) -> bool {
    inputs_marked(m, arcs) && has_room(m, arcs)
}

/// Consume one token per input, then produce one per output, capped.
fn apply(m: Marks, (from, to): Arcs) -> Marks {
    let eaten: Marks = std::array::from_fn(|i| m[i] - usize::from(from.contains(&i)));
    std::array::from_fn(|i| (eaten[i] + usize::from(to.contains(&i))).min(CAP))
}

fn step(m: Marks, (from, to): &(Vec<usize>, Vec<usize>)) -> Option<Marks> {
    let (from, to) = (arcs(from), arcs(to));
    let arcs = (from.as_slice(), to.as_slice());
    enabled(m, arcs).then(|| apply(m, arcs))
}

fn successors(spec: &Spec, m: Marks) -> Vec<Marks> {
    spec.iter().filter_map(|t| step(m, t)).collect()
}

/// BFS state: every marking seen so far, and the newest layer of them.
type Layer = (HashSet<Marks>, Vec<Marks>);

fn fresh_markings(spec: &Spec, (seen, frontier): &Layer) -> HashSet<Marks> {
    let next = frontier.iter().flat_map(|m| successors(spec, *m));
    next.filter(|n| !seen.contains(n)).collect()
}

fn reach(spec: &Spec, layer: Layer) -> usize {
    let fresh = fresh_markings(spec, &layer);
    if fresh.is_empty() {
        return layer.0.len();
    }
    let all = layer.0.union(&fresh).copied().collect();
    reach(spec, (all, fresh.into_iter().collect()))
}

/// Number of distinct markings reachable from `init`.
pub fn reference_count(spec: &Spec, init: Marks) -> usize {
    reach(spec, (HashSet::from([init]), vec![init]))
}
