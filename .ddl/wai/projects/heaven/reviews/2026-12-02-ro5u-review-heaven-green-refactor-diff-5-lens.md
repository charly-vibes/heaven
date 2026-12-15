---
reviews: 2026-12-02-green-implemented-all-modules-minimum-correct-mo.md
verdict: fail
severity: {critical: 0, high: 2, medium: 3, low: 3}
tags: [pipeline-run:tdd-ro5-2026-12-02-heaven-skillnet-cli-model-check-and-enforce-agent-skills-as-petri-nets, pipeline-step:fix-review]
---

# RO5U review — heaven GREEN+REFACTOR diff

5 lenses: correctness, boundaries, error handling, safety, clarity.

## Critical

None.

## High

1. **src/reach.rs — visited-dedup drops priors.** A marking reached with
   prior-set P1 (contains the required prior) is not re-enqueued with a
   smaller P2, so gate violations only visible on the smaller-prior path are
   missed. Weakens the core gate guarantee (catitas 3c25ea53: "the gate
   closes every path into the place, not just one transition").
   **Fix:** dedup key = (marking, gate-relevant priors).

2. **src/cli.rs Check — exit 0 on BudgetHit despite static findings.** Static
   checks (forged evidence, class 3) are budget-independent proved facts and
   must count toward the exit code even when exploration hits the budget.
   **Fix:** `exit = finding_exit(static_findings)` always; reach findings
   only count when exhausted.

## Medium

3. **GateViolation noise:** per-path findings with no dedup — the same
   violation repeats for every path prefix. Fix: dedup on (transition, gated
   place).
4. **main.rs error path:** prints stderr only; piped agents get no JSON error
   envelope. Fix: emit genesis error envelope on HeavenError.
5. **explore() runs on docs with DanglingArc findings:** ghost places enter
   markings; ceiling() defaults unknown places to TOKEN_CEILING. Fix: CLI
   skips exploration when static findings exist.

## Low

6. TOKEN_CEILING=8 silently bounds capacity-less places — false deadlock
   possible. Cheap fix: include ceiling in check payload.
7. replay continues after unknown-transition finding; cascading mismatches
   possible. Acceptable per-event policy; document.
8. doctor is a stub (tracked: heaven-teg / genesis DoctorCheck).

No fixes applied in review step (review-only). Verdict: fix High + Medium
before green-tidy; Lows cheap or tracked.

