//! Bounded state-space exploration. Honest UNKNOWN on budget exhaustion.

use crate::checks::Finding;
use crate::model::NetDoc;
use crate::semantics;
use std::collections::{BTreeSet, HashSet, VecDeque};

mod book;
mod ceiling;
mod node;
mod trail;
use book::Book;
use node::{Attempt, Key, Node, outcomes, required_priors};
use trail::{Step, extend};

pub use crate::semantics::TOKEN_CEILING;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReachReport {
    pub outcome: Outcome,
    pub states: usize,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The full reachable space was explored within the budget.
    Exhausted,
    /// The budget ran out — the result is UNKNOWN, never a clean pass.
    BudgetHit,
}

/// Explore the reachable markings up to `budget` states. Deadlocks that are
/// not terminal produce `Deadlock` findings (proved, with a firing-sequence
/// witness) — or, when the dead marking exists only because an output place
/// with no declared capacity sits at the implicit `TOKEN_CEILING`, a
/// `CeilingDeadlock` hypothesis naming the blocking places; gate violations
/// on explored paths produce `GateViolation`
/// (deduped per transition+place); declared terminals never reached produce
/// `UnreachableTerminal` hypotheses. Budget exhaustion reports `BudgetHit`
/// with **no findings** — an honest UNKNOWN never claims violations.
///
/// Outcome-unknown transitions (`outcome = "unknown"`, e.g. an operation
/// that may have succeeded remotely despite a local timeout) fire normally —
/// the operation was issued — but a path through one cannot *prove* a
/// terminal. Paths are therefore tracked with an uncertainty bit (part of
/// the dedup key, mirroring the gate-relevant-priors discipline, so a clean
/// path to the same marking is still explored and still proves): a terminal
/// reached only through uncertain paths yields an `UnreachableTerminal`
/// finding labeled `unknown` — a hypothesis, never a clean pass — whose
/// witness records provenance (the first outcome-unknown transition on the
/// path). Model-internal facts downstream of an uncertain firing stay
/// proved: the net's structure deadlocking or violating a gate is a fact
/// about the model regardless of the remote outcome. On `BudgetHit` all
/// exploration findings are discarded as before.
///
/// Every distinct state is queued, and so explored, at most once: the key is
/// inserted into the seen set when a successor is enqueued, so `states`
/// counts distinct states, never firing sequences. Deadlock findings are
/// keyed by marking — two orders (or prior sets) reaching one dead marking
/// are one fact, reported with the first breadth-first witness.
///
/// An enabled `prob` transition is an attempt with two outcomes: it fires
/// (explored when p > 0) or fails, consuming its inputs and producing nothing
/// (explored when p < 1; path segment `<t> (failed)`, no gate check). So a net
/// whose only route to a terminal is a failable attempt has a Deadlock.
///
/// Reachability dedup keys on (marking, gate-relevant priors, uncertainty):
/// the same marking reached with and without a required prior — or with and
/// without an unresolved remote outcome upstream — is explored both ways, so
/// a gate violation is never hidden and a clean terminal proof is never
/// suppressed by an uncertain path that got there first.
pub fn explore(doc: &NetDoc, budget: usize) -> ReachReport {
    let mut explorer = Explorer::new(doc);
    let (states, budget_hit) = explorer.run(budget);
    if budget_hit {
        // Honest UNKNOWN: a bounded run that did not decide claims nothing.
        return ReachReport {
            outcome: Outcome::BudgetHit,
            states,
            findings: Vec::new(),
        };
    }
    ReachReport {
        outcome: Outcome::Exhausted,
        states,
        findings: explorer.book.findings(states),
    }
}

/// The search: breadth-first queue plus the dedup set; everything it learns
/// goes into the `Book`.
struct Explorer<'a> {
    doc: &'a NetDoc,
    /// Gate `requires_prior` places, computed once: the dedup key keeps only
    /// these of a node's priors.
    required: BTreeSet<String>,
    seen: HashSet<Key>,
    queue: VecDeque<Node<'a>>,
    book: Book<'a>,
}

impl<'a> Explorer<'a> {
    fn new(doc: &'a NetDoc) -> Self {
        let marking = doc.initial_marking();
        let priors = marking.keys().cloned().collect();
        let root = Node {
            marking,
            priors,
            tip: None,
            unknown: None,
        };
        let required = required_priors(doc);
        Explorer {
            doc,
            seen: HashSet::from([root.key(&required)]),
            required,
            queue: VecDeque::from([root]),
            book: Book::new(doc),
        }
    }

    /// Breadth-first until the queue drains (`false`) or the budget is hit
    /// with states still queued (`true`). Returns the states explored.
    fn run(&mut self, budget: usize) -> (usize, bool) {
        let mut states = 0;
        while let Some(node) = self.queue.pop_front() {
            if states >= budget {
                return (states, true);
            }
            states += 1;
            self.visit(&node);
        }
        (states, false)
    }

    fn visit(&mut self, node: &Node<'a>) {
        self.book.mark(node);
        let doc = self.doc;
        let enabled = semantics::enabled_names(doc, &node.marking);
        if enabled.is_empty() {
            self.book.deadlock(node);
        }
        for name in enabled {
            self.expand(node, name);
        }
    }

    /// Queue a successor unless its key was already seen (dedup at enqueue);
    /// only a queued state gets a trail link (its `child.tip` is still the
    /// parent's).
    fn enqueue(&mut self, mut child: Node<'a>, step: Step<'a>) {
        if self.seen.insert(child.key(&self.required)) {
            child.tip = extend(&child.tip, step);
            self.queue.push_back(child);
        }
    }

    fn expand(&mut self, node: &Node<'a>, name: &'a str) {
        let doc = self.doc;
        let attempt = Attempt {
            name,
            t: &doc.transition[name],
        };
        let (fires, fails) = outcomes(attempt.t);
        if fires {
            self.book.gates(node, &attempt);
            let step = Step {
                name,
                failed: false,
            };
            self.enqueue(node.fired(doc, &attempt), step);
        }
        if fails {
            self.enqueue(node.failed(&attempt), Step { name, failed: true });
        }
    }
}
