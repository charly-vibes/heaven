# kernel-net-behavior Specification

## Purpose
Defines what the heaven kernel does with a skill net: how documents parse, the
firing rule and token ceiling, which findings `check`, `replay`, and `merge`
report (kind, class, label, witness), how exploration stays bounded and
honest, and the exit-code and envelope contract every command obeys.

## Requirements

### Requirement: Net documents are strict TOML with kind-conditioned cells

A net document SHALL parse only when every field is known
(`deny_unknown_fields`) and every kind-conditioned cell is present and
well-typed: `det` carries `expect_exit`, `sem` non-empty `judges`, `prob` `p`
in [0, 1]. A transition SHALL NOT list a place twice in `in` or `out`, and no
name SHALL be both a place and a transition. Parse failures are usage errors
(exit 2, naming the offending transition or place), never findings.

#### Scenario: Det without an expect-exit cell is a parse error

- **WHEN** a net declares a `det` transition without `expect_exit`
- **THEN** parsing fails with exit 2 and the message names the transition

#### Scenario: Unknown fields are rejected

- **WHEN** any table carries a key outside its declared shape
- **THEN** parsing fails with exit 2; unknown fields are never tolerated

#### Scenario: A duplicate input arc is a parse error

- **WHEN** a transition declares `in = ["a", "a"]`
- **THEN** parsing fails with exit 2 and the message names the transition and
  the place `a`; the transition never fires on one token

#### Scenario: A place and a transition sharing a name is a parse error

- **WHEN** a net declares both `[place.run]` and `[transition.run]`
- **THEN** parsing fails with exit 2 and the message names `run`

#### Scenario: A top-level port table is rejected

- **WHEN** a net declares `[port.seam]` outside any place
- **THEN** parsing fails with exit 2 as an unknown field; the port is
  declared as `port = { role = "..." }` on the place instead

#### Scenario: Header cells default

- **WHEN** a net declares `[net]` with only `name`
- **THEN** it parses with `version` `0.1.0` and empty `terminal` and
  `initial`; a `[net]` without `name` fails to parse

#### Scenario: Sem and prob cells are validated

- **WHEN** a `sem` transition has no `judges`, or a `prob` transition has `p`
  outside [0, 1]
- **THEN** parsing fails with exit 2 and the message names the transition

### Requirement: Initial marking comes from explicit counts or auto-sources

The kernel SHALL seed the initial marking from explicit `[net.initial]` counts
when that table is non-empty, and otherwise SHALL seed one token in every
declared place with no incoming arc (auto-sources). An explicit count of zero
SHALL seed no token: the place is not marked and does not satisfy a gate prior.

#### Scenario: Explicit initial replaces auto-seeding

- **WHEN** `[net.initial]` names some places and a declared auto-source place
  is absent from it
- **THEN** the auto-source place starts with zero tokens; explicit counts
  replace the default entirely

#### Scenario: Auto-sources start marked

- **WHEN** a net declares no `[net.initial]` counts
- **THEN** every place with no incoming arc starts with one token

#### Scenario: A zero count does not satisfy a gate

- **WHEN** `[net.initial]` declares `s = 1` and `approved = 0`, place `done`
  is gated on `approved`, and transition `ship` moves `s` to `done`
- **THEN** check reports a GateViolation for `ship` producing into `done`, and
  replaying a `ship` event reports the same GateViolation

### Requirement: Firing is enabled, conservative, and ceiling-bounded

The kernel SHALL treat a transition as enabled exactly when every input place
holds at least one token and every output place is below its ceiling or is an
input of the same transition (self-loop). Firing SHALL consume one token per
input and produce one token per output, never exceeding any ceiling. A
place's ceiling is its declared `capacity`, else the implicit per-place
default of 8 (`TOKEN_CEILING`).

#### Scenario: Multi-input synchronization consumes from each

- **WHEN** a transition lists two inputs and both hold tokens
- **THEN** firing consumes one token from each in a single step

#### Scenario: Production respects the ceiling

- **WHEN** an output place sits at its ceiling
- **THEN** the transition is disabled — no marking ever holds more tokens in a
  place than its ceiling (self-loop consumption excepted)

### Requirement: Exploration is bounded and honest about its limits

