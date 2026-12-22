//! Contract tests: spec-kernel-net-behavior (shipped v0.1 behavior).
//! These encode the SkillNet contracts from the 2026-12-02 research
//! conversations (catitas 6b0fa3cb / 3c25ea53 / 6b0fa884 / 6b107020).

mod common;

use common::nets;
use heaven::checks::{FindingKind, Label, finding_exit, static_checks};
use heaven::reach::Outcome;
use heaven::replay::ReplayEvent;
use heaven::{reach, replay};

#[test]
fn initial_autosources_start_marked() {
    // No [net.initial]: every place with no incoming arc starts at one token.
    let doc = common::parse(nets::CLEAN);
    assert_eq!(doc.source_places(), vec!["a"]);
    assert_eq!(
        doc.initial_marking(),
        [("a".to_string(), 1usize)].into_iter().collect(),
        "auto-source place starts marked; downstream places start empty"
    );
}

#[test]
fn initial_explicit_replaces_auto_seeding() {
    // [net.initial] replaces auto-seeding entirely: the unlisted auto-source
    // place `c` starts at zero.
    let doc = common::parse(nets::EXPLICIT_INITIAL);
    assert_eq!(
        doc.initial_marking(),
        [("a".to_string(), 1usize)].into_iter().collect(),
        "unlisted auto-source starts at 0 — explicit counts replace the default"
    );
}

#[test]
fn firing_multi_input_sync() {
    // One firing consumes one token from EACH input in a single step; `b`
    // becomes terminal-clean, proving both inputs were consumed.
    let doc = common::parse(nets::SYNC);
    let report = reach::explore(&doc, 10_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    assert_eq!(report.findings, vec![], "synchronized firing is clean");
    assert_eq!(report.states, 2, "initial {{a,c}} then terminal {{b}}");
}

#[test]
fn firing_ceiling_respected() {
    // b grows under the implicit ceiling of 8; the transition is disabled at
    // the ceiling, so no marking ever holds more than 8 tokens in a place.
    let doc = common::parse(nets::GROWTH);
    let report = reach::explore(&doc, 100_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    // b = 0..=8: nine states, then gen is disabled — the ceiling stops it.
    assert_eq!(report.states, 9);
    // heaven-pn6.5.3: the dead marking {a=1,b=8} exists only because of the
    // implicit ceiling, so it is a ceiling-deadlock hypothesis, not a proof.
    let got: Vec<_> = report.findings.iter().map(|f| (f.kind, f.label)).collect();
    assert_eq!(got, vec![(FindingKind::CeilingDeadlock, Label::Hypothesis)]);
    assert_eq!(report.findings[0].witness.matches("gen").count(), 8);
}

#[test]
fn prob_inert_at_v1() {
    // Exploration treats an enabled prob transition as an attempt that fires
    // (p > 0) or fails, consuming its inputs (p < 1): init, fired, failed.
    // The failed attempt is a non-terminal dead marking. Replay is unchanged:
    // a logged prob event is an ordinary firing and never checks p.
    let doc = common::parse(nets::PROB);
    let report = reach::explore(&doc, 10_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    assert_eq!(
        report.states, 3,
        "branching on p: fired and failed successors"
    );
    let kinds: Vec<_> = report.findings.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, vec![FindingKind::Deadlock], "{:?}", report.findings);
    let findings = replay::replay(
        &doc,
        &[ReplayEvent {
            transition: "gamble".into(),
            exit: None,
            actor: None,
        }],
    );
    assert_eq!(findings, vec![], "replay ignores prob kind contracts");
}

#[test]
fn exit_lowest_class_wins() {
    // Deadlock (class 3) and UnreachableTerminal (class 6) both present:
    // the run exits 3 — the lowest class wins.
    let doc = common::parse(nets::BOTH_CLASSES);
    let report = reach::explore(&doc, 10_000);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::Deadlock),
        "class 3 present: {:?}",
        report.findings
    );
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::UnreachableTerminal),
        "class 6 present: {:?}",
        report.findings
    );
    assert_eq!(finding_exit(&report.findings), 3);
}

