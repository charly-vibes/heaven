//! Beads export freshness check.
//!
//! Purpose: verify the bd workspace's `issues.jsonl` exists, parses, and matches `bd list`.
//! Responsibilities: resolve the beads directory, validate JSONL rows, compare with bd.
//! Rationale: split from `doctor.rs` to keep that file under the size budget; the
//! public items are re-exported there so `heaven::doctor::...` paths are unchanged.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use genesis::doctor::DoctorCheck;
use genesis::suite_linter::{LintResult, Severity};

/// The resolved beads `issues.jsonl` exists, parses as JSONL, and matches `bd list`.
pub struct BeadsExport;

impl DoctorCheck for BeadsExport {
    fn name(&self) -> &'static str {
        "heaven.beads-export"
    }

    fn description(&self) -> &'static str {
        "Beads export freshness: issues.jsonl in the bd workspace parses and matches bd list"
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        self.run_with_env(repo_root, std::env::var_os("BEADS_DIR"))
    }
}

impl BeadsExport {
    /// [`DoctorCheck::run`] with `BEADS_DIR` injected instead of read from the process.
    pub fn run_with_env(
        &self,
        repo_root: &Path,
        beads_env: Option<OsString>,
    ) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let dir = beads_dir(repo_root, beads_env);
        let export = dir.join("issues.jsonl");
        let shown = export.display();
        if !export.is_file() {
            return Ok(vec![LintResult::with_fix(
                format!("{shown} not found (set BEADS_DIR to relocate the beads directory)"),
                Severity::Error,
                "bd export",
            )]);
        }
        let text = std::fs::read_to_string(&export)?;
        let export_rows = match export_row_count(&text, &shown.to_string()) {
            Ok(rows) => rows,
            Err(findings) => return Ok(findings),
        };
        if let Some(finding) = bd_mismatch_finding(export_rows, &dir, &shown.to_string()) {
            return Ok(vec![finding]);
        }
        Ok(vec![])
    }
}

/// The beads directory as `bd` resolves it: `BEADS_DIR` (relative values
/// against `repo_root`), else `<repo_root>/.beads`.
pub fn beads_dir(repo_root: &Path, beads_env: Option<OsString>) -> PathBuf {
    match beads_env.filter(|v| !v.is_empty()) {
        Some(v) => repo_root.join(v),
        None => repo_root.join(".beads"),
    }
}

/// Count non-empty JSONL rows with an `id`, or the error finding for the first bad line.
fn export_row_count(text: &str, shown: &str) -> Result<usize, Vec<LintResult>> {
    let mut rows = 0usize;
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed: serde_json::Result<serde_json::Value> = serde_json::from_str(line);
        match parsed {
            Ok(v) if v.get("id").is_some() => rows += 1,
            _ => {
                return Err(vec![LintResult::new(
                    format!("{} line {} is not a JSON object with an id", shown, i + 1),
                    Severity::Error,
                )]);
            }
        }
    }
    Ok(rows)
}

/// `bd list` row-count mismatch; `None` when bd is missing, errors, or unparsable.
fn bd_mismatch_finding(export_rows: usize, dir: &Path, shown: &str) -> Option<LintResult> {
    let output = Command::new("bd")
        .arg("list")
        .arg("--json")
        .env("BEADS_DIR", dir)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let list: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let bd_rows = list.as_array().map_or(0, |a| a.len());
    if bd_rows == export_rows {
        return None;
    }
    Some(LintResult::new(
        format!(
            "{} has {} rows but bd list reports {}",
            shown, export_rows, bd_rows
        ),
        Severity::Warning,
    ))
}
