//! Embedded-markdown skill parser tests: complete-document structure,
//! unknown-column/section handling, pipe escaping, evidence typing, and
//! table shape freedoms (header-only, non-normative column order).
//! Exit-code/error semantics live in the sibling `skill_parse.rs`.

#![cfg(feature = "skill-format")]

mod common;

#[path = "common/skill_fixture.rs"]
mod fixture;

use fixture::{
    exit_of, find_anchor, find_place, find_resource, find_transition, frontmatter, mentions,
    parses, rejects, skill_appended, skill_replaced,
};
use heaven::skill::{AnchorKind, Evidence, ResourceRef, SkillDoc};

fn complete_skill_parses_doc() -> SkillDoc {
    parses(&fixture::complete_skill(), "complete skill parses")
}

#[test]
fn complete_skill_parses() {
    let doc = complete_skill_parses_doc();
    assert_eq!(doc.frontmatter.id, "verification-before-completion");
    assert_eq!(doc.requirements.len(), 3);
    assert_eq!(doc.places.len(), 4);
    assert_eq!(doc.transitions.len(), 3);
    assert_eq!(doc.ports.len(), 1);
    assert_eq!(doc.scenarios.len(), 3);
    assert_eq!(doc.resources.len(), 2);

    // Tables carry the net: multi-input In cells list place IDs.
    let claim = find_transition(&doc, "claim-done");
    assert_eq!(claim.kind, "sem");
    assert_eq!(claim.judges, vec!["human", "independent-evaluator"]);
    assert_eq!(claim.implements, vec!["REQ-002"]);
    assert_eq!(claim.prose.step.as_deref(), Some("[[STEP-002]]"));

    // Places evidence typing.
    let tests_green = find_place(&doc, "tests-green");
    assert_eq!(tests_green.initial, 0);
    assert_eq!(tests_green.evidence, Evidence::Yes);
    assert_eq!(doc.places[0].initial, 1);

    // Anchor inventory: heading, bold, and html forms.
    for id in [
        "STEP-001",
        "STEP-002",
        "STEP-003",
        "REQ-002",
        "report-template",
    ] {
        assert!(doc.anchor_exists(id), "anchor {id} inventoried");
    }
    assert_eq!(find_anchor(&doc, "REQ-002").kind, AnchorKind::Bold);
    assert_eq!(find_anchor(&doc, "report-template").kind, AnchorKind::Html);

    // Fenced block inventory: the block cites its Resources row.
    assert_eq!(doc.code_blocks.len(), 1);
    assert_eq!(doc.code_blocks[0].info, "sh");
    assert_eq!(doc.code_blocks[0].refs, vec!["RES-test"]);

    // Resource Reference `#anchor` resolution.
    assert_eq!(
        find_resource(&doc, "RES-report").reference,
        ResourceRef::Anchor("report-template".to_string())
    );
    assert!(doc.resolves_reference(&ResourceRef::Anchor("report-template".to_string())));
    let dangling = ResourceRef::Anchor("no-such-anchor".to_string());
    assert!(!doc.resolves_reference(&dangling));
    assert!(doc.resolves_reference(&ResourceRef::Path("tests/run.sh".to_string())));
    assert!(doc.resolves_reference(&ResourceRef::None));
}

#[test]
fn unknown_column_in_known_table_is_error() {
    let doc = skill_replaced(
        "| ID      | Requirement                                                              | Kind      |",
        "| ID      | Requirement                                                              | Vibe      |",
    );
    let err = rejects(&doc, "unknown column is rejected");
    assert_eq!(err.rule(), Some("row_shape"));
    assert_eq!(err.exit_code(), 4);
    assert!(mentions(&err.to_string(), &["Requirements", "Vibe"]));
}

#[test]
fn pipe_escaped_in_judges_cell_parses() {
    let doc = skill_replaced(
        "| human, independent-evaluator  |",
        "| human \\| auditor, independent-evaluator  |",
    );
    let doc = parses(&doc, "escaped pipe parses");
    assert_eq!(
        find_transition(&doc, "claim-done").judges,
        vec!["human | auditor", "independent-evaluator"]
    );
}

#[test]
fn evidence_outside_yes_no_is_shape() {
    let doc = skill_replaced(
        "| tests-green | verification-evidence | 0       | yes      |",
        "| tests-green | verification-evidence | 0       | maybe    |",
    );
    let err = rejects(&doc, "maybe evidence rejected");
    assert_eq!(err.exit_code(), 4);
    assert_eq!(err.rule(), Some("row_shape"));
    assert!(mentions(&err.to_string(), &["tests-green", "`yes`"]));
}

#[test]
fn unknown_section_is_ignored_entirely() {
    let doc = skill_appended(
        "\n## Disclosure\n\n| ID | Level | Nonsense |\n|----|-------|----------|\n| D-1 | all | — |\n",
    );
    let doc = parses(&doc, "unknown section ignored");
    assert_eq!(doc.requirements.len(), 3);
}

#[test]
fn header_only_tables_are_valid() {
    let body = include_str!("fixtures/skills/inline/header_only_tables.md");
    let doc = parses(&frontmatter(body), "header-only tables parse");
    assert!(doc.requirements.is_empty());
    assert!(doc.transitions.is_empty());
}

#[test]
fn column_order_is_not_normative() {
    let body = include_str!("fixtures/skills/inline/reordered_tables.md");
    let doc = parses(&frontmatter(body), "any column order parses");
    assert_eq!(doc.requirements[0].id, "REQ-001");
    assert_eq!(doc.places[0].id, "done");
    assert_eq!(doc.transitions[0].input, vec!["done"]);
    assert_eq!(exit_of(&doc.transitions[0]), Some(0));
}
