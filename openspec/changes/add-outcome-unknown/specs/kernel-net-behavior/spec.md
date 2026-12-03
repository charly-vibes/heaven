# kernel-net-behavior — outcome-unknown as first-class (delta)

## ADDED Requirements

### Requirement: Outcome uncertainty is a declared transition cell

A transition SHALL be allowed to declare `outcome = "unknown"` — its
operation may have taken effect remotely even though its local result is
unresolved (e.g. a timed-out request). `"unknown"` SHALL be the only
accepted value: any other value is a parse error at exit 2 naming the
transition. When the cell is absent — the only v0.1 shape — the document
SHALL parse identically to v0.1: unknown fields are still rejected, and no
other behavior changes.

#### Scenario: The declared cell parses first-class

- **WHEN** a net declares a transition with `outcome = "unknown"`
- **THEN** parsing succeeds and the transition is marked outcome-unknown

#### Scenario: Any other value is rejected

- **WHEN** a net declares `outcome = "maybe"` on a transition
- **THEN** parsing fails with exit 2 and the message names the transition
  and the rejected value

#### Scenario: Nets without the cell are untouched

- **WHEN** a v0.1 net carries no `outcome` key
- **THEN** it parses and explores identically to v0.1, and a mistyped key
  (`outcomee`) is still rejected as an unknown field

### Requirement: Exploration never proves a terminal through an unresolved outcome

Exploration SHALL treat an outcome-unknown transition as fireable (the
operation was issued) while tracking per-path passage through one; the
uncertainty bit joins the reachability dedup key. A terminal reached only
through such paths SHALL NOT be a proved clean pass: exploration SHALL
yield an `UnreachableTerminal` finding (class 6) labeled `unknown` whose
witness names the uncertain transition. A clean path to the terminal SHALL
still prove it.

#### Scenario: Terminal only through unknown outcome is honest, not a false success

- **WHEN** a net's terminal is reachable solely through an outcome-unknown
  transition
- **THEN** exploration reports `UnreachableTerminal` labeled `unknown` with
  a witness naming that transition and the firing path, and the run exits 6
  — never a clean pass

#### Scenario: A clean path still proves the terminal

- **WHEN** the same terminal is also reachable without any outcome-unknown
  firing
- **THEN** exploration reports no findings and exits 0 — the uncertain twin
  path suppresses nothing

### Requirement: Uncertainty poisons only the terminal claim

Model-internal facts downstream of an uncertain firing SHALL stay proved:
a deadlock or gate violation there is a fact about the net (class 3). On
budget exhaustion, all exploration findings — uncertain-terminal ones
included — SHALL be discarded with `outcome: "unknown"` and exit 0, as in
v0.1.

#### Scenario: Structure downstream of an uncertain firing stays proved

- **WHEN** a marking reached only after an outcome-unknown firing has no
  enabled transitions and no terminal token
- **THEN** exploration reports a proved `Deadlock` (class 3) — the
  unreconciled uncertainty deadlocking is a net defect

#### Scenario: Budget exhaustion keeps the exit-0 contract

- **WHEN** exploration of a net with outcome-unknown transitions exceeds
  the budget
- **THEN** the report is `outcome: "unknown"` with no exploration findings
  and exit 0

### Requirement: Replay records the unresolved remote outcome

When a logged event fires a transition that declares
`outcome = "unknown"`, replay SHALL record an `UnknownOutcome` finding
(class 6, label `unknown`) whose witness names the event, the transition,
and the owed reconciliation before a duplicative retry. The marking SHALL
still advance (the event happened in the world). A non-enabled event SHALL
record nothing — it cannot have fired, so no outcome is uncertain.

#### Scenario: A fired uncertain event is recorded

- **WHEN** a log event fires an outcome-unknown transition with its local
  exit matching `expect_exit`
- **THEN** replay reports exactly one `UnknownOutcome` finding and the run
  exits 6 — the log conforms, the remote outcome stays open

#### Scenario: A known-outcome replay stays clean

- **WHEN** a log fires only transitions without the declaration, all
  conforming
- **THEN** replay reports no findings and exits 0 — no fact is invented
