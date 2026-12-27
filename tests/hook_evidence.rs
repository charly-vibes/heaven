//! Claude Code hook: what mints evidence, and what makes it stale.

mod common;

use assert_cmd::assert::OutputAssertExt;
use common::hook::{BACKGROUND, COMMIT, PIPED, PRE, Project, SUCCESS, TEST, with_command};
use common::nets;
use serde_json::json;
use std::path::Path;
use std::process::Command;

const NOTHING: [&str; 0] = [];

const TWO_STEPS: &str = r#"
net = "commit-gate.toml"
change = ["edit_tests", "edit_lint"]

[observe]
run_tests = ["cargo test"]
run_lint = ["cargo clippy"]

[guard]
commit = ["git commit"]
"#;

#[test]
fn a_passing_run_mints_evidence() {
    let project = Project::new();
    let reply = project.succeed("  cargo   test ");
    let events = project.events();
    assert!(reply.silent(), "{}", reply.stderr);
    assert_eq!(project.logged(), ["run_tests"]);
    assert_eq!(events[0]["exit"], 0);
    assert_eq!(events[0]["actor"], "claude-code");
    assert_eq!(events[0]["command"], "  cargo   test ");
    let tree = events[0]["tree"].as_str().expect("a tree digest");
    assert!(
        tree.len() == 64 && tree.chars().all(|c| c.is_ascii_hexdigit()),
        "a sha256 digest of the tree id and the add errors: {tree}"
    );
}

#[test]
fn a_failing_run_mints_nothing() {
    let project = Project::new();
    project.fail(TEST);
    assert_eq!(project.logged(), NOTHING);
    project.succeed(TEST);
    project.fail(TEST);
    assert_eq!(project.logged(), ["run_tests", "edit"]);
    assert!(project.propose(COMMIT).denied());
}

#[test]
fn a_piped_or_chained_run_mints_nothing() {
    let project = Project::new();
    project.send(&with_command(
        project.payload(PIPED),
        "cargo test | tail -5",
    ));
    project.succeed("cargo test || true");
    project.succeed("cargo\ntest");
    assert_eq!(project.logged(), NOTHING);
    assert!(project.propose(COMMIT).denied());
}

#[test]
fn a_background_run_mints_nothing() {
    let project = Project::new();
    let mut launched = with_command(project.payload(BACKGROUND), TEST);
    launched["tool_input"]["run_in_background"] = json!(false);
    let mut requested = with_command(project.payload(SUCCESS), TEST);
    requested["tool_input"]["run_in_background"] = json!(true);
    project.send(&launched);
    project.send(&requested);
    assert_eq!(project.logged(), NOTHING);
}

#[test]
fn an_unproven_exit_mints_nothing() {
    let project = Project::new();
    let mut interrupted = with_command(project.payload(SUCCESS), TEST);
    interrupted["tool_response"]["interrupted"] = json!(true);
    let mut interpreted = with_command(project.payload(SUCCESS), TEST);
    interpreted["tool_response"]["returnCodeInterpretation"] = json!("Files differ");
    let mut unanswered = with_command(project.payload(SUCCESS), TEST);
    unanswered["tool_response"] = json!("done");
    project.send(&interrupted);
    project.send(&interpreted);
    project.send(&unanswered);
    assert_eq!(project.logged(), NOTHING);
}

#[test]
fn an_uninitialised_submodule_does_not_break_the_guard() {
    let project = Project::new();
    let oid = "1234567890123456789012345678901234567890";
    let link = format!("160000,{oid},vendor/sub");
    project.git(&["update-index", "--add", "--cacheinfo", &link]);
    // Until the submodule is initialised the path holds no repository; what
    // sits there instead must not matter to the fingerprint.
    std::fs::create_dir_all(project.path("repo/vendor/sub")).expect("test I/O succeeds");
    project.put(("repo/vendor/sub/leftover.txt", "not a repository"));
    let reply = project.succeed(TEST);
    assert!(reply.silent(), "{}", reply.stderr);
    assert_eq!(project.logged(), ["run_tests"]);
    assert!(!project.propose(COMMIT).denied());
}

