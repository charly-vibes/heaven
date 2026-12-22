# kernel-net-behavior — the shipped v0.1 kernel contract (delta)

## ADDED Requirements

### Requirement: Net documents are strict TOML with kind-conditioned cells

A net document SHALL parse only when every field is known (`deny_unknown_fields`
across `[net]`, places, transitions, and ports) and every kind-conditioned cell
is present and well-typed: `det` carries `expect_exit` (integer), `sem` carries
non-empty `judges`, `prob` carries `p` in [0, 1]. `[net]` requires `name`;
`version` defaults to `0.1.0`; `terminal` and `initial` default empty. Parse
failures are usage errors — exit 2 with a message naming the offending
transition — never findings.

#### Scenario: Det without an expect-exit cell is a parse error

- **WHEN** a net declares a `det` transition without `expect_exit`
- **THEN** parsing fails with exit 2 and the message names the transition

#### Scenario: Unknown fields are rejected

- **WHEN** any table carries a key outside its declared shape
- **THEN** parsing fails with exit 2 — unknown fields are never tolerated

### Requirement: Initial marking comes from explicit counts or auto-sources

The kernel SHALL seed the initial marking from explicit `[net.initial]` counts
when that table is non-empty, and otherwise SHALL seed one token in every
declared place with no incoming arc (auto-sources).

#### Scenario: Explicit initial replaces auto-seeding

- **WHEN** `[net.initial]` names some places and a declared auto-source place
  is absent from it
- **THEN** the auto-source place starts with zero tokens — explicit counts
  replace the default entirely

#### Scenario: Auto-sources start marked

- **WHEN** a net declares no `[net.initial]` counts
- **THEN** every place with no incoming arc starts with one token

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
Within budget it SHALL report `outcome: "exhausted"` with every exploration
finding and the explored state count; on budget exhaustion it SHALL report
`outcome: "unknown"` with NO exploration findings — a bounded run that did
not decide claims nothing — and exit 0. Static proved facts (e.g. forged
evidence) stand regardless of the outcome.

#### Scenario: Budget exhaustion reports unknown

- **WHEN** a growing net exceeds the state budget
- **THEN** check reports `outcome: "unknown"` with no exploration findings and
  exits 0

#### Scenario: Exhausted exploration reports states

- **WHEN** the full reachable space fits the budget
- **THEN** check reports `outcome: "exhausted"` with the explored state count

### Requirement: Findings carry kind, class, label, and witness

Every finding SHALL name its kind, epistemic label, and witness, and the run
exit SHALL be the lowest-numbered class present (0 when clean). Labels are
`proved` and `hypothesis`; `sampled` and `unknown` are reserved and never
emitted at v1.

#### Scenario: Kinds map to classes

- **WHEN** findings are classified
- **THEN** violations — Deadlock, GateViolation, ForgedEvidence,
  ReplayMismatch, MergeConflict — are class 3; malformed documents —
  DanglingArc — are class 4; hypotheses — UnreachableTerminal — are class 6

#### Scenario: Labels state epistemic strength

- **WHEN** a finding is labelled
- **THEN** `proved` means established by exhaustive exploration within the
  stated bounds and `hypothesis` means suspected, never verified

#### Scenario: Exit code is the lowest class present

- **WHEN** findings of classes 3 and 6 are both present
- **THEN** the run exits 3 — the lowest class wins

### Requirement: Dangling references abort exploration

An arc, gate prior, or terminal declaration naming an undeclared place SHALL
be a DanglingArc finding (class 4, proved), and the kernel SHALL NOT explore
a document carrying any DanglingArc — ghost places never enter markings —
reporting `outcome: "skipped"` instead.

#### Scenario: Dangling arcs skip exploration

- **WHEN** a transition references an undeclared place
- **THEN** check reports the DanglingArc with outcome `skipped` and exits 4

### Requirement: Deadlock is a proved quiescent non-terminal marking

A reachable marking with no enabled transitions and no token in any declared
terminal place SHALL be a Deadlock finding (class 3, proved) whose witness
names the firing sequence that reached it. A quiescent marking holding a
terminal token is a clean stop.

#### Scenario: Quiescent non-terminal marking is a deadlock

- **WHEN** exploration reaches a marking where nothing is enabled and no
  terminal place holds a token
- **THEN** a Deadlock finding witnesses the exact path, e.g. `init -> … -> …`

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

`heaven replay` SHALL validate a JSONL firing log against the net and report
ReplayMismatch (class 3, proved) for unknown transitions, kind-contract lies,
and non-enabled events. A non-enabled event SHALL NOT advance the marking;
kind-contract violations are recorded while the event still advances.

#### Scenario: Log lines are lenient

- **WHEN** a log has events with `transition` (required), `exit`, `actor`,
  unknown extra fields, or blank lines
- **THEN** unknown fields are ignored and blank lines skipped (D3: logs are
  lenient where nets are strict); a malformed line is a parse error (exit 2)

#### Scenario: Mismatch catalogue

- **WHEN** an event names an unknown transition, a `det` event's exit is
  absent or differs from `expect_exit`, a `sem` event has no actor or an actor
  outside the declared judges, or the transition is not enabled at that marking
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

### Requirement: Composition glues only through declared ports

`heaven merge` SHALL fuse same-named places exactly when both documents
declare them as ports with compatible roles and capacities. Duplicate
transition names SHALL conflict. Any conflict SHALL abort the glue entirely,
reporting every conflict at exit 3 — an accidental name clash is refused,
never silently merged.

#### Scenario: Compatibility rules

- **WHEN** two same-named ports are compared
- **THEN** roles are compatible when one side produces and the other consumes
  (`out` + `in`) or either is `io`; capacities are compatible when one is
  unset or both are equal

#### Scenario: Successful glue shape

- **WHEN** a glue succeeds
- **THEN** `a`'s place declarations are kept (capacity backfilled from `b`),
  terminals are unioned, initial counts are extended (shared keys take `b`'s
  value), and the result is named `a+b` with `a`'s version; merge is binary,
  N nets chain invocations

#### Scenario: Undeclared seam is refused

- **WHEN** both documents declare a place of the same name and not both
  declare it as a port
- **THEN** merge reports a MergeConflict and exits 3 without producing output

#### Scenario: Complementary roles glue

- **WHEN** both documents declare a same-named place as ports with roles
  `out` and `in`
- **THEN** merge emits the glued TOML — the fused place keeps `a`'s
  declaration

### Requirement: prob is declared, never simulated

A `prob` transition SHALL declare `p` in [0, 1] at parse time, and `p` SHALL
have no runtime effect at v1: exploration does not branch on it, replay does
not check it, and no finding depends on it. Stochastic reachability is
deferred (heaven-j1l).

#### Scenario: Prob has no runtime effect at v1

- **WHEN** a net with a `prob` transition is checked or replayed
- **THEN** the `prob` transition fires as an ordinary transition —
  deterministic exploration, no probability claims in any output

### Requirement: Exit codes and envelopes are the command contract

Every command SHALL exit 0 (clean, or honest unknown), 3 (violation),
4 (malformed document), 6 (hypothesis), or 2 (usage, parse, IO). When piped,
output SHALL be a genesis JSON envelope carrying the run facts; on a TTY it
SHALL be human-readable. `heaven diagram` renders read-only at exit 0 — a
render is never a finding.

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
- **THEN** the render is emitted read-only with exit 0 — no findings exist on
  the render path
