//! Heaven's doctor checks, registered with the genesis doctor framework.
//!
//! Each check implements [`genesis::doctor::DoctorCheck`] following the
//! framework's registration pattern (see genesis-vibes
//! `artifact_contract/wiring.rs`): an empty `Vec<LintResult>` is a pass, a
//! `Severity::Warning` finding is a warn, a `Severity::Error` finding is a
//! fail. Checks are read-only over `repo_root`.

use std::path::Path;
use std::process::Command;

use genesis::doctor::DoctorCheck;
use genesis::suite_linter::{LintResult, Severity};

// ── beads export freshness ────────────────────────────────────────────

/// `.beads/issues.jsonl` exists, parses as JSONL, and matches `bd list`.
pub struct BeadsExport;

impl DoctorCheck for BeadsExport {
    fn name(&self) -> &'static str {
        "heaven.beads-export"
    }

    fn description(&self) -> &'static str {
        "Beads export freshness: .beads/issues.jsonl parses and matches bd list"
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let export = repo_root.join(".beads/issues.jsonl");
        if !export.is_file() {
            return Ok(vec![LintResult::with_fix(
                ".beads/issues.jsonl not found",
                Severity::Error,
                "bd export",
            )]);
        }

        let text = std::fs::read_to_string(&export)?;
        let mut export_rows = 0usize;
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let parsed: serde_json::Result<serde_json::Value> = serde_json::from_str(line);
            match parsed {
                Ok(v) if v.get("id").is_some() => export_rows += 1,
                _ => {
                    return Ok(vec![LintResult::new(
                        format!(
                            ".beads/issues.jsonl line {} is not a JSON object with an id",
                            i + 1
                        ),
                        Severity::Error,
                    )]);
                }
            }
        }

        // Count comparison only when bd itself succeeds; a missing or
        // erroring bd (or a non-repo tempdir) is not a heaven finding.
        if let Ok(output) = Command::new("bd").arg("list").arg("--json").output()
            && output.status.success()
            && let Ok(list) = serde_json::from_slice::<serde_json::Value>(&output.stdout)
        {
            let bd_rows = list.as_array().map_or(0, |a| a.len());
            if bd_rows != export_rows {
                return Ok(vec![LintResult::new(
                    format!(
                        ".beads/issues.jsonl has {} rows but bd list reports {}",
                        export_rows, bd_rows
                    ),
                    Severity::Warning,
                )]);
            }
        }

        Ok(vec![])
    }
}

// ── espectacular config ───────────────────────────────────────────────

/// `.espectacular/config.toml` exists, parses, and has non-empty `[runners]`.
pub struct EspectacularConfig;

impl DoctorCheck for EspectacularConfig {
    fn name(&self) -> &'static str {
        "heaven.espectacular-config"
    }

    fn description(&self) -> &'static str {
        "Espectacular config presence: .espectacular/config.toml with non-empty [runners]"
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let config = repo_root.join(".espectacular/config.toml");
        if !config.is_file() {
            return Ok(vec![LintResult::with_fix(
                ".espectacular/config.toml not found",
                Severity::Error,
                "espectacular init",
            )]);
        }

        let text = std::fs::read_to_string(&config)?;
        let value: toml::Value = match text.parse() {
            Ok(v) => v,
            Err(e) => {
                return Ok(vec![LintResult::new(
                    format!(".espectacular/config.toml does not parse: {}", e),
                    Severity::Error,
                )]);
            }
        };

        let runners_nonempty = value
            .get("runners")
            .and_then(|r| r.as_table())
            .is_some_and(|t| !t.is_empty());
        if !runners_nonempty {
            return Ok(vec![LintResult::new(
                ".espectacular/config.toml has no [runners] entries",
                Severity::Warning,
            )]);
        }

        Ok(vec![])
    }
}

// ── CI workflow gate pipeline ─────────────────────────────────────────

/// `.github/workflows/ci.yml` exists and a step actually runs `just ci`.
pub struct CiWorkflow;

