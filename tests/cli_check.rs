//! End-to-end CLI tests: genesis envelope contract, exit codes, format.

use assert_cmd::Command;
use predicates::str::contains;
use std::io::Write;

fn heaven() -> Command {
    Command::cargo_bin("heaven").expect("heaven binary")
}

fn write_net(dir: &std::path::Path, name: &str, content: &str) -> std::path::PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, content).expect("write net");
    p
}

const CLEAN_NET: &str = r#"
[net]
name = "ok"
version = "0.1.0"
terminal = ["done"]

[place.a]
[place.b]
[place.done]
evidence = true

[transition.go]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["b"]

[transition.finish]
kind = "det"
expect_exit = 0
in = ["b"]
out = ["done"]
"#;

const DEADLOCK_NET: &str = r#"
[net]
name = "stuck"
terminal = []

[place.x]
[place.y]

[transition.stuck]
kind = "det"
expect_exit = 0
in = ["x"]
out = ["y"]
"#;

// === version contract ===

#[test]
fn version_json_emits_envelope() {
    heaven()
        .args(["--version", "--json"])
        .assert()
        .success()
        .stdout(contains("\"ok\":true"))
        .stdout(contains("heaven"));
}

// === check ===

#[test]
fn check_clean_net_exit_zero_json_envelope() {
    let dir = tempfile::tempdir().unwrap();
    let net = write_net(dir.path(), "ok.toml", CLEAN_NET);
    heaven()
        .arg("--json")
        .args(["check", net.to_str().unwrap()])
        .assert()
        .success()
        .stdout(contains("\"ok\":true"))
        .stdout(contains("\"outcome\":\"exhausted\""));
}

#[test]
fn check_deadlock_exit_three() {
    let dir = tempfile::tempdir().unwrap();
    let net = write_net(dir.path(), "stuck.toml", DEADLOCK_NET);
    heaven()
        .arg("--json")
        .args(["check", net.to_str().unwrap()])
        .assert()
        .code(3)
        .stdout(contains("deadlock"));
}

#[test]
fn check_malformed_net_exit_two_json_error_envelope() {
    let dir = tempfile::tempdir().unwrap();
    let net = write_net(dir.path(), "bad.toml", "not toml at all ]]");
    heaven()
        .arg("--json")
        .args(["check", net.to_str().unwrap()])
        .assert()
        .failure()
        .stdout(contains("\"ok\":false"));
}

#[test]
fn check_budget_exhaustion_exit_zero_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let growth_net = r#"
[net]
name = "growth"
terminal = []

[net.initial]
a = 1

[place.a]
[place.b]

[transition.gen]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["a", "b"]
"#;
    let net = write_net(dir.path(), "growth.toml", growth_net);
    heaven()
        .arg("--json")
        .args(["check", net.to_str().unwrap(), "--budget", "5"])
        .assert()
        .success()
        .stdout(contains("\"outcome\":\"unknown\""))
        .stdout(contains("\"token_ceiling\":8"));
}

#[test]
fn check_budget_hit_still_reports_static_facts() {
    // RO5U-H2: forged evidence is a static proved fact, independent of the
    // exploration budget — it must surface (exit 3) even on UNKNOWN reach.
    let dir = tempfile::tempdir().unwrap();
    let forged_growth = r#"
[net]
name = "forge-growth"
terminal = []

[net.initial]
a = 1

[place.a]
[place.b]
[place.done]
evidence = true

[transition.claim]
kind = "sem"
judges = ["human"]
in = ["a"]
out = ["done"]

[transition.gen]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["a", "b"]
"#;
    let net = write_net(dir.path(), "forge.toml", forged_growth);
    heaven()
        .arg("--json")
        .args(["check", net.to_str().unwrap(), "--budget", "3"])
        .assert()
        .code(3)
        .stdout(contains("\"outcome\":\"unknown\""))
        .stdout(contains("forged-evidence"));
}

// === diagram ===

#[test]
fn diagram_dot_to_stdout() {
    let dir = tempfile::tempdir().unwrap();
    let net = write_net(dir.path(), "ok.toml", CLEAN_NET);
    heaven()
        .args(["diagram", net.to_str().unwrap()])
        .assert()
        .success()
        .stdout(contains("digraph"))
        .stdout(contains("doublecircle"));
}

// === replay ===

#[test]
fn replay_valid_log_exit_zero() {
    let dir = tempfile::tempdir().unwrap();
    let net = write_net(dir.path(), "ok.toml", CLEAN_NET);
    let log = dir.path().join("log.jsonl");
    let mut f = std::fs::File::create(&log).unwrap();
    writeln!(f, r#"{{"transition":"go","exit":0}}"#).unwrap();
    writeln!(f, r#"{{"transition":"finish","exit":0}}"#).unwrap();

    heaven()
        .arg("--json")
        .args(["replay", net.to_str().unwrap(), log.to_str().unwrap()])
        .assert()
        .success()
        .stdout(contains("\"ok\":true"));
}

#[test]
fn replay_forged_completion_exit_three() {
    let dir = tempfile::tempdir().unwrap();
    let net = write_net(dir.path(), "ok.toml", CLEAN_NET);
    let log = dir.path().join("log.jsonl");
    let mut f = std::fs::File::create(&log).unwrap();
    writeln!(f, r#"{{"transition":"finish","exit":0}}"#).unwrap();

    heaven()
        .arg("--json")
        .args(["replay", net.to_str().unwrap(), log.to_str().unwrap()])
        .assert()
        .code(3)
        .stdout(contains("replay-mismatch"));
}

// === merge ===

#[test]
fn merge_via_cli_writes_glued_net() {
    let dir = tempfile::tempdir().unwrap();
    let a = write_net(
        dir.path(),
        "a.toml",
        r#"
[net]
name = "author"
[place.a]
[place.seam]
port = { role = "out" }

[transition.submit]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["seam"]
"#,
    );
    let b = write_net(
        dir.path(),
        "b.toml",
        r#"
[net]
name = "reviewer"
[place.seam]
port = { role = "in" }
[place.fixed]

[transition.fix]
kind = "det"
expect_exit = 0
in = ["seam"]
out = ["fixed"]
"#,
    );
    let out = dir.path().join("glued.toml");
    heaven()
        .arg("--json")
        .args([
            "merge",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(contains("author+reviewer"));
    let glued = std::fs::read_to_string(&out).unwrap();
    assert!(glued.contains("author+reviewer"));
    assert!(glued.contains("fixed"));
}
