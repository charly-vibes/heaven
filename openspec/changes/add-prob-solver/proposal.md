# Proposal: add-prob-solver

## Why

The kernel froze `prob` as *declared, never simulated* (kernel spec D4):
`p ∈ [0,1]` is parsed and otherwise inert, so a net can declare uncertainty
about its own operations but nothing can answer "how likely is the
guarantee actually reached?". Ticket heaven-pzq (v0.2) asks for stochastic
reachability: given the declared `p` values, compute the probability of
reaching the declared terminal. Research conv 3c25ea53 provides a
verification anchor (prototype `prob` returned 0.874329 on the four-skill
glued net, matching an independent hand calculation), and E3/B1 of
`notes/experiments-benchmarks.org` consume the solver downstream.

## What changes

- New module `src/prob.rs`: builds the finite DTMC over the kernel's own
  bounded reachable markings (same ceilings, same enabled/firing rule as
  `reach::explore`), under a declared maximal-step semantics, and solves —
  in **exact rational arithmetic** — for the probability of ever marking
  each declared terminal place. Budget/exactness overruns report UNKNOWN
  with no numbers, matching the kernel's bounded-and-honest discipline.
- New subcommand `heaven prob <net> [--budget N]`: genesis envelope JSON
  with the solved probabilities; exit 0 when solved or honestly unknown,
  exit 2 on parse/validation errors (a `prob` edge with `p` outside [0,1]
  is already a parse rejection at v0.1 — the contract is pinned by test).
- New integration tests `tests/prob_solver.rs` (RED first: they fail until
  the subcommand is wired), including the research-anchor oracle test and
  the hand derivation of what THIS repo's 9-state glued-4 fixture actually
  yields (1, exactly — see design D4; the 0.874329 oracle belongs to the
  64-state research net, ro5u wave-1 MED-1).

## Capabilities

### add-prob-solver

- `prob-solver` — stochastic reachability over declared p: DTMC
  semantics, exact rational solving, honest budget bounds, `heaven prob`
  CLI and exit contract.

## Out of scope

- Changing kernel v0.1 behavior: `p` stays parsed-never-simulated for
  `check` and `replay`; the solver reads declared values, it does not
  simulate runs or estimate p from measurements.
- Monte-Carlo/simulation-based solving, per-edge confidence intervals.
- Multi-terminal attribution beyond first-contact semantics (v1 nets
  declare one terminal; see design D1).
- Extract (heaven-v26), PNML export (heaven-qzj), DoctorCheck
  (heaven-2hp), B1 bench wiring (heaven-xes consumes this).

## Impact

- Additive: new module, new subcommand, new tests. No kernel semantics,
  exit-code, or fixture change. `check`/`replay`/`merge` untouched; the
  only edits outside `src/prob.rs` are the `pub mod prob;` line and the
  CLI dispatch arm (listed in tasks §4 for the orchestrator).
