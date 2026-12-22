//! Findings bookkeeping for `reach::explore`.
//!
//! Purpose: everything the search records about the states it visits.
//!
//! Responsibilities:
//! - which places were ever marked, and which by a clean (proved) path;
//! - terminals reached only through outcome-unknown paths, with witnesses;
//! - Deadlock findings, deduped by marking (a dead marking caused only by the
//!   implicit token ceiling is a `CeilingDeadlock` hypothesis instead), and
//!   gate violations, deduped per (transition, gated place);
//! - witness paths, rebuilt from a node's trail tip only for findings;
//! - the final finding list, including unreachable-terminal hypotheses.
//!
//! Rationale: separates "what did we learn" from "which state is next", so the
//! search loop in `reach.rs` stays small. No firing happens here.

use super::ceiling::{ceiling_blockers, ceiling_note};
use super::node::{Attempt, Node, marked, path_text, uncertain_witness};
use super::trail::path;
use crate::checks::{Finding, FindingKind, Label, violated_gates};
use crate::model::NetDoc;
use crate::semantics::Marking;
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub(super) struct Book<'a> {
    doc: &'a NetDoc,
    findings: Vec<Finding>,
    reported_gates: HashSet<(String, String)>,
    dead_markings: HashSet<Marking>,
    ever_marked: BTreeSet<String>,
    /// Terminals a clean path has marked — the proved subset.
    ever_marked_clean: BTreeSet<String>,
    /// Terminals reached only via uncertain paths, with provenance witnesses
    /// recorded at mark time (first uncertain path wins — BFS is
    /// deterministic).
    uncertain_witnesses: BTreeMap<String, String>,
}

fn unreachable_terminal(t: &str, states: usize) -> Finding {
    Finding {
        kind: FindingKind::UnreachableTerminal,
        label: Label::Hypothesis,
        witness: format!(
            "terminal place `{t}` was not reachable within the explored space ({states} states)"
        ),
    }
}

/// Witness for producing into a gated place without its prior: the firing
/// path including the violating transition, and the facts it violates.
fn gate_witness(fired: &[String], place: &str, prior: &str) -> String {
    let transition = fired.last().map_or("", String::as_str);
    format!(
        "{}: transition `{transition}` produces into gated place `{place}` without prior `{prior}`",
        path_text(fired)
    )
}

/// The finding for a dead non-terminal marking reached by `path`: a proved
/// Deadlock, or a CeilingDeadlock hypothesis when the implicit token ceiling
/// is what blocks a transition.
fn dead_finding(doc: &NetDoc, node: &Node, path: &[String]) -> Finding {
    let base = format!(
        "{} reaches a deadlock (no enabled transitions)",
        path_text(path)
    );
    let blockers = ceiling_blockers(doc, &node.marking);
    match blockers.is_empty() {
        true => Finding {
            kind: FindingKind::Deadlock,
            label: Label::Proved,
            witness: base,
        },
        false => Finding {
            kind: FindingKind::CeilingDeadlock,
            label: Label::Hypothesis,
            witness: format!("{base} {}", ceiling_note(&blockers)),
        },
    }
}

impl<'a> Book<'a> {
    pub(super) fn new(doc: &'a NetDoc) -> Self {
        Book {
            doc,
            findings: Vec::new(),
            reported_gates: HashSet::new(),
            dead_markings: HashSet::new(),
            ever_marked: BTreeSet::new(),
            ever_marked_clean: BTreeSet::new(),
            uncertain_witnesses: BTreeMap::new(),
        }
    }

    /// Note the places a visited state marks.
    pub(super) fn mark(&mut self, node: &Node) {
        self.ever_marked.extend(node.marking.keys().cloned());
        match &node.unknown {
            // An unresolved remote outcome upstream means this marking
            // cannot prove any terminal it touches; keep the witness.
            Some(first) => {
                let fresh = self.uncertain_marks(node, first);
                self.uncertain_witnesses.extend(fresh);
            }
            // A clean path proves every terminal it marks.
            None => self.ever_marked_clean.extend(node.marking.keys().cloned()),
        }
    }

    /// Witnesses for terminals this uncertain state marks for the first time.
    fn uncertain_marks(&self, node: &Node, first: &str) -> Vec<(String, String)> {
        let terminals = self.doc.net.terminal.iter();
        terminals
            .filter(|p| marked(&node.marking, p))
            .filter(|p| !self.uncertain_witnesses.contains_key(*p))
            .map(|p| (p.clone(), uncertain_witness(p, first, &path(&node.tip))))
            .collect()
    }

    /// A non-terminal quiescent marking is a Deadlock (or a CeilingDeadlock
    /// hypothesis), reported once per marking (first breadth-first witness).
    pub(super) fn deadlock(&mut self, node: &Node) {
        let terminals = self.doc.net.terminal.iter();
        let terminal_hit = terminals.into_iter().any(|p| marked(&node.marking, p));
        if terminal_hit || !self.dead_markings.insert(node.marking.clone()) {
            return;
        }
        let path = path(&node.tip);
        self.findings.push(dead_finding(self.doc, node, &path));
    }

    /// Producing into a gated place requires the prior to have been marked
    /// earlier on this path. Deduped per (transition, gated place) — the
    /// violation is one fact, not one fact per path prefix.
    pub(super) fn gates(&mut self, node: &Node, a: &Attempt) {
        for (place_name, prior) in violated_gates(self.doc, a.t, &node.priors) {
            if self
                .reported_gates
                .insert((a.name.to_owned(), place_name.clone()))
            {
                let mut fired = path(&node.tip);
                fired.push(a.name.to_owned());
                self.findings.push(Finding {
                    kind: FindingKind::GateViolation,
                    label: Label::Proved,
                    witness: gate_witness(&fired, &place_name, &prior),
                });
            }
        }
    }

    fn terminal_finding(&self, t: &str, states: usize) -> Option<Finding> {
        if !self.ever_marked.contains(t) {
            return Some(unreachable_terminal(t, states));
        }
        if self.ever_marked_clean.contains(t) {
            return None;
        }
        // Marked, but only through outcome-unknown paths — a proved
        // "reached" would be a false success. Report the hypothesis with its
        // provenance instead (class 6, never a clean pass).
        let witness = self.uncertain_witnesses.get(t);
        Some(Finding {
            kind: FindingKind::UnreachableTerminal,
            label: Label::Unknown,
            witness: witness
                .expect("uncertain-only terminal has a witness recorded at mark time")
                .clone(),
        })
    }

    /// Exploration findings, then terminal hypotheses.
    pub(super) fn findings(self, states: usize) -> Vec<Finding> {
        let terminals = self.doc.net.terminal.iter();
        let tail: Vec<Finding> = terminals
            .filter_map(|t| self.terminal_finding(t, states))
            .collect();
        self.findings.into_iter().chain(tail).collect()
    }
}
