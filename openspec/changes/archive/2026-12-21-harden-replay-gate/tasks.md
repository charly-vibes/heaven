# Tasks: harden-replay-gate

## 1. Correspondence wiring

- [x] 1.1 Declare one contract flag per new or changed scenario under
      `.espectacular/changes/harden-replay-gate/kernel-net-behavior/`;
      verify `ah check --changes harden-replay-gate` lists them

## 2. Line-numbered witnesses (RED → GREEN)

- [x] 2.1 RED (`tests/cli_replay.rs`): a log whose line 3 is blank and line
      4 holds an unknown transition yields a witness starting
      `log line 4:`; verify it fails at HEAD (`event 2:`)
- [x] 2.2 GREEN: `read_log` returns physical line numbers; replay renders
      `log line N:` (D3), including the `UnknownOutcome` witness; update
      `kernel_replay` and `outcome_unknown` witness assertions; verify
      `cargo test` passes

## 3. Declared-capacity enforcement (RED → GREEN)

- [x] 3.1 RED (`tests/kernel_replay.rs`): the `capacity = 1` fixture fired
      three times reports ReplayMismatch on the 2nd and 3rd events and exits
      3; a place with no declared capacity at 9 tokens reports nothing;
      verify they fail at HEAD
- [x] 3.2 GREEN: overflow check after `fire_unbounded` (D1), reporting only
      when a count rises above capacity; verify 3.1 and `kernel_replay`
      pass; update the README "Budgets are modeled" bullet to say replay
      enforces declared capacities; add a CHANGELOG line

## 4. `--require-terminal` (RED → GREEN)

- [x] 4.1 RED (`tests/cli_replay.rs`): an unfinished conforming log exits 0
      without the flag and 3 with it; with no declared terminal, the flag
      exits 2; verify they fail at HEAD
- [x] 4.2 GREEN: CLI flag plus end-of-log check (D2); document it in the
      README "Commands" block; verify 4.1 passes

## 5. Integration

- [x] 5.1 `just ci` passes

## Workflow follow-up

- Tracking: epic heaven-pn6.4. 1.1 + 2.x → heaven-pn6.4.1, 3.x →
  heaven-pn6.4.2, 4.x → heaven-pn6.4.3, 5.1 + archive → heaven-pn6.4.4
  (HITL).
- Land after `fix-kernel-exploration` task 2.3 (replay routed through
  `fire_unbounded`, heaven-pn6.1.6).
- Archive after `spec-kernel-net-behavior` and `add-outcome-unknown`. At
  archive, amend kernel design D7 and the `replay_lenient_logs` row in
  `layer.md`.
