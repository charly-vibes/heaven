//! The shipped examples behave as the README and the book say they do.

mod common;

use common::cli::{heaven, sandbox};

const NET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/verification.toml");
const RECONCILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/timeout-reconcile.toml"
);

const COMMIT_GATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/commit-gate.toml");
const COMMIT_HOOK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/commit-gate.hook.toml"
);
const UNBOUND_COMMAND: &str = r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","session_id":"example","cwd":".","tool_input":{"command":"ls"}}"#;

const DEPLOY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/theory/deploy.toml");
const DEPLOY_DRAFT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/theory/deploy-draft.toml"
);
const THREE_TRIES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/theory/three-tries.toml"
);

/// Exit code and stdout of `heaven <command> --json <net>`.
fn report(command: &str, net: &str) -> (Option<i32>, String) {
    let run = heaven().args([command, "--json", net]).assert();
    let out = run.get_output();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.code(), text)
}

/// Exit code of `heaven check --json <net>`.
fn check_exit(net: &str) -> Option<i32> {
    let run = heaven().args(["check", "--json", net]).assert();
    run.get_output().status.code()
}

/// Exit code and stdout of replaying one shipped log.
fn replay(log: &str) -> (Option<i32>, String) {
    let path = format!("{}/examples/logs/{log}", env!("CARGO_MANIFEST_DIR"));
    let run = heaven()
        .args(["replay", "--json", "--require-terminal", NET, &path])
        .assert();
    let out = run.get_output();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.code(), text)
}

#[test]
fn shipped_nets_exit_as_documented() {
    assert_eq!(check_exit(NET), Some(0));
    assert_eq!(check_exit(RECONCILE), Some(6));
    assert_eq!(check_exit(COMMIT_GATE), Some(0));
}

#[test]
fn commit_gate_binding_loads_and_ignores_unbound_commands() {
    let state = sandbox();
    heaven()
        .args(["hook", "claude-code", "--bind", COMMIT_HOOK, "--state-dir"])
        .arg(state.path())
        .write_stdin(UNBOUND_COMMAND)
        .assert()
        .code(0)
        .stdout("");
    let written = std::fs::read_dir(state.path()).map(Iterator::count);
    assert_eq!(written.ok(), Some(0), "an unbound command writes no log");
}

#[test]
fn claiming_without_evidence_is_a_gate_violation() {
    let dir = sandbox();
    let path = dir.path().join("broken.toml");
    let text = std::fs::read_to_string(NET).unwrap_or_default();
    let broken = text.replacen("in = [\"tests_green\"]", "in = [\"implemented\"]", 1);
    assert_ne!(text, broken, "the guard arc must exist to be removed");
    assert!(std::fs::write(&path, broken).is_ok());
    assert_eq!(check_exit(&path.to_string_lossy()), Some(3));
}

#[test]
fn honest_log_replays_clean() {
    assert_eq!(replay("verification-honest.jsonl").0, Some(0));
}

#[test]
fn dishonest_logs_are_rejected_for_the_documented_reason() {
    let cases = [
        (
            "verification-skipped-run.jsonl",
            "`claim_done` is not enabled",
        ),
        (
            "verification-failed-run.jsonl",
            "det `run_tests` expects exit",
        ),
        ("verification-self-approved.jsonl", "vouched by `agent`"),
    ];
    for (log, reason) in cases {
        let (code, out) = replay(log);
        assert_eq!(code, Some(3), "{log}: {out}");
        assert!(out.contains(reason), "{log}: {out}");
    }
}

#[test]
fn the_deploy_draft_fails_in_both_documented_ways() {
    let (code, out) = report("check", DEPLOY_DRAFT);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("init -> approve -> deploy: "), "{out}");
    assert!(out.contains("init -> test reaches a deadlock"), "{out}");
}

#[test]
fn the_fixed_deploy_net_has_the_six_states_the_book_draws() {
    let (code, out) = report("check", DEPLOY);
    let json: serde_json::Value = serde_json::from_str(&out).unwrap_or_default();
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(json["data"]["outcome"], "exhausted");
    assert_eq!(json["data"]["states"], 6);
}

#[test]
fn three_tries_are_likely_and_still_not_proved() {
    let (check, out) = report("check", THREE_TRIES);
    assert_eq!(check, Some(3), "{out}");
    let (prob, out) = report("prob", THREE_TRIES);
    assert_eq!(prob, Some(0), "{out}");
    assert!(out.contains("999/1000"), "{out}");
}
