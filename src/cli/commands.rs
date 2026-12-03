//! Per-subcommand execution: each helper returns the process exit code.

use serde_json::json;

use super::{Emitter, Format, load_net};

pub(super) fn check(emit: &Emitter, path: &str, budget: usize) -> Result<i32, crate::HeavenError> {
    let doc = load_net(path)?;
    let static_findings = crate::checks::static_checks(&doc);
    let (outcome, reach_states, findings) = explore_or_skip(&doc, budget, static_findings);
    let exit = crate::checks::finding_exit(&findings);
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
    let has_dangling = static_findings
        .iter()
        .any(|f| f.kind == crate::checks::FindingKind::DanglingArc);
    if has_dangling {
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
    };
    print!("{rendered}");
    Ok(0)
}

pub(super) fn replay(
    emit: &Emitter,
    path: &str,
    path_log: &str,
) -> Result<i32, crate::HeavenError> {
    let doc = load_net(path)?;
    let log = read_log(path_log)?;
    let findings = crate::replay::replay(&doc, &log);
    let exit = crate::checks::finding_exit(&findings);
    emit.emit(json!({ "events": log.len(), "findings": findings }))?;
    Ok(exit)
}

/// Parse the JSONL firing log, quoting the 1-based offending line.
fn read_log(path_log: &str) -> Result<Vec<crate::replay::ReplayEvent>, crate::HeavenError> {
    let text = std::fs::read_to_string(path_log)?;
    let mut log = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        log.push(
            serde_json::from_str::<crate::replay::ReplayEvent>(line)
                .map_err(|e| crate::HeavenError::Parse(format!("log line {}: {e}", n + 1)))?,
        );
    }
    Ok(log)
}

/// Arguments of the `merge` subcommand (bundled to bound parameters).
pub(super) struct MergeArgs<'a> {
    pub a: &'a str,
    pub b: &'a str,
    pub out: Option<&'a String>,
}

pub(super) fn merge(emit: &Emitter, args: MergeArgs<'_>) -> Result<i32, crate::HeavenError> {
    let doc_a = load_net(args.a)?;
    let doc_b = load_net(args.b)?;
    let glued = match crate::merge::merge(&doc_a, &doc_b) {
        Ok(glued) => glued,
        Err(conflicts) => {
            let exit = crate::checks::finding_exit(&conflicts);
            emit.emit(json!({ "conflicts": conflicts }))?;
            return Ok(exit);
        }
    };
    write_glued(&glued, args.out)?;
    emit.emit(json!({
        "name": glued.net.name,
        "places": glued.place.len(),
        "transitions": glued.transition.len(),
        "written": args.out,
    }))?;
    Ok(0)
}

/// Write the glued net to `out`, or stdout when absent.
fn write_glued(
    glued: &crate::model::NetDoc,
    out: Option<&String>,
) -> Result<(), crate::HeavenError> {
    let toml_text = toml::to_string(glued).map_err(|e| crate::HeavenError::Parse(e.to_string()))?;
    match out {
        Some(p) => std::fs::write(p, toml_text)?,
        None => print!("{toml_text}"),
    }
    Ok(())
}

pub(super) fn prob(emit: &Emitter, path: &str, budget: usize) -> Result<i32, crate::HeavenError> {
    let doc = load_net(path)?;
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
    Ok(0)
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
        .map_err(|e| crate::HeavenError::Parse(format!("doctor report: {e}")))?;
    emit.emit(value)?;
    Ok(i32::from(report.summary.fail > 0))
}
