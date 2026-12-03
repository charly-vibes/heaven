#![cfg(feature = "spike-hegel")]
//! The `kernel.net.behavior.layer` port-merge identity law under the
//! hegel-rust engine (hegeltest 0.54.x, lib target `hegel`) — the challenger
//! half of the heaven-i35 PBT engine spike. Compiled **only** under
//! `--features spike-hegel`; the default `cargo test` never builds this file.
//!
//! True API surface (hegeltest 0.54.3): there is **no** `hegeltest::property`
//! and **no** `Tc`. The engine-driven path is `#[hegel::test] fn x(tc:
//! TestCase)` (a `TestCase` draws with an explicit generator argument,
//! `tc.draw(gs::integers::<u8>())`); the example-based path is
//! [`hegeltest::ExplicitTestCase`]: values are pre-registered with
//! `with_value(name, source, value)` and consumed in call order by
//! `tc.draw(generator)` under the names `draw_1`, `draw_2`, … (the generator
//! argument is mandatory but ignored on this path).
//! `ExplicitTestCase::run` executes the body exactly once against those
//! fixed values — no engine generation, no shrinking, no reproduce blob; on
//! failure it prints the recorded `let draw_N = …` lines plus the panic
//! diagnostic and re-raises the panic.
//!
//! That constraint shapes this file: the structural generators keep the
//! proptest twin's primitive draw sequence (`gs::integers::<u8>()`,
//! `gs::booleans()` over the `%4/%5/%3/%2` pools, mirroring
//! `tests/pbt_laws.rs` case-for-case), but the identity law runs as ONE
//! fixed explicit case (`identity_case()`, 20 primitive draws) instead of a
//! 100-case engine sweep. Docs are compared as `serde_json` values
//! (`same_doc`/`same_doc_modulo_name`): the model types do not derive
//! `PartialEq`, and every doc field serializes (fields behind
//! `skip_serializing_if` do so symmetrically on both sides of a merge). The
//! `seeded_failure_*` test is deliberately broken, exactly like its proptest
//! twin: it asserts the impossible name preservation, fails on every run,
//! and its "counterexample" is the explicit value list itself — nothing is
//! shrunk.

use heaven::hegeltest;
use heaven::hegeltest::generators as gs;
use heaven::merge::merge;
use heaven::model::{Gate, Kind, NetDoc, NetMeta, Place, PortDecl, Transition};
use std::collections::BTreeMap;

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
        port: BTreeMap::new(),
    }
}

// ------------------------------------------------------------- equality --

/// Field-wise comparison via the doc serialization: the model types do not
/// derive `PartialEq`, but their serde projection covers every field.
fn same_doc(a: &NetDoc, b: &NetDoc) -> bool {
    serde_json::to_value(a).expect("NetDoc always serializes")
        == serde_json::to_value(b).expect("NetDoc always serializes")
}

/// Same, with the composed `net.name` zeroed on both sides — the one field
/// `merge` is defined to change (`format!("{}+", a.net.name)`).
fn same_doc_modulo_name(a: &NetDoc, b: &NetDoc) -> bool {
    let mut left = a.clone();
    left.net.name = String::new();
    let mut right = b.clone();
    right.net.name = String::new();
    same_doc(&left, &right)
}

// ----------------------------------------------------------- generators --
// Primitive-only draws (`gs::integers::<u8>()`, `gs::booleans()`),
// structurally identical to the strategies in tests/pbt_laws.rs. On the
// explicit path each draw consumes the next pre-registered value
// (`draw_1`, `draw_2`, …); the generator argument is required by the
// signature but ignored.

/// One place over the `p0..p3` pool, mirroring
/// `pbt_laws.rs::place_strategy` draw-for-draw: optional capacity, optional
/// port (role + optional capacity), evidence flag, gate flag (gate target
/// pinned to `p0`).
fn draw_place(tc: &hegeltest::ExplicitTestCase) -> (String, Place) {
    let pn = tc.draw(gs::integers::<u8>()) % 4;
    let cap = tc
        .draw(gs::booleans())
        .then(|| (tc.draw(gs::integers::<u8>()) % 5) as usize);
    let port = tc.draw(gs::booleans()).then(|| PortDecl {
        role: ROLES[(tc.draw(gs::integers::<u8>()) % 3) as usize].to_string(),
        capacity: tc
            .draw(gs::booleans())
            .then(|| (tc.draw(gs::integers::<u8>()) % 5) as usize),
    });
    let evidence = tc.draw(gs::booleans());
    let gated = tc.draw(gs::booleans());
    (
        format!("p{pn}"),
        Place {
            capacity: cap,
            evidence,
            gate: gated.then(|| Gate {
                requires_prior: "p0".to_string(),
            }),
            port,
        },
    )
}

