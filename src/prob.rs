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

use crate::model::{Kind, NetDoc, Transition};
use crate::reach::TOKEN_CEILING;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// State budget for the DTMC build — beyond this the run is UNKNOWN
/// (honest), never a probability computed from a truncated space.
pub const STATE_BUDGET: usize = 4096;

/// Upper bound on exact elimination steps; past it the solve refuses
/// honestly (a few seconds of worst-case work) instead of truncating or
/// hanging. Deterministic: the same system always refuses at the same step.
const ELIMINATION_OPS_LIMIT: usize = 64_000_000;

type Marking = BTreeMap<String, usize>;

/// Exact rational: reduced, denominator positive, i128 parts, checked ops.
///
/// Declared probabilities are recovered from the shortest decimal that
/// round-trips the parsed f64 — the decimal the TOML wrote (`0.9` → 9/10,
/// never the binary mantissa). Display renders `n` or `n/d`;
/// [`Rational::to_decimal_string`] yields an exact decimal only when the
/// reduced denominator splits into 2s and 5s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Rational {
    pub const ZERO: Rational = Rational { num: 0, den: 1 };
    pub const ONE: Rational = Rational { num: 1, den: 1 };

    /// Reduced `num/den`, sign normalized to a positive denominator;
    /// `None` when `den` is zero.
    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd(num.unsigned_abs(), den.unsigned_abs());
        Some(Rational {
            num: num / g as i128,
            den: den / g as i128,
        })
    }

    /// Parses the exact rational a plain decimal string denotes
    /// ("0.9", "1", "0.875" — digits and an optional point, no exponent).
    /// `None` on malformed input or i128 overflow.
    pub fn from_decimal(text: &str) -> Option<Self> {
        let text = text.trim();
        let (sign, rest) = match text.strip_prefix('-') {
            Some(r) => (-1i128, r),
            None => (1, text.strip_prefix('+').unwrap_or(text)),
        };
        let (int_part, frac_part) = match rest.split_once('.') {
            Some((i, f)) => (i, f),
            None => (rest, ""),
        };
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if !int_part.chars().all(|c| c.is_ascii_digit())
            || !frac_part.chars().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        let mut num: i128 = 0;
        for c in int_part.chars().chain(frac_part.chars()) {
            num = num.checked_mul(10)?.checked_add((c as u8 - b'0') as i128)?;
        }
        let den = 10i128.checked_pow(frac_part.len() as u32)?;
        Rational::new(sign * num, den)
    }

    /// The declared probability as an exact rational: the shortest
    /// round-tripping decimal of the parsed f64 is the decimal the net
    /// declared (Rust's f64 `Display` never uses exponent notation).
    fn declared_p(p: f64) -> Self {
        Rational::from_decimal(&format!("{p}")).expect("declared p renders as a plain decimal")
    }

    /// Exact terminating decimal (`None` when the denominator has prime
    /// factors other than 2 and 5 — [`Display`] is the contract then).
    pub fn to_decimal_string(&self) -> Option<String> {
        let mut den = self.den;
        let (mut twos, mut fives) = (0u32, 0u32);
        while den % 2 == 0 {
            den /= 2;
            twos += 1;
        }
        while den % 5 == 0 {
            den /= 5;
            fives += 1;
        }
        if den != 1 {
            return None;
        }
        let decimals = twos.max(fives);
        let sign = if self.num < 0 { "-" } else { "" };
        let den_u = self.den as u128;
        let int_part = self.num.unsigned_abs() / den_u;
        let mut rem = self.num.unsigned_abs() % den_u;
        let mut frac = String::new();
        for _ in 0..decimals {
            rem = rem.checked_mul(10)?;
            frac.push((b'0' + (rem / den_u) as u8) as char);
            rem %= den_u;
        }
        if decimals == 0 {
            Some(format!("{sign}{int_part}"))
        } else {
            Some(format!("{sign}{int_part}.{frac}"))
        }
    }

    /// Nearest f64 — for the ±1e-6 oracle tolerance in tests and reports.
    pub fn approx_f64(&self) -> f64 {
        self.num as f64 / self.den as f64
    }

    // Inherent names kept (not std::ops impls): call sites use the explicit
    // checked-Option semantics; clippy's should_implement_trait is silent by
    // design here.
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, o: Self) -> Option<Self> {
        Rational::new(
            self.num
                .checked_mul(o.den)?
                .checked_add(o.num.checked_mul(self.den)?)?,
            self.den.checked_mul(o.den)?,
        )
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, o: Self) -> Option<Self> {
        Rational::new(
            self.num
                .checked_mul(o.den)?
                .checked_sub(o.num.checked_mul(self.den)?)?,
            self.den.checked_mul(o.den)?,
        )
    }

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, o: Self) -> Option<Self> {
        Rational::new(self.num.checked_mul(o.num)?, self.den.checked_mul(o.den)?)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn div(self, o: Self) -> Option<Self> {
        self.mul(o.inv()?)
    }

    /// Multiplicative inverse; `None` for zero.
    pub fn inv(self) -> Option<Self> {
        Rational::new(self.den, self.num)
    }
}

