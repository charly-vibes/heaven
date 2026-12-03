//! Fixture nets for the probabilistic-solver tests, loaded verbatim from
//! `fixtures/nets/` so test sources stay free of inline multi-line fixture
//! strings. Included via `#[path]` by `prob_solver.rs` / `prob_cli.rs`.

#![allow(dead_code)]

/// Acyclic two-edge chain of p = 0.5 each: the product is exactly 1/4 —
/// the fail branch of `second` burns `a`, and `first` cannot re-fire
/// (`task` was consumed), so no retry exists.
pub const TWO_PROB_CHAIN: &str = include_str!("../fixtures/nets/prob_two_chain.toml");

/// Deterministic net: no prob edges, terminal reachable — probability is
/// exactly 1 (certain reach is the degenerate case, not a guess).
pub const NO_PROB: &str = include_str!("../fixtures/nets/prob_linear_det.toml");

/// Retry loop: the det `remint` re-mints `work` after every failed
/// attempt, so the prob edge (p = 0.5) is retried forever — a cyclic
/// system whose absorption probability is exactly 1.
pub const RETRY_LOOP: &str = include_str!("../fixtures/nets/prob_retry_loop.toml");

/// A prob edge with p outside [0, 1] must never reach the solver: parse
/// rejects it as a usage error naming the transition.
pub const BAD_P: &str = include_str!("../fixtures/nets/prob_bad_interval.toml");

/// The canonical four-skill glued net (9 states), loaded verbatim.
pub const GLUED4: &str = include_str!("../fixtures/skills/canonical/glued-4.toml");

use crate::common::expect_some;
use heaven::prob::{ProbReport, Rational};

/// The exact rational `num/den`, panicking with `what` if it is invalid.
pub fn rational(num: i64, den: i64) -> Rational {
    expect_some(Rational::new(num as i128, den as i128), "rational parses")
}

/// The exact rational for a terminating decimal string.
pub fn decimal(text: &str, what: &str) -> Rational {
    expect_some(Rational::from_decimal(text), what)
}

/// 1 + `other` (the geometric-retry building block).
pub fn one_plus(other: Rational, what: &str) -> Rational {
    expect_some(Rational::ONE.add(other), what)
}

/// The solved target probability of `report`.
pub fn target(report: &ProbReport, what: &str) -> Rational {
    expect_some(report.target_probability(), what)
}
