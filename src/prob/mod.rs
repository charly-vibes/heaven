//! Stochastic reachability over declared `p` values — the prob solver.
//!
//! The kernel v0.1 froze prob as *declared, never simulated* (kernel spec
//! D4): `p ∈ [0,1]` is parsed and otherwise inert. This module gives the
//! declared values their meaning: the reachable markings — built under the
//! kernel's own rules (`initial_marking`, ceilings, enabled/firing as in
//! [`crate::reach`]) — form a finite DTMC under the maximal-step reading
//! (`openspec/changes/add-prob-solver/design.md` D1), and [`solve`]
//! reports the exact probability of ever marking each declared terminal
//! place, guarantee target first.
//!
//! Honesty rules carry over from checking: a bounded run that cannot
//! decide reports UNKNOWN with no numbers, never a truncated probability.

mod engine;
mod rational;
mod solver;

use std::collections::BTreeMap;

pub use rational::Rational;
pub use solver::solve;

/// State budget for the DTMC build — beyond this the run is UNKNOWN
/// (honest), never a probability computed from a truncated space.
pub const STATE_BUDGET: usize = 4096;

/// A reachable marking: place name → token count (empty places omitted).
type Marking = BTreeMap<String, usize>;

/// Outcome of a bounded stochastic reachability run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbOutcome {
    /// The full DTMC was built and solved exactly within the bounds.
    Solved,
    /// A bound ran out (states or elimination work) — the result is
    /// UNKNOWN, never a number.
    BudgetHit,
}

/// Stochastic reachability report: probability of ever marking each
/// declared terminal place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbReport {
    pub outcome: ProbOutcome,
    pub states: usize,
    /// Transitions carrying a declared `p` (the stochastic fan-out).
    pub prob_edges: usize,
    /// The guarantee target: the first declared terminal place.
    pub target: Option<String>,
    /// Per declared terminal place, in declaration order: exact probability
    /// of ever marking it; every entry is `None` when the bounded run did
    /// not decide — never a partial answer.
    pub terminal_probabilities: Vec<(String, Option<Rational>)>,
}

impl ProbReport {
    /// Reach probability of the guarantee target (first declared terminal).
    /// `None` when the net declares no terminal or the run did not decide.
    pub fn target_probability(&self) -> Option<Rational> {
        self.terminal_probabilities.first().and_then(|(_, p)| *p)
    }
}
