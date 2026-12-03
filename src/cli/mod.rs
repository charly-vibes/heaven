//! CLI wiring (genesis envelope, format autodetect, version-json).

mod commands;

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
    },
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
    },
    /// Run doctor checks.
    Doctor,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Format {
    Dot,
    Mermaid,
}

fn load_net(path: &str) -> Result<crate::model::NetDoc, crate::HeavenError> {
    let text = std::fs::read_to_string(path)?;
    crate::model::NetDoc::parse(&text)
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
    let json =
        serde_json::to_string(&envelope).map_err(|e| crate::HeavenError::Parse(e.to_string()))?;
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
    .map_err(|reason| crate::HeavenError::Parse(reason.to_string()))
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
    let emit = Emitter {
        format: cli.format.format(),
    };
    match cli.command {
        Command::Check { path, budget } => commands::check(&emit, &path, budget),
        Command::Diagram { path, format } => commands::diagram(&path, format),
        Command::Replay { path, path_log } => commands::replay(&emit, &path, &path_log),
        Command::Merge { a, b, out } => commands::merge(
            &emit,
            commands::MergeArgs {
                a: &a,
                b: &b,
                out: out.as_ref(),
            },
        ),
        Command::Prob { path, budget } => commands::prob(&emit, &path, budget),
        Command::Doctor => commands::doctor(&emit),
    }
}