`heaven check` SHALL explore at most `--budget` states (default 100,000).
Each distinct state (a marking with the gate-relevant priors and outcome
uncertainty of its path) SHALL be explored at most once and counted once.
Within budget it SHALL report `outcome: "exhausted"` with every exploration
finding and the state count; on exhaustion it SHALL report
`outcome: "unknown"` with NO exploration findings and exit 0.

#### Scenario: Budget exhaustion reports unknown

- **WHEN** a growing net exceeds the state budget
- **THEN** check reports `outcome: "unknown"` with no exploration findings and
  exits 0

#### Scenario: Static proved facts stand when exploration is unknown

- **WHEN** a net with a static proved fact (e.g. forged evidence) exceeds the
  state budget
- **THEN** the proved fact is still reported alongside `outcome: "unknown"`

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

### Requirement: Findings carry kind, class, label, and witness

Every finding SHALL name its kind, epistemic label, and witness, and the run
exit SHALL be the lowest-numbered class present (0 when clean). Kinds SHALL
fall into class 3 (violations), 4 (malformed documents), or 6 (hypotheses).
Labels SHALL be exactly `proved`, `hypothesis`, or `unknown`; no other label
is emitted.

#### Scenario: Kinds map to classes

- **WHEN** findings are classified
- **THEN** violations — Deadlock, GateViolation, ForgedEvidence,
  ReplayMismatch, MergeConflict — are class 3; malformed documents —
  DanglingArc — are class 4; hypotheses — UnreachableTerminal,
  UnknownOutcome, CeilingDeadlock, UncontrolledLoop — are class 6

#### Scenario: Labels state epistemic strength

- **WHEN** a finding is labelled
- **THEN** `proved` means established by exhaustive exploration within the
  stated bounds, `hypothesis` means suspected, never verified, and `unknown`
  means undecided because a remote outcome is unresolved

#### Scenario: Exit code is the lowest class present

- **WHEN** findings of classes 3 and 6 are both present
- **THEN** the run exits 3; the lowest class wins

#### Scenario: The label vocabulary is closed

- **WHEN** any command emits findings for any net in the fixture corpus
- **THEN** every finding's label is one of `proved`, `hypothesis`, `unknown`

### Requirement: Dangling references abort exploration

An arc, gate prior, terminal declaration, or `[net.initial]` key naming an
undeclared place SHALL be a DanglingArc finding (class 4, proved). The kernel
SHALL NOT explore, replay, solve, or glue a document carrying any DanglingArc,
so ghost places never enter markings: check, replay, and prob report the
findings with `outcome: "skipped"`; merge reports them without glued output;
each exits 4.

#### Scenario: Dangling arcs skip exploration

- **WHEN** a transition references an undeclared place
- **THEN** check reports the DanglingArc with outcome `skipped` and exits 4

#### Scenario: An undeclared initial key is dangling

- **WHEN** `[net.initial]` names a place no `[place.*]` declares
- **THEN** check reports a DanglingArc naming the key, outcome `skipped`,
  exit 4

#### Scenario: Merge refuses a dangling input

- **WHEN** either merge input carries a DanglingArc
- **THEN** merge reports the findings, writes no glued net, and exits 4

### Requirement: Deadlock is a proved quiescent non-terminal marking

A reachable marking with no enabled transitions and no token in a declared
terminal place SHALL be a Deadlock (class 3, proved) witnessing its firing
sequence, unless some transition has every input marked and is disabled only
by an output place with no declared capacity at the implicit ceiling. That
marking SHALL be a CeilingDeadlock (class 6, hypothesis) naming each blocking
place. A quiescent marking holding a terminal token is a clean stop.

#### Scenario: Quiescent non-terminal marking is a deadlock

- **WHEN** exploration reaches a marking where nothing is enabled and no
  terminal place holds a token
- **THEN** a Deadlock finding witnesses the exact path, e.g. `init -> … -> …`

#### Scenario: A dead marking caused by the implicit ceiling is a hypothesis

- **WHEN** a net declares `[net.initial] s = 1` and a single transition
  `gen` with `in = ["s"]` and `out = ["s", "acc"]`, and `acc` declares no
  capacity
- **THEN** check reports a CeilingDeadlock labeled `hypothesis` whose witness
  names `acc` and the implicit ceiling, reports no Deadlock, and exits 6
  absent lower-class findings

#### Scenario: A declared capacity makes the dead marking a proved deadlock

