---
id: kernel.net.behavior.layer
kind: intent
statement: "WHEN a net is checked or replayed, THE kernel SHALL prove bounded structural facts deterministically and gate live behavior honestly."
---

<!-- Error labels are file-id-namespaced (error-contract): a failure label
here reads `kernel.net.behavior.layer.<variant_head>(field, …)`. The archive
companion re-keys that namespace to the deployed spec id when it attaches
the layer. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| strict_parse | invariant | `document parses only with known fields ∧ kind-conditioned cells present: det→expect_exit, sem→judges non-empty, prob→p ∈ [0,1]; parse failure is exit 2, never a finding` | [[kernel.net.behavior.layer]] |
| initial_seeding | invariant | `initial marking = explicit [net.initial] when non-empty, else every declared place with no incoming arc starts at 1` | [[kernel.net.behavior.layer]] |
| enabled_rule | invariant | `t enabled ⟺ every input > 0 ∧ (every output < ceiling ∨ output ∈ t.inputs)` | [[kernel.net.behavior.layer]] |
| ceiling_bounded | invariant | `ceiling(p) = declared capacity else 8 (TOKEN_CEILING); firing never places a token above the ceiling` | [[kernel.net.behavior.layer]] |
| budget_honest | invariant | `explore ≤ budget states (default 100000); budget exhaustion → outcome unknown, exploration findings discarded, exit 0` | [[kernel.net.behavior.layer]] |
| exit_min_class | invariant | `exit = min over finding classes else 0; violations=3 (Deadlock, GateViolation, ForgedEvidence, ReplayMismatch, MergeConflict), malformed=4 (DanglingArc), hypothesis=6 (UnreachableTerminal)` | [[kernel.net.behavior.layer]] |
| dangling_skips | invariant | `arc, gate prior, or terminal naming an undeclared place → DanglingArc class 4 proved; exploration skipped on any dangling arc` | [[kernel.net.behavior.layer]] |
| deadlock_proved | invariant | `quiescent marking without terminal token → Deadlock class 3 proved; witness names the firing sequence` | [[kernel.net.behavior.layer]] |
| gate_closes_all | invariant | `producing into gated place without requires_prior marked earlier on the path → GateViolation class 3 proved; deduped per (transition, place); prior-bearing and prior-less paths explored separately` | [[kernel.net.behavior.layer]] |
| provenance_det | invariant | `non-det producing into evidence place → ForgedEvidence class 3 proved; the static fact stands even on unknown outcome` | [[kernel.net.behavior.layer]] |
| terminal_hypothesis | invariant | `terminal never marked after full exploration → UnreachableTerminal class 6 hypothesis (bounded scope only)` | [[kernel.net.behavior.layer]] |
| replay_lenient_logs | invariant | `log event = {transition, exit?, actor?}; unknown log fields ignored at v1; unknown transition, det exit mismatch, sem non-judge actor, non-enabled → ReplayMismatch class 3 proved; a non-enabled event does not advance the marking` | [[kernel.net.behavior.layer]] |
| port_only_glue | invariant | `same-named places fuse iff both declare ports with compatible roles ∧ compatible capacities; duplicate transition names conflict; any conflict aborts the glue at exit 3` | [[kernel.net.behavior.layer]] |
| prob_declared_not_simulated | invariant | `p ∈ [0,1] required at parse; p has no runtime effect at v1 — exploration does not branch, replay does not check` | [[kernel.net.behavior.layer]] |

## Model

### States

- `authored`
- `parsed`
- `explored`
- `replayed`
- `composed`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| parse | authored | parsed | [[kernel.net.behavior.layer.strict_parse]] ∧ [[kernel.net.behavior.layer.initial_seeding]] |
| explore | parsed | explored | [[kernel.net.behavior.layer.enabled_rule]] ∧ [[kernel.net.behavior.layer.ceiling_bounded]] ∧ [[kernel.net.behavior.layer.budget_honest]] ∧ [[kernel.net.behavior.layer.deadlock_proved]] ∧ [[kernel.net.behavior.layer.gate_closes_all]] ∧ [[kernel.net.behavior.layer.provenance_det]] ∧ [[kernel.net.behavior.layer.terminal_hypothesis]] ∧ [[kernel.net.behavior.layer.dangling_skips]] ∧ [[kernel.net.behavior.layer.exit_min_class]] |
| replay | explored | replayed | [[kernel.net.behavior.layer.replay_lenient_logs]] ∧ [[kernel.net.behavior.layer.prob_declared_not_simulated]] |
| compose | replayed | composed | [[kernel.net.behavior.layer.port_only_glue]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|------------|
| strict_parse_unit | unit | [[kernel.net.behavior.layer.strict_parse]] | `det-without-expect-exit fixture` | `NetDoc::parse(det_without_exit) → Err naming the transition, exit 2` |
| unknown_fields_unit | unit | [[kernel.net.behavior.layer.strict_parse]] | `unknown-key fixture` | `NetDoc::parse(unknown_field) → Err, exit 2` |
| initial_explicit_unit | unit | [[kernel.net.behavior.layer.initial_seeding]] | `explicit-initial fixture` | `initial marking = declared counts; an unlisted auto-source starts at 0` |
| autosource_unit | unit | [[kernel.net.behavior.layer.initial_seeding]] | `no-initial fixture` | `every no-incoming-arc place starts at 1` |
| multisync_unit | unit | [[kernel.net.behavior.layer.enabled_rule]] | `two-input transition fixture` | `firing consumes one token from each input in one step` |
| ceiling_unit | unit | [[kernel.net.behavior.layer.ceiling_bounded]] | `at-capacity output fixture` | `transition disabled at ceiling; no marking exceeds any ceiling` |
| budget_unknown_unit | unit | [[kernel.net.behavior.layer.budget_honest]] | `growth fixture, budget 5` | `outcome unknown, exploration findings empty, exit 0` |
| exit_class_unit | unit | [[kernel.net.behavior.layer.exit_min_class]] | `class-3 + class-6 fixture` | `exit 3 — the lowest class wins` |
| dangling_skip_unit | unit | [[kernel.net.behavior.layer.dangling_skips]] | `dangling-arc fixture` | `outcome skipped, DanglingArc proved, exit 4` |
| deadlock_unit | unit | [[kernel.net.behavior.layer.deadlock_proved]] | `stuck-path fixture` | `Deadlock proved with firing-sequence witness` |
| gate_prior_unit | unit | [[kernel.net.behavior.layer.gate_closes_all]] | `gate-without-prior fixture` | `GateViolation proved naming transition, place, prior` |
| forged_unit | unit | [[kernel.net.behavior.layer.provenance_det]] | `sem-to-evidence fixture` | `ForgedEvidence proved; stands with outcome unknown` |
| terminal_hyp_unit | unit | [[kernel.net.behavior.layer.terminal_hypothesis]] | `unreachable-terminal fixture` | `UnreachableTerminal hypothesis, exit 6 absent lower class` |
| replay_lenient_unit | unit | [[kernel.net.behavior.layer.replay_lenient_logs]] | `log with unknown-field line fixture` | `extra log fields ignored; det exit lie and self-approval still fire ReplayMismatch` |
| glue_unit | unit | [[kernel.net.behavior.layer.port_only_glue]] | `out+in pair, clash pair` | `complementary roles glue; undeclared seam refused at exit 3` |
| prob_inert_unit | unit | [[kernel.net.behavior.layer.prob_declared_not_simulated]] | `prob-net fixture` | `prob transition fires as ordinary; no probability claims anywhere in output` |
