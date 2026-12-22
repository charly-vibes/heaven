//! End-to-end CLI tests: parse errors, dangling nets, diagram formats.

mod common;

use common::cli::{Fixture, sandbox, write_net};
use common::nets;

fn heaven() -> assert_cmd::Command {
    common::cli::heaven()
}

/// Captures the raw stdout of an `Assert` as a lossy UTF-8 string.
fn stdout_of(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stdout).into_owned()
}

/// Writes `content` into a fresh sandbox, runs `heaven <args> <net>`.
fn run_net(fixture: (&str, &str), args: &[&str]) -> assert_cmd::assert::Assert {
    let sb = sandbox();
    let (name, content) = fixture;
    let net = write_net(&sb, Fixture { name, content });
    heaven().args(args).arg(&net).assert()
}

#[test]
fn dangling_skips_exploration() {
    // Ghost places never enter markings: DanglingArc (class 4, proved),
    // outcome skipped, exit 4.
    let out = run_net(("dangling.toml", nets::CLI_DANGLING), &["--json", "check"]).code(4);
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("\"outcome\":\"skipped\"") && stdout.contains("dangling-arc"),
        "dangling net skips exploration: {stdout}"
    );
}

#[test]
fn parse_det_requires_expect_exit() {
    // A det transition without expect_exit is a parse error (exit 2) that
    // names the offending transition — never a finding.
    let out = run_net(("late.toml", nets::CLI_DET_NO_EXIT), &["--json", "check"]).code(2);
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("\"ok\":false")
            && stdout.contains("finish")
            && stdout.contains("expect_exit"),
        "parse error names the transition: {stdout}"
    );
}

#[test]
fn parse_unknown_fields_rejected() {
    let out = run_net(("bad.toml", nets::CLI_BAD_FIELDS), &["--json", "check"]).code(2);
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("\"ok\":false") && stdout.contains("surprise"),
        "unknown field named in error: {stdout}"
    );
}

#[test]
fn diagram_renders_exit0() {
    // A render is never a finding: read-only dot and mermaid, exit 0.
    let dot = run_net(("ok.toml", nets::CLEAN), &["diagram"]).success();
    let dot_out = stdout_of(&dot);
    assert!(dot_out.contains("digraph"), "dot render: {dot_out}");
    let mermaid = run_net(
        ("ok.toml", nets::CLEAN),
        &["diagram", "--format", "mermaid"],
    )
    .success();
    let mermaid_out = stdout_of(&mermaid);
    assert!(
        mermaid_out.contains("flowchart LR"),
        "mermaid render: {mermaid_out}"
    );
}

/// Writes `content` as a net, asserts `check` exits 2, returns the JSON output.
fn rejected_output(content: &str) -> String {
    let out = run_net(("bad.toml", content), &["--json", "check"]).code(2);
    let stdout = stdout_of(&out);
    assert!(stdout.contains("\"ok\":false"), "error envelope: {stdout}");
    stdout
}

const DUP_HEAD: &str = "[net]\nname = \"mult\"\nterminal = [\"b\"]\n[net.initial]\na = 1\n[place.a]\n[place.b]\n[transition.t]\nkind = \"det\"\nexpect_exit = 0\n";
const COLLIDE: &str = "[net]\nname = \"collide\"\nterminal = [\"done\"]\n[place.run]\n[place.done]\n[transition.run]\nkind = \"det\"\nexpect_exit = 0\nin = [\"run\"]\nout = [\"done\"]\n";
const PORT: &str = "[net]\nname = \"p\"\n[place.a]\n[port.seam]\nrole = \"out\"\n";

#[test]
fn malformed_nets_rejected_with_named_error() {
    let dup_in = format!("{DUP_HEAD}in = [\"a\", \"a\"]\nout = [\"b\"]\n");
    let dup_out = format!("{DUP_HEAD}in = [\"a\"]\nout = [\"b\", \"b\"]\n");
    let cases: [(&str, &str, &str); 6] = [
        ("duplicate input arc", &dup_in, "`a`"),
        ("duplicate input arc", &dup_in, "`t`"),
        ("duplicate output arc", &dup_out, "`b`"),
        ("duplicate output arc", &dup_out, "`t`"),
        ("place/transition collision", COLLIDE, "`run`"),
        ("port table", PORT, "port"),
    ];
    for (label, toml, needle) in cases {
        let stdout = rejected_output(toml);
        assert!(
            stdout.contains(needle),
            "{label} names `{needle}`: {stdout}"
        );
    }
}
