# Tasks: fix-kernel-exploration

## 1. Correspondence wiring

- [ ] 1.1 Declare one contract flag per new or changed scenario under
      `.espectacular/changes/fix-kernel-exploration/kernel-net-behavior/`
      (names = test fns); verify `ah check --changes fix-kernel-exploration`
      lists them

## 2. Tidy First: shared firing semantics (refactor, no behavior change)

- [ ] 2.1 Extract `src/semantics.rs` (`Marking`, `ceiling`, `enabled`,
      `fire`, `fire_unbounded`, `consume`; `//!` Purpose/Responsibilities/
      Rationale header) and route `reach.rs` through it; verify `cargo test`
      and `just lint` pass with `git diff --stat -- tests/` empty
- [ ] 2.2 Route `prob/engine.rs` through the module and delete its copies;
      verify `cargo test --test prob_solver --test prob_cli` passes
- [ ] 2.3 Route `replay.rs` through `fire_unbounded`; verify
      `cargo test --test kernel_replay --test cli_replay --test outcome_unknown`
      passes

## 3. Explore each state once (RED → GREEN)

- [ ] 3.1 RED: in `tests/kernel_reach.rs`, nets of n independent det
      transitions (n = 4, 8) assert `states == 2^n` and `Exhausted` at the
      default budget; a diamond net asserts exactly one Deadlock; verify all
      fail at HEAD (65 / 109,601 states, two Deadlocks)
- [ ] 3.2 GREEN: dedup at enqueue (D2) and key Deadlock findings by
      marking; verify 3.1 plus `kernel_reach`, `kernel_contracts`, and
      `outcome_unknown` pass; add a CHANGELOG line
- [ ] 3.3 Property test (`tests/pbt_laws.rs`): for generated nets without
      gates or outcome-unknown transitions, `explore().states` equals the
      marking count of an independent reference BFS written in the test;
      verify it passes, and fails when 3.2 is reverted

## 4. Explore failed prob attempts (RED → GREEN)

- [ ] 4.1 RED: fixture `tests/fixtures/nets/prob_fail_deadlock.toml` (only
      path to the terminal is a p = 0.5 prob transition); tests assert a
      Deadlock witness containing `(failed)`, identical findings at
      p = 0.99, no failure branch at p = 1, and no firing branch at p = 0;
      verify they fail at HEAD
- [ ] 4.2 GREEN: generate fire/consume successors per D3; update the
      `kernel_contracts.rs` "no branching on p" test to the new contract;
      verify `cargo test` passes
- [ ] 4.3 Corpus audit: run `heaven check` over every
      `tests/fixtures/**/*.toml` containing `prob`, update expectations for
      changed findings, and record each change in CHANGELOG; verify the
      fixture manifests (`tests/fixtures/skills/manifest.toml`) pass

## 5. Tidy: exploration performance (refactor, no behavior change)

- [ ] 5.1 Hoist the gate-required prior set; replace per-state path vectors
      with parent indices (D4); verify `cargo test` passes and the 8-way
      independent net checks in under 100 ms (`time heaven check`)

## 6. Integration

- [ ] 6.1 `just ci` passes (fmt, clippy -D warnings, tests, pretender)

## Workflow follow-up

- Tracking: epic heaven-pn6.1. 1.1 + 3.x → heaven-pn6.1.2, 2.1 →
  heaven-pn6.1.1, 2.2 → heaven-pn6.1.5, 2.3 → heaven-pn6.1.6, 4.1-4.2 →
  heaven-pn6.1.3, 4.3 → heaven-pn6.1.7, 5.1 → heaven-pn6.1.4, 6.1 + archive
  → heaven-pn6.1.8 (HITL).
- Archive after `spec-kernel-net-behavior` is archived (MODIFIED deltas
  need the main `kernel-net-behavior` spec).
- At archive: update `layer.md` rows `budget_honest` and
  `prob_declared_not_simulated` to the modified requirements.
