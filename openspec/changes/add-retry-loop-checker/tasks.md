# Tasks — add-retry-loop-checker

## 1. Correspondence wiring

- [ ] 1.1 Declare the contract flags (one per scenario, names = test fns)
      under `.espectacular/changes/add-retry-loop-checker/retry-loop-checker/`
      and implement them as `tests/retry_checker.rs` cases;
      `ah check --changes add-retry-loop-checker --run-tests` stays green
      from the first slice

## 2. Checker (TDD: RED fixtures first, then the module)

- [x] 2.1 RED fixtures: `tests/fixtures/nets/retry_{no_budget,self_loop,
      with_capacity,with_drain,vestigial_drain,and_deadlock}.toml` — the
      positives yield no exit-6 finding until `heaven::retry` lands (RED by
      unresolved `heaven::retry` until lib wiring; then assertion RED until
      the checker emits)
- [x] 2.2 `tests/retry_checker.rs`: positives (class 6, hypothesis label,
      witness naming/tracing the cycle, vestigial-drain oracle), negatives
      (capacity control, wired drain, canonical corpus, acyclic net),
      soundness oracles (min-class never masks a class-3 violation;
      withheld-on-UNKNOWN is a wiring contract — see 3.1; determinism)
- [x] 2.3 `src/retry.rs`: re-consumption graph over declared places,
      Tarjan SCCs, control rule (capacity on a loop place ∨ loop
      transition consumes a drain place), one finding per uncontrolled SCC
      with deterministic cycle witness (D2/D3/D5/D6)

## 3. Wiring (orchestrator-owned files — one-line changes)

- [ ] 3.1 `src/lib.rs`: add `pub mod retry;` (alphabetical, after
      `pub mod replay;`)
- [ ] 3.2 `src/cli.rs` `Command::Check`, exhausted branch only (D4 —
      hypotheses withheld on `unknown`/`skipped`): after
      `all.extend(report.findings);` add
      `all.extend(crate::retry::retry_loop_checks(&doc));`
- [ ] 3.3 GREEN: `cargo test --test retry_checker` green; full suite green
      (frozen budget-exhaustion tests exercise ceiling-only loops only at
      `--budget` runs where hypotheses are withheld — D4 audit)

## 4. Gates

- [ ] 4.1 `just ci` green (fmt, clippy -D warnings, tests)

## 5. Issue lifecycle

- [ ] 5.1 At archive: close heaven-fxh; cross-check the heaven-nq4 E2
      retry-no-budget specimen against D7 (strip budget + arcs + loop
      capacities, or adopt `retry_no_budget.toml`'s shape) and keep the
      detector↔corpus alignment noted there
