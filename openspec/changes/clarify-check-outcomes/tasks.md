# Tasks: clarify-check-outcomes

## 1. Correspondence wiring

- [ ] 1.1 Declare one contract flag per new or changed scenario under
      `.espectacular/changes/clarify-check-outcomes/{kernel-net-behavior,retry-loop-checker}/`;
      verify `ah check --changes clarify-check-outcomes` lists them

## 2. Tidy First: label vocabulary (refactor, no output change)

- [x] 2.1 Remove `Label::Sampled`; fix the `Label` docs to list `unknown`
      as emitted (D4); verify `cargo test` passes and
      `rg -n Sampled src tests` finds nothing

## 3. `uncontrolled-loop` kind (RED → GREEN)

- [x] 3.1 RED (`tests/retry_checker.rs`): loop findings assert kind
      `uncontrolled-loop`; a terminal-less loop net emits no
      `unreachable-terminal`; verify they fail at HEAD
- [x] 3.2 GREEN: add `FindingKind::UncontrolledLoop` (class 6) and emit it
      from `retry.rs`; update `retry_checker` assertions; verify
      `cargo test` passes; add a CHANGELOG BREAKING line

## 4. `ceiling-deadlock` hypothesis (RED → GREEN)

- [ ] 4.1 RED (`tests/kernel_reach.rs`): the `gen` net yields
      CeilingDeadlock/hypothesis naming `acc`, exit 6, and no Deadlock; with
      `capacity = 8` on `acc`, a proved Deadlock, exit 3; verify they fail
      at HEAD
- [ ] 4.2 GREEN: dead-marking classification (D2); verify 4.1,
      `kernel_reach`, `pbt_ceiling`, and `retry_checker` (the "exit 3 with a
      violation" scenario fixture) pass; add a CHANGELOG BREAKING line
- [ ] 4.3 Corpus audit: run `heaven check` across
      `tests/fixtures/**/*.toml`, update expectations whose Deadlock became
      CeilingDeadlock, and list them in CHANGELOG; verify the fixture
      manifests pass

## 5. `--fail-on-unknown` (RED → GREEN)

- [ ] 5.1 RED (`tests/cli_check.rs`, `tests/prob_cli.rs`): `--budget 1`
      exits 0 without the flag and 5 with it, for check and prob; decided
      runs are unaffected by the flag; verify they fail at HEAD
- [ ] 5.2 GREEN: the flag on `Check` and `Prob` (D3); update the README
      exit contract (`5` = unknown under `--fail-on-unknown`); verify 5.1
      passes

## 6. Integration

- [ ] 6.1 `just ci` passes

## Workflow follow-up

- Tracking: epic heaven-pn6.5. 2.1 → heaven-pn6.5.1, 1.1 + 3.x →
  heaven-pn6.5.2, 4.1-4.2 → heaven-pn6.5.3, 4.3 → heaven-pn6.5.5, 5.x →
  heaven-pn6.5.4, 6.1 + archive → heaven-pn6.5.6 (HITL).
- Land after `fix-kernel-exploration`.
- Archive after `spec-kernel-net-behavior` and `add-retry-loop-checker`. At
  archive, update `layer.md` rows `exit_min_class` and `deadlock_proved`.
