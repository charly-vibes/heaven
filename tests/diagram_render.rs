//! Diagram render tests: DOT and mermaid output is valid for any declared name.
//!
//! Covers quoting/escaping in DOT, generated ids and labels in mermaid, and
//! the evidence-place shape distinction in both formats.

mod common;

use heaven::diagram;

const HYPHEN: &str = include_str!("fixtures/nets/hyphen_names.toml");

const QUOTED: &str = r##"[net]
name = "quoted"
terminal = ["b"]
[place."a\"x"]
[place.b]
evidence = true
[transition.go]
kind = "det"
expect_exit = 0
in = ["a\"x"]
out = ["b"]
"##;

#[test]
fn dot_quotes_hyphenated_ids() {
    let dot = diagram::render_dot(&common::parse(HYPHEN));
    assert!(
        dot.contains("\"tests-green\" [shape=doublecircle, label=\"tests-green\"];"),
        "{dot}"
    );
    assert!(dot.contains("\"run-tests\" -> \"run\";"), "{dot}");
    assert!(dot.contains("\"run\" -> \"tests-green\";"), "{dot}");
    // No unquoted hyphen outside `->`.
    for line in dot.lines().filter(|l| l.contains("->")) {
        assert!(line.trim().starts_with('"'), "unquoted edge source: {line}");
    }
}

#[test]
fn dot_escapes_quotes_in_names() {
    let dot = diagram::render_dot(&common::parse(QUOTED));
    assert!(
        dot.contains("\"a\\\"x\" [shape=circle, label=\"a\\\"x\"];"),
        "{dot}"
    );
    assert!(dot.contains("\"a\\\"x\" -> \"go\";"), "{dot}");
}

#[test]
fn dot_smoke_graphviz_accepts_hyphen_names() {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new("dot")
        .arg("-Tsvg")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return; // Graphviz not installed: skip.
    };
    let dot = diagram::render_dot(&common::parse(HYPHEN));
    child
        .stdin
        .take()
        .expect("stdin piped")
        .write_all(dot.as_bytes())
        .expect("write dot");
    let out = child.wait_with_output().expect("dot runs");
    assert!(
        out.status.success(),
        "dot rejected output: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mermaid_ids_carry_declared_names() {
    let m = diagram::render_mermaid(&common::parse(HYPHEN));
    assert!(m.contains("run_tests((\"run-tests\"))"), "{m}");
    assert!(m.contains("tests_green(((\"tests-green\")))"), "{m}");
    assert!(m.contains("run[\"run\"]"), "{m}");
    assert!(m.contains("run_tests --> run"), "{m}");
    assert!(m.contains("run --> tests_green"), "{m}");
    assert!(!m.contains('$'), "stray $: {m}");
}

#[test]
fn mermaid_distinguishes_evidence_places() {
    let m = diagram::render_mermaid(&common::parse(HYPHEN));
    assert!(m.contains("(((\"tests-green\")))"), "{m}");
    assert!(
        m.contains("((\"run-tests\"))") && !m.contains("(((\"run-tests\")))"),
        "{m}"
    );
    assert!(m.contains("classDef evidence"), "{m}");
    assert!(m.contains("class tests_green"), "{m}");
    assert!(!m.contains("class run_tests"), "{m}");
}

#[test]
fn mermaid_escapes_quotes_in_labels() {
    let m = diagram::render_mermaid(&common::parse(QUOTED));
    assert!(m.contains("a_x((\"a#quot;x\"))"), "{m}");
    assert!(m.contains("go[\"go\"]"), "{m}");
    assert!(m.contains("a_x --> go"), "{m}");
}

#[test]
fn mermaid_suffixes_colliding_ids() {
    let both: &str = r#"[net]
name = "collide"
terminal = ["a_b"]
[place."a-b"]
[place."a_b"]
[transition.go]
kind = "det"
expect_exit = 0
in = ["a-b"]
out = ["a_b"]
"#;
    let m = diagram::render_mermaid(&common::parse(both));
    assert!(m.contains("a_b(("), "{m}");
    assert!(m.contains("a_b_1(("), "{m}");
}
