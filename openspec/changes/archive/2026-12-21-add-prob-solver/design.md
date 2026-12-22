# Design — add-prob-solver

## Context

`src/reach.rs` explores the kernel's bounded marking space
deterministically (ceilings = declared capacity else `TOKEN_CEILING = 8`,
enabled = inputs marked ∧ outputs have room, firing conserves tokens);
`src/model.rs` already parses `prob` transitions with a validated
`p ∈ [0,1]` that nothing consumes. The reference net
`tests/fixtures/skills/canonical/glued-4.toml` declares exactly one prob
edge (`merge_branch`, p = 0.9) and guarantees `verified` is unreachable
without det-minted evidence. Research conv 3c25ea53 anchored a prototype
prob solver at 0.874329 on a 64-state variant of the glued net; the repo's
fixture is the 9-state variant (ro5u wave-1 review MED-1).

## Goal

Compute, exactly and deterministically, the probability that the declared
guarantee target is reached, from declared `p` values alone — no
simulation, no float drift, and the crate's honesty rule: a bounded run
that cannot decide claims nothing.

## Decisions

### D1 — Semantics: maximal-step DTMC over the kernel's own markings

The reachable markings (kernel rules: `initial_marking`, ceilings,
enabled/firing exactly as `reach::explore`) are the states of a finite
DTMC. One **maximal step** = every transition enabled at step start
attempts once, in canonical declaration order (BTreeMap key order),
composed against the evolving marking — an earlier firing in the same step
that consumed the tokens or filled the room cancels a later attempt.
A `prob` transition **fires with probability p** (consume + produce,
ceiling-capped) or **fails with probability 1−p** (the attempt burns its
inputs and produces nothing — irreversible work, which is what makes
probabilities discriminate; a no-op failure would make every p > 0 edge
a.s.-certain through free retries). Non-prob transitions are p = 1.
Branch weights per step multiply to exactly 1.

States dedup on the marking alone. `reach::explore` additionally keys on
gate-relevant priors, but that split exists to surface gate *violations*;
gates never block firing, so transition dynamics — and therefore
probabilities — are prior-blind. Mirroring the prior split would only
duplicate the linear system.

A marking holding any declared terminal place is absorbing success
(`reach` already treats this as terminal). Exploration prunes there:
continuation cannot change "ever marked". Nets declaring several terminals
get **first-contact** attribution per terminal (v1 guarantee nets declare
one terminal — glued-4 declares `verified`; documented honestly).

### D2 — Arithmetic: exact rationals, p taken as declared

Probabilities are exact rationals (`Rational`, i128 parts, always reduced;
checked ops). The declared `p` is recovered as the shortest decimal that
round-trips the parsed f64 — Rust's `Display` for f64 never uses exponent
notation, so `format!("{p}")` is the decimal the TOML wrote (`0.9` → 9/10,
never 8106479329266893/2^53). Display renders `n` or `n/d`;
`to_decimal_string()` yields an exact decimal only when the reduced
denominator splits into 2s and 5s (else `None` — Display is the contract);
`approx_f64()` exists for the ±1e-6 oracle tolerance in tests.

### D3 — Bounded and honest, twice over

- **Build bound** `STATE_BUDGET = 4096` states: exceeding it returns
  `BudgetHit` — outcome `unknown`, every probability `None`, exit 0.
  Same discipline as `check`: UNKNOWN is never a clean pass.
- **Solve bound** `ELIMINATION_OPS_LIMIT = 64_000_000` elimination steps:
  absorbing-probability systems are solved by exact Gaussian elimination;
  beyond the op bound (a few seconds of work) the solve refuses honestly
  rather than truncate or hang. i128 overflow inside a checked op is the
  same refusal. No partial numbers are ever reported.

Singular systems cannot survive the pre-pass (states with no path to an
absorbing state are excluded as probability 0), but if elimination still
meets a zero pivot it returns UNKNOWN — a degenerate chain is never
guessed at.

### D4 — The oracle: 0.874329 belongs to the research net; THIS fixture is exactly 1

Hand derivation for `glued-4.toml` under D1/D2 (single prob edge,
`merge_branch` p = 0.9):

- Every marking below merge-ready is deterministic (all other transitions
  are p = 1 and fire every step), so the chain reaches merge-ready with
  probability 1.
- At merge-ready, `check_branch` (earlier in canonical order, self-loop on
  `review_ok`) re-mints `branch_clean` every step, so `merge_branch` is
  enabled at its turn **every** step: it fires with 0.9 → `merged` →
  `sign_off` → `verified` (nothing consumes `merged`, so `sign_off` stays
  enabled), or fails with 0.1 → the step's net effect leaves the
  merge-ready marking intact → retry.
- P(ever mark `verified`) = Σ_{k≥1} 0.9 · 0.1^{k−1} = 0.9/(1 − 0.1) = **1,
  exactly**.

The research anchor 0.874329 was computed on the 64-state research
composition (conv 3c25ea53), not on this 9-state fixture — the wave-1
review (MED-1) flagged exactly this divergence. Per ticket: the fixture is
**not** tuned. The oracle stays as an `#[ignore = "anchor mismatch: …"]`
contract test carrying the computed value; the active sibling test pins
the hand-derived exact 1 so the semantics cannot drift silently.
Re-deriving the oracle against research granularity is a fixture-
regeneration decision, tracked on heaven-pzq, not smuggled in here.

### D5 — CLI: `heaven prob`, exit 0/2, genesis envelope

`heaven prob <net> [--budget N]` (default `STATE_BUDGET`). JSON envelope:
`outcome` (`solved`/`unknown`), `states`, `budget`, `prob_edges`,
`target` (first declared terminal), `probability` (exact `n`/`n/d` string
or null), `decimal` (exact terminating decimal or null), `terminals`
(per-place list). Exit 0 for solved and honestly-unknown runs (matching
`check`'s UNKNOWN-exits-0 rule); exit 2 for parse/validation errors —
`p` outside [0,1] is already rejected at parse with the transition named
(kernel spec: parse failures are usage errors, never findings).

## Risks

- Exact elimination on wide systems → guarded by D3's op bound (honest
  unknown, seconds, never hangs).
- Fixture drift: if `glued-4.toml` ever gains a prob edge or a drain, the
  hand derivation in D4 changes — the active exact-1 test fails loudly
  and D4 must be re-derived, not patched.