#[test]
fn a_run_in_a_subdirectory_mints_evidence() {
    let project = Project::new();
    let mut payload = with_command(project.payload(SUCCESS), TEST);
    payload["cwd"] = json!(project.path("repo/sub"));
    let mut hook = project.stateful();
    hook.env("CLAUDE_PROJECT_DIR", project.path("repo"));
    let reply = common::hook::answer(hook, &payload.to_string());
    assert!(reply.silent(), "{}", reply.stderr);
    assert_eq!(project.logged(), ["run_tests"]);
}

#[test]
fn an_edit_after_the_tests_blocks_the_commit() {
    let project = Project::new();
    project.succeed(TEST);
    project.put(("repo/src.txt", "two"));
    assert!(project.propose(COMMIT).denied());
    project.succeed(TEST);
    assert!(project.propose(COMMIT).silent());
}

#[test]
fn an_edit_withdraws_the_evidence_of_a_later_step() {
    let project = Project::new();
    project.put(("gate/commit-gate.toml", nets::TESTS_THEN_LINT));
    project.put(("gate/binding.toml", TWO_STEPS));
    project.succeed(TEST);
    project.succeed("cargo clippy");
    assert!(project.propose(COMMIT).silent());
    project.put(("repo/src.txt", "two"));
    assert!(project.propose(COMMIT).denied());
    assert_eq!(project.logged(), ["run_tests", "run_lint", "edit_lint"]);
}

/// `edit` would overfill `unverified` here, because the run left it marked.
#[test]
fn a_stuck_withdrawal_is_a_binding_error() {
    let project = Project::new();
    let net = nets::COMMIT_GATE.replacen(
        "out = [\"tests_green\"]",
        "out = [\"unverified\", \"tests_green\"]",
        1,
    );
    project.put(("gate/commit-gate.toml", &net));
    let (seen, blocked) = (project.succeed(TEST), project.propose(COMMIT));
    assert_eq!((seen.code, blocked.code), (Some(2), Some(2)));
    let why = seen.stderr;
    assert!(
        why.contains("cannot be withdrawn from") && why.contains("capacity"),
        "{why}"
    );
    assert_eq!(project.logged(), NOTHING);
}

#[test]
fn a_new_file_makes_evidence_stale_unless_ignored() {
    let project = Project::new();
    project.succeed(TEST);
    project.put(("repo/build.log", "noise"));
    assert!(project.propose(COMMIT).silent());
    project.put(("repo/new.txt", "new"));
    assert!(project.propose(COMMIT).denied());
}

#[test]
fn the_fingerprint_covers_the_worktree_above_the_root() {
    let project = Project::new();
    let mut run = with_command(project.payload(SUCCESS), TEST);
    run["cwd"] = json!(project.path("repo/sub"));
    project.send(&run);
    project.put(("repo/src.txt", "two"));
    let mut commit = with_command(project.payload(common::hook::PRE), COMMIT);
    commit["cwd"] = json!(project.path("repo/sub"));
    assert!(project.send(&commit).denied());
    assert_eq!(project.logged(), ["run_tests", "edit"]);
}

#[test]
fn staging_does_not_make_evidence_stale() {
    let project = Project::new();
    project.put(("repo/src.txt", "two"));
    project.put(("repo/new.txt", "new"));
    project.succeed(TEST);
    project.git(&["add", "-A"]);
    let reply = project.propose(COMMIT);
    assert!(reply.silent(), "{}{}", reply.stdout, reply.stderr);
}

