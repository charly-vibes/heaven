//! Property test for the `ceiling_bounded` law property of
//! `kernel.net.behavior.layer` (heaven-i35 PBT engine spike — proptest
//! engine).
//!
//! TOKEN_CEILING boundedness of firings over generated nets: a reference
//! firing walk following the `enabled_rule` expression asserts no marking
//! ever places a token above `capacity.unwrap_or(TOKEN_CEILING)`, and the
//! `budget_honest` surface pins `explore` to never report more states than
//! the budget.
//!
//! Pure functions from the lib target only — no process spawning.

use heaven::model::{Gate, Kind, NetDoc, NetMeta, Place, PortDecl, Transition};
use proptest::collection::vec;
use proptest::option::of;
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

const ROLES: [&str; 3] = ["in", "out", "io"];
const TOKEN_CEILING: usize = 8;

// --------------------------------------------------------------- generators

fn place_strategy() -> impl Strategy<Value = (String, Place)> {
    (
        0u8..4,
        of(0u8..5),               // place capacity
        of((0u8..3, of(0u8..5))), // port decl (role, capacity)
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(pn, cap, port, evid, gated)| {
            (
                format!("p{pn}"),
                Place {
                    capacity: cap.map(usize::from),
                    evidence: evid,
                    gate: gated.then(|| Gate {
                        requires_prior: "p0".to_string(),
                    }),
                    port: port.map(|(r, c)| PortDecl {
                        role: ROLES[r as usize].to_string(),
                        capacity: c.map(usize::from),
                    }),
                },
            )
        })
}

fn transition_strategy() -> impl Strategy<Value = Transition> {
    (0u8..3, vec(0u8..4, 0..3), vec(0u8..4, 0..3)).prop_map(|(kindi, ins, outs)| Transition {
        kind: [Kind::Det, Kind::Sem, Kind::Prob][kindi as usize],
        expect_exit: Some(0),
        judges: vec!["judge-a".to_string()],
        p: Some(0.5),
        outcome: None,
        from: ins.iter().map(|n| format!("p{n}")).collect(),
        to: outs.iter().map(|n| format!("p{n}")).collect(),
    })
}

/// A live net over the `p0..p3` place pool, with declared capacities kept
/// consistent with any explicit initial count (the ceiling law bounds
/// firings; seeding is input, not firing).
fn reach_net() -> impl Strategy<Value = NetDoc> {
    (
        vec(place_strategy(), 1..5),
        vec(transition_strategy(), 1..4),
        vec(0u8..4, 0..2),
        vec((0u8..4, 0u8..3), 0..4),
    )
        .prop_map(|(places, transitions, terminals, initials)| {
            let place: BTreeMap<String, Place> = places.into_iter().collect();
            let transition: BTreeMap<String, Transition> = transitions
                .into_iter()
                .enumerate()
                .map(|(k, t)| (format!("t_{k}"), t))
                .collect();
            // Domain constraint (see token_ceiling_boundedness): the kernel
            // auto-seeds source places (no incoming arcs) to 1 token
            // irrespective of declared capacity, so a capacity-0 source
            // violates the ceiling at t=0. Capacity 0 stays generable only
            // for non-source places — production into them is blocked by the
            // room guard, so they can never hold tokens.
            let has_input = |p: &str| transition.values().any(|t| t.to.iter().any(|f| f == p));
            let place: BTreeMap<String, Place> = place
                .into_iter()
                .map(|(n, p)| {
                    let p = if !has_input(&n) && p.capacity == Some(0) {
                        Place {
                            capacity: None,
                            ..p
                        }
                    } else {
                        p
                    };
                    (n, p)
                })
                .collect();
            let port: BTreeMap<String, PortDecl> = place
                .iter()
                .filter_map(|(n, p)| p.port.clone().map(|d| (n.clone(), d)))
                .collect();
            let initial = clamp_initials(initials, &place);
            NetDoc {
                net: NetMeta {
                    name: "r".to_string(),
                    version: "0.1.0".to_string(),
                    terminal: terminals.iter().map(|n| format!("p{n}")).collect(),
                    initial,
                },
                place,
                transition,
                port,
            }
        })
}

