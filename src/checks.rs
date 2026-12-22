//! Static checks: findings carry a kind, an epistemic label, and a witness.

use crate::model::{NetDoc, Transition};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub kind: FindingKind,
    pub label: Label,
    pub witness: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FindingKind {
    /// Arc references an unknown place (malformed document).
    DanglingArc,
    /// Non-`det` transition produces into an evidence place.
    ForgedEvidence,
    /// A path produced into a gated place without the required prior.
    GateViolation,
    /// A reachable marking has no enabled transitions and no terminal token.
    Deadlock,
    /// A terminal place is unreachable (hypothesis — bounded scope only).
    UnreachableTerminal,
    /// A replay event contradicts the net.
    ReplayMismatch,
    /// Composition conflict at an undeclared seam.
    MergeConflict,
    /// A fired operation's remote outcome is unresolved (declared
    /// `outcome = "unknown"`): it may have taken effect remotely, so
    /// reconciliation is owed before a duplicative retry.
    UnknownOutcome,
    /// A retry loop with no declared capacity or drain place: the implicit
    /// token ceiling is its only control (hypothesis).
    UncontrolledLoop,
    /// A dead non-terminal marking that exists only because an output place
    /// with no declared capacity sits at the implicit token ceiling
    /// (hypothesis — declaring a capacity makes it a proved `Deadlock`).
    CeilingDeadlock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Label {
    /// Established by exhaustive exploration within the stated bounds.
    Proved,
    /// Suspected, never verified.
    Hypothesis,
    /// Undecided: a remote outcome is unresolved, so the run cannot decide.
    Unknown,
}

impl FindingKind {
    /// Exit-code class: violation=3, malformed document=4, hypothesis=6.
    pub fn class(self) -> i32 {
        match self {
            FindingKind::Deadlock
            | FindingKind::GateViolation
            | FindingKind::ForgedEvidence
            | FindingKind::ReplayMismatch
            | FindingKind::MergeConflict => 3,
            FindingKind::DanglingArc => 4,
            FindingKind::UnreachableTerminal
            | FindingKind::UnknownOutcome
            | FindingKind::UncontrolledLoop
            | FindingKind::CeilingDeadlock => 6,
        }
    }
}

/// Exit code for a set of findings: the lowest-numbered class present, or 0.
pub fn finding_exit(findings: &[Finding]) -> i32 {
    findings.iter().map(|f| f.kind.class()).min().unwrap_or(0)
}

/// Gates on `t.to` violated by producing without the prior marked earlier
/// on the same run. Returns (place, required_prior) pairs; callers format
/// the witness for their context (exploration path vs replay event).
pub fn violated_gates(
    doc: &NetDoc,
    t: &Transition,
    priors: &BTreeSet<String>,
) -> Vec<(String, String)> {
    t.to.iter()
        .filter_map(|p| {
            doc.place
                .get(p)
                .and_then(|place| place.gate.as_ref())
                .filter(|gate| !priors.contains(&gate.requires_prior))
                .map(|gate| (p.clone(), gate.requires_prior.clone()))
        })
        .collect()
}

/// Dangling arcs: transitions referencing unknown places.
fn dangling_arcs(doc: &NetDoc) -> Vec<Finding> {
    doc.transition
        .iter()
        .flat_map(|(tname, t)| {
            t.from
                .iter()
                .chain(t.to.iter())
                .filter(|p| !doc.place.contains_key(*p))
                .map(move |p| Finding {
                    kind: FindingKind::DanglingArc,
                    label: Label::Proved,
                    witness: format!("transition `{tname}` references unknown place `{p}`"),
                })
        })
        .collect()
}

/// Dangling gate priors, terminal declarations, and initial-marking keys.
fn dangling_declarations(doc: &NetDoc) -> Vec<Finding> {
    gate_priors(doc)
        .into_iter()
        .chain(terminal_decls(doc))
        .chain(initial_decls(doc))
        .collect()
}

fn gate_priors(doc: &NetDoc) -> Vec<Finding> {
    doc.place
        .iter()
        .filter_map(|(pname, place)| {
            place
                .gate
                .as_ref()
                .filter(|gate| !doc.place.contains_key(&gate.requires_prior))
                .map(|gate| Finding {
                    kind: FindingKind::DanglingArc,
                    label: Label::Proved,
                    witness: format!(
                        "place `{pname}` gate references unknown prior place `{}`",
                        gate.requires_prior
                    ),
                })
        })
        .collect()
}

fn terminal_decls(doc: &NetDoc) -> Vec<Finding> {
    doc.net
        .terminal
        .iter()
        .filter(|t| !doc.place.contains_key(*t))
        .map(|t| Finding {
            kind: FindingKind::DanglingArc,
            label: Label::Proved,
            witness: format!("[net] terminal references unknown place `{t}`"),
        })
        .collect()
}

fn initial_decls(doc: &NetDoc) -> Vec<Finding> {
    doc.net
        .initial
        .keys()
        .filter(|k| !doc.place.contains_key(*k))
        .map(|k| Finding {
            kind: FindingKind::DanglingArc,
            label: Label::Proved,
            witness: format!("[net.initial] references unknown place `{k}`"),
        })
        .collect()
}

/// Token provenance: only `det` transitions may mint evidence.
fn forged_evidence(doc: &NetDoc) -> Vec<Finding> {
    use crate::model::Kind;

    doc.transition
        .iter()
        .flat_map(|(tname, t)| {
            t.to.iter().filter_map(move |p| {
                let mints = doc.place.get(p).is_some_and(|pl| pl.evidence) && t.kind != Kind::Det;
                mints.then_some(Finding {
                    kind: FindingKind::ForgedEvidence,
                    label: Label::Proved,
                    witness: format!(
                        "transition `{tname}` ({}) produces into evidence place `{p}`; only det transitions may mint evidence",
                        t.kind.kind_text()
                    ),
                })
            })
        })
        .collect()
}

/// Well-formedness + provenance checks (dangling arcs, forged evidence).
/// Gate violations and deadlocks are path properties — see `reach::explore`.
pub fn static_checks(doc: &crate::model::NetDoc) -> Vec<Finding> {
    [
        dangling_arcs(doc),
        dangling_declarations(doc),
        forged_evidence(doc),
    ]
    .concat()
}