impl std::fmt::Display for Rational {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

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

/// Places never exceed their ceiling: declared capacity, else the kernel's
/// implicit per-place default (same rule as `reach::explore`).
fn ceiling(doc: &NetDoc, place: &str) -> usize {
    doc.place
        .get(place)
        .and_then(|p| p.capacity)
        .unwrap_or(TOKEN_CEILING)
}

/// Enabled transitions in canonical (declaration) order — same predicate
/// as `reach::explore`: inputs marked, outputs below ceiling or self-loop.
fn enabled<'a>(doc: &'a NetDoc, marking: &Marking) -> Vec<&'a str> {
    doc.transition
        .iter()
        .filter(|(_, t)| {
            t.from
                .iter()
                .all(|p| marking.get(p).copied().unwrap_or(0) > 0)
        })
        .filter(|(_, t)| {
            t.to.iter().all(|p| {
                marking.get(p).copied().unwrap_or(0) < ceiling(doc, p) || t.from.contains(p)
            })
        })
        .map(|(name, _)| name.as_str())
        .collect()
}

/// Consume one token per input (empty places leave the marking).
fn consume_inputs(marking: &Marking, t: &Transition) -> Marking {
    let mut next = marking.clone();
    for p in &t.from {
        if let Some(c) = next.get_mut(p) {
            *c -= 1;
            if *c == 0 {
                next.remove(p);
            }
        }
    }
    next
}

/// Fire: consume, then produce, capped at the output's ceiling (the
/// consume-first order is what lets self-loops respect ceilings — mirrors
/// `reach::explore`).
fn fire(doc: &NetDoc, marking: &Marking, t: &Transition) -> Marking {
    let mut next = consume_inputs(marking, t);
    for p in &t.to {
        let room = ceiling(doc, p);
        let count = next.entry(p.clone()).or_insert(0);
        if *count < room {
            *count += 1;
        }
    }
    next
}

/// Compose one maximal step: `enabled[idx..]` attempt in order against
/// `marking`; prob transitions branch (fire p / fail 1−p — a failed
/// attempt burns its inputs and produces nothing). A transition that an
/// earlier firing in the same step disabled (tokens consumed, room filled)
/// does not attempt. `None` on exactness overflow — honest UNKNOWN.
fn compose_step(
    doc: &NetDoc,
    enabled: &[&str],
    idx: usize,
    marking: Marking,
    weight: Rational,
    out: &mut Vec<(Marking, Rational)>,
) -> Option<()> {
    let Some(&name) = enabled.get(idx) else {
        out.push((marking, weight));
        return Some(());
    };
    let t = &doc.transition[name];
    let still_enabled = t
        .from
        .iter()
        .all(|p| marking.get(p).copied().unwrap_or(0) > 0)
        && t.to
            .iter()
            .all(|p| marking.get(p).copied().unwrap_or(0) < ceiling(doc, p) || t.from.contains(p));
    if !still_enabled {
        return compose_step(doc, enabled, idx + 1, marking, weight, out);
    }
    if t.kind == Kind::Prob {
        let p = Rational::declared_p(t.p.expect("prob parses only with declared p"));
        // Fires.
        compose_step(
            doc,
            enabled,
            idx + 1,
            fire(doc, &marking, t),
            weight.mul(p)?,
            out,
        )?;
        // Fails: the attempt happened, its work is lost.
        compose_step(
            doc,
            enabled,
            idx + 1,
            consume_inputs(&marking, t),
            weight.mul(Rational::ONE.sub(p)?)?,
            out,
        )?;
        Some(())
    } else {
        compose_step(doc, enabled, idx + 1, fire(doc, &marking, t), weight, out)
    }
}

