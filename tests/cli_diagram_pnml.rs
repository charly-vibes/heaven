//! CLI tests for `heaven diagram --format pnml`: stdout equals the library
//! export, the render is read-only (exit 0), and malformed nets fail the same
//! way as the dot and mermaid formats.

mod common;

use common::cli::{Fixture, heaven, sandbox, write_net};
use common::nets;
use heaven::pnml::export_pnml;

/// Runs `heaven diagram <net> --format <format>`, returning (exit code, stdout).
fn diagram(content: &str, format: &str) -> (i32, String) {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "net.toml",
            content,
        },
    );
    let out = heaven()
        .args(["diagram", &net, "--format", format])
        .output()
        .expect("run heaven");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.code().unwrap_or(-1), stdout)
}

#[test]
fn pnml_stdout_equals_library_export() {
    for content in [nets::CLEAN, nets::GATED, nets::PROB, nets::SEM_REVIEW] {
        let (code, stdout) = diagram(content, "pnml");
        assert_eq!(code, 0, "a render is never a finding");
        assert_eq!(stdout, export_pnml(&common::parse(content)));
    }
}

#[test]
fn pnml_output_is_a_pnml_document() {
    let (_, stdout) = diagram(nets::CLEAN, "pnml");
    assert!(stdout.starts_with("<?xml") || stdout.starts_with("<pnml"));
    assert!(
        stdout.trim_end().ends_with("</pnml>"),
        "closed root: {stdout}"
    );
}

#[test]
fn malformed_net_fails_like_the_other_formats() {
    for format in ["dot", "mermaid", "pnml"] {
        let (code, stdout) = diagram(nets::CLI_BAD_FIELDS, format);
        assert_eq!(code, 2, "{format}: parse error exits 2");
        assert!(
            stdout.contains("\"ok\":false") && stdout.contains("surprise"),
            "{format}: error envelope naming the field: {stdout}"
        );
    }
}
