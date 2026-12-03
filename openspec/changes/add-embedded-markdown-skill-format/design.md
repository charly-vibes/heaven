# Design — add-embedded-markdown-skill-format

## Context

The kernel (v0.1, shipped) consumes strict TOML nets with
`det`/`prob`/`sem` transitions, evidence provenance, place gates, and
port-glued composition. The research conversations (catitas 6b0fa884)
walked EDN → embedded-EDN → **markdown tables as canonical source**, and
settled: "Markdown tables are the canonical source; compile them into the
machine representation," with named prose elements (`[REQ-001]`,
`[STEP-002]`, `[SCN-001]`) as the join between prose and contract.
specodelic proves the pattern at fleet scale: fixed tables, stable IDs,
typed `[[wiki-links]]`, closed kind columns, named linter rules,
append-only revisions.

## Goal

SKILL.md — the file humans and agent harnesses already read — fully embeds
the net; heaven checks the prose↔contract relationship, not just the net.

## Decisions

### D1 — Markdown canonical; net compiled (not generated back)

Tables are the only hand-edited contract; `heaven compile` derives NetDoc
TOML. Rejected: TOML-canonical with generated markdown (skills are read by
humans/agents far more than written); bidirectional sync (two sources of
truth, merge nightmares). Mirrors specodelic's compile direction and the
conversation's "diagram is always generated" stance.

### D2 — One file, fully embedded

Fixed table set v1: frontmatter, Requirements, Places, Transitions,
Ports, Scenarios, Resources. The conversation sketched thirteen table
types; v1 folds Arcs into In/Out list cells (kernel `from`/`to` are
already `Vec<String>` — multi-input synchronization needs no separate
arcs table), folds Guards into a Transition column (specodelic's guard
pattern), and defers Disclosure + Types to later revisions. Fewer tables,
same expressiveness for the v1 kernel semantics.

### D3 — Stable IDs are the join; `[[refs]]` are typed

Anchors like `### [STEP-002] Run preflight` and row IDs `REQ-001` share
one namespace; unique across the file (specodelic `unique_id`). Reference
columns carry `[[ID]]` sets; dangling = finding (specodelic `total_refs`).
Cross-file links deferred: skills are single files in every directory
sampled (skills.sh, HumanLayer, antithesishq).

### D4 — Closed vocabularies, inherited kernel invariants

Kind columns are closed sets (specodelic `constraint_kind_closed`; kernel
`deny_unknown_fields`). Kernel parse invariants (det→expect_exit,
sem→judges, prob→p) re-surface at the markdown layer as row-referenced
findings — one enforcement, two projections.

### D5 — The honest boundary stays visible

Requirements of kind `epistemic`/`reporting` are traceable (Implements
citations) but declared non-mechanical — the conversation: "I would not
make every requirement executable. Some are semantic or human-judged. They
should still be expressible, traceable, and explicitly marked as not
mechanically enforceable." Coverage requires an Implements citation or an
explicit non-mechanical marking; silent absence is a finding.

### D6 — One execution path per command

`check/diagram/replay/merge` detect input kind by frontmatter presence:
markdown → compile → act; TOML → act. No `compile` step is ever required
in a workflow; `heaven compile` exists for artifact emission (digest +
format version header) and interchange. Findings from the markdown path
carry row IDs in witnesses; the compiled path carries kernel IDs.

### D7 — Lint rules are named, unit-tested modules

specodelic's checker pattern at v1 scale: one module per rule
(`frontmatter`, `refs`, `vocab`, `anchors`, `resources`, `coverage`),
each with fixture fixtures (materialize → `rule_fired` assertions), run in
a fixed partial order (frontmatter → refs → everything else). Prose is
never inspected outside anchors (specodelic `prose_untouched`) — the
linter reads structure, not rationale.

### D8 — Parser: markdown-native, not regex

`pulldown-cmark` for block structure (headings, tables, fenced blocks,
anchors); a small table-extraction layer over its events. Frontmatter via
`serde_yaml`. Unknown table sections are ignored (forward-compatible with
future table types — specodelic's revision-growth discipline), unknown
*columns* in known tables are errors.

## Risks / trade-offs

- **Table dialect drift**: GitHub-flavored tables only; pipe escaping in
  `Judges`/`Implements` cells is an authoring hazard → lint warns on
  unparseable cells with the row ID (fail loud, not silent).
- **Anchors vs headings**: `[STEP-002]` lives inside heading text; anchor
  extraction is the riskiest parsing bit → fixtures pin the accepted
  heading and bold-anchor forms.
- **Coverage vs noise**: strict coverage on `sem` transitions may feel
  heavy for tiny skills → the `But`/Verifies cells make one row cover
  several contracts; a skill with no `sem` transitions has no coverage
  obligation.

## Migration

Existing `examples/verification.toml` gains a worked SKILL.md counterpart
in `examples/skills/verification/SKILL.md`; CI asserts
`check skill.md` ≡ `check compiled.toml`. TOML stays accepted (machine
interchange + fixtures), so nothing breaks.

## Open questions

- Should `merge` accept two SKILL.md files and emit a merged SKILL.md?
  v1: accept markdown, emit TOML (merged markdown needs table splicing —
  deferred with cross-file links in v0.2).
- EARS pattern set: adopt specodelic's five patterns verbatim (likely —
  fleet consistency beats local taste).
