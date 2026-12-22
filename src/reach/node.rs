//! Exploration nodes for `reach::explore`.
//!
//! Purpose: the queued-state type and the pure helpers around it.
//!
//! Responsibilities:
//! - `Node`: marking, priors, witness tip (a shared parent-pointer list), and
//!   first outcome-unknown transition of one queued state, with its dedup
//!   `Key`;
//! - `Attempt`: the transition being expanded;
//! - `fired` / `failed`: the two successors of an attempt (a failed `prob`
//!   attempt consumes its inputs and produces nothing);
//! - `outcomes`: which of those a transition explores, from its `p`;
//! - witness text helpers.
//!
//! Rationale: keeps `reach.rs` to the search loop and finding bookkeeping.
//! Everything here is a pure function of a `NetDoc` and a node; firing itself
//! stays in `semantics`.

use super::trail::Tip;
use crate::model::{Kind, NetDoc, Transition};
use crate::semantics::{self, Marking};
use std::collections::BTreeSet;

/// The places some gate `requires_prior`: only these distinguish paths for
/// reachability, the rest of a node's priors is context-free. Computed once
/// per exploration.
pub(super) fn required_priors(doc: &NetDoc) -> BTreeSet<String> {
    doc.place
        .values()
        .filter_map(|p| p.gate.as_ref().map(|g| g.requires_prior.clone()))
        .collect()
}

/// One enabled transition under exploration: its name and definition.
pub(super) struct Attempt<'a> {
    pub(super) name: &'a str,
    pub(super) t: &'a Transition,
}

/// Dedup key: marking, gate-relevant priors, outcome uncertainty.
pub(super) type Key = (Marking, BTreeSet<String>, bool);

/// A queued state: marking, places ever marked on its path (priors), the
/// last link of its firing sequence in the `Trail` (witnesses; `None` for
/// the initial state), and the first outcome-unknown transition on the path,
/// if any (uncertainty poisons terminal proofs). A successor starts with its
/// parent's tip until the explorer links it.
pub(super) struct Node<'a> {
    pub(super) marking: Marking,
    pub(super) priors: BTreeSet<String>,
    pub(super) tip: Tip<'a>,
    pub(super) unknown: Option<String>,
}

impl<'a> Node<'a> {
    /// The dedup key; `required` is the exploration's `required_priors`.
    pub(super) fn key(&self, required: &BTreeSet<String>) -> Key {
        (
            self.marking.clone(),
            self.priors.intersection(required).cloned().collect(),
            self.unknown.is_some(),
        )
    }

    fn unknown_after(&self, a: &Attempt) -> Option<String> {
        let own = || a.t.outcome_unknown().then(|| a.name.to_owned());
        self.unknown.clone().or_else(own)
    }

    /// Successor where the attempt fired.
    pub(super) fn fired(&self, doc: &NetDoc, a: &Attempt) -> Node<'a> {
        let marking = semantics::fire(doc, &self.marking, a.t);
        let priors = self.priors.iter().chain(self.marking.keys());
        Node {
            priors: priors.chain(marking.keys()).cloned().collect(),
            marking,
            tip: self.tip.clone(),
            unknown: self.unknown_after(a),
        }
    }

    /// Successor where the `prob` attempt failed: inputs consumed, nothing
    /// produced.
    pub(super) fn failed(&self, a: &Attempt) -> Node<'a> {
        Node {
            marking: semantics::consume(&self.marking, a.t),
            priors: self
                .priors
                .iter()
                .chain(self.marking.keys())
                .cloned()
                .collect(),
            tip: self.tip.clone(),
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
