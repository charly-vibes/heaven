//! Claude Code hook: which commands are blocked, and which bindings are valid.

mod common;

use common::hook::{COMMIT, Project, TEST};
use common::nets;

const REVIEW: &str = r#"
[transition.review]
kind = "sem"
judges = ["human"]
in = ["unverified"]
out = ["unverified"]
"#;

/// Transition at fault, and the binding file that misuses it.
const BAD_BINDINGS: [(&str, &str); 6] = [
    (
        "ghost_run",
        "net = \"commit-gate.toml\"\n[observe]\nghost_run = [\"cargo test\"]\n",
    ),
    (
        "ghost_guard",
        "net = \"commit-gate.toml\"\n[guard]\nghost_guard = [\"git commit\"]\n",
    ),
    (
        "ghost_change",
        "net = \"commit-gate.toml\"\nchange = \"ghost_change\"\n",
    ),
    (
        "review",
        "net = \"commit-gate.toml\"\n[guard]\nreview = [\"git commit\"]\n",
    ),
    (
        "commit",
        "net = \"commit-gate.toml\"\n[guard]\ncommit = [\"  \"]\n",
    ),
    (
        "run_tests",
        "net = \"commit-gate.toml\"\n[observe]\nrun_tests = []\n",
    ),
];

/// Transitions that take evidence away without withdrawing it properly.
const POOR_CHANGES: &str = r#"
[transition.edit_both]
kind = "det"
expect_exit = 0
in = ["tests_green", "lint_green"]
out = ["unverified"]

[transition.downgrade]
kind = "det"
expect_exit = 0
in = ["lint_green"]
out = ["tests_green"]
"#;

/// Evidence place that would last, and the binding file that lets it.
const LASTING: [(&str, &str); 4] = [
    (
        "tests_green",
        "net = \"commit-gate.toml\"\n[observe]\nrun_tests = [\"cargo test\"]\n",
    ),
    (
        "lint_green",
        "net = \"commit-gate.toml\"\nchange = \"edit_tests\"\n[observe]\nrun_lint = [\"lint\"]\n",
    ),
    (
        "lint_green",
        "net = \"commit-gate.toml\"\nchange = [\"edit_both\"]\n[observe]\nrun_lint = [\"lint\"]\n",
    ),
    (
        "lint_green",
        "net = \"commit-gate.toml\"\nchange = [\"downgrade\"]\n[observe]\nrun_lint = [\"lint\"]\n",
    ),
];

#[test]
fn a_bad_binding_fails_closed() {
    let project = Project::new();
    let net = format!("{}{REVIEW}", nets::COMMIT_GATE);
    project.put(("gate/commit-gate.toml", &net));
    assert_eq!(project.tolerated(&BAD_BINDINGS), Vec::<&str>::new());
}

#[test]
fn evidence_that_cannot_go_stale_is_a_binding_error() {
    let project = Project::new();
    let net = format!("{}{POOR_CHANGES}", nets::TESTS_THEN_LINT);
    project.put(("gate/commit-gate.toml", &net));
    assert_eq!(project.tolerated(&LASTING), Vec::<&str>::new());
}

#[test]
fn an_unknown_binding_key_is_an_error() {
    let project = Project::new();
    project.put((
        "gate/binding.toml",
        "net = \"commit-gate.toml\"\ngaurd = {}\n",
    ));
    let reply = project.propose(COMMIT);
    assert_eq!(reply.code, Some(2));
    assert!(reply.stderr.contains("gaurd"), "{}", reply.stderr);
}

#[test]
fn an_untested_commit_is_denied() {
    let project = Project::new();
    let reply = project.propose(COMMIT);
    let reason = reply.deny_reason();
    assert_eq!(reply.code, Some(0));
    assert!(reply.denied(), "{}", reply.stdout);
    assert!(reason.contains("commit-gate"), "{reason}");
    assert!(reason.contains("run `cargo test`"), "{reason}");
}

#[test]
fn a_tested_commit_passes_silently() {
    let project = Project::new();
    project.succeed(TEST);
    let reply = project.propose(COMMIT);
    assert_eq!(reply.stdout, "");
    assert!(reply.silent(), "{}", reply.stderr);
}

