//! Exploration nodes for `reach::explore`.
//!
//! Purpose: the queued-state type and the pure helpers around it.
//!
//! Responsibilities:
//! - `Node`: marking, priors, witness path, and first outcome-unknown
//!   transition of one queued state, with its dedup `Key`;
//! - `Attempt`: the transition being expanded;
//! - `fired` / `failed`: the two successors of an attempt (a failed `prob`
//!   attempt consumes its inputs and produces nothing);
//! - `outcomes`: which of those a transition explores, from its `p`;
//! - witness text helpers.
//!
//! Rationale: keeps `reach.rs` to the search loop and finding bookkeeping.
//! Everything here is a pure function of a `NetDoc` and a node; firing itself
//! stays in `semantics`.

use crate::model::{Kind, NetDoc, Transition};
use crate::semantics::{self, Marking};
use std::collections::BTreeSet;

/// Gate-relevant prior subset: only places some gate `requires_prior` matter
/// for distinguishing paths; the rest is context-free for reachability.
pub(super) fn gate_relevant_priors(doc: &NetDoc, priors: &BTreeSet<String>) -> BTreeSet<String> {
    let required: BTreeSet<String> = doc
        .place
        .values()
        .filter_map(|p| p.gate.as_ref().map(|g| g.requires_prior.clone()))
        .collect();
    priors.intersection(&required).cloned().collect()
}

/// One enabled transition under exploration: its name and definition.
pub(super) struct Attempt<'a> {
    pub(super) name: &'a str,
    pub(super) t: &'a Transition,
}

/// Dedup key: marking, gate-relevant priors, outcome uncertainty.
pub(super) type Key = (Marking, BTreeSet<String>, bool);

/// Path segment suffix marking a failed `prob` attempt.
pub(super) const FAILED: &str = " (failed)";

/// A queued state: marking, places ever marked on its path (priors), the
/// firing sequence so far (witnesses), and the first outcome-unknown
/// transition on the path, if any (uncertainty poisons terminal proofs).
pub(super) struct Node {
    pub(super) marking: Marking,
    pub(super) priors: BTreeSet<String>,
    pub(super) path: Vec<String>,
    pub(super) unknown: Option<String>,
}

impl Node {
    pub(super) fn key(&self, doc: &NetDoc) -> Key {
        (
            self.marking.clone(),
            gate_relevant_priors(doc, &self.priors),
            self.unknown.is_some(),
        )
    }

    fn step(&self, segment: String) -> Vec<String> {
        self.path.iter().cloned().chain([segment]).collect()
    }

    fn unknown_after(&self, a: &Attempt) -> Option<String> {
        let own = || a.t.outcome_unknown().then(|| a.name.to_owned());
        self.unknown.clone().or_else(own)
    }

    /// Successor where the attempt fired.
    pub(super) fn fired(&self, doc: &NetDoc, a: &Attempt) -> Node {
        let marking = semantics::fire(doc, &self.marking, a.t);
        let priors = self.priors.iter().chain(self.marking.keys());
        Node {
            priors: priors.chain(marking.keys()).cloned().collect(),
            marking,
            path: self.step(a.name.to_owned()),
            unknown: self.unknown_after(a),
        }
    }

    /// Successor where the `prob` attempt failed: inputs consumed, nothing
    /// produced.
    pub(super) fn failed(&self, a: &Attempt) -> Node {
        Node {
            marking: semantics::consume(&self.marking, a.t),
            priors: self
                .priors
                .iter()
                .chain(self.marking.keys())
                .cloned()
                .collect(),
            path: self.step(format!("{}{FAILED}", a.name)),
            unknown: self.unknown_after(a),
        }
    }
}

/// Which outcomes of an enabled transition are explored: (fires, fails).
/// Only a `prob` transition can fail, and only when p < 1; it fires only
/// when p > 0.
pub(super) fn outcomes(t: &Transition) -> (bool, bool) {
    match (t.kind, t.p) {
        (Kind::Prob, Some(p)) => (p > 0.0, p < 1.0),
        _ => (true, false),
    }
}

pub(super) fn marked(marking: &Marking, place: &str) -> bool {
    marking.get(place).copied().unwrap_or(0) > 0
}

pub(super) fn path_text(path: &[String]) -> String {
    match path.is_empty() {
        true => "init".to_string(),
        false => format!("init -> {}", path.join(" -> ")),
    }
}

pub(super) fn uncertain_witness(tname: &str, first_unknown: &str, path: &[String]) -> String {
    format!(
        "terminal place `{tname}` is reached only through outcome-unknown transition `{first_unknown}` (path `init -> {}`): the remote outcome is unresolved, so terminal success is not proved",
        path.join(" -> ")
    )
}
