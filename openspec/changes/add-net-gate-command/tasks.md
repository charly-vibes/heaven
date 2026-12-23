# Tasks: add-net-gate-command

## 1. Correspondence wiring

- [x] 1.1 One contract flag per scenario under
      `.espectacular/changes/add-net-gate-command/`

## 2. Gate (heaven-8l9)

- [x] 2.1 RED then GREEN: `src/gate.rs` decision function on replay's state
- [x] 2.2 RED then GREEN: `heaven gate` command, exits 0, 3, 5, 2

## 3. Claude Code hook

- [x] 3.1 RED then GREEN: bindings, command matching, tree fingerprint
- [x] 3.2 RED then GREEN: pre and post handling on captured payloads
- [x] 3.3 `heaven hook claude-code` command, `--audit`, `--state-dir`

## 4. Example and docs

- [x] 4.1 `examples/commit-gate.toml` and its binding file, checked by tests
- [x] 4.2 Guide page, CLI reference, status, FAQ, changelog

## 5. Trial

- [x] 5.1 Real agent runs, audited and gated, on the same tasks
- [ ] 5.2 Report and go or no-go call

## 6. Integration

- [x] 6.1 `just ci` and `ah check --changes add-net-gate-command` pass
