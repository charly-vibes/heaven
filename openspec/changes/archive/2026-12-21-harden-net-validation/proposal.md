# Proposal: harden-net-validation

## Why

Several kinds of document that should be refused are trusted (architecture
review 2026-12-21):

- `in = ["a", "a"]` fires with one token: the second consume silently does
  nothing (CORR-002).
- `[net.initial] approved = 0` satisfies a gate that requires `approved`
  (CORR-007).
- An undeclared `[net.initial]` key enters the marking unnoticed (CORR-008).
- A place and a transition with the same name merge in diagrams and PNML
  (CORR-009).
- The top-level `[port.*]` table is parsed but never used (DRAFT-004).

Worse, only `heaven check` runs the static checks. `heaven replay`, the
runtime gate, accepts a net in which a `sem` transition mints evidence
(exit 0; `check` exits 3), and `heaven prob` reports `"solved"`,
probability `1`, for a terminal that does not exist (CORR-003, CORR-004,
DRAFT-002).

## What Changes

- **BREAKING**: parsing rejects, with exit 2 and a message naming the
  culprit:
  - a place listed twice in one transition's `in` or `out`;
  - a name declared as both a place and a transition;
  - a top-level `[port.<name>]` table. Ports are declared only on places.
- `[net.initial]` entries with count 0 seed no token and do not count as
  marked. A non-empty table still replaces auto-seeding.
- A `[net.initial]` key naming an undeclared place is a DanglingArc
  (class 4).
- **BREAKING**: `replay`, `prob`, and `merge` run the static checks before
  their engines:
  - Any DanglingArc refuses the run with exit 4: `outcome: "skipped"` for
    replay and prob, no glued output for merge.
  - Replay also refuses any class-3 static finding (ForgedEvidence) with
    exit 3 and replays no events.
  - `diagram` keeps rendering the raw parse. A render is never a finding.
- Internal, no behavior change: `HeavenError::Parse` stops serving as the
  catch-all for serialization failures. Exit codes are unchanged.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `kernel-net-behavior`:
  - "Net documents are strict TOML with kind-conditioned cells" (duplicate
    arcs, name collisions, no top-level port table);
  - "Initial marking comes from explicit counts or auto-sources" (zero
    counts);
  - "Dangling references abort exploration" (initial keys; replay, prob,
    and merge refuse too);
  - new requirement: replay refuses a net that fails static checks.
- `prob-solver`: new requirement: `heaven prob` refuses dangling nets with
  exit 4.

## Impact

- Code: `src/model.rs` (validation, `PortDecl` top-level field removed),
  `src/checks.rs`, `src/cli/{mod,commands}.rs`, `src/merge.rs` (port-table
  union removed), `src/lib.rs` (error variants). README "Commands" and
  "Exit contract".
- Fixture audit: no fixture uses a top-level port table, duplicate arcs, or
  zero initial counts, so the breaking parse changes hit no shipped net.
- Ordering: archive after `spec-kernel-net-behavior` and `add-prob-solver`.
