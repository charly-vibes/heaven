# skill-format — embedded markdown skill format (delta)

## ADDED Requirements

### Requirement: SKILL.md is the canonical, fully embedded skill artifact

A skill SHALL be one markdown file (SKILL.md) with YAML frontmatter (`id`,
`kind: skill`, `version`, `statement` matching one EARS pattern) whose body
fully embeds the process contract: prose sections with stable ID anchors
and a fixed table set — Requirements, Places, Transitions, Ports,
Scenarios, Resources. No separate hand-maintained contract file SHALL be
required or produced.

#### Scenario: A complete skill parses from one file

- **WHEN** a SKILL.md carries valid frontmatter, anchored prose, and all
  six tables with well-formed rows
- **THEN** parsing succeeds and the extracted contract contains every
  declared place, transition, port, scenario, and resource

#### Scenario: Non-EARS statement is rejected at the format layer

- **WHEN** the frontmatter `statement` matches none of the five EARS
  patterns
- **THEN** lint reports a `frontmatter_valid` finding and the run exits 4

### Requirement: Transitions embed the net

The Transitions table SHALL carry, per row: ID, Kind, In,
Out, Expect exit, Judges, p, Guard, Step, and Implements. The In and Out
cells hold comma-separated place IDs; Guard holds prose or `[[REQ-id]]`
citations; Step cites the prose anchor teaching the step; Implements
cites the Requirements the transition enforces. Conditional cells are
required by Kind and em-dash elsewhere: Expect exit on `det` rows,
Judges on `sem` rows, `p` on `prob` rows.

#### Scenario: Multi-input synchronization needs no arcs table

- **WHEN** a transition row lists two places in its In cell
- **THEN** the compiled net consumes a token from each — kernel
  `Transition.from` receives both, preserving concurrency semantics

#### Scenario: Transition row shape is fixed

- **WHEN** a Transitions row omits a required column value (e.g. no Step
  citation)
- **THEN** lint reports a row-shape finding naming the row ID and column

### Requirement: Every table's schema is fixed

The Places table SHALL carry columns ID, Token type, Initial, Evidence,
and Description; Ports: ID, Role, Capacity, Description; Scenarios: ID,
Given, When, Then, But, and Verifies; Resources: ID, Role, Reference,
and Description. A known table with an unknown column is a format
error, never a warning. The fixed table set is always present —
header-only tables are valid where the machine is unused — never
omitted.

#### Scenario: Unknown column in a known table is a format error

- **WHEN** a row of a known table declares a column outside that
  table's fixed schema
- **THEN** lint reports a `row_shape` finding naming the table, row ID,
  and offending column, and exits 4

#### Scenario: Header-only tables are valid

- **WHEN** a skill uses no ports or external resources and its Ports
  and Resources tables carry only the header row
- **THEN** lint and compile succeed — table presence is mandatory, rows
  are not

### Requirement: Vocabularies are closed sets

Kind and role columns SHALL be closed: transition Kind ∈ {det, prob,
sem}; Requirement kind ∈ {safety, consistency, reporting, epistemic,
evidence, failure-handling}; Port role ∈ {in, out, io}; Resource role ∈
{source, script, test, reference, config}. Unknown kinds and unknown
columns in known tables are format errors, never warnings.

#### Scenario: det without expected exit is a row-level format error

- **WHEN** a transition row declares Kind `det` with an empty Expect-exit
  cell
- **THEN** lint reports the finding naming the row ID and exits 4

#### Scenario: Invented kind is rejected

- **WHEN** a Requirement row declares kind `audit`, outside the closed
  set
- **THEN** lint reports a vocabulary finding naming the row and the
  allowed set

### Requirement: Stable IDs join prose and tables

Row IDs and prose anchors (`**[REQ-001]**`, `### [STEP-002] Run preflight`,
`<a id="report-template"></a>`) SHALL be unique across the file, and every
`[[...]]` reference SHALL resolve to a declared row or anchor. A Guard or
Step pointing at an undeclared ID is a referential-integrity finding,
never silently kept. A Resource Reference cell of the form `#anchor`
SHALL resolve to a declared anchor; dangling `#anchor` references are
`total_refs` findings.