#[test]
fn a_commit_that_changed_files_is_reported() {
    let command = "echo two > src.txt && git commit -am x";
    let project = Project::new();
    project.succeed(TEST);
    assert!(project.propose(command).silent());
    project.put(("repo/src.txt", "two"));
    let answer = project.succeed(command).json();
    let reason = answer["reason"].to_string();
    assert_eq!(answer["decision"], "block");
    assert!(reason.contains("files changed"), "{reason}");
    assert!(reason.contains("run `cargo test`"), "{reason}");
}

#[test]
fn the_fingerprint_leaves_the_repository_untouched() {
    let project = Project::new();
    project.put(("repo/new.txt", "not in the object store"));
    let index = std::fs::read(project.path("repo/.git/index")).ok();
    let objects = project.git(&["count-objects", "-v"]);
    project.succeed(TEST);
    assert_eq!(project.logged(), ["run_tests"]);
    assert_eq!(
        std::fs::read(project.path("repo/.git/index")).ok(),
        index,
        "index bytes"
    );
    assert_eq!(project.git(&["count-objects", "-v"]), objects);
}

/// Git in a given directory; the helper keeps the test bodies flat.
fn git_in(dir: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir).args(args).assert().success();
}

#[test]
fn a_nested_repository_with_a_space_in_its_name_is_covered() {
    let project = Project::new();
    let nested = project.path("repo/vendor my repo");
    git_in(&project.path("repo"), &["init", "-q", "vendor my repo"]);
    git_in(&nested, &["config", "user.name", "T"]);
    git_in(&nested, &["config", "user.email", "t@e"]);
    project.put(("repo/vendor my repo/pin.txt", "one"));
    git_in(&nested, &["add", "-A"]);
    git_in(&nested, &["commit", "-q", "-m", "pin"]);
    project.git(&["add", "-A"]);
    project.succeed(TEST);
    assert!(project.propose(COMMIT).silent());
    project.put(("repo/vendor my repo/pin.txt", "two"));
    assert!(project.propose(COMMIT).denied());
}

#[test]
fn a_nested_repository_makes_evidence_stale() {
    let project = Project::new();
    git_in(&project.path("repo"), &["init", "-q", "vendor"]);
    git_in(&project.path("repo/vendor"), &["config", "user.name", "T"]);
    git_in(
        &project.path("repo/vendor"),
        &["config", "user.email", "t@e"],
    );
    project.put(("repo/vendor/pin.txt", "one"));
    git_in(&project.path("repo/vendor"), &["add", "-A"]);
    git_in(&project.path("repo/vendor"), &["commit", "-q", "-m", "pin"]);
    project.succeed(TEST);
    assert!(project.propose(COMMIT).silent());
    project.put(("repo/vendor/pin.txt", "two"));
    assert!(project.propose(COMMIT).denied());
}

#[test]
fn a_worktree_commit_is_judged_on_its_own_tree() {
    let project = Project::new();
    let wt = project.path("wt").to_string_lossy().into_owned();
    project.git(&["worktree", "add", &wt, "-b", "side"]);
    project.succeed(TEST);
    let broken = with_command(project.payload(PRE), COMMIT);
    let mut there = broken;
    there["cwd"] = json!(project.path("wt"));
    assert!(project.send(&there).silent());
    project.put(("wt/src.txt", "two"));
    let mut again = with_command(project.payload(PRE), COMMIT);
    again["cwd"] = json!(project.path("wt"));
    assert!(project.send(&again).denied());
}

#[test]
#[cfg(unix)]
fn an_unaddable_file_does_not_block_commits() {
    use std::os::unix::fs::PermissionsExt;
    let project = Project::new();
    project.put(("repo/locked.txt", "keep"));
    let locked = project.path("repo/locked.txt");
    std::fs::set_permissions(&locked, PermissionsExt::from_mode(0o000)).expect("chmod");
    project.succeed(TEST);
    let reply = project.propose(COMMIT);
    std::fs::set_permissions(&locked, PermissionsExt::from_mode(0o644)).expect("chmod");
    assert!(reply.silent(), "{}{}", reply.stdout, reply.stderr);
}
