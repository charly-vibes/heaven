# Proposal: add-genesis-doctorcheck

## Why

`heaven doctor` is a stub: it prints a canned `"doctor": "heaven"` JSON object
and exits 0 without inspecting the repository (src/cli.rs `Command::Doctor`).
The charly-vibes suite standardizes on the genesis-vibes doctor framework
(`genesis::doctor::DoctorCheck` / `DoctorRunner`), which tools like
artifact-contract checks already use (`artifact_contract/wiring.rs`). Heaven
ships real repo hygiene artifacts — the beads export, the espectacular spec
config, the CI gate workflow, and the skill fixture manifest — and none of
them are validated today.

## What changes

- New `src/doctor.rs` module implementing four `DoctorCheck`s registered with
  the genesis doctor framework, following its registration pattern exactly
  (empty `Vec<LintResult>` = pass; `Severity::Warning` = warn;
  `Severity::Error` = fail):
  - `heaven.beads-export` — `.beads/issues.jsonl` exists, parses as JSONL,
    each row carries an `id`; when `bd` is available, the export row count
    matches `bd list --json` (mismatch warns).
  - `heaven.espectacular-config` — `.espectacular/config.toml` exists, parses
    as TOML, and `[runners]` is present and non-empty (missing config fails;
    empty runners warns).
  - `heaven.ci-workflow` — `.github/workflows/ci.yml` exists and a job step
    actually runs `just ci` (no `just ci` warns).
  - `heaven.fixture-manifest` — `tests/fixtures/skills/manifest.toml` parses,
    every `[[fixture]]` row has `path`/`command`/`expected_exit`, and every
    referenced fixture path exists (missing row fields or files fail).
- A `heaven::doctor::checks()` constructor returning the checks as
  `Vec<Box<dyn genesis::doctor::DoctorCheck>>` plus a `run(root)` convenience
  that drives a `genesis::doctor::DoctorRunner`, so the CLI wiring (orchestrator
  scope) is a one-line replacement of the stub.

## Capabilities

- `doctor-checks` (specs/doctor-checks/spec.md)

## Impact

- Kernel v0.1 untouched. No existing behavior changes; the `Doctor` command
  output gains real per-check results once the orchestrator wires
  `src/cli.rs` to `heaven::doctor::run`.
- New module + integration tests only; no new dependencies (serde_json and
  toml are already direct deps; genesis-vibes 0.16 provides the framework).
