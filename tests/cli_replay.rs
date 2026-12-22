//! End-to-end CLI tests: replay logs and merge writes.

mod common;

use common::cli::{Fixture, sandbox, write_log, write_net};
use common::nets;
use predicates::str::contains;

fn heaven() -> assert_cmd::Command {
    common::cli::heaven()
}

/// Captures the raw stdout of an `Assert` as a lossy UTF-8 string.
fn stdout_of(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stdout).into_owned()
}

/// The JSONL line for a det event with a reported exit.
fn det_line(transition: &str, exit: u32) -> String {
    format!("{{\"transition\":\"{transition}\",\"exit\":{exit}}}")
}

/// The JSONL line for a sem event vouched by an actor.
fn sem_line(transition: &str, actor: &str) -> String {
    format!("{{\"transition\":\"{transition}\",\"actor\":\"{actor}\"}}")
}

#[test]
fn replay_valid_log_exit_zero() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let log = write_log(&sb, &[det_line("go", 0), det_line("finish", 0)]);
    let out = heaven()
        .arg("--json")
        .args(["replay", &net, &log])
        .assert()
        .success();
    let stdout = stdout_of(&out);
    out.stdout(contains("\"ok\":true"));
    assert!(stdout.contains("\"ok\":true"), "valid replay: {stdout}");
    assert!(stdout.contains("\"outcome\":\"replayed\""), "{stdout}");
}

#[test]
fn replay_forged_completion_exit_three() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let log = write_log(&sb, &[det_line("finish", 0)]);
    let out = heaven()
        .arg("--json")
        .args(["replay", &net, &log])
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    out.stdout(contains("replay-mismatch"));
    assert!(
        stdout.contains("replay-mismatch"),
        "forged completion refused: {stdout}"
    );
}

#[test]
fn replay_det_exit_lie() {
    // A det event reporting a wrong exit is a ReplayMismatch witnessing the
    // expected and the reported exit.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let log = write_log(&sb, &[det_line("go", 1)]);
    let out = heaven()
        .arg("--json")
        .args(["replay", &net, &log])
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    out.stdout(contains("replay-mismatch"))
        .stdout(contains("expects exit Some(0)"))
        .stdout(contains("Some(1)"));
    assert!(
        stdout.contains("replay-mismatch")
            && stdout.contains("expects exit Some(0)")
            && stdout.contains("Some(1)"),
        "exit lie witnessed: {stdout}"
    );
}

#[test]
fn replay_self_approval_refused() {
    // A sem event vouched by an actor outside the declared judges is a
    // ReplayMismatch naming the actor and the judges.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "review.toml",
            content: nets::SEM_REVIEW,
        },
    );
    let log = write_log(&sb, &[sem_line("approve", "author")]);
    let out = heaven()
        .arg("--json")
        .args(["replay", &net, &log])
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    out.stdout(contains("replay-mismatch"))
        .stdout(contains("author"))
        .stdout(contains("human-reviewer"));
    assert!(
        stdout.contains("replay-mismatch")
            && stdout.contains("author")
            && stdout.contains("human-reviewer"),
        "self-approval witnessed: {stdout}"
    );
}

#[test]
fn merge_via_cli_writes_glued_net() {
    let sb = sandbox();
    let a = write_net(
        &sb,
        Fixture {
            name: "a.toml",
            content: nets::CLI_MERGE_AUTHOR,
        },
    );
    let b = write_net(
        &sb,
        Fixture {
            name: "b.toml",
            content: nets::CLI_MERGE_REVIEWER,
        },
    );
    let out_path = sb.path().join("glued.toml");
    let out = heaven()
        .arg("--json")
        .args(["merge", &a, &b, "--out"])
        .arg(&out_path)
        .assert()
        .success();
    let stdout = stdout_of(&out);
    out.stdout(contains("author+reviewer"));
    assert!(
        stdout.contains("author+reviewer"),
        "glue reported on stdout: {stdout}"
    );
    let glued = std::fs::read_to_string(&out_path).expect("glued net written");
    assert!(glued.contains("author+reviewer"));
    assert!(glued.contains("fixed"));
}

#[test]
fn merge_undeclared_seam_refused() {
    // Same-named places without compatible declared ports: MergeConflict,
    // exit 3, and no glued output is produced.
    let sb = sandbox();
    let a = write_net(
        &sb,
        Fixture {
            name: "a.toml",
            content: nets::CLI_MERGE_AUTHOR,
        },
    );
    let b = write_net(
        &sb,
        Fixture {
            name: "b.toml",
            content: nets::CLI_CLASHER,
        },
    );
    let out_path = sb.path().join("glued.toml");
    let out = heaven()
        .arg("--json")
        .args(["merge", &a, &b, "--out"])
        .arg(&out_path)
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    out.stdout(contains("merge-conflict"));
    assert!(
        stdout.contains("merge-conflict"),
        "conflict reported: {stdout}"
    );
    assert!(
        !out_path.exists(),
        "a refused merge must not produce output"
    );
}

/// Stdout of `heaven --json replay` on a `(net, log)` pair of checked-in
/// fixtures, asserting the refusal exit code 3.
fn replay_refused(fixtures: (&str, &str)) -> String {
    let (net, log) = fixtures;
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/nets/");
    let mut cmd = heaven();
    cmd.arg("--json")
        .args(["replay", &format!("{dir}{net}"), &format!("{dir}{log}")]);
    stdout_of(&cmd.assert().code(3))
}

#[test]
fn replay_forged_evidence_net_skipped_exit_three() {
    // A judge-vouched event on a net whose sem transition mints evidence:
    // replay refuses the net itself, before reading any event.
    let stdout = replay_refused(("forged_replay.toml", "forged.jsonl"));
    assert!(stdout.contains("\"outcome\":\"skipped\""), "{stdout}");
    assert!(stdout.contains("forged-evidence"), "{stdout}");
    assert!(stdout.contains("\"events\":0"), "{stdout}");
}

#[test]
fn replay_witness_cites_one_based_log_line() {
    // Line 3 is blank and line 4 names an unknown transition: the witness
    // cites the physical line, the numbering parse errors already use.
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let lines = [
        det_line("go", 0),
        det_line("finish", 0),
        String::new(),
        "{\"transition\":\"nope\"}".to_string(),
    ];
    let log = write_log(&sb, &lines);
    let out = heaven()
        .arg("--json")
        .args(["replay", &net, &log])
        .assert()
        .code(3);
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("log line 4: unknown transition `nope`"),
        "{stdout}"
    );
}

/// Exit code of `heaven replay` for `net` with a one-event `go` log.
fn replay_exit(net: &str, extra: &[&str]) -> i32 {
    let sb = sandbox();
    let path = write_net(
        &sb,
        Fixture {
            name: "net.toml",
            content: net,
        },
    );
    let log = write_log(&sb, &[det_line("go", 0)]);
    let out = heaven().args(["replay", &path, &log]).args(extra).assert();
    out.get_output().status.code().unwrap_or(-1)
}

#[test]
fn replay_require_terminal_gates_unfinished_logs() {
    assert_eq!(
        replay_exit(nets::CLEAN, &[]),
        0,
        "prefix logs pass by default"
    );
    assert_eq!(
        replay_exit(nets::CLEAN, &["--require-terminal"]),
        3,
        "log ends outside the declared terminal"
    );
}

#[test]
fn replay_require_terminal_without_declared_terminal_is_usage_error() {
    assert_eq!(replay_exit(nets::DEADLOCK, &["--require-terminal"]), 2);
}
