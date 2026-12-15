---
reviews: 2026-12-03-ro5u-review-wave-1-pass-0-critical-0-high-1.md
verdict: pass
severity: {critical: 0, high: 0, medium: 1, low: 3}
tags: [pipeline-run:tdd-ro5-2026-12-03-heaven-afk-orchestration, pipeline-step:ro5u-review]
---

# RO5U review — wave-1 diff (3tt contract tests, nq4 fixtures, 6st corpus, tm0 register, teg registration, i35 PBT spike)

Reviewer: orchestrator Main (dispatched reviewer agents failed on api.z.ai DNS
after 10 retries — infrastructure, not work product; review performed inline
over the verification-verified surfaces). Date: 2026-12-03. HEAD a13a586.
Full detail: .wai/resources/heaven-ro5u-review-2026-12-03-wave1.md

5 lenses: correctness, boundaries, spec fidelity, maintainability, risk.

## Critical

None.

## High

None.

## Medium

1. **tests/fixtures/skills/canonical/glued-4.toml — state-count anchor
   divergence.** The fixture explores 9 states; the research record
   (conv 3c25ea53) anchors the glued-4 reference net at 64 states and a
   0.874329 prob oracle. The composition granularity differs, so the prob
   solver (heaven-pzq) must re-derive the oracle against THIS net or the
   fixture must be regenerated at the research granularity. Flagged in the
   heaven-nq4 close note and the manifest — tracked, not silent. Owner:
   heaven-pzq verification step.

## Low

1. tests/common/nets.rs `#![allow(dead_code)]` could mask a future unused
   fixture const (31 consts, spot-checked in use; no current dead item).
2. Token conservation (spec req 3) is covered implicitly via the
   multi-input-sync contract test; no dedicated conservation assertion.
3. tests/pbt_laws.proptest-regressions deliberately deleted — the proptest
   persistence story is recorded in notes/pbt-engine-spike-decision.md only.

## Evidence base

- Distinct tester passes: wave1-tester (green step) and
  subagent:heaven-afk-orchestration:test-refactor (refactor step) — both
  STEP VERIFICATION PASS on the post-refactor tree: cargo test 51 passed /
  2 intentional ignores; clippy -D warnings clean; fmt clean; pretender
  27 known / 0 new; ah check --run-tests 21 passed + 1 documented
  frozen-kernel deviation (heaven-8fc).
- Fixture oracle: 36/36 manifest rows vs the real kernel binary.
- dulce tool_registry_drift: 11/11. Vendor files.sha256: verified.
