//! Embedded-markdown skill parser tests: frontmatter/EARS violations,
//! table row-shape violations, and exit-code semantics (2 usage / 4 shape).
//! Table-shape/structure coverage lives in the sibling `skill_tables.rs`.

#![cfg(feature = "skill-format")]

mod common;

#[path = "common/skill_fixture.rs"]
mod fixture;

use fixture::{mentions, skill_line_replaced, skill_replaced};
use heaven::skill::{SkillDoc, SkillError, ears_matches};

/// Parses `doc` expecting failure; returns the error without any unwrap.
fn parse_err(doc: &str) -> SkillError {
    match SkillDoc::parse(doc) {
        Err(err) => err,
        Ok(_) => panic!("expected the document to be rejected"),
    }
}

/// Asserts `samples` all match (or all fail to match) the EARS shape.
fn assert_ears(samples: &[&str], expected: bool) {
    for s in samples {
        assert_eq!(ears_matches(s), expected, "ears_matches({s})");
    }
}

#[test]
fn ears_shapes_are_shape_only() {
    let positive = [
        "THE system SHALL respond.",
        "WHEN triggered THE system SHALL respond.",
        "WHILE busy THE system SHALL respond.",
        "IF broken THEN THE system SHALL respond.",
        "WHEN triggered THEN the system SHALL respond.",
        "WHERE the flag IS INCLUDED THE system SHALL respond.",
    ];
    assert_eq!(positive.len(), 6, "positive matrix complete");
    assert_ears(&positive, true);
    let negative = [
        "does its best, probably",
        "the system shall respond",            // lowercase keywords
        "WHEN triggered the system SHALL …",   // missing uppercase THE slot
        "IF broken THE system SHALL respond.", // IF needs THEN
        "WHILE busy SHALL respond",            // missing THE slot
        "WHERE flag IS INCLUDED SHALL respond",
    ];
    assert_eq!(negative.len(), 6, "negative matrix complete");
    assert_ears(&negative, false);
}

#[test]
fn missing_frontmatter_field_is_shape_not_usage() {
    // Distinct from the other shape tests: names the missing field.
    let doc = skill_line_replaced("version: 0.1.0\n", "");
    let err = parse_err(&doc);
    assert_eq!(err.rule(), Some("frontmatter_valid"));
    assert_eq!(err.exit_code(), 4);
    assert!(mentions(&err.to_string(), &["`version`"]));
    assert!(err.to_string().contains("missing frontmatter field"));
    assert_eq!(err.exit_code(), 4);
}

#[test]
fn non_ears_statement_is_shape() {
    let doc = skill_replaced(
        "statement: \"THE skill SHALL mark work verified only after an executable verification run has produced evidence and a declared judge has vouched for the claim.\"",
        "statement: \"Make sure everything works before saying it does.\"",
    );
    let err = parse_err(&doc);
    assert_eq!(err.rule(), Some("frontmatter_valid"));
    assert_eq!(err.exit_code(), 4);
    assert!(mentions(&err.to_string(), &["EARS"]));
}

#[test]
fn unparseable_invariant_cell_is_shape() {
    // Implements is invariant-bearing: a malformed `[[` reference cannot
    // prove the row-shape invariant — finding, not parse failure (D12).
    let doc = skill_replaced("| [[REQ-001]] |", "| [[REQ-001 |");
    println!(
        "DOC-CONTAINS-NEEDLE-AFTER: {}",
        doc.contains("| [[REQ-001 |")
    );
    let idx = doc.find("Transitions").unwrap_or(0);
    println!(
        "DOC-AROUND-TRANSITIONS:\n{}",
        &doc[idx.saturating_sub(200)..idx + 400]
    );
    let err = parse_err(&doc);
    assert_eq!(err.rule(), Some("row_shape"));
    assert_eq!(err.exit_code(), 4);
    assert!(mentions(&err.to_string(), &["run-tests", "`Implements`"]));
}

#[test]
fn unparseable_in_cell_is_shape() {
    let doc = skill_replaced(
        "| run-tests | det  | implemented | tests-green |",
        "| run-tests | det  | implemented, | tests-green |",
    );
    let err = parse_err(&doc);
    assert_eq!(err.rule(), Some("row_shape"));
    assert_eq!(err.exit_code(), 4);
    assert!(mentions(&err.to_string(), &["`In`", "Transitions"]));
}

#[test]
fn malformed_table_row_is_usage() {
    let doc = skill_replaced(
        "| REQ-001 | Verification evidence must come from an executable test run.             | evidence  |",
        "| REQ-001 | Verification evidence must come from an executable test run. | evidence  | extra |",
    );
    let err = parse_err(&doc);
    assert_eq!(err.exit_code(), 2);
    assert!(matches!(err, SkillError::Usage(_)));
    assert!(mentions(&err.to_string(), &["line ", "`Requirements`"]));
}

#[test]
fn malformed_frontmatter_yaml_is_usage() {
    let doc = skill_replaced("version: 0.1.0\n", "version: [0.1.0\n");
    let err = parse_err(&doc);
    assert_eq!(err.exit_code(), 2);
    assert!(matches!(err, SkillError::Usage(_)));
    assert!(mentions(&err.to_string(), &["frontmatter"]));
}

#[test]
fn no_frontmatter_is_usage() {
    let err = parse_err("# Just prose\n");
    assert_eq!(err.exit_code(), 2);
}
