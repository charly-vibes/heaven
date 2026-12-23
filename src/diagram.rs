//! Read-only rendering. A render is never a finding.
//!
//! Purpose: turn a parsed net into Graphviz DOT or a mermaid preview.
//! Responsibilities: quote/escape declared names so output parses for any
//! legal name; keep evidence places visually distinct.
//! Rationale: declared names may contain hyphens, spaces or quotes, which
//! bare DOT/mermaid ids cannot carry.

use crate::model::{NetDoc, Transition};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A DOT double-quoted string: `\` and `"` escaped, newlines as `\n`.
fn dot_quote(s: &str) -> String {
    let mut q = String::with_capacity(s.len() + 2);
    q.push('"');
    for c in s.chars() {
        match c {
            '\\' => q.push_str("\\\\"),
            '"' => q.push_str("\\\""),
            '\n' => q.push_str("\\n"),
            _ => q.push(c),
        }
    }
    q.push('"');
    q
}

/// One DOT place node: circle, or doublecircle for evidence.
fn dot_place(out: &mut String, name: &str, evidence: bool) {
    let shape = if evidence { "doublecircle" } else { "circle" };
    let q = dot_quote(name);
    let _ = writeln!(out, "  {q} [shape={shape}, label={q}];");
}

/// One DOT transition box plus its input and output arcs.
fn dot_transition(out: &mut String, name: &str, t: &Transition) {
    let tq = dot_quote(name);
    let _ = writeln!(out, "  {tq} [shape=box, label={tq}];");
    for p in &t.from {
        let _ = writeln!(out, "  {} -> {tq};", dot_quote(p));
    }
    for p in &t.to {
        let _ = writeln!(out, "  {tq} -> {};", dot_quote(p));
    }
}

/// Graphviz DOT: places as circles (evidence: doublecircle), transitions as boxes.
pub fn render_dot(doc: &NetDoc) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "digraph {} {{", dot_quote(&doc.net.name));
    let _ = writeln!(out, "  rankdir=LR;");
    for (name, place) in &doc.place {
        dot_place(&mut out, name, place.evidence);
    }
    for (name, t) in &doc.transition {
        dot_transition(&mut out, name, t);
    }
    let _ = writeln!(out, "}}");
    out
}

/// Mermaid label text: a quoted string with `"` as the `#quot;` entity.
fn mermaid_label(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "#quot;"))
}

/// A mermaid node id: alphanumerics and underscores only, so any legal
/// declared name maps to one; a leading digit gets an underscore.
fn mermaid_id(s: &str) -> String {
    let id: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if id.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{id}")
    } else {
        id
    }
}

/// One mermaid place node: `(((..)))` for evidence, `((..))` otherwise.
fn mermaid_place(id: &str, name: &str, evidence: bool) -> String {
    let label = mermaid_label(name);
    if evidence {
        format!("  {id}((({label})))\n")
    } else {
        format!("  {id}(({label}))\n")
    }
}

/// An id unique against `used`: the sanitized name, or the name with a
/// numeric suffix once taken.
fn fresh_id(base: String, used: &mut Vec<String>) -> String {
    let mut id = base.clone();
    let mut n = 1;
    while used.iter().any(|seen| seen == &id) {
        id = format!("{base}_{n}");
        n += 1;
    }
    used.push(id.clone());
    id
}

/// Name-derived ids for every place: declared places first, then places
/// named only by arcs (dangling nets still render).
fn mermaid_places<'a>(out: &mut String, doc: &'a NetDoc) -> BTreeMap<&'a str, String> {
    let mut ids: BTreeMap<&str, String> = BTreeMap::new();
    let mut used: Vec<String> = Vec::new();
    let mut place_of = |name: &str, out: &mut String, evidence: bool| {
        let id = fresh_id(mermaid_id(name), &mut used);
        out.push_str(&mermaid_place(&id, name, evidence));
        id
    };
    for (name, place) in &doc.place {
        let id = place_of(name, out, place.evidence);
        ids.insert(name, id);
    }
    let arcs = doc
        .transition
        .values()
        .flat_map(|t| t.from.iter().chain(&t.to));
    for p in arcs {
        if !ids.contains_key(p.as_str()) {
            let id = place_of(p, out, false);
            ids.insert(p, id);
        }
    }
    ids
}

/// One mermaid transition node plus its input and output arcs.
fn mermaid_transition(
    out: &mut String,
    (name, t): (&String, &Transition),
    ids: &BTreeMap<&str, String>,
) {
    let _ = writeln!(out, "  {}[{}]", mermaid_id(name), mermaid_label(name));
    for p in &t.from {
        let _ = writeln!(out, "  {} --> {}", ids[p.as_str()], mermaid_id(name));
    }
    for p in &t.to {
        let _ = writeln!(out, "  {} --> {}", mermaid_id(name), ids[p.as_str()]);
    }
}

/// Mermaid flowchart preview (not a complete net representation).
/// Node ids derive from the declared names; labels carry them verbatim;
/// evidence places get the `evidence` class.
pub fn render_mermaid(doc: &NetDoc) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "flowchart LR");
    let ids = mermaid_places(&mut out, doc);
    let evidence: Vec<String> = doc
        .place
        .iter()
        .filter(|(_, place)| place.evidence)
        .map(|(name, _)| ids[name.as_str()].clone())
        .collect();
    for ((name, t), ids_ref) in doc.transition.iter().zip(std::iter::repeat(&ids)) {
        mermaid_transition(&mut out, (name, t), ids_ref);
    }
    if !evidence.is_empty() {
        let _ = writeln!(
            out,
            "  classDef evidence stroke-width:4px,stroke-dasharray: 5 2"
        );
        let _ = writeln!(out, "  class {}", evidence.join(","));
    }
    out
}
