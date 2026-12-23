//! Claude Code hook: a guarded command inside a call whose exit code says
//! nothing about it, such as `git commit; grep x`.

mod common;

use common::hook::{COMMIT, FAILURE, Project, Reply, SUCCESS, TEST, with_command};
use serde_json::json;

/// The answer to a commit that also edited, whose call ended with `ended`.
fn answer_to_an_unclear_commit(ended: impl Fn(&Project, &str) -> Reply) -> (Project, Reply) {
    let command = "echo two > src.txt && git commit -qam x; git grep -n absent";
    let project = Project::new();
    project.succeed(TEST);
    assert!(project.propose(command).silent());
    project.put(("repo/src.txt", "two"));
    let reply = ended(&project, command);
    (project, reply)
}

#[test]
fn a_commit_with_an_unknown_exit_is_reported() {
    let (project, reply) = answer_to_an_unclear_commit(|project, command| {
        let mut payload = with_command(project.payload(SUCCESS), command);
        payload["tool_response"]["returnCodeInterpretation"] = json!("No matches found");
        project.send(&payload)
    });
    let answer = reply.json();
    let reason = answer["reason"].to_string();
    assert_eq!(answer["decision"], "block", "{}", reply.stderr);
    assert!(reason.contains("may have gone through"), "{reason}");
    assert!(reason.contains("run `cargo test`"), "{reason}");
    assert_eq!(project.logged(), ["run_tests", "edit"]);
    assert!(project.propose(COMMIT).denied());
}

#[test]
fn a_commit_in_a_failed_call_is_reported() {
    let (project, reply) = answer_to_an_unclear_commit(Project::fail);
    let answer = reply.json();
    let reason = answer["reason"].to_string();
    assert_eq!(answer["decision"], "block", "{}", reply.stderr);
    assert!(reason.contains("may have gone through"), "{reason}");
    assert_eq!(project.logged(), ["run_tests", "edit"]);
}

#[test]
fn an_unclear_commit_of_tested_files_is_not_reported() {
    let command = "git commit -m x; git grep -n absent";
    let project = Project::new();
    project.succeed(TEST);
    let mut payload = with_command(project.payload(SUCCESS), command);
    payload["tool_response"]["returnCodeInterpretation"] = json!("No matches found");
    assert!(project.send(&payload).silent());
    assert!(project.fail(command).silent());
    assert_eq!(project.logged(), ["run_tests"]);
}

#[test]
fn audit_does_not_report_an_unclear_commit() {
    let (project, reply) = answer_to_an_unclear_commit(|project, command| {
        let mut hook = project.stateful();
        hook.arg("--audit");
        let failed = with_command(project.payload(FAILURE), command);
        common::hook::answer(hook, &failed.to_string())
    });
    assert!(reply.silent(), "{}{}", reply.stdout, reply.stderr);
    assert_eq!(project.decisions(), ["allow", "allow", "deny"]);
}
