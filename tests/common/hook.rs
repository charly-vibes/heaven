//! A temporary project gated by `heaven hook claude-code`.
//!
//! Purpose: drive the hook through the binary with captured payloads.
//! Responsibilities: a git repository, a net with its binding file, a state
//! directory, payload builders, and readers for the log and the trace.
//! Rationale: only the exchange with the harness is simulated; git, files,
//! and the process are real. Inherited git variables are dropped, since the
//! suite may itself run inside a git hook.

use super::cli::heaven;
use super::{expect_some, nets};
use assert_cmd::Command;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub const PRE: &str = include_str!("../fixtures/hook/pre.json");
pub const SUCCESS: &str = include_str!("../fixtures/hook/post_success.json");
pub const FAILURE: &str = include_str!("../fixtures/hook/post_failure.json");
pub const PIPED: &str = include_str!("../fixtures/hook/post_piped_failure.json");
pub const BACKGROUND: &str = include_str!("../fixtures/hook/post_background.json");

pub const TEST: &str = "cargo test";
pub const COMMIT: &str = "git commit -m x";

pub const BINDING: &str = r#"
net = "commit-gate.toml"
change = "edit"

[observe]
run_tests = ["cargo test"]

[guard]
commit = ["git commit"]
"#;

const GIT_VARIABLES: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// What the hook answered.
pub struct Reply {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Reply {
    /// Exit 0 and no output: the harness carries on as usual.
    pub fn silent(&self) -> bool {
        self.code == Some(0) && self.stdout.is_empty()
    }

    /// The JSON answer; null when nothing was printed.
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.stdout).unwrap_or_default()
    }

    pub fn denied(&self) -> bool {
        self.json()["hookSpecificOutput"]["permissionDecision"] == "deny"
    }

    /// The reason of a deny answer, or an empty string.
    pub fn deny_reason(&self) -> String {
        let answer = self.json();
        let reason = answer["hookSpecificOutput"]["permissionDecisionReason"].as_str();
        reason.unwrap_or_default().to_owned()
    }
}

/// `payload` with its command replaced.
pub fn with_command(mut payload: Value, command: &str) -> Value {
    payload["tool_input"]["command"] = json!(command);
    payload
}

pub struct Project {
    dir: TempDir,
}

impl Project {
    /// A repository with `src.txt` committed and `*.log` ignored.
    pub fn new() -> Self {
        let dir = done(tempfile::tempdir());
        let project = Project { dir };
        ["repo/sub", "hooks", "gate"]
            .iter()
            .for_each(|name| done(std::fs::create_dir_all(project.path(name))));
        project.put(("gate/commit-gate.toml", nets::COMMIT_GATE));
        project.put(("gate/binding.toml", BINDING));
        project.put(("repo/src.txt", "one"));
        project.put(("repo/.gitignore", "*.log\n"));
        project.init();
        project
    }

    fn init(&self) {
        let hooks = self.path("hooks");
        self.git(&["init", "-q"]);
        self.git(&["config", "user.name", "Test"]);
        self.git(&["config", "user.email", "test@example.com"]);
        self.git(&["config", "commit.gpgsign", "false"]);
        self.git(&["config", "core.hooksPath", &hooks.to_string_lossy()]);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "start"]);
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Writes a file, given as its name and text.
    pub fn put(&self, (name, text): (&str, &str)) {
        done(std::fs::write(self.path(name), text));
    }

    /// Runs git in the repository and returns its stdout.
    pub fn git(&self, args: &[&str]) -> String {
        let mut command = isolated(Command::new("git"));
        let done = command
            .arg("-C")
            .arg(self.path("repo"))
            .args(args)
            .assert()
            .success();
        String::from_utf8_lossy(&done.get_output().stdout).into_owned()
    }

    /// A captured payload placed in this repository.
    pub fn payload(&self, captured: &str) -> Value {
        let root = self.path("repo").to_string_lossy().into_owned();
        parsed(&captured.replace("@ROOT@", &root))
    }

    /// The hook command, before its input and any extra flags.
    pub fn hook(&self) -> Command {
        let mut command = isolated(heaven());
        command
            .env_remove("CLAUDE_PROJECT_DIR")
            .args(["hook", "claude-code", "--bind"])
            .arg(self.path("gate/binding.toml"));
        command
    }

    /// The hook command writing to this project's state directory.
    pub fn stateful(&self) -> Command {
        let mut command = self.hook();
        command.arg("--state-dir").arg(self.path("state"));
        command
    }

    pub fn send(&self, payload: &Value) -> Reply {
        answer(self.stateful(), &payload.to_string())
    }

    /// Sends a captured payload, given with the command to put in it.
    fn call(&self, (captured, command): (&str, &str)) -> Reply {
        self.send(&with_command(self.payload(captured), command))
    }

    pub fn propose(&self, command: &str) -> Reply {
        self.call((PRE, command))
    }

    pub fn succeed(&self, command: &str) -> Reply {
        self.call((SUCCESS, command))
    }

    /// The command failed with exit 1.
    pub fn fail(&self, command: &str) -> Reply {
        let captured = FAILURE.replace("Exit code 2", "Exit code 1");
        self.call((&captured, command))
    }

    /// Those of `commands` the hook denies.
    pub fn denied<'a>(&self, commands: &[&'a str]) -> Vec<&'a str> {
        let all = commands.iter().copied();
        all.filter(|c| self.propose(c).denied()).collect()
    }

    /// Those of `bindings` that do not exit 2 with the paired name on stderr.
    pub fn tolerated<'a>(&self, bindings: &[(&'a str, &str)]) -> Vec<&'a str> {
        let all = bindings.iter();
        all.filter(|case| !self.rejects(case))
            .map(|(name, _)| *name)
            .collect()
    }

    fn rejects(&self, (name, binding): &(&str, &str)) -> bool {
        self.put(("gate/binding.toml", binding));
        let reply = self.propose(COMMIT);
        reply.code == Some(2) && reply.stderr.contains(name)
    }

    /// The transitions in the session log, oldest first.
    pub fn logged(&self) -> Vec<String> {
        field(&self.events(), "transition")
    }

    pub fn events(&self) -> Vec<Value> {
        read_lines(&self.path("state/fixture-session.jsonl"))
    }

    /// The decisions in the trace, oldest first.
    pub fn decisions(&self) -> Vec<String> {
        let trace = read_lines(&self.path("state/fixture-session.decisions.jsonl"));
        field(&trace, "decision")
    }
}

/// Sends `input` to a prepared hook command.
pub fn answer(mut command: Command, input: &str) -> Reply {
    let output = done(command.write_stdin(input).output());
    Reply {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Shields a command from the caller's git environment and settings.
fn isolated(mut command: Command) -> Command {
    GIT_VARIABLES.iter().for_each(|name| {
        command.env_remove(name);
    });
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    command
}

/// The value of an I/O step the tests cannot do without.
fn done<T>(result: std::io::Result<T>) -> T {
    expect_some(result.ok(), "test I/O succeeds")
}

fn parsed(text: &str) -> Value {
    expect_some(serde_json::from_str(text).ok(), "valid JSON")
}

/// JSON lines of a file; none when it does not exist.
pub fn read_lines(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().map(parsed).collect()
}

fn field(records: &[Value], name: &str) -> Vec<String> {
    let texts = records.iter().map(|r| r[name].as_str());
    texts.map(|t| t.unwrap_or_default().to_owned()).collect()
}
