//! PNML export. One-way: `NetDoc` → PNML XML. No import path exists.

use crate::model::{NetDoc, Place, Transition};
use std::fmt::Write as _;

/// Export a net document as PNML. Places, transitions, and arcs map 1:1;
/// kernel metadata with no standard PNML equivalent is carried in
/// `<toolspecific tool="heaven">` annotations. Round-trip import is a
/// non-goal (v0.2 boundary).
pub fn export_pnml(doc: &NetDoc) -> String {
    let mut out = String::new();
    header(&mut out, doc);
    places(&mut out, doc);
    transitions(&mut out, doc);
    arcs(&mut out, doc);
    footer(&mut out);
    out
}

/// XML prologue: declaration, `<pnml>`, and the `<net>` header with name.
fn header(out: &mut String, doc: &NetDoc) {
    let name = escape(&doc.net.name);
    let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(out, "<pnml>");
    let _ = writeln!(out, r#"  <net id="{name}">"#);
    let _ = writeln!(out, "    <name><text>{name}</text></name>");
}

/// All `<place>` elements in map order, each with marking and toolspecific.
fn places(out: &mut String, doc: &NetDoc) {
    let initial = doc.initial_marking();
    for (name, place) in &doc.place {
        let _ = writeln!(out, r#"    <place id="{}">"#, escape(name));
        let marking = initial.get(name).copied().unwrap_or(0);
        if marking != 0 {
            let _ = writeln!(
                out,
                "      <initialMarking><text>{marking}</text></initialMarking>"
            );
        }
        let spec = place_spec(place);
        if !spec.is_empty() {
            toolspecific(out, doc, &spec);
        }
        let _ = writeln!(out, "    </place>");
    }
}

/// All `<transition>` elements in map order with their toolspecific payload.
fn transitions(out: &mut String, doc: &NetDoc) {
    for (name, t) in &doc.transition {
        let _ = writeln!(out, r#"    <transition id="{}">"#, escape(name));
        let _ = writeln!(out, "      <name><text>{}</text></name>", escape(name));
        let spec = transition_spec(t);
        toolspecific(out, doc, &spec);
        let _ = writeln!(out, "    </transition>");
    }
}

/// All `<arc>` elements: place→transition then transition→place per
/// transition, ids `a{i}-from-to`.
fn arcs(out: &mut String, doc: &NetDoc) {
    for (i, (tname, t)) in doc.transition.iter().enumerate() {
        let ends = t
            .from
            .iter()
            .map(|p| (p.as_str(), tname.as_str()))
            .chain(t.to.iter().map(|p| (tname.as_str(), p.as_str())));
        for (from, to) in ends {
            let _ = writeln!(
                out,
                r#"    <arc id="a{i}-{}-{}" source="{}" target="{}"/>"#,
                escape(from),
                escape(to),
                escape(from),
                escape(to)
            );
        }
    }
}

/// Closing `</net>` and `</pnml>` tags.
fn footer(out: &mut String) {
    let _ = writeln!(out, "  </net>");
    let _ = writeln!(out, "</pnml>");
}

/// Emit the `<toolspecific tool="heaven">` wrapper around a payload.
fn toolspecific(out: &mut String, doc: &NetDoc, spec: &str) {
    let _ = writeln!(
        out,
        r#"      <toolspecific tool="heaven" version="{}">{spec}</toolspecific>"#,
        escape(&doc.net.version)
    );
}

/// `<toolspecific>` payload for one place: capacity, evidence, gate, port.
fn place_spec(place: &Place) -> String {
    let mut spec = String::new();
    if let Some(cap) = place.capacity {
        let _ = write!(spec, "<capacity>{cap}</capacity>");
    }
    if place.evidence {
        let _ = write!(spec, "<evidence>true</evidence>");
    }
    if let Some(gate) = &place.gate {
        let _ = write!(
            spec,
            r#"<gate requires_prior="{}"/>"#,
            escape(&gate.requires_prior)
        );
    }
    if let Some(port) = &place.port {
        let _ = write!(spec, r#"<port role="{}"/>"#, escape(&port.role));
    }
    spec
}

/// `<toolspecific>` payload for one transition: kind, expect_exit, judges, p.
fn transition_spec(t: &Transition) -> String {
    let mut spec = format!("<kind>{}</kind>", t.kind.kind_text());
    if let Some(exit) = t.expect_exit {
        let _ = write!(spec, "<expect_exit>{exit}</expect_exit>");
    }
    if !t.judges.is_empty() {
        let _ = write!(spec, "<judges>");
        for j in &t.judges {
            let _ = write!(spec, "<judge>{}</judge>", escape(j));
        }
        let _ = write!(spec, "</judges>");
    }
    if let Some(p) = t.p {
        let _ = write!(spec, "<p>{p}</p>");
    }
    spec
}

/// Escape for both text and attribute positions (conservative, well-formed
/// in either).
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}
