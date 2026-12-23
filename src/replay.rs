//! Replay: validate an agent's firing log against the net. This is the
//! runtime gate — an agent cannot mint evidence or skip gated steps.

use crate::checks::Finding;
use crate::model::NetDoc;
use crate::semantics::Marking;
use serde::Deserialize;
use std::collections::BTreeSet;

mod contracts;
mod step;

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

/// Optional replay inputs (bundled to bound parameters).
#[derive(Debug, Clone, Copy, Default)]
pub struct ReplayOptions<'a> {
    /// 1-based physical log line of each event; absent means event order.
    pub lines: Option<&'a [usize]>,
    /// Report a mismatch when the log ends outside every declared terminal.
    pub require_terminal: bool,
}

/// What replay carries between events.
pub(crate) struct State {
    marking: Marking,
    priors: BTreeSet<String>,
}

impl State {
    /// The tokens on the places; empty places are absent.
    pub(crate) fn marking(&self) -> &Marking {
        &self.marking
    }
}

/// One event in context (bundled to bound parameters).
struct Step<'a> {
    doc: &'a NetDoc,
    event: &'a ReplayEvent,
    line: usize,
}

/// Validate the log against the net; an empty result means the log conforms.
pub fn replay(doc: &NetDoc, log: &[ReplayEvent]) -> Vec<Finding> {
    replay_with(doc, log, &ReplayOptions::default())
}

/// [`replay`] with explicit log line numbers and end-of-log requirements.
pub fn replay_with(doc: &NetDoc, log: &[ReplayEvent], opts: &ReplayOptions) -> Vec<Finding> {
    let (state, mut findings) = replay_state(doc, log, opts.lines);
    if opts.require_terminal {
        findings.extend(terminal_finding(doc, &state.marking));
    }
    findings
}

/// The state after the whole log, with every finding on the way. `lines` is
/// [`ReplayOptions::lines`].
pub(crate) fn replay_state(
    doc: &NetDoc,
    log: &[ReplayEvent],
    lines: Option<&[usize]>,
) -> (State, Vec<Finding>) {
    let marking = doc.initial_marking();
    let priors = marking.keys().cloned().collect();
    let mut state = State { marking, priors };
    let findings = log
        .iter()
        .enumerate()
        .flat_map(|(i, event)| {
            let line = lines.and_then(|l| l.get(i).copied()).unwrap_or(i + 1);
            step::step(&Step { doc, event, line }, &mut state)
        })
        .collect();
    (state, findings)
}

/// Findings of one event that is not in the log, tried after `state`; their
/// witnesses cite no log line.
pub(crate) fn try_event(doc: &NetDoc, event: &ReplayEvent, mut state: State) -> Vec<Finding> {
    let line = 0;
    let findings = step::step(&Step { doc, event, line }, &mut state);
    findings.into_iter().map(without_line).collect()
}

fn without_line(finding: Finding) -> Finding {
    let cited = finding.witness.strip_prefix("log line 0: ");
    let witness = cited.unwrap_or(&finding.witness).to_owned();
    Finding { witness, ..finding }
}

/// A mismatch when no declared terminal place holds a token.
fn terminal_finding(doc: &NetDoc, marking: &Marking) -> Option<Finding> {
    let reached = doc
        .net
        .terminal
        .iter()
        .any(|p| marking.get(p).is_some_and(|n| *n > 0));
    let text = format!("log ends with no terminal marked (final marking {marking:?})");
    (!reached).then(|| Finding {
        kind: crate::checks::FindingKind::ReplayMismatch,
        label: crate::checks::Label::Proved,
        witness: format!("end of log: {text}"),
    })
}
