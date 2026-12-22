# kernel-net-behavior: findings and exits say what was established (delta)

## MODIFIED Requirements

### Requirement: Findings carry kind, class, label, and witness

Every finding SHALL name its kind, epistemic label, and witness, and the run
exit SHALL be the lowest-numbered class present (0 when clean):
- class 3, violations: Deadlock, GateViolation, ForgedEvidence,
  ReplayMismatch, MergeConflict;
- class 4, malformed documents: DanglingArc;
- class 6, hypotheses: UnreachableTerminal, UnknownOutcome, CeilingDeadlock,
  UncontrolledLoop.

Labels SHALL be exactly `proved` (established by exhaustive exploration
within the stated bounds), `hypothesis` (suspected, never verified), and
`unknown` (undecided because a remote outcome is unresolved). No other label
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

### Requirement: Deadlock is a proved quiescent non-terminal marking

A reachable marking with no enabled transitions and no token in any declared
terminal place SHALL be a Deadlock finding (class 3, proved) whose witness
names the firing sequence that reached it, unless the marking is
ceiling-induced: some transition has every input marked and is disabled only
because an output place with no declared capacity sits at the implicit
ceiling. A ceiling-induced dead marking SHALL instead be a CeilingDeadlock
finding (class 6, hypothesis) whose witness also names each blocking place.
A quiescent marking holding a terminal token is a clean stop.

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

### Requirement: Exit codes and envelopes are the command contract

Every command SHALL exit 0 (clean, or honest unknown), 3 (violation),
4 (malformed document), 6 (hypothesis), or 2 (usage, parse, IO, including
unreadable inputs and malformed log lines). With `--fail-on-unknown`,
`heaven check` and `heaven prob` SHALL exit 5 instead of 0 when the outcome
is `unknown`. When piped, output SHALL be a genesis JSON envelope carrying
the run facts (`outcome`, `states`, `budget`, `token_ceiling`, `findings`).
On a TTY it SHALL be human-readable, with `--json`/`--human` overriding
autodetect. `--version --json` parses before any command, and errors emit
the error envelope in JSON mode. `heaven diagram` renders read-only dot or
mermaid output at exit 0; a render is never a finding.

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
