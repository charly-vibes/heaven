# skill-format — embedded markdown skill format (delta)

## ADDED Requirements

### Requirement: SKILL.md is the canonical, fully embedded skill artifact

A skill SHALL be one markdown file (SKILL.md) with YAML frontmatter (`id`,
`kind: skill`, `version`, `statement` matching one EARS pattern) whose body
fully embeds the process contract: prose sections with stable ID anchors
and a fixed table set — Requirements, Places, Transitions, Ports,
Scenarios, Resources. No separate hand-maintained contract file SHALL be
required or produced. The five EARS patterns are adopted verbatim from
specodelic (Revision 23), shape-only — word choice inside slots is never
judged: Ubiquitous `THE <system> SHALL <response>`; Event-Driven `WHEN
<trigger> THE <system> SHALL <response>`; State-Driven `WHILE <state> THE
<system> SHALL <response>`; Unwanted-Behavior `IF <condition> THEN THE
<system> SHALL <response>` (also `WHEN <trigger> THEN … SHALL`);
Optional-Feature `WHERE <feature> IS INCLUDED THE <system> SHALL
<response>`.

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
Judges on `sem` rows, `p` on `prob` rows. Column order within a table
is not normative — column membership is.

#### Scenario: Multi-input synchronization needs no arcs table

- **WHEN** a transition row lists two places in its In cell
- **THEN** the compiled net consumes a token from each — kernel
  `Transition.from` receives both, preserving concurrency semantics

#### Scenario: Transition row shape is fixed

- **WHEN** a Transitions row omits a required column value (e.g. no Step
  citation)
- **THEN** lint reports a row-shape finding naming the row ID and column

### Requirement: Every table's schema is fixed

The Requirements table SHALL carry columns ID, Requirement, and Kind —
the Requirement cell is free prose (must/shall modality, no EARS); the
Places table SHALL carry columns ID, Token type, Initial, Evidence, and
Description — Token type is authoring documentation at v1: never
compiled, never linted (the Types table defers to a later revision);
Ports: ID, Role, Capacity, Description; Scenarios: ID,
Given, When, Then, But, and Verifies; Resources: ID, Role, Reference,
and Description. Cell values are typed per column, mirroring the
kernel: Initial and Capacity are non-negative integers, Expect exit is
an integer, `p` is a decimal in [0, 1], Evidence is `yes` or `no` —
closed, undecorated; the em-dash `—` is the null marker in every
optional cell of every table. A known table with an unknown column is a
format error, never a warning. A section whose heading is outside the
fixed set is ignored entirely — forward-compatible with future table
types. The fixed table set is always present — header-only tables are
valid where the machine is unused — never omitted.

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

#### Scenario: Unknown table section is ignored

- **WHEN** a SKILL.md carries a section whose heading is not one of the
  fixed table names
- **THEN** parsing, lint, and compile succeed with the section ignored —
  forward compatibility never escalates to an error

### Requirement: Vocabularies are closed sets

Kind and role columns SHALL be closed: transition Kind ∈ {det, prob,
sem}; Requirement kind ∈ {safety, consistency, reporting, epistemic,
evidence, failure-handling} — `epistemic` and `reporting` are the
non-mechanical kinds, exempt from Implements/Guard tracing (see
coverage); Port role ∈ {in, out, io}; Resource role ∈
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
`[[...]]` reference SHALL resolve to a declared row or anchor. Ports rows
are the one exception: a port attaches to a place, so a Ports row's ID
SHALL equal a declared Places row ID — it names its place rather than
entering a second namespace. A Guard or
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

#### Scenario: Duplicate ID is a finding

- **WHEN** two rows — or a row and a prose anchor — share one ID
- **THEN** lint reports a `unique_id` finding naming the duplicated ID
  and exits 4

#### Scenario: A port row names its place

- **WHEN** a Ports row's ID equals a declared Places row ID with a role
  from the closed set
- **THEN** lint succeeds and compile attaches the port to that place —
  merge glues through it exactly as hand-written TOML does

### Requirement: Format linter with kernel-discipline findings

`heaven lint <SKILL.md>` SHALL run exactly these format rules —
frontmatter_valid, unique_id, total_refs, vocab, row_shape,
step_anchors, resource_roles, coverage — over the file's structure,
never inspecting rationale prose, reporting findings with kind,
epistemic label, and witness. Layer constraint ids (e.g.
`code_blocks_inventoried`) are spec-model identities joined to rules
by the contracts, never a second rule registry. A fenced code block is
inventoried by citing a declared Resources row ID (`[[RES-id]]`) in
its body; a block citing none is anonymous. A Resources row need not
map to a block — external files and anchors are inventoried by their
Reference alone. Exit codes: 0 clean; 4 malformed shape; 2 usage (parse
failures short-circuit before any rule runs; non-markdown input is
refused with a hint naming `check`). Kernel-level findings are never
lint findings — on the markdown path they surface through `check`,
which lints first.

