# Proposal: harden-replay-gate

## Why

`heaven replay` is the runtime gate, but it misses three things a harness
needs (architecture review 2026-12-21):

- **EDGE-002**: it ignores declared capacities (kernel design D7). The
  modeling idioms the README and D6 present, such as a capacity-1 mutex,
  worktree exclusivity, or a bounded budget, are never enforced at runtime:
  filling a `capacity = 1` place three times replays with exit 0.
- **EDGE-004**: it accepts a log that stops before any terminal place is
  marked, with no way to ask "did the run actually finish?".
- **CLAR-005**: witnesses number events from 0 ("event 0"), while log parse
  errors number lines from 1 ("log line 1"), so the two point at different
  lines of the same file.

## What Changes

- **BREAKING**: an event that leaves a place above its *declared* `capacity`
  is a ReplayMismatch (class 3, proved). The marking still advances, in the
  spirit of D7 ("the event happened; the lie is found"). The implicit
  ceiling of 8 is still not enforced at runtime, since it is an exploration
  bound, not a declaration.
- New `heaven replay --require-terminal`: a conforming log that ends with
  no declared terminal place marked is a ReplayMismatch (class 3) naming the
  final marking. Without the flag, prefix validation is unchanged.
- **BREAKING** (witness text): replay witnesses name the event by its
  1-based physical line in the log file (`log line 3: ...`), the same
  numbering as log parse errors.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `kernel-net-behavior`: "Replay validates firing logs as the runtime gate"
  (declared-capacity overflow, `--require-terminal`, line-numbered
  witnesses).

## Impact

- Code: `src/replay.rs`, `src/cli/{mod,commands}.rs` (flag, line numbers
  carried from `read_log`). Tests: `tests/kernel_replay.rs`,
  `tests/cli_replay.rs`, `tests/outcome_unknown.rs` (witness text).
- Depends on `fix-kernel-exploration` task 2.1 (shared `fire_unbounded`)
  to avoid editing the duplicated firing code.
- Ordering: archive after `spec-kernel-net-behavior` and
  `add-outcome-unknown`.
