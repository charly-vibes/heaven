# doctor-checks Specification

## Purpose
Defines `heaven doctor`: the repository health checks (beads export,
fixture manifest, espectacular config, CI gate pipeline), how each reports
pass, warn, or fail, and how the beads directory is resolved.

## Requirements

### Requirement: Doctor checks run under the genesis doctor framework

Every heaven doctor check SHALL implement `genesis::doctor::DoctorCheck`
(name, description, `run(repo_root) -> Result<Vec<LintResult>, _>`) and SHALL
be obtainable as a trait object via `heaven::doctor::checks()`. A check with
no findings passes; findings with `Severity::Warning` warn; findings with
`Severity::Error` fail. No check SHALL mutate the repository in `run`.

#### Scenario: A healthy repository passes every check

- **WHEN** a repository root contains a parseable `.beads/issues.jsonl`, a
  `.espectacular/config.toml` with a non-empty `[runners]` table, a
  `.github/workflows/ci.yml` whose steps run `just ci`, and a
  `tests/fixtures/skills/manifest.toml` whose fixture paths all exist
- **THEN** `heaven::doctor::run(root)` reports every check as pass with zero
  warnings and zero failures

#### Scenario: A missing artifact fails its check

- **WHEN** any of `.beads/issues.jsonl`, `.espectacular/config.toml`,
  `.github/workflows/ci.yml`, or `tests/fixtures/skills/manifest.toml` is
  absent
- **THEN** the corresponding check reports a `Severity::Error` finding and the
  other checks are unaffected

### Requirement: beads export freshness

The beads check SHALL resolve the beads directory as `bd` does: `BEADS_DIR`
when set (relative values resolve against the repository root), otherwise
`<root>/.beads`. It SHALL fail, naming the resolved path, when `issues.jsonl`
there is missing or has a line that is not a JSON object with an `id`. When
`bd list --json` succeeds under the same `BEADS_DIR`, a row-count mismatch
with the export SHALL warn, not fail.

#### Scenario: Corrupt JSONL line fails the check

- **WHEN** the resolved `issues.jsonl` contains a line that is not a JSON
  object
- **THEN** the check reports a `Severity::Error` finding naming the bad line

#### Scenario: BEADS_DIR relocates the export

- **WHEN** `BEADS_DIR=.ddl/beads` is set, `.ddl/beads/issues.jsonl` is valid,
  and no `.beads/` directory exists
- **THEN** the check passes

#### Scenario: A missing export names the resolved path

- **WHEN** neither `BEADS_DIR` nor `<root>/.beads/issues.jsonl` provides an
  export
- **THEN** the check fails with a message naming `<root>/.beads/issues.jsonl`
  and the `BEADS_DIR` override

### Requirement: espectacular runner configuration

The espectacular check SHALL fail when `.espectacular/config.toml` is missing
or unparseable, and SHALL warn when the `[runners]` table is absent or empty.

#### Scenario: Empty runners table warns

- **WHEN** `.espectacular/config.toml` parses but defines no runners
- **THEN** the check reports a `Severity::Warning` finding and does not fail

### Requirement: CI workflow runs the gate pipeline

The CI check SHALL fail when `.github/workflows/ci.yml` is missing, and SHALL
warn when the workflow exists but no step runs `just ci`.

#### Scenario: Workflow without the gate pipeline warns

- **WHEN** `ci.yml` exists but no step command contains `just ci`
- **THEN** the check reports a `Severity::Warning` finding and does not fail

### Requirement: fixture manifest integrity

The fixture-manifest check SHALL fail when `tests/fixtures/skills/manifest.toml`
is missing or unparseable, when a `[[fixture]]` row lacks `path`, `command`,
or `expected_exit`, or when a row's `path` does not exist under the repo root.

#### Scenario: Dangling fixture path fails the check

- **WHEN** a manifest row references a `path` that does not exist on disk
- **THEN** the check reports a `Severity::Error` finding naming the missing
  fixture path
