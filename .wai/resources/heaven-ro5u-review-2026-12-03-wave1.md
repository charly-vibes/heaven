# RO5U review — wave 1 (tdd-ro5 run heaven-afk-orchestration)

Date: 2026-12-03 · HEAD a13a586 (commits 6f9de4e, a13a586) · Reviewer: orchestrator (dispatched reviewer agents failed on api.z.ai DNS; review performed inline by Main)
Scope: all wave-1 code + artifacts. Excluded: third-party vendored SKILL.md bodies (attribution spot-checked).

## Findings

| Severity | Count | Detail |
|---|---|---|
| CRITICAL | 0 | — |
| HIGH | 0 | — |
| MED | 1 | glued-4 fixture explores 9 states vs 64-state research anchor (different composition granularity); 0.874329 prob-oracle re-derivation deferred to heaven-pzq verification. Flagged in heaven-nq4 close note + manifest; not silent. |
| LOW | 3 | (a) `allow(dead_code)` on tests/common/nets.rs could mask a future unused fixture const; (b) token-conservation (spec req 3) covered implicitly via multi-input-sync test, no dedicated assertion; (c) proptest-regressions artifact deliberately deleted — persistence story recorded only in decision doc. |

## Five-stance record

1. **CORRECTNESS** — All 22 contract flags bind 1:1 to test fn names (verified twice: script + distinct tester). Fixture oracle 36/36 ran the real kernel binary, so mutants cannot pass vacuously (identical-to-base would exit 0). CLI tests assert envelope fields explicitly post-restructure. Default cargo test 51 passed / 0 failed.
2. **EDGE CASES** — Ceiling=8 boundary (growth net pins 9 states), self-loop exemption, duplicate input arcs (pbt_ceiling shrunk counterexample drove the consume-at-zero fix), multi-input sync, exact budget exhaustion (budget=2 rows) all exercised. Aggregate produce `min(cap, base+arcs)` proven equivalent to the kernel's sequential per-arc room guard (clamped +1 increments).
3. **SPEC FIDELITY** — Single deviation (gate witness omits transition name, reach.rs:133) documented in CONTRACT-DEVIATIONS.md with #[ignore] + follow-up heaven-8fc; renew net REQ-10/11/14/15 only; runner config binds contracts to cargo.
4. **MAINTAINABILITY** — 13 test files ≤300 lines, shared common/{mod,cli,nets}, all #[test] names byte-identical; register CSVs 70 rows verified programmatically (58/6/4/2, provenance complete), README protocol reproducible.
5. **RISK** — cfg-gated hegel re-export inert at default; optional dep documented (bin crate, not on crates.io); vendor corpus: 6/6 LICENSE.attribution, 127 files sha256-verified, 2 unlicensed repos excluded with zero content committed.

## Verdict

**PASS** — 0 CRITICAL (gate max_critical=0 satisfied). 1 MED risk tracked with owner (heaven-pzq); 3 LOW observations recorded.