/// The finite DTMC over reachable markings (first-terminal-contact
/// absorbing — continuation cannot change "ever marked").
struct Dtmc {
    /// Successor edges `(state, weight)`; a state's edges sum to exactly 1.
    edges: Vec<Vec<(usize, Rational)>>,
    markings: Vec<Marking>,
    /// Absorbing success: a declared terminal place is marked.
    absorbing: Vec<bool>,
    /// Absorbing failure: quiescent without any terminal place marked.
    deadlocks: Vec<bool>,
}

/// Breadth-first build over the kernel's markings, deduped on the marking
/// alone. Returns `None` (with the explored count) on budget exhaustion.
fn build_dtmc(doc: &NetDoc, budget: usize) -> (Option<Dtmc>, usize) {
    let initial = doc.initial_marking();
    let mut seen: HashMap<Marking, usize> = HashMap::new();
    let mut markings: Vec<Marking> = Vec::new();
    let mut edges: Vec<Vec<(usize, Rational)>> = Vec::new();
    let mut absorbing: Vec<bool> = Vec::new();
    let mut deadlocks: Vec<bool> = Vec::new();
    let mut queue: VecDeque<usize> = VecDeque::new();

    seen.insert(initial.clone(), 0);
    markings.push(initial.clone());
    edges.push(Vec::new());
    absorbing.push(false);
    deadlocks.push(false);
    queue.push_back(0);

    let mut states = 0usize;
    while let Some(idx) = queue.pop_front() {
        if states >= budget {
            return (None, states);
        }
        states += 1;
        let marking = &markings[idx];

        // Terminal contact absorbs (mirrors reach::explore's terminal test;
        // checked before the quiescence test — a terminal deadlock is a
        // clean stop, not a dead end).
        if doc
            .net
            .terminal
            .iter()
            .any(|t| marking.get(t).copied().unwrap_or(0) > 0)
        {
            absorbing[idx] = true;
            continue;
        }
        let enabled_now = enabled(doc, marking);
        if enabled_now.is_empty() {
            deadlocks[idx] = true;
            continue;
        }
        let mut succs = Vec::new();
        if compose_step(
            doc,
            &enabled_now,
            0,
            marking.clone(),
            Rational::ONE,
            &mut succs,
        )
        .is_none()
        {
            return (None, states);
        }
        for (next, w) in succs {
            let next_idx = match seen.get(&next) {
                Some(&i) => i,
                None => {
                    let i = markings.len();
                    seen.insert(next.clone(), i);
                    markings.push(next);
                    edges.push(Vec::new());
                    absorbing.push(false);
                    deadlocks.push(false);
                    queue.push_back(i);
                    i
                }
            };
            edges[idx].push((next_idx, w));
        }
    }

    (
        Some(Dtmc {
            edges,
            markings,
            absorbing,
            deadlocks,
        }),
        states,
    )
}

/// Exact Gaussian elimination over rationals for `m·x = c`. `None` on
/// overflow, the work bound, or a singular system — degenerate chains are
/// refused honestly, never guessed at.
fn solve_linear(mut m: Vec<Vec<Rational>>, mut c: Vec<Rational>) -> Option<Vec<Rational>> {
    let n = m.len();
    if n == 0 {
        return Some(Vec::new());
    }
    let mut ops = 0usize;
    for col in 0..n {
        let pivot = (col..n).find(|&r| m[r][col] != Rational::ZERO)?;
        m.swap(col, pivot);
        c.swap(col, pivot);
        let inv = m[col][col].inv()?;
        for r in col + 1..n {
            let f = m[r][col].mul(inv)?;
            if f == Rational::ZERO {
                continue;
            }
            for k in col..n {
                ops += 1;
                if ops > ELIMINATION_OPS_LIMIT {
                    return None;
                }
                m[r][k] = m[r][k].sub(m[col][k].mul(f)?)?;
            }
            c[r] = c[r].sub(c[col].mul(f)?)?;
        }
    }
    let mut x = vec![Rational::ZERO; n];
    for r in (0..n).rev() {
        let mut acc = c[r];
        for k in r + 1..n {
            acc = acc.sub(m[r][k].mul(x[k])?)?;
        }
        x[r] = acc.div(m[r][r])?;
    }
    Some(x)
}