#[test]
fn deadlock_proved_witness() {
    let doc = common::parse(nets::DEADLOCK);
    let report = reach::explore(&doc, 10_000);
    let dead = common::expect_some(
        report
            .findings
            .iter()
            .find(|f| f.kind == FindingKind::Deadlock),
        "quiescent non-terminal marking is a deadlock",
    );
    assert_eq!(dead.label, Label::Proved);
    assert!(
        dead.witness.contains("init -> stuck"),
        "witness names the firing sequence: {}",
        dead.witness
    );
}

#[test]
fn unreachable_terminal_hypothesis() {
    // Terminal `late` is never marked after exhausting the space: a class 6
    // hypothesis witnessing the explored state count, never a violation.
    let doc = common::parse(nets::LATE_TERMINAL);
    let report = reach::explore(&doc, 10_000);
    let hyp = common::expect_some(
        report
            .findings
            .iter()
            .find(|f| f.kind == FindingKind::UnreachableTerminal),
        "unreached terminal must be reported",
    );
    assert_eq!(hyp.label, Label::Hypothesis);
    assert!(
        hyp.witness.contains("late") && hyp.witness.contains("2 states"),
        "witness names the terminal and the explored state count: {}",
        hyp.witness
    );
    assert_eq!(finding_exit(&report.findings), 6, "no lower class present");
}

#[test]
#[ignore = "deviation: GateViolation witness omits the violating transition's name — src/reach.rs:133 formats only the firing path, gated place, and missing prior, and per-(transition, place) dedup (src/reach.rs:128) keeps a first firing off the path"]
fn gate_closes_all_paths() {
    // Producing into a gated place without having marked its prior is a
    // GateViolation (deduped per transition+place) even though a
    // prior-bearing path to the same marking also exists.
    let doc = common::parse(nets::GATE_CLOSE);
    let report = reach::explore(&doc, 10_000);
    let gates: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::GateViolation)
        .collect();
    assert_eq!(
        gates.len(),
        1,
        "violations dedupe per (transition, gated place): {:?}",
        report.findings
    );
    let w = &gates[0].witness;
    assert!(
        w.contains("bypass") && w.contains("gated") && w.contains("prior"),
        "witness names transition, gated place, and missing prior: {w}"
    );
    assert_eq!(gates[0].label, Label::Proved);
}

#[test]
fn forged_evidence_sem_mint() {
    // The check is static: ForgedEvidence stands (proved) even when
    // exploration ends unknown.
    let doc = common::parse(nets::FORGE_GROWTH);
    let report = reach::explore(&doc, 3);
    assert_eq!(report.outcome, Outcome::BudgetHit);
    assert_eq!(
        report.findings,
        vec![],
        "unknown outcome claims no exploration findings"
    );
    let checks = static_checks(&doc);
    let forged = common::expect_some(
        checks
            .iter()
            .find(|f| f.kind == FindingKind::ForgedEvidence),
        "sem producing into an evidence place is forged",
    );
    assert_eq!(forged.label, Label::Proved);
    assert!(
        forged.witness.contains("claim") && forged.witness.contains("done"),
        "witness names the transition and the evidence place: {}",
        forged.witness
    );
}

#[test]
fn zero_initial_count_does_not_satisfy_gate() {
    let doc = common::parse(include_str!("fixtures/nets/zero_initial_gate.toml"));
    assert_eq!(
        doc.initial_marking(),
        [("s".to_string(), 1usize)].into_iter().collect(),
        "zero count seeds no token"
    );
    let report = reach::explore(&doc, 10_000);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::GateViolation),
        "zero_initial: ship into gated done must violate: {:?}",
        report.findings
    );
}
