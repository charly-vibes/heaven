//! RED-first integration tests for heaven's doctor checks: tempdir repo
//! states for pass and fail paths — never mutating this repo.

use std::fs;
use std::path::Path;

use genesis::doctor::DoctorCheck;
use genesis::suite_linter::Severity;
use heaven::doctor::{BeadsExport, CiWorkflow, EspectacularConfig, FixtureManifest};

/// Unique tempdir that cleans up on drop.
struct TempRepo(tempfile::TempDir);

impl TempRepo {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(dir.path().is_dir(), "tempdir exists on creation");
        Self(dir)
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    /// Writes one repo file; mirrors `common::cli::Fixture`'s pair bundle.
    fn write(&self, entry: (&str, &str)) {
        let (rel, content) = entry;
        let p = self.path().join(rel);
        fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        fs::write(p, content).expect("write");
    }
}

type Ran = Result<Vec<genesis::suite_linter::LintResult>, Box<dyn std::error::Error>>;

fn pairs(ran: Ran) -> Vec<(String, Severity)> {
    let mut out = Vec::new();
    for r in ran.expect("check runs") {
        out.push((r.message, r.severity));
    }
    out
}

fn findings(check: &dyn DoctorCheck, root: &Path) -> Vec<(String, Severity)> {
    pairs(check.run(root))
}

/// True when no finding carries Error severity (a stray `bd` may Warn).
fn free_of_errors(found: &[(String, Severity)]) -> bool {
    found.is_empty() || found.iter().all(|(_, s)| *s != Severity::Error)
}

/// True when every finding carries Error severity.
fn all_errors(found: &[(String, Severity)]) -> bool {
    found.iter().all(|f| f.1 == Severity::Error)
}

/// True when exactly one Warning finding was reported (and no Errors).
fn one_warning(found: &[(String, Severity)]) -> bool {
    found.len() == 1 && found[0].1 == Severity::Warning
}

/// True when all four checks ran (pass or warn) and none failed.
fn all_checks_ran_clean(summary: genesis::doctor::DoctorSummary) -> bool {
    summary.fail == 0 && summary.pass + summary.warn >= 4
}

const GOOD_CONFIG: &str = r#"
[runners]
cargo = ["cargo", "test", "--"]
"#;

const GOOD_CI: &str = "jobs:\n  ci:\n    steps:\n      - run: just ci\n";

const GOOD_MANIFEST: &str = r#"
[[fixture]]
path = "tests/fixtures/skills/canonical/clean.toml"
family = "clean"
command = "check"
expected_exit = 0
expected_classes = []
"#;

/// Seed a tempdir state that passes every check.
fn good_repo() -> TempRepo {
    let t = TempRepo::new();
    t.write((
        ".beads/issues.jsonl",
        "{\"id\":\"h-1\",\"title\":\"a\"}\n{\"id\":\"h-2\",\"title\":\"b\"}\n",
    ));
    t.write((".espectacular/config.toml", GOOD_CONFIG));
    t.write((".github/workflows/ci.yml", GOOD_CI));
    t.write(("tests/fixtures/skills/manifest.toml", GOOD_MANIFEST));
    assert!(
        t.path().join(".beads/issues.jsonl").is_file(),
        "fixture seeded"
    );
    t.write((
        "tests/fixtures/skills/canonical/clean.toml",
        "# fixture net\n",
    ));
    t
}

// ── beads export freshness ────────────────────────────────────────────

#[test]
fn beads_pass_on_valid_export() {
    let repo = good_repo();
    // A failing `bd` is "not available"; a stray one may only Warn.
    let found = findings(&BeadsExport, repo.path());
    assert!(
        free_of_errors(&found) && found.iter().all(|(m, _)| !m.is_empty()),
        "expected no Error findings, got {found:?} — a stray `bd` reporting Error-severity findings?"
    );
}

#[test]
fn beads_fails_on_missing_export() {
    let t = TempRepo::new();
    let found = findings(&BeadsExport, t.path());
    assert_eq!(found.len(), 1, "exactly one finding: {found:?}");
    assert_eq!(found[0].1, Severity::Error);
    assert!(
        found[0].0.contains("issues.jsonl"),
        "names the file: {found:?}"
    );
}

#[test]
fn beads_dir_env_relocates_export() {
    let t = TempRepo::new();
    t.write((".ddl/beads/issues.jsonl", "{\"id\":\"a-1\"}\n"));
    let found = pairs(BeadsExport.run_with_env(t.path(), Some(".ddl/beads".into())));
    assert!(
        free_of_errors(&found),
        "expected no Error findings: {found:?}"
    );
}

#[test]
fn beads_dir_missing_export_names_resolved_path() {
    let t = TempRepo::new();
    let found = BeadsExport.run_with_env(t.path(), None).unwrap_or_default();
    assert_eq!(found.len(), 1, "exactly one finding: {found:?}");
    assert_eq!(found[0].severity, Severity::Error);
    let expected = t.path().join(".beads/issues.jsonl");
    assert!(
        found[0].message.contains(&expected.display().to_string())
            && found[0].message.contains("BEADS_DIR"),
        "names resolved path and BEADS_DIR: {found:?}"
    );
}