- **WHEN** the same net declares `capacity = 8` on `acc`
- **THEN** check reports a Deadlock labeled `proved` and exits 3

### Requirement: Unreached terminals are hypotheses

After exploring the full reachable space, a declared terminal place that was
never marked SHALL yield an UnreachableTerminal finding (class 6, hypothesis)
witnessing the explored state count — bounded-scope suspicion, never a
violation claim.

#### Scenario: Unreachable terminal is a hypothesis

- **WHEN** exploration exhausts the space without ever marking a declared
  terminal
- **THEN** the finding is labeled hypothesis and the run exits 6 absent
  lower-class findings

### Requirement: Gates close every path into a place

Producing into a gated place whose `requires_prior` was never marked earlier
on the same path SHALL be a GateViolation finding (class 3, proved).
Reachability SHALL explore prior-bearing and prior-less paths to the same
marking separately — a violation is never hidden by a prior-bearing path
that arrived first — and SHALL deduplicate the violation per (transition,
gated place).

#### Scenario: Producing without prior is a gate violation

- **WHEN** a firing sequence produces into a gated place without having
  marked its required prior
- **THEN** a GateViolation finding names the transition, the gated place, and
  the missing prior

### Requirement: Only det mints evidence

A non-`det` transition producing into an evidence place SHALL be a
ForgedEvidence finding (class 3, proved). The check is static: it stands even
when exploration ends unknown.

#### Scenario: Sem producing evidence is forged

- **WHEN** a `sem` transition produces into an evidence place
- **THEN** a ForgedEvidence finding names the transition and the place — the
  agent cannot mint evidence by claiming it

### Requirement: Replay validates firing logs as the runtime gate

`heaven replay` SHALL validate a JSONL firing log (events carry `transition`,
`exit`, `actor`). It SHALL report ReplayMismatch (class 3, proved) for an
unknown transition, a `det` or `sem` kind-contract lie, a non-enabled event,
or a place above its declared `capacity`. A non-enabled event SHALL NOT
advance the marking; other mismatches do. Every witness SHALL cite the
1-based physical log line. `--require-terminal` makes a log ending without a
marked terminal a ReplayMismatch.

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

### Requirement: Composition glues only through declared ports

`heaven merge` SHALL fuse same-named places exactly when both documents
declare them as ports with compatible roles and capacities and, if both
gate, the same `requires_prior`. Duplicate transition names SHALL conflict.
Any conflict SHALL abort the glue, reporting every conflict at exit 3. A
successful glue SHALL seed exactly what each side seeds on its own, union
terminals, and name the result `a+b`. Merge is binary.

#### Scenario: Compatibility rules

- **WHEN** two same-named ports are compared
- **THEN** roles are compatible when one side produces and the other consumes
  (`out` + `in`) or either is `io`; capacities are compatible when one is
  unset or both are equal; and when both declare a gate the `requires_prior`
  places must be equal

#### Scenario: Successful glue shape

- **WHEN** a glue succeeds
- **THEN** `a`'s place declarations are kept (capacity backfilled from `b`,
  evidence and gate protection added from either side), terminals are
  unioned, the initial marking seeds what each side seeds on its own, and the
  result is named `a+b` with `a`'s version; merge is binary, N nets chain
  invocations

#### Scenario: Undeclared seam is refused

- **WHEN** both documents declare a place of the same name and not both
  declare it as a port
- **THEN** merge reports a MergeConflict and exits 3 without producing output

#### Scenario: Complementary roles glue

- **WHEN** both documents declare a same-named place as ports with roles
  `out` and `in`
- **THEN** merge emits the glued TOML; the fused place keeps `a`'s
  declaration apart from the protection either side adds

#### Scenario: Evidence protection survives fusion

- **WHEN** `b` declares the port place `seam` with `evidence = true`, `a`
  does not, and `a` has a `sem` transition producing into `seam`
- **THEN** the glued `seam` is an evidence place and checking the glued net
  reports ForgedEvidence for `a`'s transition

#### Scenario: Conflicting gates refuse the glue

- **WHEN** both sides gate the fused place on different `requires_prior`
  places
- **THEN** merge reports a MergeConflict naming the place and both priors,
  and exits 3

#### Scenario: An implicitly seeded side keeps its starting tokens

