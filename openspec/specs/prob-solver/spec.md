# prob-solver Specification

## Purpose
Defines `heaven prob`: exact stochastic reachability over the kernel's own
bounded markings, where each declared `p` is an attempt probability, reported
as a rational with an honest unknown on budget exhaustion.

## Requirements

### Requirement: States are the kernel's own bounded markings

The solver SHALL build its state space from the kernel's own rules —
`initial_marking`, per-place ceilings (declared capacity else
`TOKEN_CEILING`), and the enabled/firing rule of `reach::explore`. States
SHALL dedup on the marking alone, and a marking holding any declared
terminal place SHALL be an absorbing success.

#### Scenario: Terminal contact absorbs

- **WHEN** a reachable marking holds a declared terminal place
- **THEN** it is absorbing — continuation is not explored, and the event
  `terminal marked` counts as happened with probability 1 from there

### Requirement: One step attempts every enabled transition once

A step SHALL attempt every transition enabled at step start exactly once,
in canonical declaration order, composed against the evolving marking.
A `prob` transition SHALL fire with probability p (consume + produce,
ceiling-capped) or fail with probability 1−p (consume its inputs, produce
nothing). Non-prob transitions SHALL have probability 1, and the branch
weights of one step SHALL sum to exactly 1.

#### Scenario: A failed prob attempt burns its inputs

- **WHEN** a prob edge with p = 0.5 is attempted from a marking holding
  exactly one token in its input place
- **THEN** the fail branch consumes that token and produces nothing — the
  successor has an empty marking and, with no other enabled transition,
  dead-ends without the terminal

#### Scenario: Acyclic prob edges multiply

- **WHEN** a chain of two prob edges (p = 0.5 each) leads to the terminal
- **THEN** the reported probability is exactly 1/4

### Requirement: Probabilities are exact rationals derived from declared decimals

All arithmetic SHALL be exact rational (reduced, checked, no float
accumulation). A declared p SHALL be interpreted as the shortest
round-tripping decimal of its parsed f64 — the decimal the TOML declared.
Reports SHALL render probabilities exactly (`n`/`n/d`, or a terminating
decimal when the reduced denominator splits into 2s and 5s); no
non-terminating decimal SHALL ever be pretended.

#### Scenario: Declared 0.9 is the rational 9/10

- **WHEN** a prob edge declares `p = 0.9`
- **THEN** the solver uses exactly 9/10 — not the f64 mantissa

#### Scenario: Non-terminating results are shown as fractions

- **WHEN** an exact probability is 1/3
- **THEN** it renders as `1/3` — no decimal approximation is claimed

### Requirement: A bounded run that cannot decide claims nothing

The solver SHALL bound its DTMC build at `STATE_BUDGET` states (default
4096) and its exact elimination work at a declared op limit; exceeding
either SHALL report outcome `unknown` with every probability `None` —
never a truncated or partial number.

#### Scenario: Budget exhaustion reports unknown

- **WHEN** the reachable space exceeds the budget (e.g. `--budget 2` on a
  two-edge chain needing three states)
- **THEN** the run reports outcome `unknown` with null probabilities and
  exits 0

### Requirement: The guarantee target is reported per declared terminal

The report SHALL list, per declared terminal place in declaration order,
the exact probability of ever marking it; the guarantee target is the
first declared terminal. A net declaring no terminal SHALL report no
target (honest N/A), not a fabricated probability.

#### Scenario: Glued-4 reports verified

- **WHEN** the glued-4 reference net is solved (terminal `verified`, one
  prob edge p = 0.9 with a re-minting retry loop)
- **THEN** the exact probability is 1 — geometric retry
  0.9/(1−0.1) — and the ignored research-oracle test records the 0.874329
  divergence against the 64-state research net without tuning the fixture

#### Scenario: No declared terminal is an honest N/A

- **WHEN** a net declares no `terminal` places
- **THEN** the target is null and no probability is invented

### Requirement: heaven prob exits 0 solved-or-unknown and 2 on usage errors

`heaven prob <net> [--budget N]` SHALL emit the genesis JSON envelope and
exit 0 when the run solved or honestly reported unknown; parse and
validation failures — including a `prob` edge whose p lies outside
[0, 1] — SHALL exit 2 as usage errors, naming the offending transition,
never findings.

#### Scenario: p outside the unit interval is a usage error

- **WHEN** a net declares `kind = "prob"` with `p = 1.5` and is solved via
  `heaven prob`
- **THEN** the run exits 2 and the message names the transition and the
  [0, 1] constraint

#### Scenario: Solved run exits zero with the envelope

- **WHEN** the two-edge p = 0.5 chain is solved via `heaven prob --json`
- **THEN** the envelope is ok with probability `1/4` and exact decimal
  `0.25`, exit 0

### Requirement: heaven prob refuses nets with dangling references

`heaven prob` SHALL run the static well-formedness checks before building
the chain. When any DanglingArc is present, it SHALL report the findings with
`outcome: "skipped"`, no `probability`, and exit 4. It never computes a
number for a ghost place.

#### Scenario: Undeclared terminal yields no probability

- **WHEN** a net declares `terminal = ["z"]` and a transition producing into
  `z`, but no `[place.z]`
- **THEN** `heaven prob` reports two DanglingArc findings, `outcome:
  "skipped"`, `probability: null`, and exits 4
