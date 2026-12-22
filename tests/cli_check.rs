//! End-to-end CLI tests: genesis envelope contract, exit codes, format.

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

// === version contract ===

#[test]
fn version_json_emits_envelope() {
    let out = heaven().args(["--version", "--json"]).assert().success();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":true"))
        .stdout(contains("heaven"));
    assert!(
        stdout.contains("\"ok\":true") && stdout.contains("heaven"),
        "version envelope on stdout: {stdout}"
    );
}

// === check ===

#[test]
fn check_clean_net_exit_zero_json_envelope() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":true"))
        .stdout(contains("\"outcome\":\"exhausted\""));
    assert!(
        stdout.contains("\"ok\":true") && stdout.contains("\"outcome\":\"exhausted\""),
        "clean check envelope: {stdout}"
    );
}

#[test]
fn check_deadlock_exit_three() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "stuck.toml",
            content: nets::DEADLOCK,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    out.stdout(contains("deadlock"));
    assert!(
        stdout.contains("deadlock"),
        "deadlock named on stdout: {stdout}"
    );
}

#[test]
fn check_malformed_net_exit_two_json_error_envelope() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "bad.toml",
            content: "not toml at all ]]",
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .failure();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":false"));
    assert!(
        stdout.contains("\"ok\":false"),
        "error envelope on stdout: {stdout}"
    );
}

#[test]
fn check_budget_exhaustion_exit_zero_unknown() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "growth.toml",
            content: nets::GROWTH,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net, "--budget", "5"])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"outcome\":\"unknown\""))
        .stdout(contains("\"token_ceiling\":8"));
    assert!(
        stdout.contains("\"outcome\":\"unknown\"") && stdout.contains("\"token_ceiling\":8"),
        "unknown outcome honest on stdout: {stdout}"
    );
}

#[test]
fn check_budget_hit_still_reports_static_facts() {
    // RO5U-H2: forged evidence is a static proved fact, independent of the
    // exploration budget — it must surface (exit 3) even on UNKNOWN reach.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "forge.toml",
            content: nets::CLI_FORGE,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net, "--budget", "3"])
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    out.stdout(contains("\"outcome\":\"unknown\""))
        .stdout(contains("forged-evidence"));
    assert!(
        stdout.contains("\"outcome\":\"unknown\"") && stdout.contains("forged-evidence"),
        "static facts surface on UNKNOWN: {stdout}"
    );
}

// === diagram ===

#[test]
fn diagram_dot_to_stdout() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let out = heaven().args(["diagram", &net]).assert().success();
    let stdout = stdout_of(&out);
    out.stdout(contains("digraph"))
        .stdout(contains("doublecircle"));
    assert!(
        stdout.contains("digraph") && stdout.contains("doublecircle"),
        "DOT render on stdout: {stdout}"
    );
}

// === Contract tests: spec-kernel-net-behavior (CLI behavior) ===

#[test]
fn envelope_piped_json() {
    // Piped stdout autodetects JSON: the envelope carries the run facts.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    // assert_cmd pipes stdout (not a TTY), so no --json flag is passed.
    let out = heaven().args(["check", &net]).assert().success();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":true"))
        .stdout(contains("\"outcome\""))
        .stdout(contains("\"states\""))
        .stdout(contains("\"budget\""))
        .stdout(contains("\"token_ceiling\":8"))
        .stdout(contains("\"findings\""));
    assert!(
        stdout.contains("\"ok\":true")
            && stdout.contains("\"outcome\"")
            && stdout.contains("\"states\"")
            && stdout.contains("\"budget\"")
            && stdout.contains("\"token_ceiling\":8")
            && stdout.contains("\"findings\""),
        "piped JSON envelope: {stdout}"
    );
}

#[test]
fn check_exhausted_reports_states() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"outcome\":\"exhausted\""))
        .stdout(contains("\"states\":3"));
    assert!(
        stdout.contains("\"outcome\":\"exhausted\"") && stdout.contains("\"states\":3"),
        "state count reported: {stdout}"
    );
}

#[test]
fn check_budget_unknown_exit0() {
    // Budget exhaustion claims nothing: outcome unknown, no exploration
    // findings, and exit 0 — never a clean pass, but not a failure either.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "growth.toml",
            content: nets::GROWTH,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net, "--budget", "5"])
        .assert()
        .code(0);
    let stdout = stdout_of(&out);
    out.stdout(contains("\"outcome\":\"unknown\""))
        .stdout(contains("\"findings\":[]"));
    assert!(
        stdout.contains("\"outcome\":\"unknown\"") && stdout.contains("\"findings\":[]"),
        "UNKNOWN claims no findings: {stdout}"
    );
}

#[test]
fn initial_ghost_is_dangling_arc_and_skipped() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "initial_ghost.toml",
            content: include_str!("fixtures/nets/initial_ghost.toml"),
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net])
        .assert()
        .code(4);
    let stdout = stdout_of(&out);
    assert!(stdout.contains("dangling-arc"), "kind named: {stdout}");
    assert!(stdout.contains("ghost"), "ghost key named: {stdout}");
    assert!(stdout.contains("skipped"), "exploration skipped: {stdout}");
}

/// Exit code of `heaven check <net> <extra…>` for a fixture net body.
fn check_exit(content: &str, extra: &[&str]) -> i32 {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "net.toml",
            content,
        },
    );
    let out = heaven().args(["check", &net]).args(extra).assert();
    out.get_output().status.code().unwrap_or(-1)
}

#[test]
fn check_fail_on_unknown_exits_five_only_when_undecided() {
    assert_eq!(check_exit(nets::GROWTH, &["--budget", "1"]), 0);
    let flagged = ["--budget", "1", "--fail-on-unknown"];
    assert_eq!(check_exit(nets::GROWTH, &flagged), 5);
    assert_eq!(check_exit(nets::CLEAN, &["--fail-on-unknown"]), 0);
}
