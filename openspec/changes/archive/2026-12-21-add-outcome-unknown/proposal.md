# Proposal: add-outcome-unknown

## Why

"An operation that times out may have succeeded remotely. We need a
first-class :outcome-unknown state and explicit reconciliation behavior,
rather than treating every failure as retryable" (conv 6b0fa884; REQ-004 of
the Claude API skill sketch: an uncertain remote outcome must be reconciled
before a potentially duplicative retry). The v0.1 kernel is binary at the
operation level: a `det` transition either reports its `expect_exit` or the
replay flags a `ReplayMismatch` — there is no way to say "the operation was
issued, its remote effect is unresolved". Worse, exploration silently
*proves* the terminal through such an operation: a marking reached after a
timed-out-but-maybe-succeeded call counts as a clean pass (exit 0) — a false
success, exactly the failure mode REQ-004 forbids. The kernel's budget
UNKNOWN (exit 0, no findings) covers only checker budget exhaustion, not
operation-level outcome uncertainty.

## What changes

- `Transition` gains an optional cell `outcome = "unknown"` (the only
  accepted value; anything else is a parse error at exit 2 naming the
  transition). Absent — the only v0.1 shape — parses identically;
  `deny_unknown_fields` stays intact.
- Exploration (`reach::explore`) tracks an uncertainty bit per path: a
  transition declaring `outcome = "unknown"` fires normally (the operation
  was issued) but poisons terminal proofs downstream. A terminal reached
  only through uncertain paths yields an `UnreachableTerminal` finding
  labeled `unknown` (class 6 — hypothesis, never a clean pass) whose witness
  records provenance: the first outcome-unknown transition on the path. A
  clean path to the same terminal still proves it (the uncertainty bit joins
  the dedup key, mirroring the gate-relevant-priors discipline).
- Replay (`replay::replay`) records the unresolved fact: an event that
  *fires* an outcome-unknown transition produces an `UnknownOutcome` finding
  (new kind, class 6, label `unknown`) naming the event, the transition, and
  the owed reconciliation; the marking still advances (the event happened in
  the world).
- Budget-exhaustion semantics are unchanged: `BudgetHit` still reports
  `outcome: "unknown"` with no exploration findings and exit 0 — and now
  also discards uncertain-terminal findings (an incomplete exploration
  cannot claim "only uncertain paths reach done"). The exit contract
  0/3/4/6/2 is preserved throughout.

## Capabilities

### add-outcome-unknown

- `kernel-net-behavior` — delta: the declared outcome-unknown cell, honest
  exploration through unresolved outcomes, and the replay-side fact.

## Out of scope

- A `sem-unknown` kind variant — rejected (design D1): uncertainty attaches
  to the operation, not to the judgment discipline.
- Reconciliation *machinery*: the kernel never executes nets; the idiom
  (uncertain op produces into a reconciliation place consumed by a reconcile
  transition) is modeled by the net author and shown in the format primer.
- Stochastic `prob` solving (heaven-j1l), harness-hook enforcement,
  replay-log leniency tightening (spec-kernel D3).

## Impact

- Backward compatible: every v0.1 net parses and explores identically; all
  22 contract tests keep passing. New findings exist only on nets that
  declare the field. Check and replay of such nets can exit 6 (hypothesis
  class) — a new honest answer between clean pass (0) and violation (3),
  within the frozen exit contract.
