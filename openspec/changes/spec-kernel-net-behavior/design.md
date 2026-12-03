# Design — spec-kernel-net-behavior

## Context

heaven v0.1 (shipped) implements typed Petri nets for agent skills in
~930 lines across `src/`: strict TOML nets (`model.rs`), static checks
(`checks.rs`), bounded exploration (`reach.rs`), replay (`replay.rs`),
composition (`merge.rs`), rendering (`diagram.rs`), CLI (`cli.rs`). The
research conversations prototyped this checker first (catitas 3c25ea53:
Catherine's discipline — strict documents, findings with class/label/
witness, honest UNKNOWN, exit = lowest class) and a ChatGPT thread tested
it against five real skills. The kernel kept the discipline but was never
specified; `add-embedded-markdown-skill-format` depends on its contracts.

## Goal

Describe the shipped v0.1 behavior exactly — one normative delta spec,
three-layer correspondence (scenarios ↔ spk layer ↔ cargo contracts), no
code change.

## Decisions

### D1 — Retroactive spec discipline: describe what IS

The delta specifies shipped behavior, verified line-by-line against
`src/` before writing. Where documentation disagreed with code, code wins
and the doc is corrected in the same change: README's det-layer row
claimed "retry budgets" — no retry machinery exists (`grep -rin retry
src/` is empty); the conversations model retry budgets as *draining
places* (an idiom), so the README row drops the claim and documents the
idiom. Speculating about future behavior here would recreate the
two-sources-of-truth problem this repo kills.

### D2 — Honesty boundaries are normative, not tone

Budget exhaustion discards **exploration** findings (claims nothing) but
static proved facts stand (ForgedEvidence survives an unknown outcome) —
`reach.rs` returns an empty finding list on `BudgetHit`; `cli.rs` keeps
static findings. `UnreachableTerminal` is a hypothesis "bounded scope
only" — its class (6) is below no violation. Labels `sampled` and
`unknown` exist in the enum but nothing emits them at v1; the spec says
so rather than inventing emitters.

### D3 — Logs are lenient where nets are strict

`ReplayEvent` deserializes without `deny_unknown_fields`: an unknown key
in a log line is ignored, while one unknown key in a net TOML is fatal.
This asymmetry is **declared**: logs come from heterogeneous harnesses
(the future hook appends actions), nets come from a single strict
compiler path. Tightening logs is a v0.2 decision argued with real
harness evidence, not made speculatively here. The spec pins the current
policy so the future decision is a visible delta, not drift.

### D4 — prob is declared, never simulated

`p ∈ [0,1]` is required at parse (kernel invariant) and has **no runtime
effect**: exploration never branches on it, replay never checks it
(`Kind::Prob => {}`), no finding depends on it. This is the v1 stance —
the README already says "a guess, not a measurement" — and the spec makes
it testable. The j1l prob solver inherits a verification anchor: the
prototype's `prob` command returned 0.874329 on the four-skill glued net,
matching an independent hand calculation (recorded on heaven-j1l).

### D5 — Composition is binary, chainable, and refused on any conflict

`merge` glues two documents; N nets chain invocations. Same-named places
fuse only when both declare ports with compatible roles (`out`+`in`, or
either `io`) and compatible capacities; duplicate transition names
conflict; **any** conflict aborts the whole glue with every conflict
reported (exit 3). Edge pinned: shared initial-count keys take `b`'s
value (`extend` overwrite). A fused port place keeps `a`'s declaration
with capacity backfilled from `b`.

### D6 — Ceilings are the loop control

Every place is bounded: declared `capacity` or the implicit per-place
ceiling of 8 (`TOKEN_CEILING`) — that bound is what keeps the state space
finite and makes "bounded exploration" mean bounded. Retry budgets,
mutexes, and worktree exclusivity are *modeling idioms* over these bounds
(draining places, capacity-1 places), not kernel machinery; the README
now documents the idiom and the verification example can grow one.
Detection of nets whose loops rely on the implicit ceiling instead of a
declared budget is a separate filed feature (heaven — retry-loop
detector), out of scope here.

### D7 — Replay counts the movement, punishes the lie

A `det` event reporting the wrong exit, or a `sem` event vouched by a
non-judge, produces a finding **and still advances the marking** — the
event happened in the world; the log is evidence about it. Only a
non-enabled event fails to advance (it cannot have happened), and an
unknown transition is skipped entirely. Gate violations are reported per
event (no dedup — each violation is a runtime fact). Replay firing ignores
ceilings: a logged event happened; capacities are modeling bounds.

### D8 — Correspondence: one contract per scenario

22 scenarios, each bound to a declared espectacular contract with a cargo
flag (tests land in the implementation task); `layer.md` is the spk
projection (14 constraints, 16 unit properties) — each layer total within
itself, cross-layer 1:1 not required (the D11 discipline of the
skill-format change, applied here).

## Risks / trade-offs

- **Spec-code drift**: the kernel evolves; the delta goes stale. Mitigation:
  the contract flags become the executable truth at implementation time;
  `ah check --run-tests` is the drift alarm, same as the sibling change.
- **Retroactive spec bakes in accidents**: e.g. the `b`-wins initial
  overwrite (D5) may be an accident worth reversing later — the spec makes
  it visible and reversible through a normal change, not silent.

## Open questions

- Tighten replay logs (`deny_unknown_fields`)? Deferred with real-harness
  evidence (D3).