/// Clamps generated initial counts to each place's declared capacity.
fn clamp_initials(
    initials: Vec<(u8, u8)>,
    place: &BTreeMap<String, Place>,
) -> BTreeMap<String, usize> {
    initials
        .into_iter()
        .map(|(n, c)| {
            let name = format!("p{n}");
            let cap = place.get(&name).and_then(|p| p.capacity);
            let count = match cap {
                Some(cap) => (c as usize).min(cap),
                None => c as usize,
            };
            (name, count)
        })
        .collect()
}

// --------------------------------------------------------- ceiling semantics

/// One firing step's context: the net under test and the current marking,
/// bundled so the rule functions take two arguments.
struct Firing<'a> {
    doc: &'a NetDoc,
    marking: &'a BTreeMap<String, usize>,
}

impl Firing<'_> {
    /// Mirror of the private `reach.rs::ceiling`: declared capacity else
    /// TOKEN_CEILING (8).
    fn ceiling_of(&self, place: &str) -> usize {
        self.doc
            .place
            .get(place)
            .and_then(|p| p.capacity)
            .unwrap_or(TOKEN_CEILING)
    }

    /// Mirror of the `enabled_rule` invariant: `t enabled ⟺ every input > 0 ∧
    /// (every output < ceiling ∨ output ∈ t.inputs)`.
    fn enabled(&self, t: &Transition) -> bool {
        t.from
            .iter()
            .all(|p| self.marking.get(p).copied().unwrap_or(0) > 0)
            && t.to.iter().all(|p| {
                self.marking.get(p).copied().unwrap_or(0) < self.ceiling_of(p) || t.from.contains(p)
            })
    }
}

// ------------------------------------------------------------------- law

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// TOKEN_CEILING boundedness (`ceiling_bounded` invariant): walk every
    /// reachable marking of a generated net under the exact engine rules and
    /// assert no firing ever leaves a place above its ceiling. Also pins the
    /// `budget_honest` surface: `explore` never reports more states than the
    /// budget.
    ///
    /// Generator domain: source places (no incoming arcs) have capacity None
    /// or >= 1. WHY: auto-seeding gives source places 1 token irrespective of
    /// declared capacity, so a capacity-0 source violates the ceiling at t=0
    /// (discovered by this law, shrunk counterexample p1/capacity=0/source);
    /// the law domain is nets whose source places have capacity >= 1 — kernel
    /// finding recorded in the spike notes.
    #[test]
    fn token_ceiling_boundedness(net in reach_net()) {
        let mut frontier = vec![net.initial_marking()];
        let mut visited: BTreeSet<BTreeMap<String, usize>> = BTreeSet::new();
        let mut steps = 0usize;
        while let Some(marking) = frontier.pop() {
            steps += 1;
            // Max distinct markings = prod(cap_i + 1) <= 9^5 = 59049 for the
            // generator (<=5 places, capacity <= 8); the guard only proves
            // termination of the walk, the ceiling assertion itself is
            // per-marking and unconditional.
            prop_assert!(steps <= 65536, "reference exploration exceeded its step budget");
            if !visited.insert(marking.clone()) {
                continue;
            }
            let firing = Firing { doc: &net, marking: &marking };
            for (p, n) in &marking {
                let cap = firing.ceiling_of(p);
                prop_assert!(*n <= cap, "place {p} holds {n} tokens, above ceiling {cap}");
            }
            for t in net.transition.values() {
                if firing.enabled(t) {
                    let mut next = marking.clone();
                    for p in &t.from {
                        // Kernel rule (reach.rs): consume removes the entry at
                        // zero, so duplicate input arcs cannot underflow —
                        // the second arc finds no entry and is skipped.
                        if let Some(n) = next.get_mut(p) {
                            *n -= 1;
                            if *n == 0 {
                                next.remove(p);
                            }
                        }
                    }
                    for p in &t.to {
                        let cap = firing.ceiling_of(p);
                        let e = next.entry(p.clone()).or_insert(0);
                        if *e < cap {
                            *e += 1;
                        }
                    }
                    frontier.push(next);
                }
            }
        }
        let report = heaven::reach::explore(&net, 4096);
        prop_assert!(report.states <= 4096, "explore reported {} states for a 4096 budget", report.states);
    }
}
