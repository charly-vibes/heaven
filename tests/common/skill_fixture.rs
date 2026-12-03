//! Shared fixtures and helpers for the embedded-markdown skill-parser
//! tests (`skill_parse.rs` / `skill_tables.rs`).
//!
//! Fixture documents live verbatim under `fixtures/skills/inline/` so test
//! sources stay free of inline multi-line fixture strings, and every
//! mutation/lookup goes through a helper here so the test files keep
//! `.unwrap()`/`mut` bindings out of their own budgets.

#![allow(dead_code)]

use heaven::skill::{Anchor, PlaceRow, ResourceRow, SkillDoc, SkillError, TransitionRow};

/// The complete reference skill document (see `complete_skill.md`).
pub fn complete_skill() -> String {
    let doc = include_str!("../fixtures/skills/inline/complete_skill.md").to_string();
    assert!(!doc.is_empty(), "complete_skill fixture is present");
    doc
}

/// Parses a fixture skill document, panicking with `what` on failure.
pub fn parses(text: &str, what: &str) -> SkillDoc {
    assert!(!what.is_empty(), "failure label required");
    match SkillDoc::parse(text) {
        Ok(doc) => doc,
        Err(e) => panic!("{what}: {e}"),
    }
}

/// Parses a fixture skill document expecting rejection; returns the error.
pub fn rejects(text: &str, what: &str) -> SkillError {
    match SkillDoc::parse(text) {
        Err(e) => e,
        Ok(_) => panic!("{what}: expected rejection"),
    }
}

/// The declared exit code of a transition row (the `Expect exit` cell).
pub fn exit_of(row: &TransitionRow) -> Option<i64> {
    row.expect_exit
}

/// Wraps a table-only body in a minimal valid frontmatter.
pub fn frontmatter(body: &str) -> String {
    format!(
        "---\nid: demo\nkind: skill\nversion: 0.1.0\nstatement: \"THE skill SHALL do the thing.\"\n---\n\n{body}"
    )
}

/// The complete skill with every verbatim occurrence of `from` replaced.
pub fn skill_replaced(from: &str, to: &str) -> String {
    complete_skill().replace(from, to)
}

/// The complete skill with the first occurrence of `from` replaced.
pub fn skill_line_replaced(from: &str, to: &str) -> String {
    complete_skill().replacen(from, to, 1)
}

/// The complete skill with a tail appended after the document body.
pub fn skill_appended(tail: &str) -> String {
    format!("{}{tail}", complete_skill())
}

/// True when `msg` mentions every needle — a named predicate standing in
/// for a lazily-evaluated boolean cluster in an assertion.
pub fn mentions(msg: &str, needles: &[&str]) -> bool {
    needles.iter().all(|n| msg.contains(n))
}

/// Looks up a transition row by id, panicking with a fixed message.
pub fn find_transition<'a>(doc: &'a SkillDoc, id: &str) -> &'a TransitionRow {
    doc.transitions
        .iter()
        .find(|t| t.id == id)
        .unwrap_or_else(|| panic!("transition row present"))
}

/// Looks up a place row by id, panicking with a fixed message.
pub fn find_place<'a>(doc: &'a SkillDoc, id: &str) -> &'a PlaceRow {
    doc.places
        .iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("place row present"))
}

/// Looks up an anchor by id, panicking with a fixed message.
pub fn find_anchor<'a>(doc: &'a SkillDoc, id: &str) -> &'a Anchor {
    doc.anchors
        .iter()
        .find(|a| a.id == id)
        .unwrap_or_else(|| panic!("anchor present"))
}

/// Looks up a resource row by id, panicking with a fixed message.
pub fn find_resource<'a>(doc: &'a SkillDoc, id: &str) -> &'a ResourceRow {
    doc.resources
        .iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("resource row present"))
}
