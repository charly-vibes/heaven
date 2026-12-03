//! PNML export. One-way: `NetDoc` → PNML XML. No import path exists.

use crate::model::NetDoc;
use std::fmt::Write as _;

/// Export a net document as PNML. Places, transitions, and arcs map 1:1;
/// kernel metadata with no standard PNML equivalent is carried in
/// `<toolspecific tool="heaven">` annotations. Round-trip import is a
/// non-goal (v0.2 boundary).
pub fn export_pnml(doc: &NetDoc) -> String {
    let mut out = String::new();
    let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(out, r#"<pnml>"#);
    let _ = writeln!(out, r#"  <net id="{}">"#, escape(&doc.net.name));
    let _ = writeln!(
        out,
        "    <name><text>{}</text></name>",
        escape(&doc.net.name)
    );

    let initial = doc.initial_marking();
    for (name, place) in &doc.place {
        let _ = writeln!(out, r#"    <place id="{}">"#, escape(name));
        match initial.get(name).copied().unwrap_or(0) {
            0 => {}
            n => {
                let _ = writeln!(
                    out,
                    "      <initialMarking><text>{n}</text></initialMarking>"
                );
            }
        }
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
        if !spec.is_empty() {
            let _ = writeln!(
                out,
                r#"      <toolspecific tool="heaven" version="{}">{spec}</toolspecific>"#,
                escape(&doc.net.version)
            );
        }
        let _ = writeln!(out, "    </place>");
    }

    for (name, t) in &doc.transition {
        let _ = writeln!(out, r#"    <transition id="{}">"#, escape(name));
        let _ = writeln!(out, "      <name><text>{}</text></name>", escape(name));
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
        let _ = writeln!(
            out,
            r#"      <toolspecific tool="heaven" version="{}">{spec}</toolspecific>"#,
            escape(&doc.net.version)
        );
        let _ = writeln!(out, "    </transition>");
    }

    for (i, (tname, t)) in doc.transition.iter().enumerate() {
        for (from, to) in t
            .from
            .iter()
            .map(|p| (p.as_str(), tname.as_str()))
            .chain(t.to.iter().map(|p| (tname.as_str(), p.as_str())))
        {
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

    let _ = writeln!(out, "  </net>");
    let _ = writeln!(out, "</pnml>");
    out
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
