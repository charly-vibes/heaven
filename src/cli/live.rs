//! Commands that gate a running agent: `gate` and `hook`.
//!
//! Purpose: connect stdin, stdout, and exit codes to `crate::gate` and
//! `crate::hook`.
//! Responsibilities: declare both subcommands, read the one JSON input each
//! takes, and report the result in the form its caller reads.
//! Rationale: a harness reads a hook's stdout as its answer, so `hook` errors
//! go to stderr in every output mode instead of through the shared error
//! envelope, which would let the blocked command run.

use super::Emitter;
use super::commands::read_log;
use super::load::load_net;
use crate::HeavenError;
use crate::gate::{History, Phase, Request, decide_after};
use crate::hook::HookArgs;
use crate::replay::ReplayEvent;
use clap::Subcommand;
use serde_json::json;
use std::io::{Read as _, Write as _};
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum LiveCommand {
    /// Decide one event, read as JSON from stdin, against a net and a log.
    /// Never writes the log. Exits 0 on allow, 3 on deny or halted, and 5
    /// when a judge must vouch.
    Gate {
        /// Net document (TOML).
        path: String,
        /// Firing log so far (JSONL, one {transition, exit, actor} per line).
        path_log: String,
        /// Whether the event is proposed (pre) or completed (post).
        #[arg(long, value_enum)]
        phase: Phase,
    },
    /// Answer one hook call of an agent harness, read as JSON from stdin.
    /// Prints nothing when it has no objection; an error exits 2, which
    /// blocks the call.
    Hook {
        /// Harness whose hook format is spoken.
        #[arg(value_enum)]
        harness: Harness,
        /// Binding file (TOML) mapping the net's transitions to commands.
        #[arg(long)]
        bind: PathBuf,
        /// Directory of the session logs (default: the user state directory).
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Record what would be denied without denying it.
        #[arg(long)]
        audit: bool,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Harness {
    ClaudeCode,
}

pub(super) fn run(emit: &Emitter, command: LiveCommand) -> Result<i32, HeavenError> {
    match command {
        LiveCommand::Gate {
            path,
            path_log,
            phase,
        } => gate(emit, [&path, &path_log], phase),
        LiveCommand::Hook {
            harness: Harness::ClaudeCode,
            bind,
            state_dir,
            audit,
        } => Ok(hook(&HookArgs {
            bind: &bind,
            state_dir: state_dir.as_deref(),
            audit,
        })),
    }
}

fn gate(emit: &Emitter, paths: [&str; 2], phase: Phase) -> Result<i32, HeavenError> {
    let doc = load_net(paths[0])?;
    let (log, lines) = read_log(paths[1])?;
    let event: ReplayEvent = serde_json::from_str(&read_stdin()?)
        .map_err(|e| HeavenError::Parse(format!("event on stdin: {e}")))?;
    let history = History {
        events: &log,
        lines: Some(&lines),
    };
    let request = Request {
        phase,
        event: &event,
    };
    let decision = decide_after(&doc, &history, &request);
    emit.emit(json!({
        "decision": decision.decision,
        "reason": decision.reason,
        "judges": decision.judges,
        "phase": phase,
        "transition": event.transition,
        "events": log.len(),
    }))?;
    Ok(decision.decision.exit())
}

/// Exit code of one hook call; its error is reported here, on stderr only.
fn hook(args: &HookArgs<'_>) -> i32 {
    match answer_hook(args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("heaven hook: {e}");
            2
        }
    }
}

fn answer_hook(args: &HookArgs<'_>) -> Result<(), HeavenError> {
    if let Some(answer) = crate::hook::run(args, &read_stdin()?)? {
        writeln!(std::io::stdout(), "{answer}")?;
    }
    Ok(())
}

fn read_stdin() -> Result<String, HeavenError> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    Ok(text)
}
