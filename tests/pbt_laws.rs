//! Property tests for the `kernel.net.behavior.layer` law properties
//! (heaven-i35 PBT engine spike, default suite — proptest engine).
//!
//! Laws executed here, straight against the frozen kernel sources:
//! - `port_only_glue` / compose: port-merge identity (`merge(net, empty) == net`
//!   modulo the composed name) and associativity with b-wins overwrite under
//!   the exact `src/merge.rs` semantics.
//!
//! (The `ceiling_bounded` law lives in tests/pbt_ceiling.rs.)
//!
//! Pure functions from the lib target only — no process spawning. The one
//! deliberately failing `seeded_failure_*` test is a spike artifact: its
//! shrunk counterexample feeds notes/pbt-engine-spike-decision.md. Remove or
//! gate it once the engine comparison is recorded.

use heaven::merge::merge;
use heaven::model::{Gate, Kind, NetDoc, NetMeta, Place, PortDecl, Transition};
use proptest::collection::vec;
use proptest::option::of;
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

const ROLES: [&str; 3] = ["in", "out", "io"];

fn empty_doc() -> NetDoc {
    NetDoc {
        net: NetMeta {
            name: String::new(),
            version: "0.1.0".to_string(),
            terminal: Vec::new(),
            initial: BTreeMap::new(),
        },
        place: BTreeMap::new(),
        transition: BTreeMap::new(),
    }
}

// ---------------------------------------------------------------- equality
// NetDoc / Place / Transition do not derive PartialEq, so compare field-wise.

fn same_place(a: &Place, b: &Place) -> bool {
    a.capacity == b.capacity
        && a.evidence == b.evidence
        && match (&a.gate, &b.gate) {
            (None, None) => true,
            (Some(x), Some(y)) => x.requires_prior == y.requires_prior,
            _ => false,
        }
        && match (&a.port, &b.port) {
            (None, None) => true,
            (Some(x), Some(y)) => x.role == y.role && x.capacity == y.capacity,
            _ => false,
        }
}

fn same_transition(a: &Transition, b: &Transition) -> bool {
    a.kind == b.kind
        && a.expect_exit == b.expect_exit
        && a.judges == b.judges
        && a.p == b.p
        && a.from == b.from
        && a.to == b.to
}

/// The map to compare and its field-level equality, bundled so
/// `maps_agree` takes two arguments.
struct MapCmp<'a, V> {
    map: &'a BTreeMap<String, V>,
    eq: fn(&V, &V) -> bool,
}

fn maps_agree<V>(a: MapCmp<'_, V>, b: &BTreeMap<String, V>) -> bool {
    a.map.len() == b.len()
        && a.map
            .iter()
            .zip(b.iter())
            .all(|((ka, va), (kb, vb))| ka == kb && (a.eq)(va, vb))
}

/// Structural equality of everything the kernel composes, modulo the
/// composed `net.name` (which merge defines as `format!("{}+{}", a, b)`).
fn same_net_modulo_name(a: &NetDoc, b: &NetDoc) -> bool {
    a.net.version == b.net.version
        && a.net.terminal == b.net.terminal
        && a.net.initial == b.net.initial
        && maps_agree(
            MapCmp {
                map: &a.place,
                eq: same_place,
            },
            &b.place,
        )
        && maps_agree(
            MapCmp {
                map: &a.transition,
                eq: same_transition,
            },
            &b.transition,
        )
}

/// Whether D2 seeding is compositional for these nets: no place shared by two
/// of them is produced into (has an incoming arc) in any of them. Otherwise a
/// seed baked into an explicit table by the first merge is indistinguishable
/// from an author-written count in the second, and the glued `net.initial`
/// legitimately depends on grouping (documented limitation of
/// fix-merge-provenance D2: exact for pairwise merges only).
fn seeding_compositional(nets: [&NetDoc; 3]) -> bool {
    let produced: BTreeSet<&String> = nets
        .iter()
        .flat_map(|n| n.transition.values())
        .flat_map(|t| t.to.iter())
        .collect();
    let declared = |name: &String| nets.iter().filter(|n| n.place.contains_key(name)).count();
    produced.into_iter().all(|name| declared(name) < 2)
}

/// `right` with its `net.initial` replaced by `left`'s when seeding is not
/// compositional, so only that one field's comparison is narrowed.
fn align_initial(ctx: ([&NetDoc; 3], &NetDoc), right: NetDoc) -> NetDoc {
    let (nets, left) = ctx;
    let initial = match seeding_compositional(nets) {
        true => right.net.initial.clone(),
        false => left.net.initial.clone(),
    };
    NetDoc {
        net: NetMeta {
            initial,
            ..right.net.clone()
        },
        ..right
    }
}