- **WHEN** `a` declares `[net.initial] start = 1`, `b` declares no initial
  counts and has an auto-source place `bsrc`, and `b` checks clean on its own
- **THEN** the glued net seeds `start = 1` and `bsrc = 1`, does not seed the
  fused port place, and checking it reports no Deadlock caused by `bsrc`

### Requirement: Exit codes and envelopes are the command contract

Every command SHALL exit 0 (clean or honest unknown), 3 (violation),
4 (malformed document), 6 (hypothesis), or 2 (usage, parse, IO);
`--fail-on-unknown` makes `check` and `prob` exit 5 instead of 0 on an
`unknown` outcome. Piped output SHALL be a genesis JSON envelope (`outcome`,
`states`, `budget`, `token_ceiling`, `findings`), human-readable on a TTY.
`heaven diagram` renders read-only at exit 0; a render is never a finding.

#### Scenario: Usage errors exit 2

- **WHEN** inputs are unreadable or a log line is malformed
- **THEN** the command exits 2 (usage, parse, IO)

#### Scenario: Output mode selection

- **WHEN** `--json` or `--human` is passed
- **THEN** it overrides autodetect; `--version --json` parses before any
  command and errors emit the error envelope in JSON mode

#### Scenario: Piped check emits the JSON envelope

- **WHEN** check runs with piped stdout on a valid net
- **THEN** the envelope carries `outcome`, `states`, `budget`,
  `token_ceiling`, and `findings`

#### Scenario: Diagram renders without findings

- **WHEN** diagram renders a valid net in dot or mermaid
- **THEN** the render is emitted read-only with exit 0; no findings exist on
  the render path

#### Scenario: An undecided run fails only on request

- **WHEN** check runs with `--budget 1` on a net whose space exceeds one
  state
- **THEN** it reports `outcome: "unknown"` and exits 0, and with
  `--fail-on-unknown` it exits 5 with the same envelope

#### Scenario: A decided run ignores the flag

- **WHEN** check runs with `--fail-on-unknown` on a net that exhausts within
  budget
- **THEN** the exit is the lowest finding class, or 0, exactly as without the
  flag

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

### Requirement: Replay refuses a net that fails static checks

`heaven replay` SHALL run the static checks before reading any event. When
they report a finding of class 3 or 4 (e.g. ForgedEvidence, DanglingArc), it
SHALL report those findings with `outcome: "skipped"`, replay no events, and
exit with the lowest class present. A log cannot conform to a process that
itself lets an agent mint evidence.

#### Scenario: Replay refuses a forged-evidence net

- **WHEN** a `sem` transition produces into an evidence place and the log
  holds that transition's event vouched by a declared judge
- **THEN** replay reports the ForgedEvidence finding, `outcome: "skipped"`,
  and exits 3

#### Scenario: A clean net replays as before

- **WHEN** the net has no static findings
- **THEN** replay validates every event and reports `outcome: "replayed"`

### Requirement: Diagram renders are valid for every declared name

`heaven diagram` SHALL emit DOT and mermaid text that its target tool
parses for any net that parses, whatever characters the place and
transition names contain (hyphens, spaces, quotes, non-ASCII). Each node's
visible label SHALL be the declared name verbatim.

#### Scenario: A hyphenated name renders as valid DOT

- **WHEN** a net declares the place `tests-green` and diagram renders DOT
- **THEN** the output declares the node as `"tests-green"` and Graphviz
  `dot -Tsvg` parses it with exit 0

#### Scenario: Quotes in names are escaped

- **WHEN** a declared name contains a double quote
- **THEN** both renders escape it, and the label shows the name verbatim

#### Scenario: Mermaid ids are independent of declared names

- **WHEN** diagram renders mermaid for a net with hyphenated names
- **THEN** every node id is generated (`p<n>` for places, `t<n>` for
  transitions) and every label is the quoted declared name, with no `$`
  prefix

### Requirement: Evidence places are visually distinct

Both render formats SHALL draw evidence places differently from ordinary
places: DOT as `doublecircle` versus `circle`, mermaid as a double circle
`(((…)))` versus a circle `((…))`.

#### Scenario: Mermaid distinguishes an evidence place

- **WHEN** a net declares evidence place `tests_green` and ordinary place
  `implemented`
- **THEN** the mermaid render draws `tests_green` with `(((` `)))` and
  `implemented` with `((` `))`
