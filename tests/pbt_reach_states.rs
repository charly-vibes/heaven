//! Property test: `reach::explore` counts each distinct marking exactly once.
//!
//! Compared against an independent reference BFS (`common::reference_bfs`), over
//! gate-free, outcome-known, capacity-2 nets of det transitions
//! (fix-kernel-exploration task 3.3).

use heaven::model::{Kind, NetDoc, NetMeta, Place, Transition};
use proptest::array::uniform4;
use proptest::collection::vec;
use proptest::prelude::*;
use std::collections::BTreeMap;

mod common;

use common::reference_bfs::{CAP, Spec, arcs, reference_count};

fn names(v: &[usize]) -> Vec<String> {
    arcs(v).iter().map(|n| format!("p{n}")).collect()
}

fn det((from, to): &(Vec<usize>, Vec<usize>)) -> Transition {
    Transition {
        kind: Kind::Det,
        expect_exit: Some(0),
        judges: Vec::new(),
        p: None,
        outcome: None,
        from: names(from),
        to: names(to),
    }
}

fn doc_of(spec: &Spec, init: [usize; 4]) -> NetDoc {
    let place = Place {
        capacity: Some(CAP),
        evidence: false,
        gate: None,
        port: None,
    };
    let initial: BTreeMap<String, usize> = init
        .iter()
        .enumerate()
        .map(|(i, &c)| (format!("p{i}"), c))
        .collect();
    NetDoc {
        net: NetMeta {
            name: "pbt".to_string(),
            version: "0.1.0".to_string(),
            terminal: Vec::new(),
            initial,
        },
        place: (0..4).map(|n| (format!("p{n}"), place.clone())).collect(),
        transition: spec
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("t{i}"), det(t)))
            .collect(),
    }
}

proptest! {
    #[test]
    fn explore_states_equal_reference_marking_count(
        spec in vec((vec(0usize..4, 1..3), vec(0usize..4, 0..3)), 1..5),
        init in uniform4(0usize..=CAP),
    ) {
        let report = heaven::reach::explore(&doc_of(&spec, init), 100_000);
        prop_assert_eq!(report.states, reference_count(&spec, init));
    }
}
