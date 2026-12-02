//! Bounded state-space exploration. Honest UNKNOWN on budget exhaustion.

use crate::checks::{Finding, FindingKind, Label, violated_gates};
use crate::model::NetDoc;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

/// Per-place token ceiling when no capacity is declared — keeps the state
/// space finite. Declared capacities below this are respected.
pub const TOKEN_CEILING: usize = 8;

type Marking = BTreeMap<String, usize>;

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

fn ceiling(doc: &NetDoc, place: &str) -> usize {
    doc.place
        .get(place)
        .and_then(|p| p.capacity)
        .unwrap_or(TOKEN_CEILING)
}

/// Gate-relevant prior subset: only places some gate `requires_prior` matter
/// for distinguishing paths; the rest is context-free for reachability.
fn gate_relevant_priors(doc: &NetDoc, priors: &BTreeSet<String>) -> BTreeSet<String> {
    let required: BTreeSet<String> = doc
        .place
        .values()
        .filter_map(|p| p.gate.as_ref().map(|g| g.requires_prior.clone()))
        .collect();
    priors.intersection(&required).cloned().collect()
}

/// Explore the reachable markings up to `budget` states. Deadlocks that are
/// not terminal produce `Deadlock` findings (proved, with a firing-sequence
/// witness); gate violations on explored paths produce `GateViolation`
/// (deduped per transition+place); declared terminals never reached produce
/// `UnreachableTerminal` hypotheses. Budget exhaustion reports `BudgetHit`
/// with **no findings** — an honest UNKNOWN never claims violations.
///
/// Reachability dedup keys on (marking, gate-relevant priors): the same
/// marking reached with and without a required prior is explored both ways,
/// so a gate violation is never hidden by a prior-bearing path that got
/// there first.
pub fn explore(doc: &NetDoc, budget: usize) -> ReachReport {
    // Path-state: marking, places ever marked on this path (priors), and the
    // firing sequence so far (for witnesses).
    type Entry = (Marking, BTreeSet<String>, Vec<String>);

    let initial = doc.initial_marking();
    let mut findings: Vec<Finding> = Vec::new();
    let mut visited: HashSet<(Marking, BTreeSet<String>)> = HashSet::new();
    let mut reported_gates: HashSet<(String, String)> = HashSet::new();
    let mut ever_marked: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<Entry> = VecDeque::new();
    let mut states: usize = 0;
    let mut budget_hit = false;

    let init_priors: BTreeSet<String> = initial.keys().cloned().collect();
    queue.push_back((initial, init_priors, Vec::new()));

    while let Some((marking, priors, path)) = queue.pop_front() {
        if states >= budget {
            budget_hit = true;
            break;
        }
        states += 1;
        visited.insert((marking.clone(), gate_relevant_priors(doc, &priors)));
        ever_marked.extend(marking.keys().cloned());

        // Enabled transitions: inputs marked, outputs have room.
        let enabled: Vec<String> = doc
            .transition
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
            .map(|(name, _)| name.clone())
            .collect();

        if enabled.is_empty() {
            let terminal_hit = doc
                .net
                .terminal
                .iter()
                .any(|p| marking.get(p).copied().unwrap_or(0) > 0);
            if !terminal_hit {
                let path_text = if path.is_empty() {
                    "init".to_string()
                } else {
                    format!("init -> {}", path.join(" -> "))
                };
                findings.push(Finding {
                    kind: FindingKind::Deadlock,
                    label: Label::Proved,
                    witness: format!("{path_text} reaches a deadlock (no enabled transitions)"),
                });
            }
            continue;
        }

        for tname in &enabled {
            let t = &doc.transition[tname];

            // Gate check: producing into a gated place requires the prior to
            // have been marked earlier on this path. Deduped per
            // (transition, gated place) — the violation is one fact, not one
            // fact per path prefix.
            for (place_name, prior) in violated_gates(doc, t, &priors) {
                if reported_gates.insert((tname.clone(), place_name.clone())) {
                    findings.push(Finding {
                        kind: FindingKind::GateViolation,
                        label: Label::Proved,
                        witness: format!(
                            "path `init -> {}` produces into gated place `{place_name}` without prior `{prior}`",
                            path.join(" -> ")
                        ),
                    });
                }
            }

            // Fire: consume, then produce (room already checked).
            let mut next = marking.clone();
            for p in &t.from {
                if let Some(c) = next.get_mut(p) {
                    *c -= 1;
                    if *c == 0 {
                        next.remove(p);
                    }
                }
            }
            for p in &t.to {
                // Self-loops: consumed above, so re-adding respects ceilings.
                let room = ceiling(doc, p);
                let count = next.entry(p.clone()).or_insert(0);
                if *count < room {
                    *count += 1;
                }
            }
            let mut next_priors = priors.clone();
            next_priors.extend(marking.keys().cloned());
            next_priors.extend(next.keys().cloned());

            let next_key = (next.clone(), gate_relevant_priors(doc, &next_priors));
            if !visited.contains(&next_key) {
                let mut next_path = path.clone();
                next_path.push(tname.clone());
                queue.push_back((next, next_priors, next_path));
            }
        }
    }

    if budget_hit {
        // Honest UNKNOWN: a bounded run that did not decide claims nothing.
        return ReachReport {
            outcome: Outcome::BudgetHit,
            states,
            findings: Vec::new(),
        };
    }

    for t in &doc.net.terminal {
        if !ever_marked.contains(t) {
            findings.push(Finding {
                kind: FindingKind::UnreachableTerminal,
                label: Label::Hypothesis,
                witness: format!(
                    "terminal place `{t}` was not reachable within the explored space ({states} states)"
                ),
            });
        }
    }

    ReachReport {
        outcome: Outcome::Exhausted,
        states,
        findings,
    }
}
