//! Scenario-flag tests for add-prob-solver: terminal absorption and the
//! burn-on-failure rule, proved through the solver's state count and
//! exact probability.

mod common;

use common::{expect_some, parse};
use heaven::prob::{ProbOutcome, Rational, STATE_BUDGET, solve};

const ABSORB: &str = include_str!("fixtures/nets/prob_absorb.toml");
const SINGLE_BURN: &str = include_str!("fixtures/nets/prob_single_burn.toml");

#[test]
fn terminal_contact_stops_exploration() {
    let report = solve(&parse(ABSORB), STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(
        report.states, 2,
        "initial + terminal-marked only: `continue` is never explored"
    );
    assert_eq!(report.target_probability(), Some(Rational::ONE));
}

#[test]
fn failed_attempt_burns_input_and_dead_ends() {
    let report = solve(&parse(SINGLE_BURN), STATE_BUDGET);
    assert_eq!(report.outcome, ProbOutcome::Solved);
    assert_eq!(
        report.states, 3,
        "initial, fired (done), burned (empty marking)"
    );
    let half = expect_some(Rational::new(1, 2), "1/2 is valid");
    assert_eq!(
        report.target_probability(),
        Some(half),
        "no retry: the failed token is gone"
    );
}
