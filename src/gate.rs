//! Live gate: decide one event against a net and the log so far.
//!
//! Purpose: answer whether an agent may take a step (`pre`) or whether a
//! finished step counts (`post`).
//! Responsibilities: halt on a net or log that cannot be trusted, try the
//! event on the replayed state, and map its findings to a [`Decision`].
//! Rationale: the log alone determines the marking, so a decision is a pure
//! function of its inputs; files and harness formats belong to the callers.

use crate::checks::{Finding, static_checks};
use crate::model::{Kind, NetDoc, Transition};
use crate::replay::{ReplayEvent, replay_state, try_event};
use serde::Serialize;

/// When the event is judged, relative to its operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    /// Before it runs: `exit` and `actor` of the event are ignored.
    Pre,
    /// After it ran: the event must meet its transition's contract.
    Post,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    Allow,
    Deny,
    /// An enabled `sem` step: a declared judge must vouch for it.
    NeedsJudge,
    /// The net or the log cannot be trusted, so no event can be decided.
    Halted,
}

impl Verdict {
    /// Process exit code of the verdict.
    pub fn exit(self) -> i32 {
        match self {
            Verdict::Allow => 0,
            Verdict::Deny | Verdict::Halted => 3,
            Verdict::NeedsJudge => 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub decision: Verdict,
    /// Why the verdict is `deny` or `halted`.
    pub reason: Option<String>,
    /// The declared judges; empty unless the verdict is `needs-judge`.
    pub judges: Vec<String>,
}

impl Decision {
    fn refused(decision: Verdict, reason: String) -> Self {
        Self {
            decision,
            reason: Some(reason),
            judges: Vec::new(),
        }
    }
}

pub struct Request<'a> {
    pub phase: Phase,
    pub event: &'a ReplayEvent,
}

/// A log with the 1-based physical line of each event; absent means event
/// order.
pub(crate) struct History<'a> {
    pub events: &'a [ReplayEvent],
    pub lines: Option<&'a [usize]>,
}

/// Decide `request` after `log`. Neither is changed.
pub fn decide(doc: &NetDoc, log: &[ReplayEvent], request: &Request<'_>) -> Decision {
    let history = History {
        events: log,
        lines: None,
    };
    decide_after(doc, &history, request)
}

/// [`decide`] with explicit log line numbers.
pub(crate) fn decide_after(doc: &NetDoc, history: &History<'_>, request: &Request<'_>) -> Decision {
    if let Some(reason) = refusals(static_checks(doc)).next() {
        return Decision::refused(Verdict::Halted, reason);
    }
    let (state, findings) = replay_state(doc, history.events, history.lines);
    if let Some(reason) = refusals(findings).next() {
        return Decision::refused(Verdict::Halted, reason);
    }
    let transition = doc.transition.get(&request.event.transition);
    let findings = match request.phase {
        Phase::Pre => try_event(doc, &conforming(request.event, transition), state),
        Phase::Post => try_event(doc, request.event, state),
    };
    let reasons: Vec<String> = refusals(findings).collect();
    if !reasons.is_empty() {
        return Decision::refused(Verdict::Deny, reasons.join("; "));
    }
    accepted(request.phase, transition)
}

/// Witnesses of the violation (3) and malformed (4) findings. An unresolved
/// remote outcome (6) refuses nothing.
fn refusals(findings: Vec<Finding>) -> impl Iterator<Item = String> {
    findings
        .into_iter()
        .filter(|f| matches!(f.kind.class(), 3 | 4))
        .map(|f| f.witness)
}

/// The proposed event as it would read had it met its contract, so that only
/// the marking and the gates can refuse it.
fn conforming(event: &ReplayEvent, transition: Option<&Transition>) -> ReplayEvent {
    ReplayEvent {
        transition: event.transition.clone(),
        exit: transition.and_then(|t| t.expect_exit),
        actor: transition.and_then(|t| t.judges.first().cloned()),
    }
}

fn accepted(phase: Phase, transition: Option<&Transition>) -> Decision {
    let judged = transition.filter(|t| phase == Phase::Pre && t.kind == Kind::Sem);
    Decision {
        decision: judged.map_or(Verdict::Allow, |_| Verdict::NeedsJudge),
        reason: None,
        judges: judged.map(|t| t.judges.clone()).unwrap_or_default(),
    }
}
