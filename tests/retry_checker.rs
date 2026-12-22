//! Retry-loop-without-budget checker tests (heaven-fxh).
//!
//! RED-first per the tdd-ro5 pipeline: the positive fixtures below yield NO
//! exit-6 finding until `heaven::retry::retry_loop_checks` lands and is
//! wired. Oracle = the soundness sketch on bd heaven-fxh: under
//! TOKEN_CEILING every loop is bounded, so the finding is not about
//! non-termination — it flags a net whose only loop control is the implicit
//! per-place ceiling instead of a declared capacity or a wired drain
//! (retry-budget) place. Hypothesis family: exit 6 alone, never masking a
//! class-3 violation (min-class rule).

mod common;

use common::nets;
use heaven::checks::{Finding, FindingKind, Label, finding_exit};
use heaven::model::NetDoc;
use heaven::reach::{Outcome, explore};
use heaven::retry::retry_loop_checks;

// Fixture nets live verbatim under `fixtures/nets/` (same discipline as
// `common::nets`); this target keeps its subset local so the shared nets
// module stays untouched by this change.
mod fixtures {
    pub const RETRY_AND_DEADLOCK: &str = include_str!("fixtures/nets/retry_and_deadlock.toml");
    pub const RETRY_NO_BUDGET: &str = include_str!("fixtures/nets/retry_no_budget.toml");
    pub const RETRY_SELF_LOOP: &str = include_str!("fixtures/nets/retry_self_loop.toml");
    pub const RETRY_VESTIGIAL_DRAIN: &str =
        include_str!("fixtures/nets/retry_vestigial_drain.toml");
    pub const RETRY_WITH_CAPACITY: &str = include_str!("fixtures/nets/retry_with_capacity.toml");
    pub const RETRY_WITH_DRAIN: &str = include_str!("fixtures/nets/retry_with_drain.toml");

    // The canonical skill corpus: loops carry `capacity = 1` and drains —
    // declared control, so the checker must stay silent on all of them.
    pub const CANONICAL: [&str; 5] = [
        include_str!("fixtures/skills/canonical/antithesis-setup.toml"),
        include_str!("fixtures/skills/canonical/claude-api.toml"),
        include_str!("fixtures/skills/canonical/hamel-evaluator.toml"),
        include_str!("fixtures/skills/canonical/humanlayer-rpi.toml"),
        include_str!("fixtures/skills/canonical/incitaciones-renew.toml"),
    ];
}

fn parse(toml_text: &str) -> NetDoc {
    common::parse(toml_text)
}

fn retry_findings(toml_text: &str) -> Vec<Finding> {
    retry_loop_checks(&parse(toml_text))
}

/// A named predicate standing in for the lazily-evaluated boolean cluster:
/// the unproved, class-6 loop hypothesis.
fn is_hypothesis(f: &Finding) -> bool {
    f.kind == FindingKind::UncontrolledLoop && f.label == Label::Hypothesis
}

fn retry_hypotheses(toml_text: &str) -> Vec<Finding> {
    retry_findings(toml_text)
        .into_iter()
        .filter(is_hypothesis)
        .collect()
}

/// True when the finding's witness names every listed net element.
fn witness_names(f: &Finding, names: &[&str]) -> bool {
    names.iter().all(|n| f.witness.contains(n))
}

// === Positive: retry loop with no budget ===

#[test]
fn retry_loop_without_budget_is_class6_hypothesis() {
    let findings = retry_findings(fixtures::RETRY_NO_BUDGET);
    assert_eq!(
        findings.len(),
        1,
        "one finding per uncontrolled loop: {findings:?}"
    );
    let f = &findings[0];
    assert_eq!(f.kind, FindingKind::UncontrolledLoop, "class-6 family");
    assert_eq!(
        f.label,
        Label::Hypothesis,
        "never proved: ceiling bounds it"
    );
    assert_eq!(finding_exit(&findings), 6, "exit 6 when alone");
    for name in ["attempt", "retry", "work"] {
        assert!(
            f.witness.contains(name),
            "witness must name the cycle ({name}): {findings:?}"
        );
    }
}

