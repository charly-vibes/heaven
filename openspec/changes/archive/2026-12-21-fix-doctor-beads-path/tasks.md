# Tasks: fix-doctor-beads-path

## 1. Correspondence wiring

- [x] 1.1 Declare one contract flag per scenario under
      `.espectacular/changes/fix-doctor-beads-path/doctor-checks/`; verify
      `ah check --changes fix-doctor-beads-path` lists them

## 2. Directory resolution (RED → GREEN)

- [x] 2.1 RED (`tests/doctor_checks.rs`): a temp root with only
      `.ddl/beads/issues.jsonl` and an injected `BEADS_DIR=.ddl/beads`
      passes; with no override, the failure message names
      `<root>/.beads/issues.jsonl` and `BEADS_DIR`; verify they fail at HEAD
- [x] 2.2 GREEN: `beads_dir(root, env: Option<OsString>)` resolution (D1,
      D3), the same directory passed as `BEADS_DIR` to `bd list --json`;
      verify `doctor_checks` passes

## 3. Repository wiring

- [x] 3.1 Add the `.beads -> .ddl/beads` symlink (D2, separate chore
      commit); verify `bd where` resolves without `BEADS_DIR` and
      `heaven doctor` reports `fail: 0`

## 4. Integration

- [x] 4.1 `just ci` passes

## Workflow follow-up

- Tracking: epic heaven-pn6.7. 1.1 + 2.x → heaven-pn6.7.1, 3.1 →
  heaven-pn6.7.2, 4.1 + archive → heaven-pn6.7.3 (HITL).
- Archive after `add-genesis-doctorcheck`.
