# kernel-net-behavior: nets are validated before any engine runs (delta)

## MODIFIED Requirements

### Requirement: Net documents are strict TOML with kind-conditioned cells

A net document SHALL parse only when every field is known (`deny_unknown_fields`
across `[net]`, places, transitions, and place ports) and every kind-conditioned
cell is present and well-typed: `det` carries `expect_exit` (integer), `sem`
carries non-empty `judges`, `prob` carries `p` in [0, 1]. `[net]` requires
`name`; `version` defaults to `0.1.0`; `terminal` and `initial` default empty.
A transition SHALL NOT list a place twice in its `in` or in its `out`; no name
SHALL be declared both as a place and as a transition; ports are declared only
on places. Parse failures are usage errors (exit 2, with a message naming the
offending transition or place), never findings.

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

## ADDED Requirements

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
