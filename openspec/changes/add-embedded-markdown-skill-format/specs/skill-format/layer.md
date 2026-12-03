---
id: skill.format.layer
kind: intent
statement: "WHEN a skill contract is authored, THE skill-format SHALL embed the Petri-net contract as markdown tables inside one SKILL.md file that lints clean against its prose and compiles to the kernel net deterministically."
---

<!-- Error labels are file-id-namespaced (error-contract): a failure label
here reads `skill.format.layer.<variant_head>(field, …)`. The archive
companion re-keys that namespace to the deployed spec id when it attaches
the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| frontmatter_valid | invariant | `frontmatter has id, kind==skill, version, statement; statement matches one of the 5 EARS patterns` | [[skill.format.layer]] |
| unique_id | invariant | `∀ row id and prose anchor ∈ file: unique across the file` | [[skill.format.layer]] |
| total_refs | invariant | `∀ [[ref]] ∈ Guard, Step, Implements, Verifies: resolves(ref) ∧ ∀ #anchor ∈ Resource.Reference: resolves(anchor)` — no dangling reference | [[skill.format.layer]] |
| vocab_closed | invariant | `transition.kind ∈ {det, prob, sem} ∧ requirement.kind ∈ {safety, consistency, reporting, epistemic, evidence, failure-handling} ∧ port.role ∈ {in, out, io} ∧ resource.role ∈ {source, script, test, reference, config}` | [[skill.format.layer]] |
| det_row_shape | invariant | `∀ t where kind==det: expect_exit declared` — kernel invariant re-surfaced at the markdown layer; likewise `sem → judges`, `prob → p ∈ [0,1]` | [[skill.format.layer]] |
| step_anchors_resolve | invariant | `∀ t.step: the anchor exists as prose (`### [STEP-…]` or `**[REQ-…]**` form) — the net may not enforce a step the prose never teaches` | [[skill.format.layer]] |
| code_blocks_inventoried | invariant | `∀ fenced code block ∈ body: ∃ Resources row with a declared role` — code is source, script, test, reference, or config, never anonymous | [[skill.format.layer]] |
| sem_scenario_coverage | invariant | `∀ t where kind==sem: ∃ scenario whose Verifies cites a requirement t.implements` | [[skill.format.layer]] |
| evidence_asserted | invariant | `∀ place where evidence==true: ∃ scenario Then asserting it` | [[skill.format.layer]] |
| requirement_traced | invariant | `∀ r ∈ Requirements: r is cited by some Implements/Guard ∨ r.kind ∈ {epistemic, reporting} — traceable or explicitly non-mechanical, never silently absent` | [[skill.format.layer]] |
| compile_deterministic | invariant | `compile(file) is byte-identical across runs and carries the source SHA-256 + format version header` | [[skill.format.layer]] |
| one_execution_path | invariant | `check/diagram/replay/merge accept SKILL.md by compiling first — no workflow ever requires a separate compile step; TOML stays valid interchange` | [[skill.format.layer]] |
| honest_unknown | invariant | `budget exhaustion reports outcome==unknown with exit 0 and no findings; static proved facts still surface with their class` | [[skill.format.layer]] |
| prose_untouched | invariant | `the linter never inspects rationale prose outside anchors and tables` | [[skill.format.layer]] |

## Model

### States

- `draft`
- `linted`
- `compiled`
- `checked`
- `enforced`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| lint | draft | linted | [[skill.format.layer.frontmatter_valid]] ∧ [[skill.format.layer.unique_id]] ∧ [[skill.format.layer.total_refs]] ∧ [[skill.format.layer.vocab_closed]] ∧ [[skill.format.layer.det_row_shape]] ∧ [[skill.format.layer.step_anchors_resolve]] ∧ [[skill.format.layer.code_blocks_inventoried]] ∧ [[skill.format.layer.sem_scenario_coverage]] ∧ [[skill.format.layer.evidence_asserted]] ∧ [[skill.format.layer.requirement_traced]] |
| compile | linted | compiled | [[skill.format.layer.compile_deterministic]] ∧ [[skill.format.layer.prose_untouched]] |
| check | compiled | checked | [[skill.format.layer.honest_unknown]] ∧ [[skill.format.layer.one_execution_path]] |
| enforce | checked | enforced | [[skill.format.layer.one_execution_path]] |

<!-- `enforced` is reserved for v0.2 harness-hook enforcement; no v1
command transitions it. -->

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| frontmatter_valid_unit | unit | [[skill.format.layer.frontmatter_valid]] | `non-EARS statement fixture` | `materialize("skill_with_non_ears_statement") → frontmatter_valid fires, exit 4` |
| dangling_ref_fires | unit | [[skill.format.layer.total_refs]] | `skill_with_dangling_reference fixture` | `materialize("skill_with_dangling_reference") → total_refs fires naming the citing row` |
| duplicate_id_fires | unit | [[skill.format.layer.unique_id]] | `duplicate row id fixture` | `materialize("skill_with_duplicate_id") → unique_id fires naming the duplicated id` |
| invented_kind_fires | unit | [[skill.format.layer.vocab_closed]] | `requirement kind audit fixture` | `materialize("skill_with_invented_kind") → vocab_closed fires naming the allowed set` |
| det_missing_exit_fires | unit | [[skill.format.layer.det_row_shape]] | `det row without expect_exit fixture` | `materialize("skill_with_exitless_det") → det_row_shape fires naming the row` |
| untaught_step_fires | unit | [[skill.format.layer.step_anchors_resolve]] | `step citing unknown anchor fixture` | `materialize("skill_with_untaught_step") → step_anchors_resolve fires` |
| anonymous_code_fires | unit | [[skill.format.layer.code_blocks_inventoried]] | `uninventoried fenced block fixture` | `materialize("skill_with_anonymous_code") → code_blocks_inventoried fires naming the block` |
| uncovered_sem_fires | unit | [[skill.format.layer.sem_scenario_coverage]] | `sem transition without scenario fixture` | `materialize("skill_with_uncovered_sem") → sem_scenario_coverage fires` |
| unasserted_evidence_fires | unit | [[skill.format.layer.evidence_asserted]] | `evidence place without Then fixture` | `materialize("skill_with_unasserted_evidence") → evidence_asserted fires` |
| silent_requirement_fires | unit | [[skill.format.layer.requirement_traced]] | `uncited mechanical requirement fixture` | `materialize("skill_with_silent_requirement") → requirement_traced fires` |
| compile_idempotent | unit | [[skill.format.layer.compile_deterministic]] | `verification SKILL.md fixture` | `compile(file) twice == byte-identical, digest present` |
| prose_only_edit_keeps_net | unit | [[skill.format.layer.prose_untouched]] | `prose-only edit pair fixture` | `compiled net body unchanged, digest changed` |
| markdown_toml_equivalence | unit | [[skill.format.layer.one_execution_path]] | `verification SKILL.md + its compiled TOML` | `check(skill.md) ≡ check(compiled.toml) — same outcome, states, findings` |
| unknown_passthrough | unit | [[skill.format.layer.honest_unknown]] | `growth skill fixture, budget 5` | `outcome==unknown, exit 0, findings empty` |
| clean_skill_lints_green | unit | [[skill.format.layer.requirement_traced]] | `verification SKILL.md fixture` | `lint(example) → no findings, exit 0` |
