# Design: harden-replay-gate

## Context

`replay::replay` adds produced tokens with
`*marking.entry(p).or_insert(0) += 1` and never consults `capacity`. That is
by design (kernel D7: "Replay firing ignores ceilings: a logged event
happened; capacities are modeling bounds"). `read_log` skips blank lines and
discards line numbers, and witnesses use the event's index in the filtered
vector (`event {i}`, 0-based). The loop ends without inspecting the final
marking.

## Goals / Non-Goals

**Goals:**
- A declared capacity is a contract the runtime gate checks.
- The harness can require completion.
- One numbering scheme across replay output.

**Non-Goals:**
- Enforcing the implicit `TOKEN_CEILING` at runtime.
- Making `--require-terminal` the default (it would change the exit for
  every prefix log, and harnesses validating in-flight runs need prefixes).

## Decisions

### D1: Capacity overflow is found, the movement is counted

Chosen by the user (2026-12-21). After firing an enabled event, each output
place with a declared `capacity` whose count exceeds it yields a
ReplayMismatch. The marking keeps the over-capacity count, the same
"punish the lie, count the movement" stance D7 takes for exit-code lies, so
later events are judged against what actually happened. Alternative: keep
D7 and correct the README. Rejected, since capacity idioms would remain
unenforceable at runtime. Kernel design D7 is amended accordingly at
archive.

### D2: `--require-terminal` is an opt-in end-of-log check

After the last event, if no `doc.net.terminal` place holds a token, emit
one ReplayMismatch: "log ends with no terminal marked (final marking
{...})". A net declaring no terminal cannot be satisfied, so the flag then
reports usage exit 2 ("--require-terminal needs a declared terminal").
This avoids an always-failing check.

### D3: Line numbers travel with events

`read_log` returns `(line_no, ReplayEvent)` pairs with 1-based physical
line numbers, the numbering its parse errors already use. Every replay
witness, including `UnknownOutcome` from `add-outcome-unknown`, renders
`log line N:`. The JSON finding shape is unchanged: only witness text
changes.

## Risks / Trade-offs

- [Harnesses with logs that overflow declared capacities now exit 3] →
  intended. The CHANGELOG calls it BREAKING.
- [Tests asserting `event 0` witness text] → updated in the same commit as
  D3. No spec scenario pinned the old numbering.
- [Overflow findings cascade when one early overflow persists] → report
  only on the event that makes a place exceed its capacity, or exceed it
  further (count increases above capacity), not on every later event.