fn full_eq(a: &NetDoc, b: &NetDoc) -> bool {
    a.net.name == b.net.name && same_net_modulo_name(a, b)
}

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

/// A small net whose transitions are namespaced by `idx`, so two generated
/// documents never collide on transition names (transition name clashes abort
/// the glue — the law is stated over glueable triples; overlaps are exercised
/// via shared place names from the `p0..p3` pool instead).
fn net_for_merge(idx: u8) -> impl Strategy<Value = NetDoc> {
    (
        vec(place_strategy(), 0..4),
        vec(any::<bool>(), 0..2),    // which namespaced transitions exist
        vec(0u8..4, 0..2),           // terminal places
        vec((0u8..4, 0u8..3), 0..4), // explicit initial counts
    )
        .prop_map(move |(places, tflags, terminals, initials)| {
            let mut place = BTreeMap::new();
            for (n, p) in places {
                place.insert(n, p);
            }
            let mut transition = BTreeMap::new();
            for (k, _) in tflags.iter().enumerate() {
                let from: Vec<String> = place.keys().take(1).cloned().collect();
                let to: Vec<String> = place
                    .keys()
                    .next_back()
                    .map(|n| vec![n.clone()])
                    .unwrap_or_default();
                transition.insert(
                    format!("t{idx}_{k}"),
                    Transition {
                        kind: Kind::Det,
                        expect_exit: Some(0),
                        judges: Vec::new(),
                        p: None,
                        outcome: None,
                        from,
                        to,
                    },
                );
            }
            NetDoc {
                net: NetMeta {
                    name: format!("n{idx}"),
                    version: "0.1.0".to_string(),
                    terminal: terminals.iter().map(|n| format!("p{n}")).collect(),
                    initial: initials
                        .into_iter()
                        .map(|(n, c)| (format!("p{n}"), c as usize))
                        .collect(),
                },
                place,
                transition,
            }
        })
}

// ------------------------------------------------------------------- laws

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// port-merge identity: gluing onto the empty document changes nothing
    /// except the composed name (`format!("{}+", a.net.name)`).
    #[test]
    fn port_merge_identity(net in net_for_merge(0)) {
        let empty = empty_doc();
        let merged = merge(&net, &empty)
            .expect("merging onto the empty document never conflicts");
        prop_assert!(same_net_modulo_name(&merged, &net),
            "merge(net, empty) diverged from net modulo the composed name\nmerged={merged:?}\nnet={net:?}");
        prop_assert_eq!(merged.net.name, format!("{}+", net.net.name));
    }

    /// port-merge associativity with b-wins: for triples where every pairwise
    /// glue succeeds, both groupings succeed and agree exactly — including the
    /// composed name, because b-wins extension is associative.
    #[test]
    fn port_merge_associativity_b_wins(
        a in net_for_merge(0),
        b in net_for_merge(1),
        c in net_for_merge(2),
    ) {
        let ab = match merge(&a, &b) { Ok(x) => x, Err(_) => return Ok(()) };
        let bc = match merge(&b, &c) { Ok(x) => x, Err(_) => return Ok(()) };
        if merge(&a, &c).is_err() {
            return Ok(()); // not a glueable triple: law not claimed
        }
        let ab_c = merge(&ab, &c);
        let a_bc = merge(&a, &bc);
        prop_assert!(ab_c.is_ok() && a_bc.is_ok(),
            "all-pairwise-glueable triple produced a one-sided glue failure\nab_c={ab_c:?}\na_bc={a_bc:?}");
        let left = ab_c.unwrap();
        let right = align_initial(([&a, &b, &c], &left), a_bc.unwrap());
        prop_assert!(same_net_modulo_name(&left, &right),
            "merge(merge(a,b),c) != merge(a,merge(b,c)) modulo name\nleft={left:?}\nright={right:?}");
        prop_assert_eq!(left.net.name, right.net.name);
    }

    /// DELIBERATELY BROKEN — seeded failure for the engine-spike comparison
    /// (heaven-i35). It asserts the impossible: that the composed document
    /// keeps the *original* name. Every case fails; the value of this test is
    /// the shrunk counterexample each engine prints. Expected minimal
    /// counterexample under proptest: all collections shrunk to empty, leaving
    /// the name divergence alone (`"n0+"` vs `"n0"`).
    #[ignore = "seeded spike artifact — proptest counterexample (minimal empty net, n0 vs n0+) recorded in notes/pbt-engine-spike-decision.md"]
    #[test]
    fn seeded_failure_identity_including_name(net in net_for_merge(0)) {
        let merged = merge(&net, &empty_doc()).unwrap();
        prop_assert!(full_eq(&merged, &net),
            "seeded failure (name is part of the expectation)\nmerged={merged:?}\nnet={net:?}");
    }
}
