//! Ceiling-induced dead markings for `reach::explore`.
//!
//! Purpose: tell a dead marking that exists only because of the implicit
//! token ceiling from one that is a fact about the net.
//!
//! Responsibilities:
//! - `ceiling_blockers`: the places that keep ceiling-blocked transitions
//!   disabled at a dead marking (empty when the marking is a proved deadlock);
//! - `ceiling_note`: the witness suffix naming those places.
//!
//! Rationale: a place with no declared `capacity` is bounded by the kernel's
//! `TOKEN_CEILING`, an exploration artifact. A transition whose inputs are all
//! marked and whose only blockers are such full places would fire were the
//! ceiling higher, so the deadlock is a hypothesis, not a proved fact
//! (clarify-check-outcomes D2). Local to the dead marking; no re-exploration.

use crate::model::{NetDoc, Transition};
use crate::semantics::{Marking, TOKEN_CEILING, ceiling, unmarked_inputs};
use std::collections::BTreeSet;

/// Outputs of `t` that keep it disabled: full, and not freed by consuming
/// the same place as an input (self-loop).
fn full_outputs<'a>(doc: &NetDoc, marking: &Marking, t: &'a Transition) -> Vec<&'a str> {
    let count = |p: &str| marking.get(p).copied().unwrap_or(0);
    let full = |p: &&String| count(p.as_str()) >= ceiling(doc, p.as_str());
    t.to.iter()
        .filter(|p| !t.from.contains(*p))
        .filter(full)
        .map(String::as_str)
        .collect()
}

/// A place whose bound is the implicit ceiling, not a declared capacity.
fn implicit(doc: &NetDoc, place: &str) -> bool {
    doc.place.get(place).and_then(|p| p.capacity).is_none()
}

/// Places blocking transitions that have every input marked and are held
/// back only by implicit-ceiling places; empty when no transition is.
pub(super) fn ceiling_blockers<'a>(doc: &'a NetDoc, marking: &Marking) -> BTreeSet<&'a str> {
    doc.transition
        .values()
        .filter(|t| unmarked_inputs(marking, t).next().is_none())
        .map(|t| full_outputs(doc, marking, t))
        .filter(|full| !full.is_empty() && full.iter().all(|p| implicit(doc, p)))
        .flatten()
        .collect()
}

/// Witness suffix: `(implicit ceiling 8 on `a`, `b`)`.
pub(super) fn ceiling_note(blockers: &BTreeSet<&str>) -> String {
    let places: Vec<String> = blockers.iter().map(|p| format!("`{p}`")).collect();
    format!(
        "(implicit ceiling {TOKEN_CEILING} on {})",
        places.join(", ")
    )
}
