//! Bounded exact solve: the rational linear kernel, absorption
//! probabilities, and the stochastic reachability entry point.

use super::engine::{Dtmc, build_dtmc};
use super::rational::Rational;
use super::{ProbOutcome, ProbReport};
use crate::model::{Kind, NetDoc};
use std::collections::{HashMap, HashSet, VecDeque};

/// Upper bound on exact elimination steps; past it the solve refuses
/// honestly (a few seconds of worst-case work) instead of truncating or
/// hanging. Deterministic: the same system always refuses at the same step.
const ELIMINATION_OPS_LIMIT: usize = 64_000_000;

/// Dense rational system `m·x = c` plus the elimination work counter.
struct System {
    m: Vec<Vec<Rational>>,
    c: Vec<Rational>,
    ops: usize,
}

impl System {
    /// One elimination step on row `r` against pivot row `col`. `None` on
    /// overflow or the work bound.
    fn eliminate_row(&mut self, col: usize, r: usize) -> Option<()> {
        let pivot_inv = self.m[col][col].inv()?;
        let f = self.m[r][col].mul(pivot_inv)?;
        if f == Rational::ZERO {
            return Some(());
        }
        for k in col..self.m.len() {
            self.ops += 1;
            if self.ops > ELIMINATION_OPS_LIMIT {
                return None;
            }
            let delta = self.m[col][k].mul(f)?;
            self.m[r][k] = self.m[r][k].sub(delta)?;
        }
        self.c[r] = self.c[r].sub(self.c[col].mul(f)?)?;
        Some(())
    }

    /// Forward Gauss elimination: pivot per column, eliminate below.
    /// `None` on a singular system.
    fn forward(&mut self) -> Option<()> {
        let n = self.m.len();
        for col in 0..n {
            let pivot = (col..n).find(|&r| self.m[r][col] != Rational::ZERO)?;
            self.m.swap(col, pivot);
            self.c.swap(col, pivot);
            for r in col + 1..n {
                self.eliminate_row(col, r)?;
            }
        }
        Some(())
    }

    /// Numerator of `x[r]` from the already-solved tail:
    /// `c[r] − Σ_{k>r} m[r][k]·x[k]`. `None` on overflow.
    fn row_value(&self, x: &[Rational], r: usize) -> Option<Rational> {
        x[r + 1..]
            .iter()
            .enumerate()
            .try_fold(self.c[r], |acc, (off, xk)| {
                acc.sub(self.m[r][r + 1 + off].mul(*xk)?)
            })
    }

    /// Back substitution on the upper-triangular system. `None` on overflow.
    fn back(&self) -> Option<Vec<Rational>> {
        let n = self.m.len();
        let mut x = vec![Rational::ZERO; n];
        for r in (0..n).rev() {
            x[r] = self.row_value(&x, r)?.div(self.m[r][r])?;
        }
        Some(x)
    }
}

/// Exact Gaussian elimination over rationals for `m·x = c`. `None` on
/// overflow, the work bound, or a singular system — degenerate chains are
/// refused honestly, never guessed at.
fn solve_linear(m: Vec<Vec<Rational>>, c: Vec<Rational>) -> Option<Vec<Rational>> {
    let n = m.len();
    if n == 0 {
        return Some(Vec::new());
    }
    let mut sys = System { m, c, ops: 0 };
    sys.forward()?;
    sys.back()
}

/// Fast path: state 0 already absorbed — success iff THIS terminal is the
/// one marked (another terminal's contact means this place is never
/// reached within the explored — pruned — space); a terminal-less deadlock
/// absorbs at probability 0. `None` = state 0 is still transient.
fn absorbed_answer(dtmc: &Dtmc, terminal: &str) -> Option<Rational> {
    if dtmc.absorbing[0] {
        return Some(
            if dtmc.markings[0].get(terminal).copied().unwrap_or(0) > 0 {
                Rational::ONE
            } else {
                Rational::ZERO
            },
        );
    }
    if dtmc.deadlocks[0] {
        return Some(Rational::ZERO);
    }
    None
}

/// States that can reach an absorbing state at all — backward BFS over the
/// reversed edges, seeded from every absorbing state.
fn absorbing_reachable(dtmc: &Dtmc) -> HashSet<usize> {
    let n = dtmc.markings.len();
    let mut rev: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, out) in dtmc.edges.iter().enumerate() {
        for &(succ, _) in out {
            rev[succ].push(i);
        }
    }
    let mut reach: HashSet<usize> = (0..n)
        .filter(|&i| dtmc.absorbing[i] || dtmc.deadlocks[i])
        .collect();
    let mut queue: VecDeque<usize> = reach.iter().copied().collect();
    while let Some(i) = queue.pop_front() {
        for &pred in &rev[i] {
            queue.extend(reach.insert(pred).then_some(pred));
        }
    }
    reach
}

/// The transient subsystem being solved: states that can reach absorption
/// and are not themselves absorbing, in row order, with the state→row map.
struct Subsystem {
    rows: Vec<usize>,
    pos: HashMap<usize, usize>,
}

/// Equation builder for one (DTMC, terminal) query over its subsystem.
struct Encoder<'a> {
    dtmc: &'a Dtmc,
    terminal: &'a str,
    sub: Subsystem,
}

impl<'a> Encoder<'a> {
    fn new(dtmc: &'a Dtmc, terminal: &'a str, reach: &HashSet<usize>) -> Self {
        let rows: Vec<usize> = (0..dtmc.markings.len())
            .filter(|&i| reach.contains(&i) && !dtmc.absorbing[i] && !dtmc.deadlocks[i])
            .collect();
        let pos: HashMap<usize, usize> = rows
            .iter()
            .enumerate()
            .map(|(row, &si)| (si, row))
            .collect();
        Encoder {
            dtmc,
            terminal,
            sub: Subsystem { rows, pos },
        }
    }

