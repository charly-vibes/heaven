//! Claude Code hook: the session log, the decision trace, and hook errors.

mod common;

use common::cli::heaven;
use common::hook::{COMMIT, PRE, Project, TEST, answer, read_lines, with_command};
use common::nets;
use serde_json::json;

#[test]
fn the_session_log_replays_clean() {
    let project = Project::new();
    project.succeed(TEST);
    project.succeed(COMMIT);
    project.put(("repo/src.txt", "two"));
    project.succeed(TEST);
    project.succeed(COMMIT);
    assert_eq!(
        project.logged(),
        ["run_tests", "commit", "edit", "run_tests", "commit"]
    );
    heaven()
        .arg("replay")
        .arg(project.path("gate/commit-gate.toml"))
        .arg(project.path("state/fixture-session.jsonl"))
        .assert()
        .code(0);
}

#[test]
fn audit_records_without_blocking() {
    let project = Project::new();
    let payload = with_command(project.payload(PRE), COMMIT);
    let mut hook = project.stateful();
    hook.arg("--audit");
    let reply = answer(hook, &payload.to_string());
    assert!(reply.silent(), "{}{}", reply.stdout, reply.stderr);
    assert_eq!(project.decisions(), ["deny"]);
}

#[test]
fn a_hook_error_blocks_the_call() {
    let project = Project::new();
    let garbled = answer(project.stateful(), "not json");
    let mut payload = with_command(project.payload(PRE), COMMIT);
    payload["session_id"] = json!("../escape");
    let escaping = project.send(&payload);
    assert_eq!(garbled.code, Some(2));
    assert!(garbled.stderr.contains("payload"), "{}", garbled.stderr);
    assert_eq!(escaping.code, Some(2));
    assert!(
        escaping.stderr.contains("session_id"),
        "{}",
        escaping.stderr
    );
}

#[test]
fn a_root_outside_git_is_an_error() {
    let project = Project::new();
    let mut payload = with_command(project.payload(PRE), COMMIT);
    payload["cwd"] = json!(project.path("gate"));
    let reply = project.send(&payload);
    assert_eq!(reply.code, Some(2));
    assert!(reply.stderr.contains("fingerprint"), "{}", reply.stderr);
}

#[test]
fn a_contradictory_log_halts_every_guard() {
    let project = Project::new();
    project.succeed(TEST);
    let forged = "{\"transition\":\"edit\",\"exit\":0}\n{\"transition\":\"commit\",\"exit\":0}\n";
    project.put(("state/fixture-session.jsonl", forged));
    let reason = project.propose(COMMIT).deny_reason();
    assert!(reason.contains("contradicts the net"), "{reason}");
    assert!(reason.contains("fixture-session.jsonl"), "{reason}");
}

#[test]
fn other_events_and_tools_are_ignored() {
    let project = Project::new();
    let mut stop = with_command(project.payload(PRE), COMMIT);
    stop["hook_event_name"] = json!("Stop");
    let mut edit = with_command(project.payload(PRE), COMMIT);
    edit["tool_name"] = json!("Edit");
    assert!(project.send(&stop).silent());
    assert!(project.send(&edit).silent());
    assert!(!project.path("state").exists());
}

#[test]
fn the_log_defaults_to_the_user_state_directory() {
    let project = Project::new();
    let payload = with_command(project.payload(PRE), COMMIT);
    let mut hook = project.hook();
    hook.env("XDG_STATE_HOME", project.path("xdg"));
    let reply = answer(hook, &payload.to_string());
    let trace = project.path("xdg/heaven/fixture-session.decisions.jsonl");
    assert!(reply.denied(), "{}", reply.stderr);
    assert!(trace.exists());
}

#[test]
fn a_state_directory_inside_the_worktree_is_an_error() {
    let project = Project::new();
    let mut hook = project.hook();
    hook.arg("--state-dir").arg(project.path("repo/state"));
    let reply = answer(
        hook,
        &with_command(project.payload(PRE), COMMIT).to_string(),
    );
    assert_eq!(reply.code, Some(2));
    assert!(
        reply.stderr.contains("inside the worktree"),
        "{}",
        reply.stderr
    );
}

#[test]
fn a_torn_last_line_is_recovered() {
    use std::io::Write as _;
    let project = Project::new();
    project.succeed(TEST);
    let log = project.path("state/fixture-session.jsonl");
    done_mut(std::fs::OpenOptions::new().append(true).open(&log))
        .write_all(b"{\"transition\":\"commit\"")
        .expect("append a torn line");
    assert!(project.propose(COMMIT).silent());
    project.succeed(COMMIT);
    assert_eq!(project.logged(), ["run_tests", "commit"]);
}

/// Unwraps an I/O result the test cannot recover from.
fn done_mut<T>(result: std::io::Result<T>) -> T {
    result.expect("test I/O succeeds")
}

#[test]
fn a_changed_net_starts_a_fresh_log() {
    let project = Project::new();
    project.succeed(TEST);
    let comment = format!("{}\n# touched\n", nets::COMMIT_GATE);
    project.put(("gate/commit-gate.toml", &comment));
    assert!(project.propose(COMMIT).denied());
    let kept = project.path("state/fixture-session.1.jsonl");
    assert_eq!(read_lines(&kept).len(), 1, "the old log is kept");
    let logged: Vec<String> = project.logged();
    assert!(logged.is_empty(), "{logged:?}");
}
