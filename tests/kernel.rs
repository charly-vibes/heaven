//! Kernel tests: model parsing and static checks.
//! These encode the SkillNet contracts from the 2026-12-02 research
//! conversations (catitas 6b0fa3cb / 3c25ea53 / 6b0fa884 / 6b107020).

mod common;

use common::nets;
use heaven::checks::{FindingKind, Label, finding_exit, static_checks};
use heaven::model::NetDoc;

// === Slice 1: model + strict parse ===

#[test]
fn parse_valid_minimal_net() {
    let doc = common::parse(nets::CLEAN);
    assert_eq!(doc.net.name, "ok");
    assert_eq!(doc.place.len(), 3);
    assert_eq!(doc.transition.len(), 2);
    assert!(doc.place["done"].evidence);
    assert_eq!(doc.transition["go"].from, vec!["a"]);
    assert_eq!(doc.transition["go"].to, vec!["b"]);
    // source places = no incoming arcs
    assert_eq!(doc.source_places(), vec!["a"]);
}

#[test]
fn parse_rejects_unknown_field() {
    assert!(
        NetDoc::parse(nets::BAD_FIELDS).is_err(),
        "unknown fields must be rejected"
    );
}

#[test]
fn parse_kind_invariants() {
    assert!(
        NetDoc::parse(nets::DET_NO_EXIT).is_err(),
        "det requires expect_exit"
    );
    assert!(
        NetDoc::parse(nets::SEM_NO_JUDGES).is_err(),
        "sem requires judges"
    );
    assert!(NetDoc::parse(nets::PROB_NO_P).is_err(), "prob requires p");
    assert!(
        NetDoc::parse(nets::PROB_BAD_P).is_err(),
        "prob p must be within [0,1]"
    );
}

// === Slice 2: static checks ===

#[test]
fn dangling_arc_is_malformed_finding() {
    // parses; dangling refs are findings, not parse errors
    let doc = common::parse(nets::KERNEL_DANGLING);
    let findings = static_checks(&doc);
    assert!(
        findings.iter().any(|f| f.kind == FindingKind::DanglingArc),
        "dangling arc must be reported: {findings:?}"
    );
    assert_eq!(finding_exit(&findings), 4);
}

#[test]
fn forged_evidence_violation_with_witness() {
    let doc = common::parse(nets::FORGED_EVIDENCE);
    let findings = static_checks(&doc);
    let forged: Vec<_> = findings
        .iter()
        .filter(|f| f.kind == FindingKind::ForgedEvidence)
        .collect();
    assert_eq!(forged.len(), 1);
    assert_eq!(forged[0].label, Label::Proved);
    assert!(
        forged[0].witness.contains("claim"),
        "witness must name the offending transition"
    );
    assert_eq!(finding_exit(&findings), 3);
}

#[test]
fn clean_net_has_no_static_findings() {
    let doc = common::parse(nets::CLEAN);
    assert_eq!(static_checks(&doc), vec![], "clean net: no findings");
}
