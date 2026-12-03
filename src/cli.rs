//! CLI wiring (genesis envelope, format autodetect, version-json).

use clap::{Parser, Subcommand};
use genesis::guide::{CliFormat, Output, OutputFormat, Verbosity};
use serde_json::json;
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
    use genesis::envelope::{Envelope, ErrorResult, RemediationEntry};
    let remediation = RemediationEntry {
        command: "heaven <command> --human".to_string(),
        description: "rerun with --human for a readable error line".to_string(),
    };
    let err = ErrorResult::new(
        "heaven-command-error",
        &e.to_string(),
        None,
        None,
        None,
        Vec::new(),
        vec![remediation],
    )
    .map_err(|reason| crate::HeavenError::Parse(reason.to_string()))?;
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

fn run_inner(cli: Cli) -> Result<i32, crate::HeavenError> {
    let format = cli.format.format();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let version = env!("CARGO_PKG_VERSION");
    let emit = |data: serde_json::Value,
                stdout: &mut std::io::Stdout,
                stderr: &mut std::io::Stderr|
     -> Result<(), crate::HeavenError> {
        Output::success(data)
            .emit(version, format, Verbosity::Normal, stdout, stderr)
            .map_err(crate::HeavenError::Io)
    };

    match cli.command {
        Command::Check { path, budget } => {
            let doc = load_net(&path)?;
            let static_findings = crate::checks::static_checks(&doc);
            // Malformed documents (dangling arcs) are not explored: ghost
            // places would enter markings.
            let has_dangling = static_findings
                .iter()
                .any(|f| f.kind == crate::checks::FindingKind::DanglingArc);
            let (outcome, reach_states, findings) = if has_dangling {
                ("skipped", 0, static_findings)
            } else {
                let report = crate::reach::explore(&doc, budget);
                let exhausted = report.outcome == crate::reach::Outcome::Exhausted;
                let outcome = if exhausted { "exhausted" } else { "unknown" };
                if exhausted {
                    let mut all = static_findings;
                    all.extend(report.findings);
                    all.extend(crate::retry::retry_loop_checks(&doc));
                    (outcome, report.states, all)
                } else {
                    // Honest UNKNOWN: exploration claims nothing, but static
                    // proved facts (e.g. forged evidence) stand regardless.
                    (outcome, report.states, static_findings)
                }
            };
            let exit = crate::checks::finding_exit(&findings);
            emit(
                json!({
                    "outcome": outcome,
                    "states": reach_states,
                    "budget": budget,
                    "token_ceiling": crate::reach::TOKEN_CEILING,
                    "findings": findings,
                }),
                &mut stdout,
                &mut stderr,
            )?;
            Ok(exit)
        }
        Command::Diagram { path, format } => {
            let doc = load_net(&path)?;
            let rendered = match format {
                Format::Dot => crate::diagram::render_dot(&doc),
                Format::Mermaid => crate::diagram::render_mermaid(&doc),
            };
            print!("{rendered}");
            Ok(0)
        }
        Command::Replay { path, path_log } => {
            let doc = load_net(&path)?;
            let text = std::fs::read_to_string(&path_log)?;
            let mut log = Vec::new();
            for (n, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                log.push(
                    serde_json::from_str::<crate::replay::ReplayEvent>(line).map_err(|e| {
                        crate::HeavenError::Parse(format!("log line {}: {e}", n + 1))
                    })?,
                );
            }
            let findings = crate::replay::replay(&doc, &log);
            let exit = crate::checks::finding_exit(&findings);
            emit(
                json!({ "events": log.len(), "findings": findings }),
                &mut stdout,
                &mut stderr,
            )?;
            Ok(exit)
        }
        Command::Merge { a, b, out } => {
            let doc_a = load_net(&a)?;
            let doc_b = load_net(&b)?;
            match crate::merge::merge(&doc_a, &doc_b) {
                Ok(glued) => {
                    let toml_text = toml::to_string(&glued)
                        .map_err(|e| crate::HeavenError::Parse(e.to_string()))?;
                    match &out {
                        Some(p) => std::fs::write(p, toml_text)?,
                        None => print!("{toml_text}"),
                    }
                    emit(
                        json!({
                            "name": glued.net.name,
                            "places": glued.place.len(),
                            "transitions": glued.transition.len(),
                            "written": out,
                        }),
                        &mut stdout,
                        &mut stderr,
                    )?;
                    Ok(0)
                }
                Err(conflicts) => {
                    let exit = crate::checks::finding_exit(&conflicts);
                    emit(json!({ "conflicts": conflicts }), &mut stdout, &mut stderr)?;
                    Ok(exit)
                }
            }
        }
        Command::Prob { path, budget } => {
            let doc = load_net(&path)?;
            let report = crate::prob::solve(&doc, budget);
            let outcome = match report.outcome {
                crate::prob::ProbOutcome::Solved => "solved",
                crate::prob::ProbOutcome::BudgetHit => "unknown",
            };
            let (probability, decimal) = match report.target_probability() {
                Some(p) => (Some(p.to_string()), p.to_decimal_string()),
                None => (None, None),
            };
            emit(
                json!({
                    "outcome": outcome,
                    "states": report.states,
                    "budget": budget,
                    "prob_edges": report.prob_edges,
                    "target": report.target,
                    "probability": probability,
                    "decimal": decimal,
                }),
                &mut stdout,
                &mut stderr,
            )?;
            Ok(0)
        }
        Command::Doctor => {
            let report = crate::doctor::run(std::path::Path::new("."));
            emit(
                serde_json::to_value(&report)
                    .map_err(|e| crate::HeavenError::Parse(format!("doctor report: {e}")))?,
                &mut stdout,
                &mut stderr,
            )?;
            Ok(i32::from(report.summary.fail > 0))
        }
    }
}
