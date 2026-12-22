//! One replayed event: enabledness, gates, outcome, firing, capacity.
//!
//! Purpose: the per-event transition of the replay state machine.
//! Responsibilities: report non-enabled events, gate violations, unresolved
//! outcomes and declared-capacity overflow; advance the marking unbounded.
//! Rationale: the log records what happened, so the marking always advances
//! once an event is enabled; declared capacities are checked after the fact
//! and only when a count rises above them (no cascade of repeat findings).

use super::contracts::{kind_findings, mismatch, outcome_unknown_finding};
use super::{State, Step};
use crate::checks::{Finding, FindingKind, Label, violated_gates};
use crate::model::Transition;
use crate::semantics::{self, Marking};
use std::collections::BTreeMap;

/// Replay one event against `state`, returning its findings.
pub(super) fn step(step: &Step, state: &mut State) -> Vec<Finding> {
    let Some(t) = step.doc.transition.get(&step.event.transition) else {
        let text = format!("unknown transition `{}`", step.event.transition);
        return vec![mismatch(step.line, &text)];
    };
    let mut out = kind_findings(step, t);
    if let Some(blocked) = not_enabled(step, t, state) {
        out.push(blocked);
        return out;
    }
    out.extend(gate_findings(step, t, state));
    // The operation fired — it happened in the world, so the log stays valid
    // and the marking advances — but a remote effect left unresolved forbids
    // a duplicative retry until reconciliation.
    if t.outcome_unknown() {
        out.push(outcome_unknown_finding(step.line, &step.event.transition));
    }
    out.extend(fire(step, t, state));
    out
}

/// The mismatch for an event whose inputs are not all marked.
fn not_enabled(step: &Step, t: &Transition, state: &State) -> Option<Finding> {
    let missing: Vec<&str> = semantics::unmarked_inputs(&state.marking, t)
        .map(String::as_str)
        .collect();
    let text = format!(
        "`{}` is not enabled (no token in {})",
        step.event.transition,
        missing.join(", ")
    );
    (!missing.is_empty()).then(|| mismatch(step.line, &text))
}

fn gate_findings(step: &Step, t: &Transition, state: &State) -> Vec<Finding> {
    violated_gates(step.doc, t, &state.priors)
        .into_iter()
        .map(|(place, prior)| Finding {
            kind: FindingKind::GateViolation,
            label: Label::Proved,
            witness: format!(
                "log line {}: producing into gated place `{place}` without prior `{prior}`",
                step.line
            ),
        })
        .collect()
}

/// Fire unbounded, then report declared-capacity overflow.
fn fire(step: &Step, t: &Transition, state: &mut State) -> Vec<Finding> {
    let before = output_counts(&state.marking, t);
    semantics::fire_unbounded(&mut state.marking, t);
    state.priors.extend(state.marking.keys().cloned());
    overflow_findings(step, &before, &state.marking)
}

fn output_counts<'a>(marking: &Marking, t: &'a Transition) -> BTreeMap<&'a str, usize> {
    t.to.iter()
        .map(|p| (p.as_str(), marking.get(p).copied().unwrap_or(0)))
        .collect()
}

/// Mismatch for each output place whose count rose above its declared capacity.
fn overflow_findings(
    step: &Step,
    before: &BTreeMap<&str, usize>,
    marking: &Marking,
) -> Vec<Finding> {
    before
        .iter()
        .filter_map(|(place, old)| {
            let cap = step.doc.place.get(*place)?.capacity?;
            let now = marking.get(*place).copied().unwrap_or(0);
            (now > cap && now > *old).then(|| {
                let text = format!(
                    "`{}` raises `{place}` to {now}, above its declared capacity {cap}",
                    step.event.transition
                );
                mismatch(step.line, &text)
            })
        })
        .collect()
}
