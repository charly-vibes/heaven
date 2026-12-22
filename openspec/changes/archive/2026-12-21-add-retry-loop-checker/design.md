# Design — add-retry-loop-checker

## Context

The soundness sketch (bd heaven-fxh, from conv 3c25ea53): under
`TOKEN_CEILING` every loop is bounded, so a retry-loop finding is not about
non-termination — it detects a net whose only loop control is the implicit
ceiling instead of a declared retry-budget place. The conversation models
retry budgets as draining places; the canonical skill corpus wires or at
least declares them, and its loop places all carry `capacity = 1`. The E2
mutant register (heaven-nq4) seeds "retry-no-budget" as the class-6
specimen. The kernel v0.1 behavior is frozen; this change only adds a
checker beside it.

## Goal

Flag ceiling-only loops as class-6 hypotheses with zero changes to frozen
kernel semantics, zero false positives on the canonical corpus, and zero
breakage of existing `check` tests.

## Decisions

### D1 — One class-6 family kind: reuse `UnreachableTerminal`

The finding reuses `FindingKind::UnreachableTerminal` (label `hypothesis`)
rather than adding an `UnbudgetedLoop` variant. Class 6 is the hypothesis
family; the exit contract (`finding_exit` = min class) is untouched, and
`checks.rs` stays frozen. No consumer matches `FindingKind` exhaustively
(`cli.rs` compares by equality), so splitting the family into a dedicated
variant later is a one-arm addition to `class()` plus a kind — a visible,
non-breaking delta when a second class-6 emitter justifies it. The witness
prefix `retry loop \`` distinguishes these findings from reach's
terminal-reachability hypotheses in output and tests.

### D2 — Control is declared capacity on the loop, or a wired drain

A loop is **uncontrolled** exactly when
- no place on the cycle (produced by one SCC member and consumed by
  another) declares a `capacity`, and
- no transition in the SCC consumes a **drain place** — a declared place
  no transition produces into ("spent budget leaves the net").

Rationale: a declared capacity is the author bounding the loop; a drain
consumed *by a loop transition* is a budget that actually gates the loop
(every cycle iteration pays one token out of the net). A drain no loop
transition consumes is decoration — the canonical nets' `exhaust_*`
transitions sit outside their poll/plan SCCs, so there the capacities, not
the drains, are the real control; a capacity-free net with only an unwired
drain is exactly the sketch's flagged shape (pinned by the
`retry_vestigial_drain` fixture). Control is SCC-level (any controlled
place excuses the component): generous by design — false negatives are
acceptable for a hypothesis, false positives are not.

### D3 — Re-consumption graph over declared places only

Edge t1 → t2 (with witness place p) when a *declared* p is produced by t1
and consumed by t2; self-edges when p ∈ t.from ∩ t.to. Undeclared places
are skipped: they are already `DanglingArc` findings (class 4), and ghost
places never enter markings — hypothesis findings must not be derived from
garbage arcs. Malformed documents stay class 4; wiring emits retry
hypotheses only in the exhausted branch, so `outcome: "skipped"` nets
carry none.

### D4 — Disclosure: hypotheses follow reach's discipline

On `outcome: unknown` (budget exhaustion) the checker's findings are
withheld, exactly like `reach`'s `UnreachableTerminal` hypotheses: a
bounded run that did not decide claims nothing beyond proved static facts.
The findings are derivation-independent of exploration (pure static), but
the *disclosure* is outcome-conditioned to keep `check`'s contract
coherent — and it is what keeps the frozen budget-exhaustion tests
(`growth` at `--budget 5` expecting exit 0 and `"findings":[]`) true. On a
full-budget run, ceiling-only loop fixtures (growth, splitpath,
forge_growth, cli_forge — audited) gain a class-6 hypothesis; no frozen
test exercises those at default budget, and class 6 never dominates a
class-3/4 exit (min-class rule).

### D5 — Determinism is part of the contract

`BTreeMap`/`BTreeSet` iteration everywhere, edges sorted+deduped, Tarjan
over sorted transition names, witness cycle = first cycle found by DFS from
the **smallest-named SCC member** over sorted edges (stable under SCC pop
order). One finding per uncontrolled SCC; repeated calls on the same
document return equal findings in equal order (pinned by test).

### D6 — Loop = SCC cycle in the re-consumption graph

An SCC of size ≥ 2 is strongly connected and always contains a cycle; a
size-1 SCC loops only via a self-edge. Cycles that exit the component
(edges to non-member consumers) do not stop a member from being in the
loop; the witness DFS restricts itself to members. Worst-case witness
search is exponential in SCC size — irrelevant for skill-net-scale SCCs,
and bounded by the sorted-edge simple-path enumeration.

### D7 — Cross-check vs the E2 mutant corpus (heaven-nq4)

The currently seeded `*-remove-budget-place.toml` mutants delete the
`[place.*_budget]` table while arcs still reference it — as-is they are
**dangling-arc (class 4) specimens**, not class-6 ones. The honest class-6
specimen is a net whose loop has no capacities and whose budget is gone
*with its arcs* (or never wired): `retry_no_budget.toml` in this change is
that shape. When heaven-nq4 lands its corpus, the retry-no-budget seeds
should strip the budget place together with `exhaust_*` and the loop
capacities (or use this fixture shape); detectors and corpus stay aligned
on "no declared capacity/budget control" as the flag condition.

### D8 — Correspondence wiring

Contract flags land under
`.espectacular/changes/add-retry-loop-checker/retry-loop-checker/` at
implementation (task 1.1), same discipline as the sibling changes: one
declared contract per scenario below, cargo-runner flags named after the
test fn.

## Risks / trade-offs

- **False positives on deliberately ceiling-driven nets** (growth-style
  generators): they now carry a hypothesis at full budget. Accepted —
  that is the finding's point, it is class 6 (never exit-dominant), and
  authors silence it by declaring `capacity` on the loop place.
- **Vestigial drains flagged**: a net can declare a budget and never wire
  it; the checker calls that out rather than trusting the label. The fix
  is one `in` entry, and capacity control remains available.
- **Spec-code drift**: the contract flags become the executable truth;
  `ah check --changes add-retry-loop-checker --run-tests` is the alarm.

## Open questions

- Should the witness also name the loop's boundary producers (source
  transitions feeding tokens into the cycle)? Deferred — the sketch only
  requires the cycle; a richer witness can land with a real harness need.
