//! Per-event contract findings for replay.
//!
//! Purpose: the kind contracts (`det` exit, `sem` judge vouch) and the
//! witness constructors every replay finding shares.
//! Responsibilities: build `ReplayMismatch` / `UnknownOutcome` findings with
//! the `log line N:` prefix and check one event against its transition kind.
//! Rationale: keeps `replay` itself small and makes witness numbering a
//! single decision (1-based physical log lines, matching parse errors).

use super::Step;
use crate::checks::{Finding, FindingKind, Label};
use crate::model::{Kind, Transition};

/// A proved `ReplayMismatch` citing `log line N`.
pub(super) fn mismatch(line: usize, text: &str) -> Finding {
    Finding {
        kind: FindingKind::ReplayMismatch,
        label: Label::Proved,
        witness: format!("log line {line}: {text}"),
    }
}

/// The outcome-unknown fact for one fired event: the remote result is
/// unresolved (declared `outcome = "unknown"`), so the run cannot claim the
/// operation's remote effect as known — recorded as class 6, `unknown`.
pub(super) fn outcome_unknown_finding(line: usize, transition: &str) -> Finding {
    Finding {
        kind: FindingKind::UnknownOutcome,
        label: Label::Unknown,
        witness: format!(
            "log line {line}: `{transition}` fired with outcome unknown — the remote result is unresolved; reconcile before a duplicative retry"
        ),
    }
}

/// Findings from the transition-kind contract of one event.
pub(super) fn kind_findings(step: &Step, t: &Transition) -> Vec<Finding> {
    match t.kind {
        Kind::Det => det_findings(step, t),
        Kind::Sem => sem_findings(step, t),
        Kind::Prob => Vec::new(),
    }
}

fn det_findings(step: &Step, t: &Transition) -> Vec<Finding> {
    let ev = step.event;
    if ev.exit.is_some() && ev.exit == t.expect_exit {
        return Vec::new();
    }
    let text = format!(
        "det `{}` expects exit {:?}, log reports {:?}",
        ev.transition, t.expect_exit, ev.exit
    );
    vec![mismatch(step.line, &text)]
}

fn sem_findings(step: &Step, t: &Transition) -> Vec<Finding> {
    let name = &step.event.transition;
    let text = match &step.event.actor {
        None => format!(
            "sem `{name}` requires a judge vouch (declared judges: {:?})",
            t.judges
        ),
        Some(actor) if !t.judges.contains(actor) => format!(
            "sem `{name}` vouched by `{actor}` who is not a declared judge {:?}",
            t.judges
        ),
        Some(_) => return Vec::new(),
    };
    vec![mismatch(step.line, &text)]
}