fn draw_places(tc: &hegeltest::ExplicitTestCase) -> BTreeMap<String, Place> {
    let n_places = (tc.draw(gs::integers::<u8>()) % 4) as usize;
    let mut place = BTreeMap::new();
    for _ in 0..n_places {
        let (name, p) = draw_place(tc);
        place.insert(name, p);
    }
    place
}

/// One Det transition over the first/last place per flag drawn, namespaced
/// `t0_{k}` as `pbt_laws.rs::net_for_merge(0)` does, so glue never aborts on
/// a duplicate transition name.
fn draw_transitions(
    tc: &hegeltest::ExplicitTestCase,
    place: &BTreeMap<String, Place>,
) -> BTreeMap<String, Transition> {
    let n_transitions = (tc.draw(gs::integers::<u8>()) % 2) as usize;
    let from: Vec<String> = place.keys().take(1).cloned().collect();
    let to: Vec<String> = place
        .keys()
        .next_back()
        .map(|name| vec![name.clone()])
        .unwrap_or_default();
    (0..n_transitions)
        .map(|k| {
            (
                format!("t0_{k}"),
                Transition {
                    kind: Kind::Det,
                    expect_exit: Some(0),
                    judges: Vec::new(),
                    p: None,
                    outcome: None,
                    from: from.clone(),
                    to: to.clone(),
                },
            )
        })
        .collect()
}

/// Terminals and explicit initial counts, drawn after the transitions —
/// same order as the proptest twin's tuple strategy.
fn draw_net_meta(tc: &hegeltest::ExplicitTestCase) -> (Vec<String>, BTreeMap<String, usize>) {
    let n_terminals = (tc.draw(gs::integers::<u8>()) % 2) as usize;
    let terminal: Vec<String> = (0..n_terminals)
        .map(|_| format!("p{}", tc.draw(gs::integers::<u8>()) % 4))
        .collect();
    let n_initial = (tc.draw(gs::integers::<u8>()) % 4) as usize;
    let initial: BTreeMap<String, usize> = (0..n_initial)
        .map(|_| {
            let place = tc.draw(gs::integers::<u8>()) % 4;
            let count = tc.draw(gs::integers::<u8>()) % 3;
            (format!("p{place}"), count as usize)
        })
        .collect();
    (terminal, initial)
}

/// Places carrying a port declaration surface it in the net's port table,
/// as `pbt_laws.rs` builds it.
fn port_map(place: &BTreeMap<String, Place>) -> BTreeMap<String, PortDecl> {
    place
        .iter()
        .filter_map(|(name, p)| p.port.clone().map(|d| (name.clone(), d)))
        .collect()
}

/// The single net `n0` this file's laws draw (identity needs one net; the
/// associativity triple that used `idx` lives only in tests/pbt_laws.rs).
fn draw_net(tc: &hegeltest::ExplicitTestCase) -> NetDoc {
    let place = draw_places(tc);
    let transition = draw_transitions(tc, &place);
    let (terminal, initial) = draw_net_meta(tc);
    NetDoc {
        net: NetMeta {
            name: "n0".to_string(),
            version: "0.1.0".to_string(),
            terminal,
            initial,
        },
        port: port_map(&place),
        place,
        transition,
    }
}

