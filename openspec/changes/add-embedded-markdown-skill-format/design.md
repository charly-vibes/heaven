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
one namespace; unique across the file (specodelic `unique_id`). Ports
rows are the exception — a port names the place it attaches to (kernel
port-on-place, `Place.port`), so a Ports row's ID equals a Places row ID
by design; `unique_id` scopes accordingly. Reference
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
mechanically enforceable." Coverage requires an Implements citation or a
non-mechanical kind (`epistemic`/`reporting`); silent absence is a
finding.

### D6 — One execution path per command

`check/diagram/replay/merge` detect input kind by frontmatter presence:
markdown → compile → act; TOML → act. No `compile` step is ever required
in a workflow; `heaven compile` exists for artifact emission (digest +
format version header) and interchange. Compilation preserves row IDs
as the net's place and transition names, so both input paths report
identical finding witnesses.

### D7 — Lint rules are named, unit-tested modules

specodelic's checker pattern at v1 scale: one module per rule
(`frontmatter`, `refs`, `vocab`, `row_shape`, `anchors`, `resources`,
`coverage`),
each with fixture fixtures (materialize → `rule_fired` assertions), run in
a fixed partial order (frontmatter → refs → everything else). Prose is
never inspected outside anchors (specodelic `prose_untouched`) — the
linter reads structure, not rationale. Seven modules carry eight named
rules (`refs` splits into `unique_id` + `total_refs`); the executable
`rule-set` contract is the registry of truth for the inventory (D11).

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

## Decisions from the design grill (2026-12-03)

### D9 — Lint errors hard-gate the markdown path

Markdown-path commands (`compile`, `check`, `diagram`, `replay`,
`merge`) run lint first; any lint error aborts before compile/kernel
work — exit 4, findings name row IDs. Compile on a non-conforming doc is
impossible by construction; the kernel never adjudicates a contract the
format layer already rejected. Warnings never abort (no warning channel
exists at v1 — see D12). Alternative rejected: kernel findings attached
to a malformed net = two truth sources in one run and exit-code
ambiguity for callers.

### D10 — EARS statement grammar adopted verbatim

The frontmatter `statement` must match exactly one of specodelic's five
EARS patterns; shape-only grammar checking, word choice in slots never
judged; the finding witness lists the five accepted shapes. Corpus
grounding (catitas 6b0fa884/6b0fa3cb/6b107020): the conversations never
designed a skill-native grammar — free-form intent prose was pre-linter
practice (EDN `:intent`, the experimental `renew` `## Intent`), and the
authored layer was already named "Specodelic-inspired." Requirements
table cells stay free prose (must/shall modality, no EARS). Verbatim
adoption also pre-pays v0.2 `extract` (WHEN/WHILE/IF/WHERE as anchors).

### D11 — One fixture, three projections

Correspondence law across `spec.md` scenarios (28, espectacular-bound —
every scenario carries a declared contract), `layer.md` properties (15,
spk-bound), and cargo tests (28 flags): cargo tests are the executable
truth; each layer stays total *within* itself (`ah check --run-tests`;
`spk lint`), cross-layer 1:1 is explicitly not required (`rule-set` and
`prose-is-never-inspected` are property-less; coverage obligations
bundle three layer constraints into one rule and one finding source).
The `rule-set` contract is the registry of truth
for the rule inventory; when this prose disagrees with it, the prose is
amended in the same commit. Drift alarm = the existing gate stack; no
new correspondence linter at v1.

### D12 — Kernel severity discipline at the format layer

Every lint finding is class 4 (structural) → exit 4; zero findings →
exit 0. Unparseable *input* (broken table, malformed frontmatter) is
exit 2 — parse failure, not a finding. An unparseable cell in an
invariant-bearing column (Judges, Implements, In/Out) is a class-4
finding naming the row — the row-shape invariant cannot be proven. No
advisory channel at v1; the kernel's class-6 slot (UnreachableTerminal
precedent) is reserved for a future rule that earns it. The earlier
"lint warns on unparseable cells" risk note meant fail-loud — resolved
here as labeled findings, never soft passes.

### D13 — merge accepts markdown, emits TOML

v1 `merge` compiles markdown inputs and emits merged TOML exactly as
the kernel does today. Markdown→markdown output needs table splicing —
deferred with cross-file links to v0.2. Merge is composition, not
authoring.

### D14 — Roadmap ticket pruned at archive time

heaven-j1l loses "markdown authoring format" (shipped here) when this
change archives; retains prob solver, extract, PNML, harness-hook
enforcement, DoctorCheck integration. Reordering those by leverage is
the v0.2 focus conversation — separate session.

### D15 — CI dogfoods the product, not the process

`just ci` runs `heaven lint` + `heaven check` on
`examples/skills/verification/SKILL.md` as repo gates — the 4.2
equivalence test doubles as a smoke gate the README can cite ("this
repo's CI runs heaven on its own skill"). The five fixture skills stay
cargo-internal. Heaven's own dev workflow is *not* modeled as a skill
at v1 — it would duplicate wai's tdd-ro5 pipeline contract (two sources
of truth for one process, the exact anti-pattern this format kills);
revisit only if harness-hook enforcement makes the pipeline a heaven
consumer.

## Open questions

- ~~merge output format~~ → resolved (D13).
- ~~EARS pattern set~~ → resolved (D10).
- Admission criteria for an advisory-class (class-6) lint rule — argued
  when a genuine smell rule appears, not before.

## Decision (heaven-pn6.10): option B, feature `skill-format`

The `src/skill` module (parser, tables, frontmatter) is gated behind the cargo
feature `skill-format`, default off, with `pulldown-cmark` optional and enabled
by it. A plain `cargo build` compiles no skill code; CI (`just test`/`just lint`,
release workflow) runs `--all-features` so the module stays exercised.
(A) The `heaven lint` and `heaven compile` commands remain unscheduled: no CLI
wiring exists, so tasks 2.x–4.x stay open.
