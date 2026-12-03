//! Outcome-unknown transitions (heaven-78l): an operation whose remote
//! effect is unresolved — declared `outcome = "unknown"`, e.g. a timed-out
//! request that may have succeeded remotely — is first-class. Exploration
//! never claims a proved terminal through it, replay records the unresolved
//! fact, and nets without the field behave exactly as v0.1.

use heaven::checks::{FindingKind, Label, finding_exit};
use heaven::model::NetDoc;
use heaven::reach::{self, Outcome};

// Fixture nets live verbatim under `fixtures/nets/` (same discipline as
// `common::nets`); this target keeps its subset local.
const UNCERTAIN_SEND: &str = include_str!("fixtures/nets/unknown_send.toml");
const TWO_PATHS: &str = include_str!("fixtures/nets/unknown_two_paths.toml");
const UNCERTAIN_STUCK: &str = include_str!("fixtures/nets/unknown_stuck.toml");
const PLAIN: &str = include_str!("fixtures/nets/unknown_plain.toml");

fn parse_ok(toml: &str) -> NetDoc {
    NetDoc::parse(toml).expect("net parses")
}

/// Parses `toml` expecting rejection; returns the error for contract checks.
fn parse_err(toml: &str, what: &str) -> heaven::HeavenError {
    NetDoc::parse(toml).expect_err(what)
}

// === Parsing: outcome is a validated, optional cell ===

#[test]
fn outcome_unknown_field_parses_first_class() {
    let doc = parse_ok(UNCERTAIN_SEND);
    let send = doc.transition.get("send").expect("send exists");
    assert!(
        send.outcome_unknown(),
        "outcome = \"unknown\" marks the transition"
    );
    // The v0.1 shape is unaffected: absent field, same parse.
    let plain = parse_ok(PLAIN);
    assert!(
        !plain
            .transition
            .get("go")
            .expect("go exists")
            .outcome_unknown(),
        "absent outcome means the outcome is known"
    );
}

#[test]
fn outcome_anything_but_unknown_is_a_parse_error() {
    let bad = UNCERTAIN_SEND.replace("outcome = \"unknown\"", "outcome = \"maybe\"");
    let err = parse_err(&bad, "non-unknown outcome is rejected");
    assert!(
        matches!(&err, heaven::HeavenError::Parse(m) if m.contains("send") && m.contains("maybe")),
        "error names the transition and the value: {err}"
    );
}

#[test]
fn unknown_fields_are_still_rejected() {
    let typo = PLAIN.replace("expect_exit = 0", "expect_exit = 0\noutcomee = \"unknown\"");
    let err = parse_err(&typo, "a mistyped outcome key is still an unknown field");
    assert!(
        matches!(err, heaven::HeavenError::Parse(_)),
        "deny_unknown_fields survives the new cell: {err}"
    );
}

// === Exploration: a path through an unknown outcome proves nothing ===

#[test]
fn terminal_only_through_unknown_outcome_is_not_a_clean_pass() {
    let doc = parse_ok(UNCERTAIN_SEND);
    let report = reach::explore(&doc, 10_000);
    // The space was fully explored — this is a decision, not budget UNKNOWN.
    assert_eq!(report.outcome, Outcome::Exhausted);
    let unreachable: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::UnreachableTerminal)
        .collect();
    assert_eq!(
        unreachable.len(),
        1,
        "exactly one honest report for `done`: {:?}",
        report.findings
    );
    // The reserved `unknown` label is the first emitter of its kind: the run
    // decided the space but not the remote outcome.
    assert_eq!(unreachable[0].label, Label::Unknown);
    assert!(
        unreachable[0].witness.contains("send"),
        "witness records provenance (the uncertain transition): {:?}",
        unreachable[0].witness
    );
    assert!(
        unreachable[0].witness.contains("init -> send"),
        "witness records the firing path: {:?}",
        unreachable[0].witness
    );
    // Class 6: a hypothesis owed reconciliation — never exit 0, never exit 3.
    assert_eq!(finding_exit(&report.findings), 6);
}

#[test]
fn clean_path_still_proves_the_terminal() {
    let doc = parse_ok(TWO_PATHS);
    let report = reach::explore(&doc, 10_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    assert!(
        report.findings.is_empty(),
        "a clean path proves `done`; the uncertain twin must not suppress it: {:?}",
        report.findings
    );
    assert_eq!(finding_exit(&report.findings), 0);
    // Both variants of the shared marking were explored (uncertain bit in
    // the dedup key), plus the initial state.
    assert!(report.states >= 3, "both paths explored: {}", report.states);
}

#[test]
fn deadlock_downstream_of_unknown_outcome_is_still_proved() {
    let doc = parse_ok(UNCERTAIN_STUCK);
    let report = reach::explore(&doc, 10_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    let dead: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::Deadlock)
        .collect();
    assert_eq!(
        dead.len(),
        1,
        "the unreconciled outcome deadlocking is a proved model defect: {:?}",
        report.findings
    );
    assert_eq!(dead[0].label, Label::Proved);
    assert_eq!(finding_exit(&report.findings), 3);
}

#[test]
fn budget_exhaustion_keeps_the_exit_zero_contract() {
    let doc = parse_ok(UNCERTAIN_SEND);
    let report = reach::explore(&doc, 1);
    assert_eq!(report.outcome, Outcome::BudgetHit);
    assert!(
        report.findings.is_empty(),
        "an incomplete exploration claims nothing, outcome-unknown included: {:?}",
        report.findings
    );
    assert_eq!(finding_exit(&report.findings), 0);
}

// === Replay: firing records the unresolved-outcome fact ===

#[test]
fn replay_records_the_unknown_outcome_fact() {
    use heaven::replay::{ReplayEvent, replay};

    let doc = parse_ok(UNCERTAIN_SEND);
    let log = vec![ReplayEvent {
        transition: "send".to_string(),
        exit: Some(124),
        actor: None,
    }];
    let findings = replay(&doc, &log);
    let unknown: Vec<_> = findings
        .iter()
        .filter(|f| f.kind == FindingKind::UnknownOutcome)
        .collect();
    assert_eq!(
        unknown.len(),
        1,
        "the fired event records its unresolved remote outcome: {:?}",
        findings
    );
    assert_eq!(unknown[0].label, Label::Unknown);
    assert!(
        unknown[0].witness.contains("send") && unknown[0].witness.contains("reconcile"),
        "witness names the operation and the owed reconciliation: {:?}",
        unknown[0].witness
    );
    // Class 6, not a violation: nothing contradicts the net; but the run
    // never exits clean while a remote outcome is unresolved.
    assert_eq!(finding_exit(&findings), 6);
}

#[test]
fn replay_of_a_known_outcome_stays_clean() {
    use heaven::replay::{ReplayEvent, replay};

    let doc = parse_ok(PLAIN);
    let log = vec![ReplayEvent {
        transition: "go".to_string(),
        exit: Some(0),
        actor: None,
    }];
    let findings = replay(&doc, &log);
    assert!(
        findings.is_empty(),
        "no outcome-unknown fact without the declaration: {:?}",
        findings
    );
    assert_eq!(finding_exit(&findings), 0);
}
