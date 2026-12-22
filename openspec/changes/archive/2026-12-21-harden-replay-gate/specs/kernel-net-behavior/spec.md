# kernel-net-behavior: replay enforces declarations, not just ordering (delta)

## MODIFIED Requirements

### Requirement: Replay validates firing logs as the runtime gate

`heaven replay` SHALL validate a JSONL firing log against the net. An event
carries `transition` (required), `exit`, and `actor`; unknown fields in log
lines are ignored at v1, so logs are lenient where nets are strict (D3).
Blank lines are skipped; a malformed log line is a parse error (exit 2).
The kernel SHALL report ReplayMismatch (class 3, proved) for:
- an unknown transition;
- a `det` event whose exit is absent or differs from `expect_exit`;
- a `sem` event with no actor, or with an actor outside the declared judges;
- an event whose transition is not enabled at that marking;
- an event after which a place holds more tokens than its declared
  `capacity`.

A non-enabled event SHALL NOT advance the marking. Kind-contract and
capacity violations are recorded while the event still advances: the lie is
found, the token movement is counted. Gate violations are reported per event
without deduplication. Replay firing is not bounded by the implicit ceiling,
because a logged event happened. With `--require-terminal`, a log that ends
with no declared terminal place marked SHALL be a ReplayMismatch naming the
final marking. Every replay witness SHALL name its event by the 1-based
physical line of the log file.

#### Scenario: Log lines are lenient

- **WHEN** a log has events with `transition` (required), `exit`, `actor`,
  unknown extra fields, or blank lines
- **THEN** unknown fields are ignored and blank lines skipped (D3: logs are
  lenient where nets are strict); a malformed line is a parse error (exit 2)

#### Scenario: Mismatch catalogue

- **WHEN** an event names an unknown transition, a `det` event's exit is
  absent or differs from `expect_exit`, a `sem` event has no actor or an actor
  outside the declared judges, the transition is not enabled at that marking,
  or the event leaves a place above its declared `capacity`
- **THEN** a ReplayMismatch is reported; gate violations are reported per
  event without deduplication

#### Scenario: Replay firing is not ceiling-bounded

- **WHEN** a logged event fires beyond the token ceiling
- **THEN** it still fires — a logged event happened; the lie is found, the
  token movement is counted

#### Scenario: Det exit lie is a mismatch

- **WHEN** a `det` event reports an exit different from the declared
  `expect_exit`
- **THEN** a ReplayMismatch finding witnesses the expected and reported exits

#### Scenario: Self-approval is refused

- **WHEN** a `sem` event is vouched by an actor outside the declared judges
- **THEN** a ReplayMismatch finding names the actor and the declared judges

#### Scenario: Non-enabled event does not advance

- **WHEN** an event fires a transition whose inputs hold no tokens
- **THEN** a ReplayMismatch finding names the missing inputs and the marking
  is left unchanged

#### Scenario: Exceeding a declared capacity is a mismatch

- **WHEN** place `x` declares `capacity = 1` and the log fires, three times,
  a transition that produces into `x` without consuming it
- **THEN** replay reports a ReplayMismatch for the second and the third
  events, naming `x`, its capacity, and the resulting count, and exits 3

#### Scenario: The implicit ceiling is not a runtime bound

- **WHEN** a place without a declared capacity receives a ninth token in a
  replayed log
- **THEN** no finding is reported for it

#### Scenario: An unfinished log fails only on request

- **WHEN** a conforming log ends before any terminal place is marked
- **THEN** replay exits 0 without `--require-terminal`, and with
  `--require-terminal` reports a ReplayMismatch naming the final marking and
  exits 3

#### Scenario: Witnesses cite the log line

- **WHEN** the third line of a log is a blank line and the fourth holds an
  unknown transition
- **THEN** the ReplayMismatch witness begins `log line 4:`
