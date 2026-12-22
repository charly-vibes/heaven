//! Kernel tests: log replay conformance.
//! These encode the SkillNet contracts from the 2026-12-02 research
//! conversations (catitas 6b0fa3cb / 3c25ea53 / 6b0fa884 / 6b107020).

mod common;

use common::nets;
use heaven::checks::{FindingKind, finding_exit};
use heaven::replay;
use heaven::replay::ReplayEvent;

#[test]
fn replay_valid_log_passes() {
    let doc = common::parse(nets::CLEAN);
    let log = vec![
        ReplayEvent {
            transition: "go".into(),
            exit: Some(0),
            actor: None,
        },
        ReplayEvent {
            transition: "finish".into(),
            exit: Some(0),
            actor: None,
        },
    ];
    assert_eq!(replay::replay(&doc, &log), vec![], "valid log conforms");
}

#[test]
fn replay_refuses_forged_completion() {
    let doc = common::parse(nets::CLEAN);
    // claiming done without the verification run
    let log = vec![ReplayEvent {
        transition: "finish".into(),
        exit: Some(0),
        actor: None,
    }];
    let findings = replay::replay(&doc, &log);
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::ReplayMismatch),
        "firing finish with no token in b must be refused"
    );
    assert_eq!(finding_exit(&findings), 3);
}

#[test]
fn replay_det_requires_matching_exit() {
    let doc = common::parse(nets::CLEAN);
    let log = vec![ReplayEvent {
        transition: "go".into(),
        exit: Some(1),
        actor: None,
    }];
    let findings = replay::replay(&doc, &log);
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::ReplayMismatch),
        "det exit mismatch must be refused"
    );
}

#[test]
fn replay_not_enabled_no_advance() {
    // A non-enabled event cannot have happened: ReplayMismatch names the
    // missing inputs and the marking is left unchanged — the following
    // events then conform exactly.
    let doc = common::parse(nets::CLEAN);
    let log = vec![
        ReplayEvent {
            transition: "finish".into(),
            exit: Some(0),
            actor: None,
        },
        ReplayEvent {
            transition: "go".into(),
            exit: Some(0),
            actor: None,
        },
        ReplayEvent {
            transition: "finish".into(),
            exit: Some(0),
            actor: None,
        },
    ];
    let findings = replay::replay(&doc, &log);
    assert_eq!(
        findings.len(),
        1,
        "only the non-enabled event mismatches: {:?}",
        findings
    );
    let w = &findings[0].witness;
    assert!(
        w.contains("finish") && w.contains("not enabled") && w.contains("b"),
        "witness names the transition and the missing inputs: {w}"
    );
}

#[test]
fn zero_initial_count_gate_violation_in_replay() {
    let doc = common::parse(include_str!("fixtures/nets/zero_initial_gate.toml"));
    let log = vec![ReplayEvent {
        transition: "ship".into(),
        exit: Some(0),
        actor: None,
    }];
    let findings = replay::replay(&doc, &log);
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::GateViolation),
        "zero_initial: replayed ship must be a GateViolation: {findings:?}"
    );
}

/// `n` copies of the capacity net's firing event `t`.
fn fire_t(n: usize) -> Vec<ReplayEvent> {
    let event = ReplayEvent {
        transition: "t".into(),
        exit: Some(0),
        actor: None,
    };
    std::iter::repeat_n(event, n).collect()
}

#[test]
fn replay_capacity_overflow_is_a_mismatch_on_each_rising_event() {
    let doc = common::parse(include_str!("fixtures/nets/replay_capacity.toml"));
    let findings = replay::replay(&doc, &fire_t(3));
    let at: Vec<&str> = findings
        .iter()
        .map(|f| f.witness.split(':').next().unwrap_or_default())
        .collect();
    assert_eq!(at, ["log line 2", "log line 3"], "{findings:?}");
    assert!(
        findings
            .iter()
            .all(|f| f.kind == FindingKind::ReplayMismatch)
    );
    assert_eq!(finding_exit(&findings), 3);
}

#[test]
fn replay_undeclared_capacity_place_is_not_enforced() {
    let text = include_str!("fixtures/nets/replay_capacity.toml").replace("capacity = 1\n", "");
    let doc = common::parse(&text);
    assert_eq!(replay::replay(&doc, &fire_t(9)), vec![], "9 tokens, no cap");
}
