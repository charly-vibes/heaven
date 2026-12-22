//! The `heaven prob` CLI-envelope contract: genesis envelope on stdout,
//! honest UNKNOWN with exit 0 on budget exhaustion, and exit 2 when a
//! declared p falls outside the unit interval. Solver-level contracts
//! live in the sibling `prob_solver.rs`.

mod common;

#[path = "common/prob_nets.rs"]
mod prob_nets;

use common::cli::{Fixture, heaven, sandbox, write_net};
use common::expect_some;
use prob_nets::{BAD_P, TWO_PROB_CHAIN};

/// The stdout of a finished `Assert`, as an owned UTF-8 string.
fn stdout_of(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stdout).into_owned()
}

/// Writes a fixture net into the sandbox and returns its path.
fn net_file(sb: &tempfile::TempDir, fixture: Fixture) -> String {
    write_net(sb, fixture)
}

#[test]
fn prob_subcommand_reports_probability_json() {
    let sb = sandbox();
    let net = net_file(
        &sb,
        Fixture {
            name: "chain.toml",
            content: TWO_PROB_CHAIN,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["prob", &net])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("\"ok\":true"),
        "genesis envelope on stdout: {stdout}"
    );
    assert!(
        stdout.contains("\"outcome\":\"solved\"")
            && stdout.contains("\"target\":\"done\"")
            && stdout.contains("\"probability\":\"1/4\"")
            && stdout.contains("\"decimal\":\"0.25\"")
            && stdout.contains("\"prob_edges\":2"),
        "exact probability in the envelope: {stdout}"
    );
}

#[test]
fn prob_budget_exhaustion_exits_zero_unknown() {
    let sb = sandbox();
    let net = net_file(
        &sb,
        Fixture {
            name: "chain.toml",
            content: TWO_PROB_CHAIN,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["prob", &net, "--budget", "2"])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("\"outcome\":\"unknown\"") && stdout.contains("\"probability\":null"),
        "honest UNKNOWN with exit 0 — never a number: {stdout}"
    );
}

#[test]
fn prob_p_outside_unit_interval_exits_two() {
    let sb = sandbox();
    let net = net_file(
        &sb,
        Fixture {
            name: "bad.toml",
            content: BAD_P,
        },
    );
    // Piped mode emits the error envelope on stdout (stderr stays empty).
    let bytes = heaven()
        .args(["prob", &net])
        .assert()
        .failure()
        .code(2)
        .get_output()
        .stdout
        .clone();
    let stdout = expect_some(String::from_utf8(bytes).ok(), "stdout is utf-8");
    assert!(
        stdout.contains("within [0, 1]"),
        "envelope must name the violated interval: {stdout}"
    );
    assert!(
        stdout.contains("submit"),
        "envelope must name the transition"
    );
}

#[test]
fn prob_dangling_terminal_skipped_exit_four() {
    // Undeclared terminal `z`: two DanglingArc findings, no probability.
    let net = format!(
        "{}/tests/fixtures/nets/dangling_terminal.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let out = heaven().arg("--json").args(["prob", &net]).assert().code(4);
    let stdout = stdout_of(&out);
    assert!(stdout.contains("\"outcome\":\"skipped\""), "{stdout}");
    assert!(stdout.contains("\"probability\":null"), "{stdout}");
    assert_eq!(stdout.matches("dangling-arc").count(), 2, "{stdout}");
}

/// Exit code of `heaven prob` on the two-step chain with `extra` arguments.
fn prob_exit(extra: &[&str]) -> i32 {
    let sb = sandbox();
    let net = net_file(
        &sb,
        Fixture {
            name: "chain.toml",
            content: TWO_PROB_CHAIN,
        },
    );
    let out = heaven().args(["prob", &net]).args(extra).assert();
    out.get_output().status.code().unwrap_or(-1)
}

#[test]
fn prob_fail_on_unknown_exits_five_only_when_undecided() {
    assert_eq!(prob_exit(&["--budget", "1"]), 0);
    assert_eq!(prob_exit(&["--budget", "1", "--fail-on-unknown"]), 5);
    assert_eq!(prob_exit(&["--fail-on-unknown"]), 0);
}
