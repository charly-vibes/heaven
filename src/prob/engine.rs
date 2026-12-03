//! The marking engine: ceilings, enabled transitions, maximal-step
//! composition, and the breadth-first DTMC build over reachable markings.

use super::Marking;
use super::rational::Rational;
use crate::model::{Kind, NetDoc, Transition};
use crate::reach::TOKEN_CEILING;
use std::collections::{HashMap, VecDeque};

/// Places never exceed their ceiling: declared capacity, else the kernel's
/// implicit per-place default (same rule as `reach::explore`).
fn ceiling(doc: &NetDoc, place: &str) -> usize {
    doc.place
        .get(place)
        .and_then(|p| p.capacity)
        .unwrap_or(TOKEN_CEILING)
}

/// The enabled predicate, up front and mid-step: inputs marked, outputs
/// below ceiling or self-loop (same rule as `reach::explore`).
fn still_enabled(doc: &NetDoc, marking: &Marking, t: &Transition) -> bool {
    t.from
        .iter()
        .all(|p| marking.get(p).copied().unwrap_or(0) > 0)
        && t.to
            .iter()
            .all(|p| marking.get(p).copied().unwrap_or(0) < ceiling(doc, p) || t.from.contains(p))
}

/// Enabled transitions in canonical (declaration) order — same predicate
/// as `reach::explore`.
fn enabled<'a>(doc: &'a NetDoc, marking: &Marking) -> Vec<&'a str> {
    doc.transition
        .iter()
        .filter(|(_, t)| still_enabled(doc, marking, t))
        .map(|(name, _)| name.as_str())
        .collect()
}

/// Takes one token from `place`, dropping the place when it empties.
fn take_one(next: &mut Marking, place: &str) {
    let Some(c) = next.get_mut(place) else {
        return;
    };
    *c -= 1;
    if *c == 0 {
        next.remove(place);
    }
}

/// Consume one token per input (empty places leave the marking).
fn consume_inputs(marking: &Marking, t: &Transition) -> Marking {
    let mut next = marking.clone();
    for p in &t.from {
        take_one(&mut next, p);
    }
    next
}

/// Fire: consume, then produce, capped at the output's ceiling (the
/// consume-first order is what lets self-loops respect ceilings — mirrors
/// `reach::explore`).
fn fire(doc: &NetDoc, marking: &Marking, t: &Transition) -> Marking {
    let mut next = consume_inputs(marking, t);
    for p in &t.to {
        let room = ceiling(doc, p);
        let count = next.entry(p.clone()).or_insert(0);
        if *count < room {
            *count += 1;
        }
    }
    next
}

/// One maximal-step composition: the net and the enabled names still to
/// attempt, in order.
struct StepCtx<'a> {
    doc: &'a NetDoc,
    enabled: &'a [&'a str],
}

/// The walk state threaded through the recursion: next index into
/// `enabled`, the marking so far, and its probability weight.
struct Walk {
    idx: usize,
    marking: Marking,
    weight: Rational,
}

/// The step's opening walk: state 0 of the composition, full marking,
/// certainty.
fn step_from(marking: &Marking) -> Walk {
    Walk {
        idx: 0,
        marking: marking.clone(),
        weight: Rational::ONE,
    }
}

/// Advance one position: past the last name the step is complete.
fn advance(idx: usize, marking: Marking, weight: Rational) -> Walk {
    Walk {
        idx: idx + 1,
        marking,
        weight,
    }
}

/// Compose one maximal step: `enabled[idx..]` attempt in order against
/// `walk.marking`; a transition that an earlier firing in the same step
/// disabled (tokens consumed, room filled) does not attempt. Returns the
/// reachable (marking, weight) pairs in composition order. `None` on
/// exactness overflow — honest UNKNOWN.
fn compose_step(ctx: &StepCtx<'_>, walk: Walk) -> Option<Vec<(Marking, Rational)>> {
    let Some(&name) = ctx.enabled.get(walk.idx) else {
        return Some(vec![(walk.marking, walk.weight)]);
    };
    let t = &ctx.doc.transition[name];
    if !still_enabled(ctx.doc, &walk.marking, t) {
        return compose_step(ctx, advance(walk.idx, walk.marking, walk.weight));
    }
    if t.kind == Kind::Prob {
        compose_prob_branch(ctx, walk, t)
    } else {
        compose_step(
            ctx,
            advance(walk.idx, fire(ctx.doc, &walk.marking, t), walk.weight),
        )
    }
}

