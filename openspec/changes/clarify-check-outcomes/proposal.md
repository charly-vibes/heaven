# Proposal: clarify-check-outcomes

## Why

Consumers act on a finding's `kind`, its `label`, and the process exit
code. Today all three can mislead (architecture review 2026-12-21):

- **CLAR-001**: retry-loop hypotheses are emitted as
  `kind: "unreachable-terminal"`, even for nets that declare no terminal.
- **EDGE-001**: a dead marking that exists only because an output place sat
  at the *implicit* ceiling of 8 is reported as `deadlock`, label `proved`,
  exit 3. For example, `gen: in=[s] out=[s,acc]` "deadlocks" after 8
  firings, although without that artificial bound it never stops.
- **CLAR-002**: exit 0 means both "clean" and "undecided": a run that hit
  its budget and proved nothing passes any exit-code gate. CI and harness
  hooks read exit codes, not envelopes.
- **CLAR-004**: the label vocabulary lists `sampled` (never emitted) and
  calls `unknown` reserved, although `add-outcome-unknown` emits it.

## What Changes

- **BREAKING** (JSON kind): retry-loop hypotheses get their own kind,
  `uncontrolled-loop` (class 6, label `hypothesis`).
- **BREAKING** (exit 3 → 6): a quiescent non-terminal marking in which some
  transition has every input marked, but is blocked only by an output place
  that has no declared capacity and sits at the implicit ceiling, is a
  `ceiling-deadlock` finding (class 6, label `hypothesis`). Its witness
  names the blocking place, e.g. `(implicit ceiling 8 on `acc`)`. Dead
  markings without such a transition stay `deadlock` / `proved` / class 3.
- New `--fail-on-unknown` on `heaven check` and `heaven prob`: an undecided
  run (`outcome: "unknown"`) exits 5 instead of 0. The default is unchanged.
- The label vocabulary becomes `proved`, `hypothesis`, `unknown`. The
  never-emitted `sampled` is removed.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `kernel-net-behavior`:
  - "Findings carry kind, class, label, and witness" (new kinds, label
    vocabulary);
  - "Deadlock is a proved quiescent non-terminal marking" (ceiling-induced
    dead markings are hypotheses);
  - "Exit codes and envelopes are the command contract" (exit 5 under
    `--fail-on-unknown`).
- `retry-loop-checker`: "Uncontrolled loops are reported as class-6
  hypotheses with a cycle witness" (kind `uncontrolled-loop`).

## Impact

- Code: `src/checks.rs` (kinds, classes, labels), `src/retry.rs`,
  `src/reach.rs` (dead-marking classification), `src/cli/{mod,commands}.rs`
  (flag). Tests: `retry_checker`, `kernel_reach`, `cli_check`, `prob_cli`,
  `pbt_ceiling`.
- Downstream consumers matching `unreachable-terminal` for loop findings,
  or relying on exit 3 for ceiling-only dead markings, must update.
  CHANGELOG lists both.
- Lands after `fix-kernel-exploration` (shared semantics module and reach
  changes). Archive after `spec-kernel-net-behavior` and
  `add-retry-loop-checker`.
