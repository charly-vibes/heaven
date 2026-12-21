# Design: fix-doctor-beads-path

## Context

`doctor::BeadsExport::run` joins `repo_root` with `.beads/issues.jsonl`,
and `bd_mismatch_finding` runs `bd list --json` in the process environment.
In this repository, the data lives at `.ddl/beads/` (ddl 0.15 layout), and
`bd` resolves a workspace only through `BEADS_DIR` or a `.beads` directory.

## Goals / Non-Goals

**Goals:** the check agrees with `bd` about where the workspace is, and
this repository passes `heaven doctor`.

**Non-Goals:** knowing about ddl layouts (`.ddl/…`) inside heaven; any bd
dolt or sync behavior.

## Decisions

### D1: Mirror bd's resolution, don't hardcode ddl

Resolve `BEADS_DIR` (relative to `repo_root`) or `.beads`. Hardcoding
`.ddl/beads` as a fallback was rejected: it would couple heaven to one
toolchain's layout and could disagree with what `bd` actually opens.

### D2: The compatibility symlink is repository wiring

`.beads -> .ddl/beads` follows the precedent ddl set with `.wai ->
.ddl/wai` (d0c4437), and fixes `bd` and `heaven doctor` together, with no
per-shell environment. It is committed as its own chore. The doctor fix
stands alone either way.

### D3: Tests set `BEADS_DIR` explicitly

Tests pass the variable to the check through a root-scoped helper, never by
mutating the test process environment (`std::env::set_var` races between
parallel tests). The resolution function takes `Option<OsString>` so tests
inject it.

## Risks / Trade-offs

- [`BEADS_DIR` points outside the repository] → allowed, matching `bd`. The
  check stays read-only.
