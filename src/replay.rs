//! Replay: validate an agent's firing log against the net. This is the
//! runtime gate — an agent cannot mint evidence or skip gated steps.

use crate::checks::{Finding, FindingKind, Label};
use crate::model::Kind;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReplayEvent {
    pub transition: String,
    /// `det` transitions must report the declared `expect_exit`.
    #[serde(default)]
    pub exit: Option<i64>,
    /// `sem` transitions must be vouched by a declared judge.
    #[serde(default)]
    pub actor: Option<String>,
}

/// The outcome-unknown fact for one fired event: the remote result is
/// unresolved (declared `outcome = "unknown"`), so the run cannot claim the
/// operation's remote effect as known — recorded as class 6, `unknown`.
fn outcome_unknown_finding(event_index: usize, transition: &str) -> Finding {
    Finding {
        kind: FindingKind::UnknownOutcome,
        label: Label::Unknown,
        witness: format!(
            "event {event_index}: `{transition}` fired with outcome unknown — the remote result is unresolved; reconcile before a duplicative retry"
        ),
    }
}

/// Validate the log against the net; an empty result means the log conforms.
pub fn replay(doc: &crate::model::NetDoc, log: &[ReplayEvent]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut marking: BTreeMap<String, usize> = doc.initial_marking();
    let mut priors: BTreeSet<String> = marking.keys().cloned().collect();

    for (i, ev) in log.iter().enumerate() {
        let Some(t) = doc.transition.get(&ev.transition) else {
            findings.push(Finding {
                kind: FindingKind::ReplayMismatch,
                label: Label::Proved,
                witness: format!("event {i}: unknown transition `{}`", ev.transition),
            });
            continue;
        };
        let name = &ev.transition;

        // Kind contracts.
        match t.kind {
            Kind::Det => {
                if ev.exit.is_none() || ev.exit != t.expect_exit {
                    findings.push(Finding {
                        kind: FindingKind::ReplayMismatch,
                        label: Label::Proved,
                        witness: format!(
                            "event {i}: det `{name}` expects exit {:?}, log reports {:?}",
                            t.expect_exit, ev.exit
                        ),
                    });
                }
            }
            Kind::Sem => match &ev.actor {
                None => findings.push(Finding {
                    kind: FindingKind::ReplayMismatch,
                    label: Label::Proved,
                    witness: format!(
                        "event {i}: sem `{name}` requires a judge vouch (declared judges: {:?})",
                        t.judges
                    ),
                }),
                Some(actor) if !t.judges.contains(actor) => findings.push(Finding {
                    kind: FindingKind::ReplayMismatch,
                    label: Label::Proved,
                    witness: format!(
                        "event {i}: sem `{name}` vouched by `{actor}` who is not a declared judge {:?}",
                        t.judges
                    ),
                }),
                Some(_) => {}
            },
            Kind::Prob => {}
        }

        // Enabledness.
        let missing: Vec<String> = t
            .from
            .iter()
            .filter(|p| marking.get(*p).copied().unwrap_or(0) == 0)
            .cloned()
            .collect();
        if !missing.is_empty() {
            findings.push(Finding {
                kind: FindingKind::ReplayMismatch,
                label: Label::Proved,
                witness: format!(
                    "event {i}: `{name}` is not enabled (no token in {})",
                    missing.join(", ")
                ),
            });
            continue;
        }

        // Gates.
        for (place_name, prior) in crate::checks::violated_gates(doc, t, &priors) {
            findings.push(Finding {
                kind: FindingKind::GateViolation,
                label: Label::Proved,
                witness: format!(
                    "event {i}: producing into gated place `{place_name}` without prior `{prior}`"
                ),
            });
        }

        // Outcome uncertainty (heaven-78l / REQ-004): the operation fired —
        // it happened in the world, so the log stays valid and the marking
        // still advances below — but its remote effect is unresolved, and a
        // potentially duplicative retry is forbidden until reconciliation.
        if t.outcome_unknown() {
            findings.push(outcome_unknown_finding(i, name));
        }

        // Fire.
        for p in &t.from {
            if let Some(c) = marking.get_mut(p) {
                *c -= 1;
                if *c == 0 {
                    marking.remove(p);
                }
            }
        }
        for p in &t.to {
            *marking.entry(p.clone()).or_insert(0) += 1;
        }
        priors.extend(marking.keys().cloned());
    }

    findings
}
