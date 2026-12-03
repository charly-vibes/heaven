# Design — add-outcome-unknown

## Context

heaven v0.1 models remote operations as binary: `det` matches `expect_exit`
or replay flags `ReplayMismatch`; exploration's honest UNKNOWN is a
*checker* property (budget exhaustion, exit 0, no findings) and says nothing
about whether a fired operation actually took effect remotely. REQ-004
(conv 6b0fa884, Claude API skill sketch) needs the opposite cut: an
operation that was issued whose remote effect is unresolved — a timeout may
hide a remote success, and a duplicative retry is forbidden until
reconciliation. Under v0.1, the closest modeling is a plain det with a
nonzero `expect_exit` — and exploration then *proves* the terminal through
it: a false success (exit 0) on the exact path where success is unknown.

## Decisions

### D1 — The uncertainty is a field on the transition, not a kind

`outcome = "unknown"` on any transition (concretely the REQ-004 case: a
`det` whose local exit is observed, `expect_exit = 124`, while the remote
effect is open). A `sem-unknown` kind was rejected: `Kind` classifies the
*judgment discipline* (det → local exit contract, sem → judges, prob →
declared guess), and uncertainty is orthogonal to all three — forking the
enum would multiply the kind-conditioned parse cells for no expressive gain.
The cell composes with every kind invariant: a `det` with
`outcome = "unknown"` still requires `expect_exit` (the *local* exit is
observed; it is the *remote* effect that is open).

### D2 — Strict cell, byte-identical absence

Only the value `"unknown"` is accepted; anything else is a parse error at
exit 2 naming the transition (`transition `send`: outcome must be
"unknown", got "maybe"`), matching the kernel's strict-parser discipline.
The field is `Option<String>` with `#[serde(default)]`: a v0.1 net (no
`outcome` key anywhere) deserializes to `None` and is rejected nowhere —
`deny_unknown_fields` stays intact, so v0.1 documents that *do* carry a
typo'd key (`outcomee`) still fail exactly as before. Serialization keeps
`skip_serializing_if = "Option::is_none"`: merged/rendered v0.1 documents
stay byte-identical.

### D3 — Uncertainty is path state in the dedup key, not a place

`explore`'s path state gains a bit: "this path fired an outcome-unknown
transition". The bit joins the reachability dedup key —
`(marking, gate-relevant priors, uncertain)` — mirroring the gate-priors
discipline (D-spec of spec-kernel-net-behavior): the same marking reached
cleanly and uncertainly is explored *both* ways, so a clean terminal proof
is never suppressed by an uncertain path that got there first, and gate
violations are never hidden. Cost: at most 2× states on nets that declare
the field; v0.1 nets are untouched (the bit is always false).

### D4 — Only the terminal proof is poisoned; model-internal facts stay proved

A path through an unresolved outcome cannot claim success — but the net's
*structure* downstream of the uncertain firing is still a fact about the
model: the operation was issued (the marking it produces is a claimed
world), so a deadlock there is a proved defect (exit 3) — for REQ-004,
"uncertain outcome with no reconciliation transition" deadlocking is exactly
the modeling bug the checker should catch. Gate violations stay proved for
the same reason. The one claim withheld is the terminal: a terminal marked
only on uncertain paths yields `UnreachableTerminal`, label `unknown`,
class 6 — a hypothesis owed reconciliation, never a clean pass, never a
violation. The witness carries provenance: the first outcome-unknown
transition on the witness path (`init -> send -> done`).

### D5 — Honest reporting uses the reserved slots; exit contract frozen

spec-kernel-net-behavior (D2) pinned `Label::Unknown` as "exists, never
emitted at v1". This change is that visible delta: exploration emits
`Label::Unknown` on uncertain-only terminals, replay emits it on recorded
events. Replay needs a subject the existing kinds cannot express honestly —
`ReplayMismatch` (class 3) would claim a contradiction that does not exist —
so `FindingKind::UnknownOutcome` is added (appended to the enum; every
existing variant and its serialized kebab-case name untouched), class 6,
serialized `unknown-outcome`. Exit = lowest class present (0/3/4/6/2) is
preserved: an unresolved outcome alone exits 6 — above no-violation, below
any violation — and mixed findings still take the lowest class.

### D6 — Budget UNKNOWN stays the strongest honesty rule

`BudgetHit` still returns **no exploration findings**, now including the
uncertain-terminal ones: an incomplete exploration cannot claim "only
uncertain paths reach done" any more than it could claim a deadlock. Exit 0,
`outcome: "unknown"` — unchanged. Only a *completed* exploration earns the
right to report the unresolved-outcome hypothesis (it has decided the
space; what it cannot decide is the remote world).

### D7 — Replay records the fact only for events that happened

The recording sits between the gate check and the fire step: a non-enabled
event `continue`s before it (it cannot have happened — no outcome to be
uncertain about), a fired event records `UnknownOutcome` and still advances
the marking (spec-kernel D7: the event happened in the world; the log is
evidence about it). Provenance: event index, transition name, and the owed
action ("reconcile before a duplicative retry").

## Risks / trade-offs

- **spec-kernel drift**: its D2/layer pin "nothing emits `unknown` at v1";
  archiving both changes together must sync that line (tasks.md). Until
  then the two deltas are the declared disagreement, not silent drift.
- **State doubling** on nets using the field: bounded by the same budget;
  `BudgetHit` behavior unchanged. Not a ceiling change (D6 of spec-kernel).
- **exit 6 is new to `check`/`replay` users**: it only appears on nets that
  declare the field — an opt-in contract, documented in the format primer.

## Correspondence

`tests/outcome_unknown.rs` binds each scenario below 1:1 (8 contracts):
parsing (3), exploration honesty (4), replay recording (2 — one negative).
RED-first note: under v0.1 the first three parsing contracts fail (the cell
is an unknown field) and `terminal_only_through_unknown_outcome_is_not_a_clean_pass`
fails as a false clean pass (exit 0, no findings).

## Open questions

- Diagram annotation for outcome-unknown transitions (dot/mermaid) —
  rendering aid, no contract impact; defer to the diagram owner.