/// The explicit case both laws run on: net `n0` with two places over the
/// `p0..p3` pool — `p0` carrying a capacity (3), an `out` port and evidence;
/// `p1` gated on `p0` with evidence — plus one structural transition, one
/// terminal and one seeded initial count. Exactly 20 primitive draws,
/// consumed in this order by `draw_net(tc)`.
fn identity_case() -> hegeltest::ExplicitTestCase {
    hegeltest::ExplicitTestCase::new()
        // draw_1: n_places = 2
        .with_value("draw_1", "2u8", 2u8)
        // place p0: name p0, capacity Some(3), port out (no capacity),
        // evidence on, gate off
        .with_value("draw_2", "0u8", 0u8)
        .with_value("draw_3", "true", true)
        .with_value("draw_4", "3u8", 3u8)
        .with_value("draw_5", "true", true)
        .with_value("draw_6", "1u8", 1u8) // ROLES[1] == "out"
        .with_value("draw_7", "false", false)
        .with_value("draw_8", "true", true)
        .with_value("draw_9", "false", false)
        // place p1: no capacity, no port, evidence on, gate on (requires p0)
        .with_value("draw_10", "1u8", 1u8)
        .with_value("draw_11", "false", false)
        .with_value("draw_12", "false", false)
        .with_value("draw_13", "true", true)
        .with_value("draw_14", "true", true)
        // draw_15: one transition (built structurally from the place keys)
        .with_value("draw_15", "1u8", 1u8)
        // draw_16/draw_17: one terminal, p1
        .with_value("draw_16", "1u8", 1u8)
        .with_value("draw_17", "1u8", 1u8)
        // draw_18/draw_19/draw_20: one initial count, p0 = 1
        .with_value("draw_18", "1u8", 1u8)
        .with_value("draw_19", "0u8", 0u8)
        .with_value("draw_20", "1u8", 1u8)
}

// ---------------------------------------------------------------- laws --

/// port-merge identity: gluing onto the empty document changes nothing
/// except the composed name (`format!("{}+", a.net.name)`). Expressed as one
/// explicit example — the ExplicitTestCase path replays fixed values, so the
/// quantified sweep stays in tests/pbt_laws.rs.
#[test]
fn port_merge_identity_hegel() {
    // Hoisted so the law's assertion is visible at the test's top level (the
    // textual assertion scan cannot see inside the `.run` closure).
    let mut ran = false;
    identity_case().run(|tc| {
        let net = draw_net(tc);
        let empty = empty_doc();
        let merged =
            merge(&net, &empty).expect("merging onto the empty document never conflicts");
        assert!(
            same_doc_modulo_name(&merged, &net),
            "merge(net, empty) diverged from net modulo the composed name\nmerged={merged:?}\nnet={net:?}"
        );
        assert_eq!(merged.net.name, format!("{}+", net.net.name));
        ran = true;
    });
    assert!(ran, "the explicit identity case body never ran");
}

/// DELIBERATELY BROKEN — seeded failure mirroring
/// `pbt_laws::seeded_failure_identity_including_name`. Asserts the composed
/// document keeps the original name (`same_doc` includes `net.name`: `n0+`
/// vs `n0`); every run fails. The explicit path neither generates nor
/// shrinks, so the printed "counterexample" is the fixed registered value
/// list (`let draw_1 = 2u8;` … `let draw_20 = 1u8;`) above the panic
/// diagnostic — the comparison artifact for
/// notes/pbt-engine-spike-decision.md.
#[ignore = "seeded spike artifact — deterministic 20-draw replay recorded in notes/pbt-engine-spike-decision.md"]
#[test]
fn seeded_failure_identity_including_name_hegel() {
    // Same hoist as `port_merge_identity_hegel`: the assertion is surfaced at
    // the test's top level (the seeded body itself stays broken on purpose).
    let mut ran = false;
    identity_case().run(|tc| {
        let net = draw_net(tc);
        let merged = merge(&net, &empty_doc()).unwrap();
        assert!(
            same_doc(&merged, &net),
            "seeded failure (name is part of the expectation)\nmerged={merged:?}\nnet={net:?}"
        );
        ran = true;
    });
    assert!(ran, "the explicit seeded case body never ran");
}

// Not ported here — both remaining proptest laws fail to transfer to the
// explicit path cleanly, so they live only in tests/pbt_laws.rs:
// `port_merge_associativity_b_wins` needs the pairwise-glueable filter, and
// `tc.assume(false)` is a usage error on an explicit case ("explicit test
// cases must not be rejected") — an explicit case has no generated phase to
// sweep triples over; `token_ceiling_boundedness` is a reference firing walk
// that is engine-independent, so an explicit twin would compare fixed
// plumbing, not engine behavior.
