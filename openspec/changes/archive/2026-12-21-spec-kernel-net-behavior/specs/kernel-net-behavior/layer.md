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
| strict_parse | invariant | `document parses only with known fields ∧ kind-conditioned cells present: det→expect_exit, sem→judges non-empty, prob→p ∈ [0,1]; no transition lists a place twice in in or in out; no name is both a place and a transition; ports only on places; parse failure is exit 2 naming the transition or place, never a finding` | [[kernel.net.behavior.layer]] |
| initial_seeding | invariant | `initial marking = explicit [net.initial] counts when non-empty, else every declared place with no incoming arc starts at 1; an explicit count of 0 seeds no token (unmarked, satisfies no gate prior)` | [[kernel.net.behavior.layer]] |
| enabled_rule | invariant | `t enabled ⟺ every input > 0 ∧ (every output < ceiling ∨ output ∈ t.inputs)` | [[kernel.net.behavior.layer]] |
| ceiling_bounded | invariant | `ceiling(p) = declared capacity else 8 (TOKEN_CEILING); firing never places a token above the ceiling` | [[kernel.net.behavior.layer]] |
| budget_honest | invariant | `explore ≤ budget states (default 100000); a state = marking + gate-relevant priors + outcome-uncertainty of its path; each distinct state explored at most once and states counts distinct states only; budget exhaustion → outcome unknown, exploration findings discarded, exit 0 (static proved facts stand)` | [[kernel.net.behavior.layer]] |
| exit_min_class | invariant | `exit = min over finding classes else 0; violations=3 (Deadlock, GateViolation, ForgedEvidence, ReplayMismatch, MergeConflict), malformed=4 (DanglingArc), hypothesis=6 (UnreachableTerminal, UnknownOutcome, CeilingDeadlock, UncontrolledLoop); labels are exactly proved|hypothesis|unknown; with --fail-on-unknown, check and prob exit 5 instead of 0 when outcome is unknown` | [[kernel.net.behavior.layer]] |
| dangling_skips | invariant | `arc, gate prior, terminal, or [net.initial] key naming an undeclared place → DanglingArc class 4 proved; no explore, replay, solve, or glue on any DanglingArc (check/replay/prob outcome skipped; merge emits no glued output); exit 4` | [[kernel.net.behavior.layer]] |
| deadlock_proved | invariant | `quiescent marking without terminal token → Deadlock class 3 proved; witness names the firing sequence; unless ceiling-induced (some transition has every input marked and is disabled only by an output place with no declared capacity at the implicit ceiling) → CeilingDeadlock class 6 hypothesis, witness also names each blocking place` | [[kernel.net.behavior.layer]] |
| gate_closes_all | invariant | `producing into gated place without requires_prior marked earlier on the path → GateViolation class 3 proved; deduped per (transition, place); prior-bearing and prior-less paths explored separately` | [[kernel.net.behavior.layer]] |
| provenance_det | invariant | `non-det producing into evidence place → ForgedEvidence class 3 proved; the static fact stands even on unknown outcome` | [[kernel.net.behavior.layer]] |
| terminal_hypothesis | invariant | `terminal never marked after full exploration → UnreachableTerminal class 6 hypothesis (bounded scope only)` | [[kernel.net.behavior.layer]] |
| replay_lenient_logs | invariant | `log event = {transition, exit?, actor?}; unknown log fields ignored at v1, blank lines skipped, malformed line exit 2; unknown transition, det exit absent/mismatch, sem no actor or non-judge actor, non-enabled, or an event leaving a place above its declared capacity → ReplayMismatch class 3 proved; a non-enabled event does not advance the marking, kind-contract and capacity violations still advance; the implicit ceiling is not a replay bound; --require-terminal: log ending with no terminal marked → ReplayMismatch naming the final marking; every witness names its event by 1-based physical log line` | [[kernel.net.behavior.layer]] |
| port_only_glue | invariant | `same-named places fuse iff both declare ports with compatible roles ∧ compatible capacities ∧ (both gated → same requires_prior); duplicate transition names conflict; any conflict aborts the glue at exit 3; a fused place is evidence if either side declares it and carries a gate if either side does, else keeps a's declaration (capacity backfilled from b); glued initial marking seeds exactly what each side seeds on its own (both implicit → implicit; else explicit counts, shared keys take b's, plus one token in each implicit side's places with no incoming arc in the glued net)` | [[kernel.net.behavior.layer]] |
| prob_attempt_two_outcomes | invariant | `p ∈ [0,1] required at parse; exploration treats each enabled prob transition as an attempt: fires (consumes inputs, produces outputs) when p > 0, fails (consumes inputs, produces nothing; witness "<transition> (failed)") when p < 1; away from the boundaries p changes no check finding; replay treats a logged prob event as a firing; probabilities are reported only by heaven prob` (supersedes removed id prob_declared_not_simulated) | [[kernel.net.behavior.layer]] |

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
| replay | explored | replayed | [[kernel.net.behavior.layer.replay_lenient_logs]] ∧ [[kernel.net.behavior.layer.prob_attempt_two_outcomes]] |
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
| prob_attempt_unit | unit | [[kernel.net.behavior.layer.prob_attempt_two_outcomes]] | `prob-only-path fixture, p = 0.5 and 0.99` | `Deadlock witness names "<transition> (failed)", exit 3; identical findings and state counts at both p; p = 1 never fails, p = 0 never fires` |
