# kernel-net-behavior: exploration explores each state once (delta)

## MODIFIED Requirements

### Requirement: Exploration is bounded and honest about its limits

`heaven check` SHALL explore at most `--budget` states (default 100,000).
A state is a marking together with the gate-relevant priors and the outcome
uncertainty of the path that reached it. Each distinct state SHALL be
explored at most once, and the reported `states` SHALL count distinct
states only. Within budget it SHALL report `outcome: "exhausted"` with every
exploration finding and the explored state count; on budget exhaustion it
SHALL report `outcome: "unknown"` with NO exploration findings (a bounded
run that did not decide claims nothing) and exit 0. Static proved facts
(e.g. forged evidence) stand regardless of the outcome.

#### Scenario: Budget exhaustion reports unknown

- **WHEN** a growing net exceeds the state budget
- **THEN** check reports `outcome: "unknown"` with no exploration findings and
  exits 0

#### Scenario: Exhausted exploration reports states

- **WHEN** the full reachable space fits the budget
- **THEN** check reports `outcome: "exhausted"` with the explored state count

#### Scenario: Interleavings of independent transitions are explored once

- **WHEN** a net with no gates and no outcome-unknown transitions has `n`
  independent `det` transitions, each moving its own token from one place to
  another
- **THEN** check reports `outcome: "exhausted"` with exactly `2^n` states
  (256 for `n = 8` at the default budget)

#### Scenario: A dead marking reached by two orders is reported once

- **WHEN** two firing orders reach the same quiescent non-terminal marking
- **THEN** check reports exactly one Deadlock finding for that marking, with
  the witness of the first firing order in breadth-first order

## REMOVED Requirements

### Requirement: prob is declared, never simulated

**Reason**: `p` was specified to have no runtime effect, so exploration fired
a `prob` transition as an ordinary one and never modeled its failure. Failed
attempts are real dead ends, so the requirement is superseded.

**Migration**: see "A prob transition is an attempt with two outcomes" below;
the scenario "Prob has no runtime effect at v1" is replaced by the four
scenarios of that requirement.

## ADDED Requirements

### Requirement: A prob transition is an attempt with two outcomes

A `prob` transition SHALL declare `p` in [0, 1] at parse time. Exploration
SHALL treat each enabled `prob` transition as an attempt with two outcomes:
it fires (consumes its inputs, produces its outputs), explored when p > 0,
or it fails (consumes its inputs, produces nothing), explored when p < 1.
Apart from these boundary values, p SHALL NOT change any `check` finding.
Replay SHALL treat a logged `prob` event as a firing. Probabilities are
reported only by `heaven prob`.

#### Scenario: A failed prob attempt is explored

- **WHEN** a net's only path to its terminal is a `prob` transition with
  `p = 0.5`
- **THEN** check reports a Deadlock whose witness names the failed attempt
  as `<transition> (failed)`, and exits 3

#### Scenario: p never changes findings away from the boundaries

- **WHEN** the same net is checked with `p = 0.5` and with `p = 0.99`
- **THEN** both runs report identical findings and state counts

#### Scenario: Certain prob transitions explore one outcome

- **WHEN** a `prob` transition declares `p = 1`
- **THEN** exploration never takes its failure outcome, and with `p = 0` it
  never takes its firing outcome

#### Scenario: Replay counts a logged prob event as a firing

- **WHEN** a replay log contains an event for an enabled `prob` transition
- **THEN** the marking advances as for any firing, and no finding depends on
  `p`