#[test]
fn self_loop_without_budget_is_flagged() {
    let findings = retry_findings(fixtures::RETRY_SELF_LOOP);
    assert_eq!(findings.len(), 1, "self-loop is a one-transition cycle");
    assert_eq!(finding_exit(&findings), 6);
    assert!(
        witness_names(&findings[0], &["poll", "job"]),
        "witness names the cycle: {findings:?}"
    );
}

#[test]
fn witness_names_the_cycle_in_order() {
    let findings = retry_findings(fixtures::RETRY_NO_BUDGET);
    assert!(
        findings[0]
            .witness
            .contains("attempt -> tried -> retry -> work -> attempt"),
        "witness traces the cycle edge by edge: {findings:?}"
    );
}

#[test]
fn vestigial_drain_does_not_control_the_loop() {
    // Sketch oracle: a DECLARED budget place that no loop transition
    // consumes is decoration — the implicit ceiling is still the only loop
    // control, so the hypothesis stands.
    let findings = retry_hypotheses(fixtures::RETRY_VESTIGIAL_DRAIN);
    assert_eq!(
        findings.len(),
        1,
        "unwired drain bounds nothing: {findings:?}"
    );
    assert_eq!(finding_exit(&findings), 6);
}

// === Negative: declared control ===

#[test]
fn loop_with_declared_capacity_is_clean() {
    assert_eq!(
        retry_findings(fixtures::RETRY_WITH_CAPACITY),
        vec![],
        "capacity on the loop place is declared control"
    );
}

#[test]
fn loop_with_wired_drain_budget_is_clean() {
    assert_eq!(
        retry_findings(fixtures::RETRY_WITH_DRAIN),
        vec![],
        "a loop transition consuming a drain place is a declared budget"
    );
    assert!(
        retry_findings(fixtures::RETRY_WITH_DRAIN).is_empty(),
        "repeatable: no buffered findings"
    );
}

#[test]
fn canonical_corpus_is_clean() {
    for (i, net) in fixtures::CANONICAL.iter().enumerate() {
        assert_eq!(
            retry_findings(net),
            vec![],
            "canonical net #{i} carries declared loop control: no hypothesis"
        );
    }
}

#[test]
fn acyclic_net_is_never_flagged() {
    // Sketch oracle: the check is about loops, not about ceiling reliance
    // generally — an acyclic net without capacities has no finding.
    let findings = retry_findings(nets::CLEAN);
    assert!(findings.is_empty(), "no loop, no hypothesis: {findings:?}");
    assert_eq!(finding_exit(&findings), 0, "clean exit");
}

// === Soundness oracles: classes and disclosure ===

#[test]
fn hypothesis_never_masks_a_violation() {
    let doc = parse(fixtures::RETRY_AND_DEADLOCK);
    let mut all = retry_loop_checks(&doc);
    let report = explore(&doc, 1_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    all.extend(report.findings);
    assert!(
        all.iter().any(|f| f.kind == FindingKind::Deadlock),
        "the dead end is proved: {all:?}"
    );
    assert!(
        all.iter().any(|f| f.kind == FindingKind::UncontrolledLoop),
        "the loop hypothesis stands alongside it: {all:?}"
    );
    assert_eq!(
        finding_exit(&all),
        3,
        "min-class rule: hypothesis (6) never masks violation (3)"
    );
}

#[test]
fn checker_is_pure_static_and_deterministic() {
    let doc = parse(fixtures::RETRY_NO_BUDGET);
    let a = retry_loop_checks(&doc);
    let b = retry_loop_checks(&doc);
    assert_eq!(a, b, "same document, same findings, same order");
    // Repeated calls must not depend on any exploration state.
    let _ = explore(&doc, 10);
    assert_eq!(retry_loop_checks(&doc), a);
}

#[test]
fn loop_finding_kind_is_uncontrolled_loop_not_terminal() {
    let findings = retry_findings(fixtures::RETRY_NO_BUDGET);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, FindingKind::UncontrolledLoop);
    assert_eq!(findings[0].kind.class(), 6);
    assert!(
        findings
            .iter()
            .all(|f| f.kind != FindingKind::UnreachableTerminal),
        "a loop is not a terminal claim: {findings:?}"
    );
}
