//! Read-only rendering. A render is never a finding.

use crate::model::NetDoc;
use std::fmt::Write as _;

/// Graphviz DOT: places as circles (evidence: doublecircle), transitions as boxes.
pub fn render_dot(doc: &NetDoc) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "digraph \"{}\" {{", doc.net.name);
    let _ = writeln!(out, "  rankdir=LR;");
    for (name, place) in &doc.place {
        let shape = if place.evidence {
            "doublecircle"
        } else {
            "circle"
        };
        let _ = writeln!(out, "  {name} [shape={shape}, label=\"{name}\"];");
    }
    for (name, t) in &doc.transition {
        let _ = writeln!(out, "  {name} [shape=box, label=\"{name}\"];");
        for p in &t.from {
            let _ = writeln!(out, "  {p} -> {name};");
        }
        for p in &t.to {
            let _ = writeln!(out, "  {name} -> {p};");
        }
    }
    let _ = writeln!(out, "}}");
    out
}

/// Mermaid flowchart preview (not a complete net representation).
pub fn render_mermaid(doc: &NetDoc) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "flowchart LR");
    for (name, place) in &doc.place {
        if place.evidence {
            let _ = writeln!(out, "  {name}(({name}))");
        } else {
            let _ = writeln!(out, "  {name}((${name}))");
        }
    }
    for (name, t) in &doc.transition {
        let _ = writeln!(out, "  {name}[{name}]");
        for p in &t.from {
            let _ = writeln!(out, "  {p} --> {name}");
        }
        for p in &t.to {
            let _ = writeln!(out, "  {name} --> {p}");
        }
    }
    out
}
