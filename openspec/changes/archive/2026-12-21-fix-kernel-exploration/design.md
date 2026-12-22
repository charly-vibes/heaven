# Design: fix-kernel-exploration

## Context

`reach::explore` (BFS) inserts a state key into `visited` when the state is
popped, and checks `visited` only when it pushes. A state queued twice
before its first pop is therefore expanded twice, and its successors are
queued again, so the number of explored states equals the number of firing
sequences (n=4: 65, n=6: 1,957, n=8: 109,601). The prob engine already
avoids this (`Space::intern` dedups at enqueue). The firing rule
(`ceiling`, the enabled predicate, consume/produce) is duplicated in
`reach.rs`, `prob/engine.rs`, and `replay.rs`, kept in line only by "same
rule as `reach::explore`" comments.

## Goals / Non-Goals

**Goals:**
- One firing-semantics implementation that every engine calls.
- Exploration cost proportional to distinct states.
- `check` and `prob` agree on which markings are reachable.

**Non-Goals:**
- Duplicate-arc semantics (rejected at parse by `harden-net-validation`).
- Replay capacity enforcement (`harden-replay-gate`) and ceiling-deadlock
  labeling (`clarify-check-outcomes`). Both build on the shared module.
- Partial-order reduction or any other change to the search strategy.

## Decisions

### D1: Shared semantics module, extracted first (Tidy First)

`src/semantics.rs` owns `Marking`, `ceiling(doc, place)`,
`enabled(doc, marking, t)`, `fire(doc, marking, t)` (ceiling-bounded),
`fire_unbounded(marking, t)` (replay, D7 of the kernel spec), and
`consume(marking, t)` (failed attempt). It lands as its own commit, with no
behavior change, verified by the unchanged suite. Then D2 and D3 land as
behavior commits. Alternative: fix each copy in place. Rejected because
every later fix (capacity, ceiling labeling, multiplicity) would have to be
applied three times again.

### D2: Dedup at enqueue

A successor's key `(marking, gate-relevant priors, uncertain)` is inserted
into `seen` when it is queued. If the insert reports the key as already
present, the successor is dropped. The initial state is seeded into `seen`.
This mirrors `prob::engine::Space::intern` and keeps each key in the queue
at most once. Alternative: dedup at dequeue (`if !visited.insert(key) {
continue }`). It is also correct, but it queues duplicates, using memory
that grows with the number of interleavings. Witness determinism is
unchanged: BFS order still decides which path gets recorded first.

Deadlock findings are additionally keyed by marking. Two states with the
same dead marking but different prior sets describe one fact.

### D3: Explore the failed attempt in `check`

For each enabled `prob` transition, successors are:
- the firing, when p > 0;
- `consume(marking, t)`, when p < 1. Its path segment is
  `<t> (failed)`, it is not subject to gate checks (it produces nothing),
  and its priors extend only with the current marking's places.

This matches `add-prob-solver` D1 (a failed attempt consumes its inputs),
so `check` and `prob` describe the same reachable markings.
Alternative: keep `check` success-only and annotate its output. Rejected by
the user (2026-12-21): `check`'s "no deadlock" would remain wrong under the
semantics `prob` uses.

### D4: Exploration performance (tidy)

Compute the gate-required prior set once per `explore` call. Replace the
per-state `Vec<String>` path with a parent-index table
(`Vec<(parent, transition, failed)>`) and rebuild a witness only when a
finding is emitted. This is behavior-preserving and lands as its own commit.

## Risks / Trade-offs

- [Nets with `prob` transitions gain findings] → audit every fixture net and
  the canonical/EDN corpus (13 files contain `prob`), update expectations,
  and list newly reported findings in CHANGELOG.
- [Witness text changes for paths through failed attempts] → only new paths
  get the `(failed)` marker. Existing witnesses are byte-identical.
- [Refactor regressions in three engines] → D1 lands alone, gated by the
  full existing suite (kernel_*, outcome_unknown, prob_*, pbt_*).
- [State counts asserted by existing tests change] → only tests that pinned
  inflated counts change. `kernel_contracts.rs:79` ("no branching on p") is
  updated to the new contract.

## Migration Plan

No data migration. Release note: state counts drop for nets with
concurrency, more nets decide within budget, and `prob` nets may report
failure-branch findings. Rollback is reverting the behavior commits. The
D1 refactor can stay.
