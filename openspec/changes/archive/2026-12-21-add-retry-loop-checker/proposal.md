# Proposal: add-retry-loop-checker

## Why

The prototype's negative-test register (research conv 3c25ea53, 2026-12-02)
includes "retry loop with no budget: reported as a hypothesis (exit 6)" — a
cycle in the net that can spin without a declared drain/budget place is
flagged as a class-6 hypothesis. Heaven v0.1 has no such finding: its only
class-6 emitter is `reach`'s `UnreachableTerminal`, and under `TOKEN_CEILING`
every loop is bounded, so exploration never notices that a net's only loop
control is the implicit per-place ceiling instead of a declared one. The
conversation models retry budgets as draining places (the worktree
mutex/capacity idiom); the README documents the idiom (D1/D6 of
`spec-kernel-net-behavior`) and explicitly defers detection of nets that
ignore it to a filed feature — this change.

## What changes

- New pure-static checker `retry_loop_checks(&NetDoc) -> Vec<Finding>`
  (`src/retry.rs`): Tarjan SCCs over the transition re-consumption graph
  (t1 → t2 via a declared place one produces and another consumes,
  self-loops included). An SCC containing a cycle is **uncontrolled** when
  no loop place declares a `capacity` and no loop transition consumes a
  drain place (a declared place no transition produces into). Each
  uncontrolled loop yields one finding: kind `UnreachableTerminal`
  (class-6 family), label `hypothesis`, witness naming the cycle.
- `heaven check` surfaces the hypotheses only when exploration exhausts —
  withheld on `outcome: unknown` and on malformed documents (any
  `DanglingArc`), the same disclosure discipline `reach`'s
  `UnreachableTerminal` already follows. Exit stays the min class present:
  exit 6 alone, never masking a class-3 violation.
- No kernel-semantics change: no exploration, no marking simulation, no
  new exit-code class, no changes to `checks.rs` or `reach.rs` semantics.

## Capabilities

### add-retry-loop-checker

- `retry-loop-checker` — the retry-loop-without-budget hypothesis: loop
  detection shape, declared-control rules, witness contract, and class-6
  disclosure.

## Out of scope

- A dedicated `UnbudgetedLoop` finding kind (the class-6 family keeps one
  kind at v1; splitting is a one-arm addition later, D1).
- Declared budget *amounts* (a `budget = N` cell), probabilistic retry
  semantics, or any `prob` runtime effect — p stays declared-never-simulated.
- Tightening the `remove-budget-place` mutant seeds (they leave dangling
  arcs, class 4 — see D7); the E2 corpus (heaven-nq4) owns its specimens.
- Cli/replay/merge behavior; diagram rendering.

## Impact

- One new module and its tests; one-line wiring in `check`'s exhausted
  branch. Nets with declared loop control (the canonical corpus: loop
  places carry `capacity = 1`, drains wired or present) see no new
  findings. Ceiling-only loops (e.g. the `growth` family fixtures) gain a
  hypothesis on full-budget runs — honest, class 6, never exit-dominant.