#[test]
fn guards_see_through_compound_commands() {
    let matching = [
        "cargo test && git commit -m x",
        "git -C . commit",
        "FOO=1 git commit",
    ];
    let other = ["echo \"git commit\"", "git log commit"];
    let project = Project::new();
    assert_eq!(project.denied(&matching), matching);
    assert_eq!(project.denied(&other), Vec::<&str>::new());
}

#[test]
fn guards_match_every_way_to_run_the_command() {
    let matching = [
        "git -c a=b commit",
        "git add -A\ngit commit -m x",
        "git commit -m \"$(cat <<'EOF'\nIt's done (really\nEOF\n)\"",
        "/usr/bin/git commit",
        "sudo -u me env -i A=1 git commit",
        "git \\\n  commit",
        "git -C \"$(pwd)\" commit",
        "echo \"$(git commit -m x)\"",
        "echo `git commit`",
        "(cd sub; git commit)",
        "if true; then git commit; fi",
        "make 2>&1 | tee out & git commit",
        "git 2>&1 commit",
        "cat <<EOF | git commit -F -\nmessage\nEOF",
        "cat <<EOF\n$(git commit)\nEOF",
        "echo $'it\\'s' && git commit -m \"it's\"",
    ];
    let project = Project::new();
    assert_eq!(project.denied(&matching), matching);
}

#[test]
fn guards_ignore_text_that_does_not_run() {
    let other = [
        "echo 'x; git commit'",
        "ls # then git commit",
        "cat > notes <<'EOF'\n$(git commit)\ngit commit\nEOF",
        "cat <<-EOF\n\tgit commit\n\tEOF",
        "echo \"a && git commit\"",
        "echo > git commit",
        "git commit-tree HEAD",
        "echo git commit",
    ];
    let project = Project::new();
    assert_eq!(project.denied(&other), Vec::<&str>::new());
}

#[test]
fn unbalanced_text_is_matched_loosely() {
    let nested = format!("{}git commit", "$(".repeat(5000));
    let unclear = [
        "git commit -m \"it",
        "echo 'a && git commit",
        nested.as_str(),
    ];
    let project = Project::new();
    assert_eq!(project.denied(&unclear), unclear);
}

#[test]
fn unbound_commands_are_ignored() {
    let project = Project::new();
    let before = project.propose("ls -la");
    let after = project.succeed("ls -la");
    assert!(before.silent(), "{}", before.stderr);
    assert!(after.silent(), "{}", after.stderr);
    assert!(!project.path("state").exists());
}

#[test]
fn the_remedy_names_an_enabled_producer() {
    let project = Project::new();
    project.put(("gate/commit-gate.toml", nets::TESTS_THEN_LINT));
    project.put((
        "gate/commit-gate.toml",
        &nets::TESTS_THEN_LINT.replace("unverified]\ncapacity = 1", "unverified]\ncapacity = 2"),
    ));
    project.put((
        "gate/binding.toml",
        "net = \"commit-gate.toml\"\nchange = [\"edit_tests\", \"edit_lint\"]\n\n[observe]\nrun_tests = [\"cargo test\"]\nrun_lint = [\"lint\"]\n\n[guard]\ncommit = [\"git commit\"]\n",
    ));
    project.succeed(TEST);
    project.succeed("lint");
    project.put(("repo/src.txt", "two"));
    let reply = project.propose(COMMIT);
    assert!(reply.denied());
    assert!(
        reply.deny_reason().contains("cargo test"),
        "{}",
        reply.deny_reason()
    );
}

#[test]
fn a_command_bound_twice_is_a_binding_error() {
    let project = Project::new();
    project.put((
        "gate/binding.toml",
        "net = \"commit-gate.toml\"\nchange = \"edit\"\n\n[observe]\nrun_tests = [\"cargo test\"]\ncommit = [\"cargo test\"]\n\n[guard]\ncommit = [\"git commit\"]\n",
    ));
    let reply = project.propose(COMMIT);
    assert_eq!(reply.code, Some(2));
    assert!(reply.stderr.contains("one transition"), "{}", reply.stderr);
}

#[test]
fn a_git_help_or_dry_run_is_not_a_commit() {
    let project = Project::new();
    let reads = ["git commit --help", "git commit -h", "git commit --dry-run"];
    assert_eq!(project.denied(&reads), Vec::<&str>::new());
    assert!(project.propose(COMMIT).denied());
}
