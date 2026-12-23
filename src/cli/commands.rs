//! Per-subcommand execution: each helper returns the process exit code.

use serde_json::json;

use super::load::{dangling_of, has_dangling, load_checked_net, load_net};
use super::{Emitter, Format};

/// Arguments of `check` and `prob` (bundled to bound parameters).
pub(super) struct BoundedArgs<'a> {
    pub path: &'a str,
    pub budget: usize,
    pub fail_on_unknown: bool,
}

/// `--fail-on-unknown`: an undecided (`unknown`) outcome exits 5 instead of 0.
fn gate_unknown(exit: i32, outcome: &str, args: &BoundedArgs<'_>) -> i32 {
    if args.fail_on_unknown && outcome == "unknown" && exit == 0 {
        5
    } else {
        exit
    }
}

pub(super) fn check(emit: &Emitter, args: BoundedArgs<'_>) -> Result<i32, crate::HeavenError> {
    let budget = args.budget;
    let (doc, static_findings) = load_checked_net(args.path)?;
    let (outcome, reach_states, findings) = explore_or_skip(&doc, budget, static_findings);
    let exit = gate_unknown(crate::checks::finding_exit(&findings), outcome, &args);
    emit.emit(json!({
        "outcome": outcome,
        "states": reach_states,
        "budget": budget,
        "token_ceiling": crate::reach::TOKEN_CEILING,
        "findings": findings,
    }))?;
    Ok(exit)
}

/// Explore the state space unless the document is malformed (dangling arcs:
/// ghost places would enter markings); UNKNOWN keeps only static proved facts.
fn explore_or_skip(
    doc: &crate::model::NetDoc,
    budget: usize,
    static_findings: Vec<crate::checks::Finding>,
) -> (&'static str, usize, Vec<crate::checks::Finding>) {
    if has_dangling(&static_findings) {
        return ("skipped", 0, static_findings);
    }
    let report = crate::reach::explore(doc, budget);
    if report.outcome != crate::reach::Outcome::Exhausted {
        return ("unknown", report.states, static_findings);
    }
    let mut findings = static_findings;
    findings.extend(report.findings);
    findings.extend(crate::retry::retry_loop_checks(doc));
    ("exhausted", report.states, findings)
}

pub(super) fn diagram(path: &str, format: Format) -> Result<i32, crate::HeavenError> {
    let doc = load_net(path)?;
    let rendered = match format {
        Format::Dot => crate::diagram::render_dot(&doc),
        Format::Mermaid => crate::diagram::render_mermaid(&doc),
        Format::Pnml => crate::pnml::export_pnml(&doc),
    };
    print!("{rendered}");
    Ok(0)
}

/// Arguments of the `replay` subcommand (bundled to bound parameters).
pub(super) struct ReplayArgs<'a> {
    pub path: &'a str,
    pub path_log: &'a str,
    pub require_terminal: bool,
}

pub(super) fn replay(emit: &Emitter, args: ReplayArgs<'_>) -> Result<i32, crate::HeavenError> {
    let (doc, static_findings) = load_checked_net(args.path)?;
    if static_findings.iter().any(blocks_replay) {
        return report_replay(emit, ReplayReport::new("skipped", 0, &static_findings));
    }
    if args.require_terminal && doc.net.terminal.is_empty() {
        return Err(crate::HeavenError::Parse(
            "--require-terminal needs a declared terminal".into(),
        ));
    }
    let (log, lines) = read_log(args.path_log)?;
    let opts = crate::replay::ReplayOptions {
        lines: Some(&lines),
        require_terminal: args.require_terminal,
    };
    let findings = crate::replay::replay_with(&doc, &log, &opts);
    report_replay(emit, ReplayReport::new("replayed", log.len(), &findings))
}

/// A log cannot conform to a net with a violation (3) or malformed (4) fact.
fn blocks_replay(finding: &crate::checks::Finding) -> bool {
    matches!(finding.kind.class(), 3 | 4)
}

/// The replay envelope body (bundled to bound parameters).
struct ReplayReport<'a> {
    outcome: &'a str,
    events: usize,
    findings: &'a [crate::checks::Finding],
}

impl<'a> ReplayReport<'a> {
    fn new(outcome: &'a str, events: usize, findings: &'a [crate::checks::Finding]) -> Self {
        Self {
            outcome,
            events,
            findings,
        }
    }
}

fn report_replay(emit: &Emitter, report: ReplayReport<'_>) -> Result<i32, crate::HeavenError> {
    let (outcome, events, findings) = (report.outcome, report.events, report.findings);
    emit.emit(json!({ "outcome": outcome, "events": events, "findings": findings }))?;
    Ok(crate::checks::finding_exit(findings))
}