#### Scenario: Dangling reference is a finding

- **WHEN** a Guard cell cites `[[REQ-099]]` and no REQ-099 row exists
- **THEN** lint reports a `total_refs` finding naming the citing row and
  exits 4

#### Scenario: Step anchor must exist as prose

- **WHEN** a transition's Step cites `[[STEP-007]]` and no `[STEP-007]`
  anchor exists in the prose
- **THEN** lint reports a `step_anchors` finding — the net may not enforce
  a step the prose never teaches

### Requirement: Format linter with kernel-discipline findings

`heaven lint <SKILL.md>` SHALL run the named format rules over the
file's structure — never inspecting rationale prose — reporting
findings with kind, epistemic label, and witness. Exit codes: 0 clean;
4 malformed shape; 2 usage (parse failures short-circuit before any
rule runs; non-markdown input is refused with a hint naming `check`).
Kernel-level findings are never lint findings — on the markdown path
they surface through `check`, which lints first.

#### Scenario: Rule set

- **WHEN** lint runs on any skill file
- **THEN** the executed rule set is exactly: frontmatter_valid,
  unique_id, total_refs, vocab, row_shape, step_anchors, resource_roles,
  coverage — each reported under its own rule name in the finding's
  kind. Layer constraint ids (e.g. `code_blocks_inventoried`) are
  spec-model identities joined to rules by the contracts, never a
  second rule registry.

#### Scenario: Prose is never inspected

- **WHEN** two skill files differ only in rationale prose outside anchors
  and tables
- **THEN** lint reports identical findings for both

#### Scenario: Uninventoried code block is a finding

- **WHEN** the skill body contains a fenced code block not listed in the
  Resources table
- **THEN** lint reports a `resource_roles` finding naming the block —
  code is source, script, test, or reference, never anonymous

#### Scenario: Semantic transition without scenario coverage

- **WHEN** a `sem` transition exists and no Scenarios row's Verifies cell
  cites a Requirement it Implements
- **THEN** lint reports a `coverage` finding — semantic contracts need
  behavior examples

#### Scenario: Malformed input is a parse failure

- **WHEN** the input has a broken table row or frontmatter that is not
  valid YAML
- **THEN** lint exits 2 with a parse-failure envelope naming the line —
  no rule runs on unparseable structure

#### Scenario: Coverage obligations

- **WHEN** lint evaluates the coverage rule
- **THEN** it requires: every `sem` transition covered by ≥ 1 scenario
  citing a Requirement it Implements; every evidence place asserted by ≥ 1
  scenario Then; every Requirement cited by ≥ 1 Implements/Guard or
  explicitly marked non-mechanical in its row

### Requirement: Compilation to the kernel net is deterministic and digest-stamped

`heaven compile <SKILL.md>` SHALL produce the kernel NetDoc TOML,
byte-identical across runs of the same input, with a header comment
recording the source SHA-256 and format version. The compiled artifact is
derived state — never a hand-maintained source of truth.

#### Scenario: Same input compiles byte-identical

- **WHEN** the same SKILL.md is compiled twice with no edit in between
- **THEN** both outputs are byte-identical including the source digest

#### Scenario: Prose-only edits change the digest, not the net

- **WHEN** only prose outside tables and anchors is edited
- **THEN** the compiled net body is unchanged and the recorded digest
  changes

### Requirement: Commands accept SKILL.md through one execution path

`check`, `diagram`, `replay`, and `merge` SHALL accept SKILL.md inputs by
compiling first — the same parse, the same findings, no separate compile
step required. TOML input remains valid everywhere (machine interchange).
Exit-code and envelope contracts of v0.1 are unchanged.

#### Scenario: check on markdown equals check on its compiled TOML

- **WHEN** `heaven check skill.md` and `heaven check compiled.toml` run on
  corresponding inputs
- **THEN** both report byte-identical results — same outcome, states,
  and findings (kind, label, witness) — because compilation preserves
  row IDs as the net's place and transition names

#### Scenario: Honest UNKNOWN passes through compilation

- **WHEN** a compiled-from-markdown net exceeds the exploration budget
- **THEN** check reports `outcome: "unknown"` with exit 0 and no findings,
  exactly as the TOML path does
