//! Kernel tests: bounded reachability and diagram rendering.
//! These encode the SkillNet contracts from the 2026-12-02 research
//! conversations (catitas 6b0fa3cb / 3c25ea53 / 6b0fa884 / 6b107020).

mod common;

use common::nets;
use heaven::checks::{FindingKind, Label, finding_exit};
use heaven::reach::Outcome;
use heaven::{diagram, reach};

// === Slice 3: bounded reachability ===

#[test]
fn clean_net_explores_exhausted_and_clean() {
    let doc = common::parse(nets::CLEAN);
    let report = reach::explore(&doc, 10_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    assert_eq!(report.findings, vec![]);
    assert!(
        report.states >= 3,
        "a->b->done plus initial: got {}",
        report.states
    );
    assert_eq!(finding_exit(&report.findings), 0);
}

#[test]
fn deadlock_proved_with_witness() {
    let doc = common::parse(nets::DEADLOCK);
    let report = reach::explore(&doc, 10_000);
    let dead: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::Deadlock)
        .collect();
    assert_eq!(
        dead.len(),
        1,
        "deadlock must be found: {:?}",
        report.findings
    );
    assert_eq!(dead[0].label, Label::Proved);
    assert!(
        dead[0].witness.contains("stuck"),
        "witness names the firing path"
    );
    assert_eq!(finding_exit(&report.findings), 3);
}

#[test]
fn gate_violation_found_on_bypass_path() {
    let doc = common::parse(nets::GATED);
    let report = reach::explore(&doc, 10_000);
    let gates: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::GateViolation)
        .collect();
    assert!(
        !gates.is_empty(),
        "bypass path must violate the gate: {:?}",
        report.findings
    );
    assert_eq!(
        gates.len(),
        1,
        "gate violation deduped per transition+place"
    );
}

#[test]
fn gate_violation_visible_on_every_reaching_path() {
    // RO5U-H1 regression: the same marking {b} reached with the prior present
    // (short path) must not hide the violation on the longer prior-free path.
    // Old dedup keyed on marking alone and skipped the second arrival.
    let doc = common::parse(nets::SPLITPATH);
    let report = reach::explore(&doc, 10_000);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::GateViolation),
        "prior-free arrival at the same marking must still be explored: {:?}",
        report.findings
    );
}

#[test]
fn budget_exhaustion_is_honest_unknown() {
    // Growth net explores 9 states (b=0..8 under the token ceiling); a budget
    // of 5 must stop early and claim nothing.
    let doc = common::parse(nets::GROWTH);
    let report = reach::explore(&doc, 5);
    assert_eq!(report.outcome, Outcome::BudgetHit);
    assert_eq!(
        report.findings,
        vec![],
        "no findings may be claimed on UNKNOWN"
    );
}

// === Slice 4: diagram ===

#[test]
fn dot_render_shapes() {
    let doc = common::parse(nets::CLEAN);
    let dot = diagram::render_dot(&doc);
    assert!(dot.contains("digraph"), "DOT digraph header");
    assert!(dot.contains("circle"), "places render as circles");
    assert!(
        dot.contains("doublecircle"),
        "evidence places render as doublecircle"
    );
    assert!(dot.contains("box"), "transitions render as boxes");
}

// === Exploration explores each state once (fix-kernel-exploration) ===

const DIAMOND: &str = include_str!("fixtures/nets/diamond.toml");
const INDEPENDENT_4: &str = include_str!("fixtures/nets/independent_4.toml");
const INDEPENDENT_8: &str = include_str!("fixtures/nets/independent_8.toml");
const PROB_FAIL: &str = include_str!("fixtures/nets/prob_fail_deadlock.toml");

/// Default `--budget` of `heaven check`.
const DEFAULT_BUDGET: usize = 100_000;

fn deadlocks(report: &reach::ReachReport) -> Vec<&heaven::checks::Finding> {
    let dead = |f: &&heaven::checks::Finding| f.kind == FindingKind::Deadlock;
    report.findings.iter().filter(dead).collect()
}

/// The `prob_fail_deadlock` fixture with its `p` replaced.
fn prob_fail(p: &str) -> reach::ReachReport {
    let toml = PROB_FAIL.replace("p = 0.5", &format!("p = {p}"));
    reach::explore(&common::parse(&toml), DEFAULT_BUDGET)
}

