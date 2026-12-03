//! PNML export tests: structural round-trip via std-only XML scanning.
//! Export-only module — RED was "no pnml export exists"; GREEN is 1:1
//! structure, escaping, and minimal empty-net output.

mod common;

#[path = "common/pnml_scan.rs"]
mod pnml_scan;

use common::nets;
use heaven::pnml::export_pnml;
use pnml_scan::{assert_well_formed_basics, collect_elements};
use std::collections::BTreeSet;

/// Arcs of `xml` as sorted (source, target) pairs, one per arc element.
fn sorted_arcs(xml: &str) -> Vec<(String, String)> {
    let mut arcs: Vec<_> = collect_elements(xml, "arc")
        .into_iter()
        .map(|e| (e.1, e.2))
        .collect();
    arcs.sort();
    arcs
}

/// The expected arc multiset: one per (source, target) pair from the
/// net's from/to lists, sorted.
fn expected_arcs(doc: &heaven::model::NetDoc) -> Vec<(String, String)> {
    let mut arcs: Vec<_> = doc
        .transition
        .iter()
        .flat_map(|(tname, t)| {
            t.from
                .iter()
                .map(move |p| (p.clone(), tname.clone()))
                .chain(t.to.iter().map(move |p| (tname.clone(), p.clone())))
        })
        .collect();
    arcs.sort();
    arcs
}

#[test]
fn structure_round_trips_1_to_1() {
    let doc = common::parse(nets::CLEAN);
    let xml = export_pnml(&doc);
    assert_well_formed_basics(&xml);

    let places: BTreeSet<String> = collect_elements(&xml, "place")
        .into_iter()
        .map(|e| e.0)
        .collect();
    let transitions: BTreeSet<String> = collect_elements(&xml, "transition")
        .into_iter()
        .map(|e| e.0)
        .collect();
    assert_eq!(places, doc.place.keys().cloned().collect());
    assert_eq!(transitions, doc.transition.keys().cloned().collect());

    // Arc multiset: one per (source, target) pair from from/to lists.
    assert_eq!(sorted_arcs(&xml), expected_arcs(&doc));

    // Arc ids unique.
    let arc_ids: Vec<_> = collect_elements(&xml, "arc")
        .into_iter()
        .map(|e| e.0)
        .collect();
    let mut sorted_ids = arc_ids.clone();
    sorted_ids.sort();
    sorted_ids.dedup();
    assert_eq!(arc_ids.len(), sorted_ids.len(), "arc ids must be unique");
}

#[test]
fn special_characters_are_escaped() {
    let toml = r#"
[net]
name = "weird & <net>"

[place."a&b<c>"]
[place."q\"uote"]

[transition."t<1>"]
kind = "det"
expect_exit = 0
in = ["a&b<c>"]
out = ["q\"uote"]
"#;
    let doc = common::parse(toml);
    let xml = export_pnml(&doc);
    assert_well_formed_basics(&xml);
    assert!(xml.contains("a&amp;b&lt;c&gt;"));
    assert!(xml.contains("q&quot;uote"));
    assert!(xml.contains("weird &amp; &lt;net&gt;"));
    // No raw special chars inside markup attributes.
    for (i, line) in xml.lines().enumerate() {
        assert!(
            !pnml_scan::raw_angle_in_attribute(line, "<>"),
            "raw angle bracket in attribute at line {}",
            i + 1
        );
    }
    // Structure still 1:1 with the escaped ids.
    let places: BTreeSet<String> = collect_elements(&xml, "place")
        .into_iter()
        .map(|e| e.0)
        .collect();
    assert_eq!(places.len(), 2);
}

#[test]
fn empty_net_exports_minimal_pnml() {
    let doc = common::parse("[net]\nname = \"empty\"\n");
    let xml = export_pnml(&doc);
    assert_well_formed_basics(&xml);
    assert!(collect_elements(&xml, "place").is_empty());
    assert!(collect_elements(&xml, "transition").is_empty());
    assert!(collect_elements(&xml, "arc").is_empty());
    assert!(xml.contains("<net id=\"empty\">"));
}

#[test]
fn initial_marking_uses_standard_inscription() {
    let toml = r#"
[net]
name = "marked"
[net.initial]
a = 3

[place.a]
[place.b]
[place.c]

[transition.go]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["b"]
"#;
    let doc = common::parse(toml);
    let xml = export_pnml(&doc);
    // `a` explicit 3 tokens; per the frozen contract
    // (explicit-initial-replaces-auto-seeding) explicit `[net.initial]`
    // suppresses auto-seeding entirely, so `c` — though a source — has NO
    // marking; `b` has none either.
    assert!(xml.contains("<initialMarking><text>3</text></initialMarking>"));
    // One element = opening + closing tag = 2 substring occurrences.
    assert_eq!(xml.matches("initialMarking").count(), 2);
    // Places b and c carry no initialMarking.
    for p in ["b", "c"] {
        let block = xml
            .split("<place ")
            .find(|s| s.starts_with(&format!("id=\"{p}\"")))
            .unwrap();
        assert!(!block.contains("initialMarking"), "place {p}");
    }
}

#[test]
fn kind_metadata_preserved_as_annotation() {
    let toml = r#"
[net]
name = "kinds"

[place.src]

[transition.d]
kind = "det"
expect_exit = 7
in = ["src"]

[transition.s]
kind = "sem"
judges = ["alice & bob"]

[transition.p]
kind = "prob"
p = 0.5
in = ["src"]
"#;
    let doc = common::parse(toml);
    let xml = export_pnml(&doc);
    assert!(xml.contains("<kind>det</kind>"));
    assert!(xml.contains("<expect_exit>7</expect_exit>"));
    assert!(xml.contains("<kind>sem</kind>"));
    assert!(xml.contains("alice &amp; bob"));
    assert!(xml.contains("<kind>prob</kind>"));
    assert!(xml.contains("<p>0.5</p>"));
}
