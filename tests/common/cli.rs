//! CLI-facing helpers: binary invocation, sandbox dirs, fixture files.
//!
//! Split from [`super`] so each file stays under the pretender per-file
//! unit budget; kernel-side tests do not compile these.

use super::expect_some;
use assert_cmd::Command;

/// Unwraps the `heaven` binary path for `assert_cmd` runs.
pub fn heaven() -> Command {
    expect_some(Command::cargo_bin("heaven").ok(), "heaven binary")
}

/// A self-deleting temporary directory for CLI fixture files.
pub fn sandbox() -> tempfile::TempDir {
    expect_some(tempfile::tempdir().ok(), "tempdir")
}

/// A named fixture file body handed to [`write_net`]/[`write_log`] (bundling
/// path and content keeps every helper at two parameters). Construct with a
/// struct literal: `Fixture { name: "ok.toml", content: nets::CLEAN }`.
pub struct Fixture<'a> {
    pub name: &'a str,
    pub content: &'a str,
}

/// Writes a fixture file into the sandbox and returns its path as a UTF-8 string.
pub fn write_net(dir: &tempfile::TempDir, fixture: Fixture) -> String {
    let path = dir.path().join(fixture.name);
    expect_some(
        std::fs::write(&path, fixture.content).ok(),
        "write fixture file",
    );
    path.to_string_lossy().into_owned()
}

/// Writes a JSONL log of one-line events and returns its path string.
pub fn write_log(dir: &tempfile::TempDir, lines: &[String]) -> String {
    let body = format!("{}\n", lines.join("\n"));
    write_net(
        dir,
        Fixture {
            name: "log.jsonl",
            content: &body,
        },
    )
}
