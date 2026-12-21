# Proposal: fix-kernel-exploration

## Why

Bounded exploration, `heaven check`'s main guarantee, deduplicates states
only against states already *dequeued*. Every interleaving is therefore
expanded separately: a net of 8 independent transitions has 256 markings,
but exploration counts 109,601 states and returns `outcome: "unknown"` at
the default budget. A diamond net reports the same Deadlock once per firing
order. On top of that, `check` treats every `prob` transition as always
succeeding, while `heaven prob` (design D1 of `add-prob-solver`) models a
failed attempt as consuming its inputs. `check` can therefore report "no
deadlock" on a net whose failure branch deadlocks. Finally, the firing rule
is written out three times (reach, prob engine, replay), so these defects
have to be fixed in every copy (architecture review 2026-12-21: CORR-001,
EDGE-003, DRAFT-001, EXCL-001, EXCL-002).

## What Changes

- Exploration explores each distinct state at most once. A state is the
  marking plus the gate-relevant priors and the outcome uncertainty of the
  path that reached it. `states` counts distinct states, and each dead
  marking produces one Deadlock finding.
- **BREAKING**: `check` explores both outcomes of every enabled `prob`
  transition: the firing (p > 0) and the failed attempt that consumes its
  inputs and produces nothing (p < 1). Nets with `prob` transitions can gain
  Deadlock or UnreachableTerminal findings they did not report before.
- Internal, no behavior change: one shared firing-semantics module (ceiling,
  enabled predicate, fire, consume-only) used by reach, the prob engine, and
  replay. Exploration stops recomputing the gate-relevant prior set and
  stops cloning the witness path for every queued state.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `kernel-net-behavior`: "Exploration is bounded and honest about its
  limits" (states are distinct and each is explored once) and "prob is
  declared, never simulated" (`check` explores both prob outcomes; p still
  never changes a finding except at the boundary values 0 and 1).

## Impact

- Code: `src/reach.rs`, `src/prob/engine.rs`, `src/replay.rs`, and a new
  shared semantics module. Tests: `tests/kernel_reach.rs`,
  `tests/kernel_contracts.rs` (the test asserting no branching on p pins the
  old contract and gets updated), `tests/outcome_unknown.rs`, plus a new
  property test.
- Users: larger nets now decide within the default budget. Nets with `prob`
  transitions may report new findings, listed in CHANGELOG.
- Ordering: `kernel-net-behavior` is not yet a main spec. Archive this
  change after `spec-kernel-net-behavior`. Related: heaven-41o (reach/replay
  pretender limits), which the extraction partly addresses.
