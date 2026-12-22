//! The kernel's firing semantics: markings, ceilings, enabledness, firing.
//!
//! Purpose: one definition of when a transition is enabled and what firing
//! it does to a marking.
//!
//! Responsibilities:
//! - the `Marking` representation (sparse: places holding zero tokens are
//!   absent) and the implicit per-place `TOKEN_CEILING`;
//! - `ceiling`: declared capacity, else the implicit ceiling;
//! - `unmarked_inputs`: the inputs lacking a token (replay's diagnostics);
//! - `enabled` / `enabled_names`: inputs marked, outputs below ceiling or
//!   self-loop (an output that is also an input is freed by consumption);
//! - `consume`: take one token per input, dropping emptied places;
//! - `fire`: consume, then produce, capped at each output's ceiling;
//! - `fire_unbounded`: consume then produce with no ceiling, in place — the
//!   replay rule (a recorded log is ground truth, so the implicit ceiling
//!   does not apply to it).
//!
//! Rationale: the firing rule used to be written out separately in the
//! reachability explorer, the probabilistic engine and replay, so a change
//! to one silently diverged from the others. Every consumer now calls this
//! module. Consume-first ordering in `fire` is what makes self-loops respect
//! ceilings. Pure functions over `(NetDoc, Marking, Transition)`; no
//! exploration state lives here.

use crate::model::{NetDoc, Transition};
use std::collections::BTreeMap;

/// Per-place token ceiling when no capacity is declared — keeps the state
/// space finite. Declared capacities below this are respected.
pub const TOKEN_CEILING: usize = 8;

/// A marking: tokens per place; places holding no tokens are absent.
pub type Marking = BTreeMap<String, usize>;

/// Places never exceed their ceiling: declared capacity, else the kernel's
/// implicit per-place default.
pub fn ceiling(doc: &NetDoc, place: &str) -> usize {
    doc.place
        .get(place)
        .and_then(|p| p.capacity)
        .unwrap_or(TOKEN_CEILING)
}

/// The inputs of `t` holding no token in `marking`, in declaration order.
pub fn unmarked_inputs<'a>(
    marking: &'a Marking,
    t: &'a Transition,
) -> impl Iterator<Item = &'a String> {
    t.from
        .iter()
        .filter(|p| marking.get(*p).copied().unwrap_or(0) == 0)
}

/// The enabled predicate: every input marked, every output below ceiling or
/// itself an input (self-loop).
pub fn enabled(doc: &NetDoc, marking: &Marking, t: &Transition) -> bool {
    unmarked_inputs(marking, t).next().is_none()
        && t.to
            .iter()
            .all(|p| marking.get(p).copied().unwrap_or(0) < ceiling(doc, p) || t.from.contains(p))
}

/// Names of the enabled transitions in canonical (declaration-map) order.
pub fn enabled_names<'a>(doc: &'a NetDoc, marking: &Marking) -> Vec<&'a str> {
    doc.transition
        .iter()
        .filter(|(_, t)| enabled(doc, marking, t))
        .map(|(name, _)| name.as_str())
        .collect()
}

/// Takes one token from `place`, dropping the place when it empties; an
/// unmarked place is left alone.
fn take_one(marking: Marking, place: &str) -> Marking {
    marking
        .into_iter()
        .filter_map(|(k, c)| match k == place {
            true => (c > 1).then_some((k, c - 1)),
            false => Some((k, c)),
        })
        .collect()
}

/// Adds one token to `place` unless it already holds `cap` (the entry is
/// created either way).
fn put_one(marking: Marking, place: &str, cap: usize) -> Marking {
    let count = marking.get(place).copied().unwrap_or(0);
    let next = count + usize::from(count < cap);
    marking
        .into_iter()
        .chain(std::iter::once((place.to_owned(), next)))
        .collect()
}

/// Consume one token per input (empty places leave the marking).
pub fn consume(marking: &Marking, t: &Transition) -> Marking {
    t.from.iter().fold(marking.clone(), |m, p| take_one(m, p))
}

/// Fire: consume, then produce, capped at each output's ceiling (the
/// consume-first order is what lets self-loops respect ceilings).
pub fn fire(doc: &NetDoc, marking: &Marking, t: &Transition) -> Marking {
    t.to.iter()
        .fold(consume(marking, t), |m, p| put_one(m, p, ceiling(doc, p)))
}

/// Fire in place with no ceiling: consume one token per input, produce one
/// per output. Replay's rule — the log records what happened, so the
/// implicit ceiling does not apply.
pub fn fire_unbounded(marking: &mut Marking, t: &Transition) {
    let consumed = t
        .from
        .iter()
        .fold(std::mem::take(marking), |m, p| take_one(m, p));
    *marking = t.to.iter().fold(consumed, |m, p| put_one(m, p, usize::MAX));
}
