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
