# Proposal: fix-doctor-beads-path

## Why

`heaven doctor` exits 1 in its own repository: the `heaven.beads-export`
check reads the hardcoded path `.beads/issues.jsonl`, but the ddl 0.15
fleet pass (0114b94) moved the beads data to `.ddl/beads/` (architecture
review 2026-12-21, CORR-011). `bd` itself only finds the workspace when
`BEADS_DIR` points there (`bd where` fails without it). The same pass gave
`.wai` a compatibility symlink, but not `.beads`.

## What Changes

- The beads check resolves the beads directory the way `bd` does: `$BEADS_DIR`
  when set (relative paths resolved against the repository root), else
  `<root>/.beads`. It reads `issues.jsonl` there, and its messages name the
  resolved path.
- The `bd list --json` comparison runs with the same `BEADS_DIR`, so both
  sides of the freshness check see the same workspace.
- Repository wiring: add `.beads -> .ddl/beads` (mirroring `.wai ->
  .ddl/wai`), so `bd` and `heaven doctor` work in this repository without
  environment setup.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `doctor-checks`: "beads export freshness" (directory resolution via
  `BEADS_DIR`, and the resolved path in messages).

## Impact

- Code: `src/doctor.rs`. Tests: `tests/doctor_checks.rs`. Repository: one
  committed symlink.
- Ordering: archive after `add-genesis-doctorcheck`.
