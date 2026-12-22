# Tasks: harden-net-validation

## 1. Correspondence wiring

- [ ] 1.1 Declare one contract flag per new or changed scenario under
      `.espectacular/changes/harden-net-validation/{kernel-net-behavior,prob-solver}/`;
      verify `ah check --changes harden-net-validation` lists them

## 2. Tidy First (refactors, no behavior change)

- [ ] 2.1 Split `HeavenError` into `Parse`/`Io`/`Serialize` (D6) and
      re-route the serialization call sites in `cli/{mod,commands}.rs`;
      verify `cargo test` passes and exit codes are unchanged (`cli_parse`)
- [ ] 2.2 Introduce `load_checked_net` and use it in `check` only (D5);
      verify `cargo test` passes

## 3. Parse-time invariants (RED → GREEN)

- [ ] 3.1 RED (`tests/cli_parse.rs`): `in = ["a","a"]`, `out = ["b","b"]`,
      `[place.run]` + `[transition.run]`, and top-level `[port.seam]` each
      exit 2 naming the culprit; verify they fail at HEAD
- [ ] 3.2 GREEN: duplicate-arc and name-collision validation in
      `NetDoc::parse`; remove `NetDoc.port` and its merge union; verify 3.1
      and `kernel_merge` pass, and `rg '^\[port\.' tests/fixtures` finds
      nothing; add a CHANGELOG migration note

## 4. Initial marking (RED → GREEN)

- [ ] 4.1 RED: the zero-count gate fixture reports a GateViolation in
      `check` and in `replay` (`tests/kernel_contracts.rs`,
      `tests/kernel_replay.rs`); verify it fails at HEAD
- [ ] 4.2 GREEN: filter zero counts in `initial_marking()` (D4); verify 4.1
      passes and `pbt_laws`/`pbt_ceiling` pass
- [x] 4.3 RED → GREEN: an undeclared `[net.initial]` key is a DanglingArc
      (outcome `skipped`, exit 4) via `checks::dangling_declarations`;
      verify the new test and `cli_check` pass

## 5. Validated boundary per command (RED → GREEN)

- [ ] 5.1 RED (`tests/cli_replay.rs`): a forged-evidence net plus a
      judge-vouched log exits 3 with `outcome: "skipped"`; a clean net
      reports `outcome: "replayed"`; verify they fail at HEAD
- [ ] 5.2 GREEN: replay refusal policy (D5); verify 5.1, `kernel_replay`,
      and `outcome_unknown` pass
- [ ] 5.3 RED → GREEN (`tests/prob_cli.rs`): prob on an undeclared terminal
      exits 4 `skipped` with null probability; verify
      `cargo test --test prob_cli` passes
- [ ] 5.4 RED → GREEN (`tests/kernel_merge.rs`): merge with a dangling input
      exits 4 without output; verify `cargo test --test kernel_merge` passes
- [ ] 5.5 Update README "Commands" and "Exit contract" for the replay, prob,
      and merge refusals; verify each documented exit code matches a
      `cli_*` test asserting it

## 6. Integration

- [ ] 6.1 `just ci` passes

## Workflow follow-up

- Tracking: epic heaven-pn6.2. 2.1 → heaven-pn6.2.1, 2.2 → heaven-pn6.2.2,
  3.x → heaven-pn6.2.3 (duplicate arcs), heaven-pn6.2.4 (name collision),
  heaven-pn6.2.5 (top-level port), 4.1-4.2 → heaven-pn6.2.6, 4.3 →
  heaven-pn6.2.7, 5.1-5.2 → heaven-pn6.2.8, 5.3 + 5.5 (prob) →
  heaven-pn6.2.9, 5.4 + 5.5 (merge) → heaven-pn6.2.10, 1.1 →
  heaven-pn6.2.3, 6.1 + archive → heaven-pn6.2.11 (HITL).
- Archive after `spec-kernel-net-behavior` and `add-prob-solver` are
  archived.
- At archive: update `layer.md` rows `strict_parse`, `initial_seeding`, and
  `dangling_skips`.