#[test]
fn independent_nets_explore_each_marking_once() {
    // 2^n markings, not the 65 / 109,601 firing sequences of n = 4 / 8; the
    // n = 8 net must also exhaust at the default budget.
    for (toml, states) in [(INDEPENDENT_4, 16), (INDEPENDENT_8, 256)] {
        let report = reach::explore(&common::parse(toml), DEFAULT_BUDGET);
        assert_eq!(report.outcome, Outcome::Exhausted);
        assert_eq!(report.states, states);
    }
}

#[test]
fn independent_8_reports_its_dead_marking_once() {
    let report = reach::explore(&common::parse(INDEPENDENT_8), DEFAULT_BUDGET);
    assert_eq!(deadlocks(&report).len(), 1, "{:?}", report.findings);
}

#[test]
fn diamond_reports_one_deadlock() {
    let report = reach::explore(&common::parse(DIAMOND), DEFAULT_BUDGET);
    assert_eq!(report.states, 4);
    let dead = deadlocks(&report);
    assert_eq!(dead.len(), 1, "one dead marking: {:?}", report.findings);
    assert!(
        dead[0].witness.starts_with("init -> t1 -> t2"),
        "first BFS order"
    );
}

// === check explores failed prob attempts ===

const FAILED_DEADLOCK: &str = "init -> try (failed) reaches a deadlock (no enabled transitions)";
const DONE_UNREACHED: &str =
    "terminal place `done` was not reachable within the explored space (2 states)";

#[test]
fn prob_fail_outcomes_follow_p() {
    // (p, states, finding witnesses, exit): p = 0.5 and 0.99 report the same
    // failed-attempt Deadlock; p = 1 never fails; p = 0 never fires.
    let table: [(&str, usize, Vec<&str>, i32); 4] = [
        ("0.5", 3, vec![FAILED_DEADLOCK], 3),
        ("0.99", 3, vec![FAILED_DEADLOCK], 3),
        ("1.0", 2, vec![], 0),
        ("0.0", 2, vec![FAILED_DEADLOCK, DONE_UNREACHED], 3),
    ];
    for (p, states, witnesses, exit) in table {
        let report = prob_fail(p);
        let got: Vec<&str> = report.findings.iter().map(|f| f.witness.as_str()).collect();
        assert_eq!(report.states, states, "states at p = {p}");
        assert_eq!(got, witnesses, "findings at p = {p}");
        assert_eq!(finding_exit(&report.findings), exit, "exit at p = {p}");
    }
}

// === Ceiling-induced dead markings are hypotheses (clarify-check-outcomes) ===

const CEILING_GEN: &str = include_str!("fixtures/nets/ceiling_gen.toml");

fn ceiling_gen(acc_decl: &str) -> reach::ReachReport {
    let toml = CEILING_GEN.replace("[place.acc]", acc_decl);
    reach::explore(&common::parse(&toml), DEFAULT_BUDGET)
}

#[test]
fn ceiling_deadlock_needs_an_undeclared_capacity() {
    // (acc declaration, kind, label, exit): the implicit ceiling makes the
    // dead marking a hypothesis; a declared capacity makes it a proved fact.
    let table = [
        (
            "[place.acc]",
            FindingKind::CeilingDeadlock,
            Label::Hypothesis,
            6,
        ),
        (
            "[place.acc]\ncapacity = 8",
            FindingKind::Deadlock,
            Label::Proved,
            3,
        ),
    ];
    for (decl, kind, label, exit) in table {
        let report = ceiling_gen(decl);
        let got: Vec<_> = report.findings.iter().map(|f| (f.kind, f.label)).collect();
        assert_eq!(got, vec![(kind, label)], "findings for `{decl}`");
        assert_eq!(finding_exit(&report.findings), exit, "exit for `{decl}`");
    }
}

#[test]
fn ceiling_deadlock_witness_names_the_blocking_place() {
    let report = ceiling_gen("[place.acc]");
    let witness = &report.findings[0].witness;
    assert!(witness.starts_with("init -> gen"), "{witness}");
    assert!(witness.contains("implicit ceiling 8 on `acc`"), "{witness}");
}
