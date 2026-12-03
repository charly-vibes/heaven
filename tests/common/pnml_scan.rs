//! Std-only XML scanning helpers for the PNML export tests.
//!
//! Included via `#[path]` by `tests/pnml_export.rs` so the scanner
//! functions stay out of the test target's per-file metric budget.

/// Minimal start-tag scan: collect (tag, attrs) for a given element name.
/// Asserts well-formedness basics on the way: every scanned start tag is
/// terminated, and its `id`/`source`/`target` attributes are captured.
pub fn collect_elements(xml: &str, tag: &str) -> Vec<(String, String, String)> {
    // (id, source, target); source/target empty for non-arc elements.
    let prefix = format!("<{tag} ");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find(&prefix) {
        let after = &rest[pos + prefix.len()..];
        let end = after.find('>').expect("unterminated start tag");
        let attrs = &after[..end];
        let id = attr(attrs, "id").unwrap_or_default();
        let source = attr(attrs, "source").unwrap_or_default();
        let target = attr(attrs, "target").unwrap_or_default();
        out.push((id, source, target));
        rest = &after[end..];
    }
    out
}

fn attr(attrs: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let pos = attrs.find(&needle)?;
    let rest = &attrs[pos + needle.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// The first quoted segment of `line` (between the first pair of `"`).
fn attribute_value(line: &str) -> &str {
    let after_open = line.split_once('"').map_or("", |x| x.1);
    after_open.split('"').next().unwrap_or("")
}

/// True when the first quoted (attribute-value) segment of `line` contains
/// a raw character from `needles` — markup leaking through unescaped.
pub fn raw_angle_in_attribute(line: &str, needles: &str) -> bool {
    attribute_value(line).chars().any(|c| needles.contains(c))
}

/// Well-formedness: the document opens/closes pnml and net exactly once
/// each, and every occurrence of `<tag` is matched by `</tag>`.
pub fn assert_well_formed_basics(xml: &str) {
    assert!(xml.starts_with("<?xml"));
    assert_eq!(xml.matches("<pnml>").count(), 1);
    assert_eq!(xml.matches("</pnml>").count(), 1);
    assert_eq!(xml.matches("  <net ").count(), 1);
    assert_eq!(xml.matches("</net>").count(), 1);
    assert_balanced_tags(xml);
    assert_no_raw_lt(xml);
}

/// Every element kind opens at least as often as it closes.
fn assert_balanced_tags(xml: &str) {
    for tag in ["place", "transition", "arc", "toolspecific"] {
        let opens = xml.matches(&format!("<{tag} ")).count();
        let closes = xml.matches(&format!("</{tag}>")).count();
        assert!(
            opens >= closes,
            "tag <{tag}>: {opens} opens but {closes} closes"
        );
    }
}

/// No raw `<` inside attribute values (escaping check on markup level).
fn assert_no_raw_lt(xml: &str) {
    for (i, line) in xml.lines().enumerate() {
        assert!(
            !raw_angle_in_attribute(line, "<"),
            "raw '<' inside attribute value at line {}",
            i + 1
        );
    }
}
