# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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