/// The prob branch: fires with the declared `p`, fails with `1−p` (a
/// failed attempt burns its inputs and produces nothing). Fire-branch
/// outcomes come first, fail-branch after — the order the step pushed.
fn compose_prob_branch(
    ctx: &StepCtx<'_>,
    walk: Walk,
    t: &Transition,
) -> Option<Vec<(Marking, Rational)>> {
    let p = Rational::declared_p(t.p.expect("prob parses only with declared p"));
    let fired = compose_step(
        ctx,
        advance(
            walk.idx,
            fire(ctx.doc, &walk.marking, t),
            walk.weight.mul(p)?,
        ),
    )?;
    let failed = compose_step(
        ctx,
        advance(
            walk.idx,
            consume_inputs(&walk.marking, t),
            walk.weight.mul(Rational::ONE.sub(p)?)?,
        ),
    )?;
    Some(fired.into_iter().chain(failed).collect())
}

/// True when any declared terminal place holds a token.
fn terminal_marked(doc: &NetDoc, marking: &Marking) -> bool {
    doc.net
        .terminal
        .iter()
        .any(|t| marking.get(t).copied().unwrap_or(0) > 0)
}

/// The finite DTMC over reachable markings (first-terminal-contact
/// absorbing — continuation cannot change "ever marked").
pub(super) struct Dtmc {
    /// Successor edges `(state, weight)`; a state's edges sum to exactly 1.
    pub(super) edges: Vec<Vec<(usize, Rational)>>,
    pub(super) markings: Vec<Marking>,
    /// Absorbing success: a declared terminal place is marked.
    pub(super) absorbing: Vec<bool>,
    /// Absorbing failure: quiescent without any terminal place marked.
    pub(super) deadlocks: Vec<bool>,
}

/// The DTMC under construction plus its BFS worklist and dedup map.
struct Space {
    seen: HashMap<Marking, usize>,
    dtmc: Dtmc,
    queue: VecDeque<usize>,
}

impl Space {
    /// Fresh tables with `initial` as state 0, queued for expansion.
    fn seed(initial: Marking) -> Self {
        let mut seen = HashMap::new();
        seen.insert(initial.clone(), 0);
        Space {
            seen,
            dtmc: Dtmc {
                edges: vec![Vec::new()],
                markings: vec![initial],
                absorbing: vec![false],
                deadlocks: vec![false],
            },
            queue: VecDeque::from([0usize]),
        }
    }

    /// Registers `next` as a fresh state and queues it; returns its index.
    fn push_state(&mut self, next: Marking) -> usize {
        let i = self.dtmc.markings.len();
        self.seen.insert(next.clone(), i);
        self.dtmc.markings.push(next);
        self.dtmc.edges.push(Vec::new());
        self.dtmc.absorbing.push(false);
        self.dtmc.deadlocks.push(false);
        self.queue.push_back(i);
        i
    }

    /// Index of `next`, registering it as a fresh state when unknown.
    fn intern(&mut self, next: &Marking) -> usize {
        if let Some(&i) = self.seen.get(next) {
            return i;
        }
        self.push_state(next.clone())
    }
}

/// Links the step's successors: dedup on the marking, weighted edges out.
fn link_succs(space: &mut Space, idx: usize, succs: Vec<(Marking, Rational)>) {
    for (next, w) in succs {
        let succ_idx = space.intern(&next);
        space.dtmc.edges[idx].push((succ_idx, w));
    }
}

/// Expands one dequeued state: terminal contact absorbs (checked before
/// the quiescence test — a terminal deadlock is a clean stop, not a dead
/// end), quiescence deadlocks, otherwise the maximal step links the
/// successors. `None` on exactness overflow — honest UNKNOWN.
fn expand(doc: &NetDoc, space: &mut Space, idx: usize) -> Option<()> {
    let marking = &space.dtmc.markings[idx];
    if terminal_marked(doc, marking) {
        space.dtmc.absorbing[idx] = true;
        return Some(());
    }
    let enabled_now = enabled(doc, marking);
    if enabled_now.is_empty() {
        space.dtmc.deadlocks[idx] = true;
        return Some(());
    }
    let succs = compose_step(
        &StepCtx {
            doc,
            enabled: &enabled_now,
        },
        step_from(marking),
    )?;
    link_succs(space, idx, succs);
    Some(())
}

/// Breadth-first build over the kernel's markings, deduped on the marking
/// alone. Returns `None` (with the explored count) on budget exhaustion.
pub(super) fn build_dtmc(doc: &NetDoc, budget: usize) -> (Option<Dtmc>, usize) {
    let mut space = Space::seed(doc.initial_marking());
    let mut states = 0usize;
    while let Some(idx) = space.queue.pop_front() {
        if states >= budget {
            return (None, states);
        }
        states += 1;
        if expand(doc, &mut space, idx).is_none() {
            return (None, states);
        }
    }
    let Space { dtmc, .. } = space;
    (Some(dtmc), states)
}
