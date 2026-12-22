//! Net loading for the CLI: raw parse, and parse paired with static findings.
//!
//! Purpose: the single place where a net document is read from disk and, when
//! a command needs it, checked once for well-formedness and provenance.
//! Responsibilities: `load_net` (parse only), `load_checked_net` (parse plus
//! `checks::static_checks`), and the dangling-reference predicates that the
//! refusal policies of `check`, `prob`, and `merge` share.
//! Rationale: static checks used to run only inside `check`, so the other
//! commands consumed unvalidated documents; each command now chooses its
//! refusal policy from the findings this module hands back.

use crate::checks::{Finding, FindingKind, static_checks};
use crate::model::NetDoc;

/// Read and parse a net document; no static checks.
pub(super) fn load_net(path: &str) -> Result<NetDoc, crate::HeavenError> {
    let text = std::fs::read_to_string(path)?;
    NetDoc::parse(&text)
}

/// Read and parse a net document, pairing it with its static findings.
pub(super) fn load_checked_net(path: &str) -> Result<(NetDoc, Vec<Finding>), crate::HeavenError> {
    let doc = load_net(path)?;
    let findings = static_checks(&doc);
    Ok((doc, findings))
}

/// Whether any finding is a dangling reference (ghost place).
pub(super) fn has_dangling(findings: &[Finding]) -> bool {
    findings.iter().any(|f| f.kind == FindingKind::DanglingArc)
}

/// The dangling-reference findings among `findings`.
pub(super) fn dangling_of(findings: &[Finding]) -> Vec<Finding> {
    findings
        .iter()
        .filter(|f| f.kind == FindingKind::DanglingArc)
        .cloned()
        .collect()
}
