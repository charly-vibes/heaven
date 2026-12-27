# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-12-27

### Added

- `heaven gate <net> <log> --phase pre|post`: decides one proposed or completed
  event, read from stdin, and answers `allow` (exit 0), `deny` or `halted`
  (exit 3), or `needs-judge` (exit 5). It never writes the log.
- `heaven hook claude-code --bind <file>`: a Claude Code hook that blocks
  commands such as `git commit` until the net allows them. Evidence comes only
  from observed exit codes and goes stale when files change. `--audit` records
  decisions without blocking; `--state-dir` moves the session logs.
- Documentation site at <https://charly-vibes.github.io/heaven/>, with a guide to
  migrating a skill and two before-and-after examples.
- Theory chapters in the documentation, with nets you can play in the page and a
  tutorial that starts from a broken net.
- Runnable nets and logs in `examples/`.
- Releases will ship prebuilt binaries for Linux, macOS, and Windows, with
  checksums and provenance, starting with the next version.

### Fixed

- `GateViolation` witnesses name the violating transition and end the firing
  path with it, e.g. "init -> bypass: transition `bypass` produces into gated
  place `gated` without prior `prior`", as the spec requires.
- An uninitialised submodule no longer fails every guarded commit: the worktree
  fingerprint falls back to the recorded gitlink id when a nested repository has
  no checkout, and a nested repository with a space in its name is fingerprinted
  as one path again.
- A hook payload with a string cut inside an emoji no longer crashes or blocks
  the hook: lone surrogate escapes become U+FFFD, and a valid high+low pair is
  kept intact.

## [0.2.0] - 2026-12-22

### BREAKING

- Retry loops are reported with kind `uncontrolled-loop`; consumers matching
  the old retry-loop kind must update.
- Dead markings caused only by a place capacity ceiling are
  `ceiling-deadlock` hypotheses (exit 6), no longer proved `deadlock`
  (exit 3). Reclassified fixtures: `growth.toml`, `ceiling_gen.toml` (both
  now report `ceiling-deadlock` and `uncontrolled-loop`). Anything matching
  on kind `deadlock` for such nets must also accept `ceiling-deadlock`.
- `check` explores failed `prob` attempts (inputs consumed, nothing
  produced), so `prob` nets can now report a `deadlock`. Fixtures whose
  findings changed: `prob.toml`, `prob_fail_deadlock.toml`,
  `prob_two_chain.toml` (each now reports `deadlock`). Every other `prob`
  fixture is unchanged.
- Parsing rejects (exit 2) duplicate arcs within `in`/`out`, a place and a
  transition sharing a name, and the top-level `[port.*]` table (use
  `[place.*]` ports).
- An undeclared key in `[net.initial]` is a dangling-arc finding.
- `replay`, `prob` and `merge` refuse nets with dangling references or
  failed static checks: `replay` reports outcome `skipped` and exits 3 on
  forged evidence; `prob` and `merge` exit 4 (`prob`: outcome `skipped`,
  probability `null`; `merge`: no glued net written).
- `merge` keeps evidence flags and gates of both sides, refuses conflicting
  gate priors on a fused place (exit 3), and preserves each side's seeding.
  Seeding is exact for pairwise merges; chained merges of nets sharing a
  later-produced place can differ by grouping.
- `replay` reports declared-capacity overflow as a violation.

### Added

- `--fail-on-unknown` on `check` and `prob`: exit 5 instead of 0 when the
  outcome is `unknown`.
- `heaven replay --require-terminal`: exit 3 when the log ends outside every
  declared terminal (usage error, exit 2, if the net has no terminal).
- `heaven diagram --format pnml`: one-way PNML export.
- Replay witnesses cite 1-based log line numbers.

### Changed

- Exploration visits each state once; reported state counts drop, witnesses
  are unchanged.
- Zero counts in `[net.initial]` seed nothing.
- DOT output quotes and escapes ids and labels (hyphenated names render);
  Mermaid uses generated ids and valid evidence/place shapes.
- `heaven doctor` resolves the beads directory from `BEADS_DIR` like `bd`.
- The skill-format module is behind the cargo feature `skill-format`
  (default off); use `cargo test --all-features` to cover it.

## [0.1.0] - 2026-12-02

### Added

- Strict TOML net format: places (capacity, evidence, gates, ports),
  transitions (`det`/`prob`/`sem` with kind invariants), ports, explicit
  `[net.initial]` marking with auto-source fallback.
- `heaven check` — static checks (dangling arcs class 4, forged evidence
  class 3) + bounded reachability (deadlock proved with firing-path witness,
  gate violations deduped per transition+place, unreachable terminals as
  hypotheses class 6, budget exhaustion = honest UNKNOWN exit 0).
- Gate-relevant prior-aware exploration: the same marking reached with and
  without a required prior is explored both ways.
- `heaven diagram` — read-only dot/mermaid render.
- `heaven replay` — runtime gate: validates firing logs (enabledness, det
  exit match, sem judge vouch, gates); refuses forged completion (exit 3).
- `heaven merge` — port-only composition; undeclared name clashes refused.
- `heaven doctor` — genesis health stub.
- Genesis wiring: JSON envelope on pipes (`--json`/`--human`), `--version
  --json` pre-parse, error envelopes for agents.
