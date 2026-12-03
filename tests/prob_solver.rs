//! Stochastic reachability (`heaven prob`): exact declared-p probabilities,
//! honest UNKNOWN, and the exit contract. The CLI-envelope contract lives
//! in the sibling `prob_cli.rs`.
//!
//! RED-first: every test here fails until `src/prob.rs` is solved and the
//! `heaven prob` subcommand is wired (`src/lib.rs` + `src/cli.rs`, owned by
//! the orchestrator — snippets recorded on heaven-pzq).
//!
//! Oracle disposition (design D4, openspec/changes/add-prob-solver): the
//! research anchor 0.874329 (conv 3c25ea53) belongs to the 64-state
//! research net; THIS repo's 9-state glued-4 fixture yields exactly 1 by
//! hand derivation (geometric retry 0.9/(1−0.1)). The fixture is not
//! tuned: the ignored test keeps the oracle visible, the active sibling
//! pins the hand-derived exact value.

mod common;

#[path = "common/prob_nets.rs"]
mod prob_nets;

use common::parse;
use heaven::model::NetDoc;
use heaven::prob::{ProbOutcome, Rational, STATE_BUDGET, solve};
use prob_nets::{GLUED4, NO_PROB, RETRY_LOOP, TWO_PROB_CHAIN, decimal, one_plus, rational, target};

fn glued4() -> NetDoc {
    parse(GLUED4)
}

// === exact rational arithmetic (the declared-precision contract) ===

#[test]
fn rational_exactness_and_display() {
    let p = decimal("0.9", "0.9 parses");
    assert_eq!(
        Rational::new(9, 10),
        Some(p),
        "declared 0.9 is exactly 9/10"
    );
    assert_eq!(p.to_string(), "9/10");
    assert_eq!(p.to_decimal_string().as_deref(), Some("0.9"));
    assert!((p.approx_f64() - 0.9).abs() < 1e-12);

    let third = rational(1, 3);
    assert_eq!(third.to_string(), "1/3", "non-terminating stays a fraction");
    assert_eq!(third.to_decimal_string(), None, "no decimal is pretended");
    assert_eq!(one_plus(third, "1 + 1/3").to_string(), "4/3");
    assert_eq!(rational(2, -4), rational(-1, 2));
    assert_eq!(Rational::new(1, 0), None, "zero denominator refused");
}

// === the research anchor and its disposition ===

/// The research oracle (conv 3c25ea53): the prototype returned 0.874329 on
/// the four-skill glued net, matching an independent hand calculation.
/// THIS fixture cannot yield it under the correct algorithm — the computed
/// value is exactly 1 (design D4); the composition granularity differs
/// (9 states here vs 64 in the research net, ro5u wave-1 MED-1). Kept as
/// the visible contract; the fixture is never tuned to meet it.
#[test]
#[ignore = "anchor mismatch: computed 1.0 vs 0.874329 — fixture granularity (9 states) differs from research net"]
fn glued4_research_oracle() {
    let doc = glued4();
    let report = solve(&doc, STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    let p = target(&report, "verified declared as terminal").approx_f64();
    assert!(
        (p - 0.874329).abs() < 1e-6,
        "computed {p} vs research anchor 0.874329"
    );
}

/// Hand derivation (design D4): below merge-ready everything is p = 1, so
/// the chain reaches merge-ready with probability 1. There, `check_branch`
/// (self-loop on `review_ok`, earlier in canonical order) re-mints
/// `branch_clean` every step, so `merge_branch` (p = 0.9) is enabled at
/// its turn every step: fire → merged → sign_off → verified (nothing
/// consumes `merged`), or fail → the step nets out unchanged → retry.
/// P = Σ_{k≥1} 0.9·0.1^{k−1} = 0.9/(1−0.1) = 1, exactly.
#[test]
fn glued4_hand_derived_probability_is_exactly_one() {
    let doc = glued4();
    let report = solve(&doc, STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(report.prob_edges, 1, "only merge_branch declares p");
    assert_eq!(report.target.as_deref(), Some("verified"));
    assert!(report.states > 0, "the DTMC explored the kernel's markings");
    assert_eq!(
        report.target_probability(),
        Some(Rational::ONE),
        "geometric retry: exact 1 (see design D4 hand derivation)"
    );
}

// === the declared-p contracts ===

#[test]
fn no_prob_edges_are_certain() {
    let doc = parse(NO_PROB);
    let report = solve(&doc, STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(report.prob_edges, 0);
    assert_eq!(report.target_probability(), Some(Rational::ONE));
}

#[test]
fn acyclic_prob_edges_multiply_exactly() {
    let doc = parse(TWO_PROB_CHAIN);
    let report = solve(&doc, STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(report.prob_edges, 2);
    assert_eq!(
        report.target_probability(),
        Some(rational(1, 4)),
        "0.5 · 0.5, no retries: failed attempts burn their inputs"
    );
    assert_eq!(target(&report, "solved").approx_f64(), 0.25);
}

#[test]
fn retry_loop_absorbs_with_probability_one() {
    let doc = parse(RETRY_LOOP);
    let report = solve(&doc, STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(
        report.target_probability(),
        Some(Rational::ONE),
        "0.5 with unbounded re-mint: geometric absorption, solved exactly"
    );
}

#[test]
fn no_declared_terminal_is_honest_na() {
    let text = NO_PROB.replace("terminal = [\"done\"]\n", "");
    let doc = parse(&text);
    let report = solve(&doc, STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(report.target, None);
    assert_eq!(
        report.target_probability(),
        None,
        "no target declared — N/A, not a fabricated probability"
    );
}

#[test]
fn budget_exhaustion_is_honest_unknown() {
    let doc = parse(TWO_PROB_CHAIN);
    // The chain needs 3 states; a budget of 2 cannot decide.
    let report = solve(&doc, 2);
    assert_eq!(report.outcome, ProbOutcome::BudgetHit);
    assert_eq!(
        report.target_probability(),
        None,
        "a bounded run that did not decide claims nothing"
    );
    assert!(
        report
            .terminal_probabilities
            .iter()
            .all(|(_, p)| p.is_none()),
        "no partial numbers on budget exhaustion"
    );
}