#### Scenario: Rule set

- **WHEN** lint runs on any skill file
- **THEN** the executed rule set is exactly the eight rules declared
  above, each reported under its own rule name in the finding's kind

#### Scenario: Prose is never inspected

- **WHEN** two skill files differ only in rationale prose outside anchors
  and tables
- **THEN** lint reports identical findings for both

#### Scenario: Uninventoried code block is a finding

- **WHEN** the skill body contains a fenced code block not listed in the
  Resources table
- **THEN** lint reports a `resource_roles` finding naming the block —
  code cites a declared Resource row or it is anonymous

#### Scenario: Malformed input is a parse failure

- **WHEN** the input has a broken table row or frontmatter that is not
  valid YAML
- **THEN** lint exits 2 with a parse-failure envelope naming the line —
  no rule runs on unparseable structure

### Requirement: Coverage obligations bind contracts to behavior examples

The `coverage` rule SHALL require, as separate findings under one rule
name: every `sem` transition covered by ≥ 1 scenario citing a
Requirement it Implements; every evidence place asserted by ≥ 1
scenario Then; every Requirement cited by ≥ 1 Implements/Guard or of
non-mechanical kind (`epistemic`, `reporting`) — traceable or
non-mechanical by declaration, never silently absent.

#### Scenario: Coverage obligations

- **WHEN** lint evaluates the coverage rule
- **THEN** it enforces the three obligations declared above — sem
  scenario coverage, evidence assertion, requirement tracing — each as
  its own finding under the `coverage` rule name

#### Scenario: Semantic transition without scenario coverage

- **WHEN** a `sem` transition exists and no Scenarios row's Verifies cell
  cites a Requirement it Implements
- **THEN** lint reports a `coverage` finding — semantic contracts need
  behavior examples

#### Scenario: Unasserted evidence place is a finding

- **WHEN** a place declares Evidence `yes` and no scenario Then asserts
  it
- **THEN** lint reports a `coverage` finding naming the place

#### Scenario: Silent requirement is a finding

- **WHEN** a mechanical Requirement (safety, consistency, evidence,
  failure-handling) is cited by no Implements or Guard cell
- **THEN** lint reports a `coverage` finding naming the requirement —
  non-mechanical kinds (`epistemic`, `reporting`) are exempt by kind

### Requirement: Compilation to the kernel net is deterministic and digest-stamped

`heaven compile <SKILL.md>` SHALL produce the kernel NetDoc TOML,
byte-identical across runs of the same input, with a header comment
recording the source SHA-256 and the format version (the constant
`heaven-skill/v1`). The default output path is the source's directory
with a `.compiled.toml` suffix unless `--out` names another. Ports rows
compile to the inline `port` declaration on their named place. The
compiled artifact is derived state — never a hand-maintained source of
truth. A compiled file is untrusted interchange: the digest header is a
comment the kernel never verifies, so derived artifacts are recompiled
from source, never hand-edited (a hand-edited compiled file would
silently diverge from its source).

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
- **THEN** both report the same results — identical outcome, states,
  and findings (kind, label, witness), compared as finding sets rather
  than raw stdout, whose input paths differ — because compilation
  preserves row IDs as the net's place and transition names

#### Scenario: Honest UNKNOWN passes through compilation

- **WHEN** a compiled-from-markdown net exceeds the exploration budget
- **THEN** check reports `outcome: "unknown"` with exit 0 and no findings,
  exactly as the TOML path does

#### Scenario: merge on markdown equals merge on its compiled TOMLs

- **WHEN** `heaven merge a.md b.md` and `heaven merge a.toml b.toml` run
  on compiled-corresponding inputs
- **THEN** both emit byte-identical merged TOML — composition glues the
  same port places with the same roles (markdown output remains
  deferred per D13)

#### Scenario: replay on markdown equals replay on its compiled TOML

- **WHEN** `heaven replay skill.md log.jsonl` and `heaven replay
  compiled.toml log.jsonl` run on corresponding inputs
- **THEN** both report the same findings against the same JSONL log — the
  runtime gate accepts the authored format directly

#### Scenario: diagram on markdown equals diagram on its compiled TOML

- **WHEN** `heaven diagram skill.md` and `heaven diagram compiled.toml`
  render corresponding inputs
- **THEN** both render the same net — row IDs are the rendered names
