//! End-to-end CLI tests: parse errors, dangling nets, diagram formats.

mod common;

use common::cli::{Fixture, sandbox, write_net};
use common::nets;
use predicates::str::contains;

fn heaven() -> assert_cmd::Command {
    common::cli::heaven()
}

/// Captures the raw stdout of an `Assert` as a lossy UTF-8 string.
fn stdout_of(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stdout).into_owned()
}

#[test]
fn dangling_skips_exploration() {
    // Ghost places never enter markings: DanglingArc (class 4, proved),
    // outcome skipped, exit 4.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "dangling.toml",
            content: nets::CLI_DANGLING,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .code(4);
    let stdout = stdout_of(&out);
    out.stdout(contains("\"outcome\":\"skipped\""))
        .stdout(contains("dangling-arc"));
    assert!(
        stdout.contains("\"outcome\":\"skipped\"") && stdout.contains("dangling-arc"),
        "dangling net skips exploration: {stdout}"
    );
}

#[test]
fn parse_det_requires_expect_exit() {
    // A det transition without expect_exit is a parse error (exit 2) that
    // names the offending transition — never a finding.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "late.toml",
            content: nets::CLI_DET_NO_EXIT,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .code(2);
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":false"))
        .stdout(contains("finish"))
        .stdout(contains("expect_exit"));
    assert!(
        stdout.contains("\"ok\":false")
            && stdout.contains("finish")
            && stdout.contains("expect_exit"),
        "parse error names the transition: {stdout}"
    );
}

#[test]
fn parse_unknown_fields_rejected() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "bad.toml",
            content: nets::CLI_BAD_FIELDS,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .code(2);
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":false"))
        .stdout(contains("surprise"));
    assert!(
        stdout.contains("\"ok\":false") && stdout.contains("surprise"),
        "unknown field named in error: {stdout}"
    );
}

#[test]
fn diagram_renders_exit0() {
    // A render is never a finding: read-only dot and mermaid, exit 0.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let dot = heaven().args(["diagram", &net]).assert().success();
    let dot_out = stdout_of(&dot);
    dot.stdout(contains("digraph"));
    assert!(dot_out.contains("digraph"), "dot render: {dot_out}");
    let mermaid = heaven()
        .args(["diagram", "--format", "mermaid", &net])
        .assert()
        .success();
    let mermaid_out = stdout_of(&mermaid);
    mermaid.stdout(contains("flowchart LR"));
    assert!(
        mermaid_out.contains("flowchart LR"),
        "mermaid render: {mermaid_out}"
    );
}