    /// True when `succ` marks the target terminal on absorption.
    fn wins(&self, succ: usize) -> bool {
        let marked = self.dtmc.markings[succ].get(self.terminal);
        self.dtmc.absorbing[succ] && marked.copied().unwrap_or(0) > 0
    }

    /// One row's terms: `x_si − Σ w·x_succ = rhs`; coefficients collected
    /// in edge order. Other absorbing outcomes contribute 0 — nothing to
    /// encode.
    fn row_equation(&self, si: usize) -> Option<(Vec<(usize, Rational)>, Rational)> {
        let edges = &self.dtmc.edges[si];
        let rhs = edges
            .iter()
            .filter(|&&(succ, _)| self.wins(succ))
            .try_fold(Rational::ZERO, |acc, &(_, w)| acc.add(w))?;
        let coeffs = edges
            .iter()
            .filter(|&&(succ, _)| !self.wins(succ))
            .filter_map(|&(succ, w)| self.sub.pos.get(&succ).map(|&col| (col, w)))
            .collect();
        Some((coeffs, rhs))
    }

    /// The full system: identity diagonal, `−w` coefficients, RHS terms.
    fn encode(&self) -> Option<(Vec<Vec<Rational>>, Vec<Rational>)> {
        let size = self.sub.rows.len();
        let eqs: Vec<(Vec<(usize, Rational)>, Rational)> = self
            .sub
            .rows
            .iter()
            .map(|&si| self.row_equation(si))
            .collect::<Option<Vec<_>>>()?;
        let mut m = vec![vec![Rational::ZERO; size]; size];
        for (row, (coeffs, _)) in eqs.iter().enumerate() {
            m[row][row] = Rational::ONE;
            for &(col, w) in coeffs {
                m[row][col] = m[row][col].sub(w)?;
            }
        }
        let c: Vec<Rational> = eqs.into_iter().map(|(_, rhs)| rhs).collect();
        Some((m, c))
    }
}

/// Exact probability of ever marking `terminal` in the built DTMC.
///
/// Absorption = first contact with a state marking the terminal
/// (probability 1) or a terminal-less deadlock (probability 0). Transient
/// states that cannot reach either cycle forever below the target —
/// probability 0, excluded from the system (which keeps the eliminated
/// matrix nonsingular). `None` = the solve refused (bounds/overflow).
fn reach_probability(dtmc: &Dtmc, terminal: &str) -> Option<Rational> {
    if let Some(p) = absorbed_answer(dtmc, terminal) {
        return Some(p);
    }
    let reach = absorbing_reachable(dtmc);
    if !reach.contains(&0) {
        // The target is unreachable from the initial state: probability 0,
        // proved by the closed recurrent class below the initial state.
        return Some(Rational::ZERO);
    }
    let enc = Encoder::new(dtmc, terminal, &reach);
    let (m, c) = enc.encode()?;
    let x = solve_linear(m, c)?;
    Some(x[enc.sub.pos[&0]])
}

/// Transitions carrying a declared `p` (the stochastic fan-out).
fn count_prob_edges(doc: &NetDoc) -> usize {
    doc.transition
        .values()
        .filter(|t| t.kind == Kind::Prob)
        .count()
}

/// Exact per-terminal probabilities, declaration order; `None` where the
/// solve refused.
fn per_terminal(doc: &NetDoc, dtmc: &Dtmc) -> TerminalProbs {
    doc.net
        .terminal
        .iter()
        .map(|t| (t.clone(), reach_probability(dtmc, t)))
        .collect()
}

/// Per declared terminal place, in declaration order: exact probability of
/// ever marking it, `None` where the bounded run did not decide.
type TerminalProbs = Vec<(String, Option<Rational>)>;

/// (outcome, probabilities): solved exactly, or UNKNOWN with no numbers —
/// one undecided terminal spoils the whole report.
fn settle(probs: TerminalProbs) -> (ProbOutcome, TerminalProbs) {
    if probs.iter().all(|(_, p)| p.is_some()) {
        (ProbOutcome::Solved, probs)
    } else {
        (
            ProbOutcome::BudgetHit,
            probs.into_iter().map(|(t, _)| (t, None)).collect(),
        )
    }
}

/// UNKNOWN report: the bounded run gave no numbers to claim.
fn undecided(doc: &NetDoc, states: usize) -> ProbReport {
    ProbReport {
        outcome: ProbOutcome::BudgetHit,
        states,
        prob_edges: count_prob_edges(doc),
        target: doc.net.terminal.first().cloned(),
        terminal_probabilities: doc.net.terminal.iter().map(|t| (t.clone(), None)).collect(),
    }
}

/// Stochastic reachability: exact probability of ever marking each declared
/// terminal place under the declared `p` values (non-prob transitions are
/// p = 1). Deterministic end to end; every bound overrun degrades to
/// [`ProbOutcome::BudgetHit`] with no numbers.
pub fn solve(doc: &NetDoc, budget: usize) -> ProbReport {
    let (dtmc, states) = build_dtmc(doc, budget);
    let Some(dtmc) = dtmc else {
        return undecided(doc, states);
    };
    let (outcome, probs) = settle(per_terminal(doc, &dtmc));
    ProbReport {
        outcome,
        states,
        prob_edges: count_prob_edges(doc),
        target: doc.net.terminal.first().cloned(),
        terminal_probabilities: probs,
    }
}