/// Parse the JSONL firing log, quoting the 1-based offending line; returns
/// the events with the 1-based physical line of each.
pub(super) fn read_log(
    path_log: &str,
) -> Result<(Vec<crate::replay::ReplayEvent>, Vec<usize>), crate::HeavenError> {
    let text = std::fs::read_to_string(path_log)?;
    let mut log = Vec::new();
    let mut lines = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        lines.push(n + 1);
        log.push(
            serde_json::from_str::<crate::replay::ReplayEvent>(line)
                .map_err(|e| crate::HeavenError::Parse(format!("log line {}: {e}", n + 1)))?,
        );
    }
    Ok((log, lines))
}

/// Arguments of the `merge` subcommand (bundled to bound parameters).
pub(super) struct MergeArgs<'a> {
    pub a: &'a str,
    pub b: &'a str,
    pub out: Option<&'a String>,
}

pub(super) fn merge(emit: &Emitter, args: MergeArgs<'_>) -> Result<i32, crate::HeavenError> {
    let (doc_a, found_a) = load_checked_net(args.a)?;
    let (doc_b, found_b) = load_checked_net(args.b)?;
    let dangling = dangling_of(&[found_a, found_b].concat());
    if !dangling.is_empty() {
        emit.emit(json!({ "outcome": "skipped", "findings": dangling }))?;
        return Ok(crate::checks::finding_exit(&dangling));
    }
    glue(emit, [&doc_a, &doc_b], args.out)
}

/// Glue two checked inputs and write or print the result.
fn glue(
    emit: &Emitter,
    docs: [&crate::model::NetDoc; 2],
    out: Option<&String>,
) -> Result<i32, crate::HeavenError> {
    let glued = match crate::merge::merge(docs[0], docs[1]) {
        Ok(glued) => glued,
        Err(conflicts) => {
            let exit = crate::checks::finding_exit(&conflicts);
            emit.emit(json!({ "conflicts": conflicts }))?;
            return Ok(exit);
        }
    };
    write_glued(&glued, out)?;
    emit.emit(json!({
        "name": glued.net.name,
        "places": glued.place.len(),
        "transitions": glued.transition.len(),
        "written": out,
    }))?;
    Ok(0)
}

/// Write the glued net to `out`, or stdout when absent.
fn write_glued(
    glued: &crate::model::NetDoc,
    out: Option<&String>,
) -> Result<(), crate::HeavenError> {
    let toml_text =
        toml::to_string(glued).map_err(|e| crate::HeavenError::Serialize(e.to_string()))?;
    match out {
        Some(p) => std::fs::write(p, toml_text)?,
        None => print!("{toml_text}"),
    }
    Ok(())
}

pub(super) fn prob(emit: &Emitter, args: BoundedArgs<'_>) -> Result<i32, crate::HeavenError> {
    let budget = args.budget;
    let (doc, static_findings) = load_checked_net(args.path)?;
    if has_dangling(&static_findings) {
        return prob_skipped(emit, budget, &dangling_of(&static_findings));
    }
    let report = crate::prob::solve(&doc, budget);
    let outcome = match report.outcome {
        crate::prob::ProbOutcome::Solved => "solved",
        crate::prob::ProbOutcome::BudgetHit => "unknown",
    };
    let (probability, decimal) = probability_fields(&report);
    emit.emit(json!({
        "outcome": outcome,
        "states": report.states,
        "budget": budget,
        "prob_edges": report.prob_edges,
        "target": report.target,
        "probability": probability,
        "decimal": decimal,
    }))?;
    Ok(gate_unknown(0, outcome, &args))
}

/// A malformed net gets no probability: report the findings, exit 4.
fn prob_skipped(
    emit: &Emitter,
    budget: usize,
    findings: &[crate::checks::Finding],
) -> Result<i32, crate::HeavenError> {
    emit.emit(json!({
        "outcome": "skipped",
        "states": 0,
        "budget": budget,
        "prob_edges": 0,
        "target": null,
        "probability": null,
        "decimal": null,
        "findings": findings,
    }))?;
    Ok(crate::checks::finding_exit(findings))
}

/// Human and exact decimal rendering of the terminal probability.
fn probability_fields(report: &crate::prob::ProbReport) -> (Option<String>, Option<String>) {
    match report.target_probability() {
        Some(p) => (Some(p.to_string()), p.to_decimal_string()),
        None => (None, None),
    }
}

pub(super) fn doctor(emit: &Emitter) -> Result<i32, crate::HeavenError> {
    let report = crate::doctor::run(std::path::Path::new("."));
    let value = serde_json::to_value(&report)
        .map_err(|e| crate::HeavenError::Serialize(format!("doctor report: {e}")))?;
    emit.emit(value)?;
    Ok(i32::from(report.summary.fail > 0))
}
