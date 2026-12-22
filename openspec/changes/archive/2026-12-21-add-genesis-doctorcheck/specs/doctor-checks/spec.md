# doctor-checks — heaven doctor checks (delta)

## ADDED Requirements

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

The beads check SHALL fail when `.beads/issues.jsonl` is missing or contains
a line that does not parse as a JSON object with an `id` field. When the `bd`
executable is available AND `bd list --json` succeeds, the number of export
rows SHALL equal the number of `bd list` rows; a mismatch SHALL warn, not
fail (the export may legitimately lag an un-synced local change).

#### Scenario: Corrupt JSONL line fails the check

- **WHEN** `.beads/issues.jsonl` contains a line that is not a JSON object
- **THEN** the check reports a `Severity::Error` finding naming the bad line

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
