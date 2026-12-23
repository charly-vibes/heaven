//! CLI wiring (genesis envelope, format autodetect, version-json).

mod commands;
mod live;
mod load;

use clap::{Parser, Subcommand};
use genesis::guide::{CliFormat, Output, OutputFormat, Verbosity};
use std::io::Write as _;

#[derive(Parser)]
#[command(
    name = "heaven",
    version,
    about = "SkillNet — model agent skills as typed Petri nets"
)]
pub struct Cli {
    #[command(flatten)]
    pub format: CliFormat,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Parse, run static checks, and explore the state space within bounds.
    /// Budget exhaustion reports UNKNOWN with exit 0 — never a clean pass.
    Check {
        /// Net document (TOML).
        path: String,
        /// State-space budget (states).
        #[arg(long, default_value_t = 100_000)]
        budget: usize,
        /// Exit 5 instead of 0 when the outcome is `unknown`.
        #[arg(long)]
        fail_on_unknown: bool,
    },
    /// Render the net (read-only; a render is never a finding).
    Diagram {
        path: String,
        /// Output format.
        #[arg(long, value_enum, default_value_t = Format::Dot)]
        format: Format,
    },
    /// Validate an agent firing log against the net (the runtime gate).
    Replay {
        /// Net document (TOML).
        path: String,
        /// Firing log (JSONL, one {transition, exit, actor} per line).
        path_log: String,
        /// Exit 3 when the log ends outside every declared terminal.
        #[arg(long)]
        require_terminal: bool,
    },
    #[command(flatten)]
    Live(live::LiveCommand),
    /// Glue two nets along shared declared ports.
    Merge {
        /// First net document (TOML).
        a: String,
        /// Second net document (TOML).
        b: String,
        /// Write the glued net to this path instead of stdout.
        #[arg(long)]
        out: Option<String>,
    },
    /// Stochastic reachability: exact probability of ever marking each
    /// declared terminal under declared p (prob transitions; others p = 1).
    /// A bounded run that cannot decide reports UNKNOWN with exit 0 —
    /// never a number.
    Prob {
        /// Net document (TOML).
        path: String,
        /// State budget for the Markov-chain exploration (states).
        #[arg(long, default_value_t = crate::prob::STATE_BUDGET)]
        budget: usize,
        /// Exit 5 instead of 0 when the outcome is `unknown`.
        #[arg(long)]
        fail_on_unknown: bool,
    },
    /// Run doctor checks.
    Doctor,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Format {
    Dot,
    Mermaid,
    /// PNML XML export (one-way; no import path).
    Pnml,
}

pub fn run(cli: Cli) -> Result<i32, crate::HeavenError> {
    let format = cli.format.format();
    match run_inner(cli) {
        Ok(code) => Ok(code),
        Err(e) => {
            if format == OutputFormat::Json {
                emit_error_envelope(&e)?;
            } else {
                eprintln!("heaven: {e}");
            }
            Ok(2)
        }
    }
}

/// Error envelope for piped agents: never a bare stderr line in JSON mode.
fn emit_error_envelope(e: &crate::HeavenError) -> Result<(), crate::HeavenError> {
    use genesis::envelope::Envelope;
    let err = command_error(e)?;
    let envelope = Envelope::error(
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION"),
        err,
        Vec::new(),
    );
    let json = serde_json::to_string(&envelope)
        .map_err(|e| crate::HeavenError::Serialize(e.to_string()))?;
    writeln!(std::io::stdout(), "{json}")?;
    Ok(())
}

/// The single-error body of the error envelope.
fn command_error(
    e: &crate::HeavenError,
) -> Result<genesis::envelope::ErrorResult, crate::HeavenError> {
    use genesis::envelope::{ErrorResult, RemediationEntry};
    let remediation = RemediationEntry {
        command: "heaven <command> --human".to_string(),
        description: "rerun with --human for a readable error line".to_string(),
    };
    ErrorResult::new(
        "heaven-command-error",
        &e.to_string(),
        None,
        None,
        None,
        Vec::new(),
        vec![remediation],
    )
    .map_err(|reason| crate::HeavenError::Serialize(reason.to_string()))
}

/// Shared JSON envelope emitter handed to every subcommand.
struct Emitter {
    format: OutputFormat,
}

impl Emitter {
    fn emit(&self, data: serde_json::Value) -> Result<(), crate::HeavenError> {
        let mut stdout = std::io::stdout();
        let mut stderr = std::io::stderr();
        Output::success(data)
            .emit(
                env!("CARGO_PKG_VERSION"),
                self.format,
                Verbosity::Normal,
                &mut stdout,
                &mut stderr,
            )
            .map_err(crate::HeavenError::Io)
    }
}

fn run_inner(cli: Cli) -> Result<i32, crate::HeavenError> {
    let format = cli.format.format();
    let emit = Emitter { format };
    match cli.command {
        Command::Check {
            path,
            budget,
            fail_on_unknown,
        } => commands::check(&emit, bounded(&path, budget, fail_on_unknown)),
        Command::Diagram { path, format } => commands::diagram(&path, format),
        Command::Replay {
            path,
            path_log,
            require_terminal,
        } => commands::replay(&emit, replay_args(&path, &path_log, require_terminal)),
        Command::Live(command) => live::run(&emit, command),
        Command::Merge { a, b, out } => commands::merge(&emit, merge_args(&a, &b, out.as_ref())),
        Command::Prob {
            path,
            budget,
            fail_on_unknown,
        } => commands::prob(&emit, bounded(&path, budget, fail_on_unknown)),
        Command::Doctor => commands::doctor(&emit),
    }
}

/// Bundle the arguments shared by the bounded commands `check` and `prob`.
fn bounded(path: &str, budget: usize, fail_on_unknown: bool) -> commands::BoundedArgs<'_> {
    commands::BoundedArgs {
        path,
        budget,
        fail_on_unknown,
    }
}

/// Bundle the `replay` arguments.
fn replay_args<'a>(
    path: &'a str,
    path_log: &'a str,
    require_terminal: bool,
) -> commands::ReplayArgs<'a> {
    commands::ReplayArgs {
        path,
        path_log,
        require_terminal,
    }
}

/// Bundle the `merge` arguments.
fn merge_args<'a>(a: &'a str, b: &'a str, out: Option<&'a String>) -> commands::MergeArgs<'a> {
    commands::MergeArgs { a, b, out }
}
