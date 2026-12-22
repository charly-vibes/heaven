//! Merge provenance: fused places keep evidence and gates from both sides, and
//! the glued net preserves each side's initial seeding.

mod common;

use common::nets;
use heaven::checks::{self, FindingKind};
use heaven::merge;
use heaven::model::NetDoc;
use heaven::reach;

const CLAIM_A: &str = include_str!("fixtures/nets/merge_claim_a.toml");
const EVIDENCE_B: &str = include_str!("fixtures/nets/merge_evidence_b.toml");
const GATE_A: &str = include_str!("fixtures/nets/merge_gate_a.toml");
const GATE_B: &str = include_str!("fixtures/nets/merge_gate_b.toml");

fn glue(a: &str, b: &str) -> NetDoc {
    let glued = merge::merge(&common::parse(a), &common::parse(b)).ok();
    common::expect_some(glued, "fixtures glue")
}

#[test]
fn evidence_union_survives_fusion() {
    let glued = glue(CLAIM_A, EVIDENCE_B);
    assert!(glued.place["seam"].evidence, "b's evidence flag survives");
    let kinds: Vec<_> = checks::static_checks(&glued)
        .into_iter()
        .map(|f| f.kind)
        .collect();
    assert!(kinds.contains(&FindingKind::ForgedEvidence));
}

#[test]
fn evidence_union_is_symmetric() {
    let glued = glue(EVIDENCE_B, CLAIM_A);
    assert!(glued.place["seam"].evidence, "evidence from either side");
}

#[test]
fn evidence_union_gate_from_one_side_is_kept() {
    let a = common::parse(GATE_A);
    let mut b = common::parse(GATE_B);
    common::expect_some(b.place.get_mut("seam"), "seam place").gate = None;
    let glued = common::expect_some(merge::merge(&a, &b).ok(), "one gate glues");
    let prior = glued.place["seam"]
        .gate
        .as_ref()
        .map(|g| g.requires_prior.as_str());
    assert_eq!(prior, Some("p"), "the only declared gate is kept");
}

#[test]
fn evidence_union_differing_gates_conflict() {
    let err = merge::merge(&common::parse(GATE_A), &common::parse(GATE_B)).err();
    let err = common::expect_some(err, "differing gate priors refuse");
    assert_eq!(err.len(), 1);
    assert_eq!(err[0].kind, FindingKind::MergeConflict);
    assert!(err[0].witness.contains("`p`"), "names the first prior");
    assert!(err[0].witness.contains("`q`"), "names the second prior");
}

#[test]
fn seeding_implicit_side_keeps_its_tokens() {
    let glued = glue(CLAIM_A, EVIDENCE_B);
    let want = [("start".to_string(), 1), ("bsrc".to_string(), 1)];
    assert_eq!(glued.net.initial, want.into_iter().collect());
}

#[test]
fn seeding_glued_net_has_no_deadlock() {
    let glued = glue(CLAIM_A, EVIDENCE_B);
    let report = reach::explore(&glued, 10_000);
    let deadlocked = report
        .findings
        .iter()
        .any(|f| f.kind == FindingKind::Deadlock);
    assert!(!deadlocked, "{:?}", report.findings);
}

#[test]
fn seeding_both_implicit_stays_implicit() {
    let glued = glue(nets::REVIEW_OUT, nets::REVIEW_IN);
    assert!(glued.net.initial.is_empty(), "{:?}", glued.net.initial);
}

#[test]
fn seeding_implicit_a_with_explicit_b() {
    let glued = glue(EVIDENCE_B, CLAIM_A);
    assert_eq!(glued.net.initial.get("bsrc"), Some(&1));
    assert_eq!(glued.net.initial.get("start"), Some(&1));
    assert_eq!(glued.net.initial.get("seam"), None, "fused input unseeded");
}
