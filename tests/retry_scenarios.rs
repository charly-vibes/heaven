//! Retry-loop checker scenarios that need their own fixtures or the CLI.

mod common;

use assert_cmd::assert::Assert;
use common::cli::{Fixture, heaven, sandbox, write_net};
use heaven::retry::retry_loop_checks;

const UNDECLARED: &str = include_str!("fixtures/nets/retry_undeclared_place.toml");
const NO_BUDGET: &str = include_str!("fixtures/nets/retry_no_budget.toml");

fn stdout_of(out: &Assert) -> String {
    String::from_utf8_lossy(&out.get_output().stdout).into_owned()
}

#[test]
fn undeclared_places_carry_no_cycle() {
    let findings = retry_loop_checks(&common::parse(UNDECLARED));
    assert!(
        findings.is_empty(),
        "ghost arcs derive no loop: {findings:?}"
    );
}

#[test]
fn budget_exhaustion_withholds_the_hypothesis() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "loop.toml",
            content: NO_BUDGET,
        },
    );
    let out = heaven()
        .arg("--json")
        .args(["check", &net, "--budget", "1"])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("\"outcome\":\"unknown\"") && !stdout.contains("uncontrolled"),
        "unknown withholds retry findings, exit 0: {stdout}"
    );
}