/// Exact probability of ever marking `terminal` in the built DTMC.
///
/// Absorption = first contact with a state marking the terminal
/// (probability 1) or a terminal-less deadlock (probability 0). Transient
/// states that cannot reach either cycle forever below the target —
/// probability 0, excluded from the system (which keeps the eliminated
/// matrix nonsingular). `None` = the solve refused (bounds/overflow).
fn reach_probability(dtmc: &Dtmc, terminal: &str) -> Option<Rational> {
    let n = dtmc.markings.len();
    if dtmc.absorbing[0] {
        // First contact already absorbed: success only if THIS terminal is
        // the one marked (another terminal's contact means this place is
        // never reached within the explored — pruned — space).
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

    // Which transient states can reach an absorbing state at all?
    let mut absorbing_reachable: HashSet<usize> = HashSet::new();
    let mut rev: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, out) in dtmc.edges.iter().enumerate() {
        for &(succ, _) in out {
            rev[succ].push(i);
        }
    }
    let mut queue: VecDeque<usize> = VecDeque::new();
    for i in 0..n {
        if dtmc.absorbing[i] || dtmc.deadlocks[i] {
            absorbing_reachable.insert(i);
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        for &pred in &rev[i] {
            if absorbing_reachable.insert(pred) {
                queue.push_back(pred);
            }
        }
    }
    if !absorbing_reachable.contains(&0) {
        // The target is unreachable from the initial state: probability 0,
        // proved by the closed recurrent class below the initial state.
        return Some(Rational::ZERO);
    }

    // Linear system over the transient subsystem: x_s = Σ w·x_succ, with
    // absorbing targets folded into the right-hand side.
    let sys: Vec<usize> = (0..n)
        .filter(|&i| absorbing_reachable.contains(&i) && !dtmc.absorbing[i] && !dtmc.deadlocks[i])
        .collect();
    let mut pos: HashMap<usize, usize> = HashMap::new();
    for (row, &si) in sys.iter().enumerate() {
        pos.insert(si, row);
    }
    let size = sys.len();
    let mut m = vec![vec![Rational::ZERO; size]; size];
    let mut c = vec![Rational::ZERO; size];
    for (row, &si) in sys.iter().enumerate() {
        m[row][row] = Rational::ONE;
        for &(succ, w) in &dtmc.edges[si] {
            if dtmc.absorbing[succ] && dtmc.markings[succ].get(terminal).copied().unwrap_or(0) > 0 {
                c[row] = c[row].add(w)?;
            } else if let Some(&col) = pos.get(&succ) {
                m[row][col] = m[row][col].sub(w)?;
            }
            // Other absorbing outcomes contribute 0 — nothing to encode.
        }
    }
    let x = solve_linear(m, c)?;
    Some(x[pos[&0]])
}

/// Stochastic reachability: exact probability of ever marking each declared
/// terminal place under the declared `p` values (non-prob transitions are
/// p = 1). Deterministic end to end; every bound overrun degrades to
/// [`ProbOutcome::BudgetHit`] with no numbers.
pub fn solve(doc: &NetDoc, budget: usize) -> ProbReport {
    let prob_edges = doc
        .transition
        .values()
        .filter(|t| t.kind == Kind::Prob)
        .count();
    let target = doc.net.terminal.first().cloned();
    let (dtmc, states) = build_dtmc(doc, budget);
    let Some(dtmc) = dtmc else {
        return ProbReport {
            outcome: ProbOutcome::BudgetHit,
            states,
            prob_edges,
            target,
            terminal_probabilities: doc.net.terminal.iter().map(|t| (t.clone(), None)).collect(),
        };
    };

    let mut probs: Vec<(String, Option<Rational>)> = doc
        .net
        .terminal
        .iter()
        .map(|t| (t.clone(), reach_probability(&dtmc, t)))
        .collect();
    let decided = probs.iter().all(|(_, p)| p.is_some());
    if !decided {
        // One undecided terminal spoils the report: claim nothing.
        probs = probs.into_iter().map(|(t, _)| (t, None)).collect();
    }
    ProbReport {
        outcome: if decided {
            ProbOutcome::Solved
        } else {
            ProbOutcome::BudgetHit
        },
        states,
        prob_edges,
        target,
        terminal_probabilities: probs,
    }
}