#[test]
fn beads_fails_on_corrupt_jsonl_line() {
    let repo = good_repo();
    repo.write((".beads/issues.jsonl", "{\"id\":\"h-1\"}\nnot json at all\n"));
    let found = findings(&BeadsExport, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
    assert!(found[0].0.contains("line 2"), "{:?}", found[0].0);
}

#[test]
fn beads_fails_on_row_without_id() {
    let repo = good_repo();
    repo.write((".beads/issues.jsonl", "{\"title\":\"no id\"}\n"));
    let found = findings(&BeadsExport, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
}

// ── espectacular config ───────────────────────────────────────────────

#[test]
fn espectacular_passes_with_nonempty_runners() {
    let repo = good_repo();
    let found = findings(&EspectacularConfig, repo.path());
    assert!(found.is_empty(), "good config must pass: {found:?}");
}

#[test]
fn espectacular_fails_on_missing_config() {
    let t = TempRepo::new();
    let found = findings(&EspectacularConfig, t.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
    assert!(all_errors(&found));
}

#[test]
fn espectacular_fails_on_unparseable_config() {
    let repo = good_repo();
    repo.write((".espectacular/config.toml", "[runners\nbroken =="));
    let found = findings(&EspectacularConfig, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
    assert!(all_errors(&found));
}

#[test]
fn espectacular_warns_on_empty_runners() {
    let repo = good_repo();
    repo.write((".espectacular/config.toml", "[runners]\n"));
    let found = findings(&EspectacularConfig, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Warning);
    assert!(one_warning(&found), "{found:?}");
}

#[test]
fn espectacular_warns_on_absent_runners_table() {
    let repo = good_repo();
    repo.write((
        ".espectacular/config.toml",
        "[paths]\nspecs = \"openspec/specs\"\n",
    ));
    let found = findings(&EspectacularConfig, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Warning);
    assert!(free_of_errors(&found));
}

// ── CI workflow ───────────────────────────────────────────────────────

#[test]
fn ci_passes_when_workflow_runs_just_ci() {
    let repo = good_repo();
    let found = findings(&CiWorkflow, repo.path());
    assert!(found.is_empty());
    assert!(free_of_errors(&found));
    assert!(!one_warning(&found), "{found:?}");
}

#[test]
fn ci_fails_on_missing_workflow() {
    let t = TempRepo::new();
    let found = findings(&CiWorkflow, t.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
    assert!(!found.is_empty(), "{found:?}");
}

#[test]
fn ci_warns_when_workflow_skips_the_gate() {
    let repo = good_repo();
    repo.write((
        ".github/workflows/ci.yml",
        "jobs:\n  ci:\n    steps:\n      - run: cargo test\n",
    ));
    let found = findings(&CiWorkflow, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Warning);
    assert!(one_warning(&found), "{found:?}");
    assert!(free_of_errors(&found));
}

// ── fixture manifest integrity ────────────────────────────────────────

#[test]
fn manifest_passes_when_every_fixture_exists() {
    let repo = good_repo();
    let found = findings(&FixtureManifest, repo.path());
    assert!(found.is_empty());
    assert!(free_of_errors(&found));
}

#[test]
fn manifest_fails_on_missing_manifest() {
    let t = TempRepo::new();
    let found = findings(&FixtureManifest, t.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
}

#[test]
fn manifest_fails_on_unparseable_manifest() {
    let repo = good_repo();
    repo.write(("tests/fixtures/skills/manifest.toml", "[[fixture\npath ="));
    let found = findings(&FixtureManifest, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
    assert!(all_errors(&found));
    assert!(!one_warning(&found), "{found:?}");
}

#[test]
fn manifest_fails_on_dangling_fixture_path() {
    let repo = good_repo();
    let manifest = GOOD_MANIFEST.replace("canonical/clean.toml", "canonical/ghost.toml");
    repo.write(("tests/fixtures/skills/manifest.toml", &manifest));
    let found = findings(&FixtureManifest, repo.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, Severity::Error);
    assert!(found[0].0.contains("ghost.toml"), "{:?}", found[0].0);
}

#[test]
fn manifest_fails_on_incomplete_row() {
    let repo = good_repo();
    repo.write((
        "tests/fixtures/skills/manifest.toml",
        "[[fixture]]\npath = \"tests/fixtures/skills/canonical/clean.toml\"\n",
    ));
    let found = findings(&FixtureManifest, repo.path());
    assert_eq!(
        found.len(),
        2,
        "missing `command` and `expected_exit`: {found:?}"
    );
    assert!(all_errors(&found));
}

// ── full runner ───────────────────────────────────────────────────────

#[test]
fn runner_reports_green_on_good_repo() {
    let repo = good_repo();
    let report = heaven::doctor::run(repo.path());
    // Ambient `bd` may add a beads Warning (see
    // beads_pass_on_valid_export): zero failures, every check having run.
    assert!(
        all_checks_ran_clean(report.summary),
        "summary: {:?}",
        report.summary
    );
}

#[test]
fn runner_counts_failures_on_empty_repo() {
    let t = TempRepo::new();
    let report = heaven::doctor::run(t.path());
    assert_eq!(report.summary.fail, 4);
}
