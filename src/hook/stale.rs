//! Withdrawal of evidence that no longer holds.
//!
//! Purpose: work out which `change` events to log when files changed or an
//! observed run failed.
//! Responsibilities: fire each `change` transition once per token it can
//! consume, and refuse to continue when evidence would stay behind.
//! Rationale: the events are planned before any is written, so a refusal
//! leaves the log, and the fingerprint in it, as they were and the next call
//! fails the same way instead of trusting the leftover evidence. Counting
//! tokens also bounds a `change` that puts back what it consumes.

use super::bindings::Bindings;
use crate::HeavenError;
use crate::gate::{self, Phase, Request, Verdict};
use crate::replay::ReplayEvent;
use crate::semantics;

/// The events that withdraw all evidence held after `log`; none when the log
/// contradicts the net, which the next decision reports.
pub(super) fn withdrawal(
    bindings: &Bindings,
    log: &[ReplayEvent],
) -> Result<Vec<ReplayEvent>, HeavenError> {
    let mut after = log.to_vec();
    for change in &bindings.change {
        drain(bindings, change, &mut after)?;
    }
    Ok(after.split_off(log.len()))
}

fn drain(bindings: &Bindings, change: &str, log: &mut Vec<ReplayEvent>) -> Result<(), HeavenError> {
    let event = bindings.completed(change);
    for _ in 0..available(bindings, change, log) {
        let request = Request {
            phase: Phase::Post,
            event: &event,
        };
        let decision = gate::decide(&bindings.net, log, &request);
        match decision.decision {
            Verdict::Allow => log.push(event.clone()),
            Verdict::Halted => return Ok(()),
            Verdict::Deny | Verdict::NeedsJudge => return Err(stuck(change, decision.reason)),
        }
    }
    Ok(())
}

/// How often `change` can fire on the tokens present after `log`.
fn available(bindings: &Bindings, change: &str, log: &[ReplayEvent]) -> usize {
    let transitions = &bindings.net.transition;
    let marking = log
        .iter()
        .filter_map(|event| transitions.get(&event.transition))
        .fold(bindings.net.initial_marking(), |mut marking, t| {
            semantics::fire_unbounded(&mut marking, t);
            marking
        });
    let inputs = transitions.get(change).into_iter().flat_map(|t| &t.from);
    let tokens = inputs.map(|place| marking.get(place).copied().unwrap_or(0));
    tokens.min().unwrap_or(0)
}

fn stuck(change: &str, reason: Option<String>) -> HeavenError {
    HeavenError::Parse(format!(
        "files changed, but the net does not let `{change}` withdraw the evidence: {}",
        reason.unwrap_or_default()
    ))
}