impl DoctorCheck for CiWorkflow {
    fn name(&self) -> &'static str {
        "heaven.ci-workflow"
    }

    fn description(&self) -> &'static str {
        "CI workflow presence: .github/workflows/ci.yml runs just ci"
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let workflow = repo_root.join(".github/workflows/ci.yml");
        if !workflow.is_file() {
            return Ok(vec![LintResult::with_fix(
                ".github/workflows/ci.yml not found",
                Severity::Error,
                "add the CI workflow running just ci",
            )]);
        }

        let text = std::fs::read_to_string(&workflow)?;
        let runs_gate = text.lines().any(|l| l.contains("just ci"));
        if !runs_gate {
            return Ok(vec![LintResult::new(
                ".github/workflows/ci.yml has no step running `just ci`",
                Severity::Warning,
            )]);
        }

        Ok(vec![])
    }
}

// ── fixture manifest integrity ────────────────────────────────────────

/// `tests/fixtures/skills/manifest.toml` parses and every fixture path exists.
pub struct FixtureManifest;

impl DoctorCheck for FixtureManifest {
    fn name(&self) -> &'static str {
        "heaven.fixture-manifest"
    }

    fn description(&self) -> &'static str {
        "Fixture manifest integrity: rows complete and fixture paths exist"
    }

    fn run(&self, repo_root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let manifest = repo_root.join("tests/fixtures/skills/manifest.toml");
        if !manifest.is_file() {
            return Ok(vec![LintResult::with_fix(
                "tests/fixtures/skills/manifest.toml not found",
                Severity::Error,
                "restore the fixture manifest",
            )]);
        }

        let text = std::fs::read_to_string(&manifest)?;
        let value: toml::Value = match text.parse() {
            Ok(v) => v,
            Err(e) => {
                return Ok(vec![LintResult::new(
                    format!("tests/fixtures/skills/manifest.toml does not parse: {}", e),
                    Severity::Error,
                )]);
            }
        };

        let mut findings = Vec::new();
        if let Some(rows) = value.get("fixture").and_then(|f| f.as_array()) {
            for (i, row) in rows.iter().enumerate() {
                let required = [
                    ("path", false),
                    ("command", false),
                    ("expected_exit", false),
                ];
                for (key, _) in &required {
                    if row.get(*key).is_none() {
                        findings.push(LintResult::new(
                            format!("manifest row {} is missing `{}`", i + 1, key),
                            Severity::Error,
                        ));
                    }
                }
                if let Some(path) = row.get("path").and_then(|p| p.as_str())
                    && !repo_root.join(path).exists()
                {
                    findings.push(LintResult::new(
                        format!(
                            "manifest row {} references missing fixture: {}",
                            i + 1,
                            path
                        ),
                        Severity::Error,
                    ));
                }
            }
        } else {
            findings.push(LintResult::new(
                "manifest declares no [[fixture]] rows",
                Severity::Warning,
            ));
        }

        Ok(findings)
    }
}

// ── registration ──────────────────────────────────────────────────────

/// All heaven doctor checks as genesis `DoctorCheck` trait objects.
pub fn checks() -> Vec<Box<dyn DoctorCheck>> {
    vec![
        Box::new(BeadsExport),
        Box::new(EspectacularConfig),
        Box::new(CiWorkflow),
        Box::new(FixtureManifest),
    ]
}

/// Run every heaven check against `repo_root` and return the genesis report.
pub fn run(repo_root: &Path) -> genesis::doctor::DoctorReport {
    // Read-only run over the checks; runner errors are surfaced by genesis as
    // per-check error entries, so the top-level call is infallible in practice.
    genesis::doctor::runner(checks())
        .run(repo_root, false)
        .expect("doctor runner failed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_have_unique_names() {
        let names: Vec<_> = checks().iter().map(|c| c.name()).collect();
        assert_eq!(names.len(), 4);
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(names.len(), sorted.len());
    }
}
