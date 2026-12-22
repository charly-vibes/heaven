# retry-loop-checker Specification

## Purpose
Defines the static retry-loop checker: cycles in a net's re-consumption graph
that no declared capacity or wired drain controls are reported as class-6
hypotheses with a cycle witness, without ever masking a violation.

## Requirements

### Requirement: Retry loops are detected statically in the re-consumption graph

The checker SHALL build the transition re-consumption graph over declared
places only (t1 → t2 when t1 produces a declared place that t2 consumes;
a self-loop when a transition consumes and produces the same place), take
its strongly connected components, and treat every component containing a
cycle as a retry loop. Undeclared places (already `DanglingArc` findings)
SHALL be excluded — hypotheses are never derived from ghost arcs.

#### Scenario: Undeclared places carry no cycle

- **WHEN** the only re-consumption candidate runs through an undeclared
  place (a `DanglingArc`)
- **THEN** no retry-loop finding is emitted for it

### Requirement: Uncontrolled loops are reported as class-6 hypotheses with a cycle witness

A retry loop SHALL be reported as one kind-`UncontrolledLoop` finding
(serialized `uncontrolled-loop`, class 6), label `hypothesis`, exactly when it
has no declared control: no place on the cycle declares a `capacity`, and no
loop transition consumes a drain place (a declared place no transition
produces into). The witness SHALL name the cycle as `t1 -> p1 -> t2 -> … -> t1`.
No retry-loop finding SHALL use the `UnreachableTerminal` kind.

#### Scenario: Two-transition retry cycle without budget is flagged

- **WHEN** a net contains a cycle (e.g. `attempt` producing `work`/`tried`,
  `retry` consuming `tried` and producing `work`) whose places carry no
  `capacity` and whose transitions consume no drain place
- **THEN** one `uncontrolled-loop`/`hypothesis` finding is emitted with
  exit 6, and the witness traces the cycle edge by edge

#### Scenario: Self-loop without budget is flagged

- **WHEN** a transition consumes and produces the same place, the place has
  no `capacity`, and the transition consumes no drain place
- **THEN** one `uncontrolled-loop` hypothesis is emitted naming the
  transition and the re-consumed place

#### Scenario: A declared-but-unwired budget place does not control the loop

- **WHEN** a drain place is declared but no loop transition consumes it,
  and the loop places carry no `capacity`
- **THEN** the hypothesis stands; the implicit token ceiling is still the
  loop's only control

#### Scenario: A loop finding is not a terminal claim

- **WHEN** a net declares no terminal place and contains an uncontrolled
  loop
- **THEN** the finding's kind is `uncontrolled-loop`, and no
  `unreachable-terminal` finding is emitted

### Requirement: Declared loop control suppresses the hypothesis

A loop SHALL NOT be flagged when any place on the cycle declares a
`capacity`, or when any transition inside the loop consumes a drain place.

#### Scenario: Capacity on the loop place is declared control

- **WHEN** a self-loop's place declares `capacity = 1`
- **THEN** no retry-loop finding is emitted for that net

#### Scenario: A wired drain place is a declared budget

- **WHEN** a loop transition consumes a declared place that no transition
  produces into
- **THEN** no retry-loop finding is emitted for that net

#### Scenario: The canonical corpus stays clean

- **WHEN** the checker runs over the canonical skill nets (loop places
  carry `capacity = 1`, drains declared)
- **THEN** no retry-loop finding is emitted for any of them

### Requirement: Nets without ceiling-only loops are never flagged

The check SHALL be about loops, not about ceiling reliance generally: an
acyclic net without capacities yields no retry-loop finding.

#### Scenario: Acyclic net without capacities is clean

- **WHEN** a net has no re-consumption cycle (e.g. `a -> b -> done`)
- **THEN** no retry-loop finding is emitted regardless of capacities

### Requirement: The hypothesis follows the class-6 disclosure discipline

The finding SHALL be label `hypothesis` (never proved: the ceiling bounds
every loop). Exit SHALL be the lowest class present — exit 6 when no
class-3/4 finding exists, and the hypothesis SHALL never mask a violation.
`heaven check` SHALL surface retry-loop hypotheses only when exploration
exhausts (`outcome: "exhausted"`); they SHALL be withheld on
`outcome: "unknown"` and on malformed documents (`outcome: "skipped"`),
matching how `reach`'s own `UnreachableTerminal` hypotheses behave.

#### Scenario: Exit 6 alone, exit 3 with a violation

- **WHEN** findings contain only retry-loop hypotheses, exit is 6
- **WHEN** a retry-loop hypothesis coexists with a proved deadlock, exit is
  3 (min-class rule) and both findings appear

#### Scenario: Budget exhaustion withholds the hypothesis

- **WHEN** `check` exhausts its state budget on a ceiling-only loop net
- **THEN** `outcome` is `"unknown"`, no retry-loop finding appears, and
  exit is 0

### Requirement: The checker is pure, static, and deterministic

The checker SHALL analyze only the parsed document — no exploration, no
marking simulation — and SHALL be deterministic: same document in, equal
findings out in equal order (sorted iteration; witness cycle from the
smallest-named loop member over sorted edges; one finding per uncontrolled
loop).

#### Scenario: Repeated checks are identical

- **WHEN** the same net is checked twice (with exploration in between)
- **THEN** both runs return equal findings in equal order
