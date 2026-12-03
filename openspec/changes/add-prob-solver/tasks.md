# Tasks — add-prob-solver

## 1. Spec

- [x] 1.1 Scaffold proposal/design/spec/layer (this change); hand
      derivation of the glued-4 oracle disposition recorded in design D4

## 2. RED — contract tests

- [ ] 2.1 `tests/prob_solver.rs`: research-oracle test on glued-4
      (0.874329 ± 1e-6) marked `#[ignore = "anchor mismatch: …"]` with the
      computed value — RED until wired; active sibling pins the
      hand-derived exact 1
- [ ] 2.2 Library tests: acyclic product exactly 1/4; retry loop exactly 1;
      no-prob net exactly 1; no-terminal N/A; budget exhaustion unknown;
      Rational display/decimal contract
- [ ] 2.3 CLI tests: `heaven prob --json` envelope with `1/4` + `0.25`;
      `--budget 1` → unknown, exit 0; `p = 1.5` → exit 2 naming the
      transition

## 3. GREEN — solver

- [ ] 3.1 `src/prob.rs`: Rational (checked i128), declared-p recovery,
      maximal-step DTMC build (kernel markings, terminal absorbing),
      reverse-reachability filter, exact Gaussian elimination with op
      bound, `ProbReport` (outcome/states/prob_edges/target/
      terminal_probabilities)

## 4. Wiring (orchestrator-owned files — do not edit from children)

- [ ] 4.1 `src/lib.rs`: add `pub mod prob;` after `pub mod model;`
- [ ] 4.2 `src/cli.rs`: add `Prob` variant to `Command` and its
      `run_inner` arm (exact snippets recorded on heaven-pzq close note)

## 5. Gates

- [ ] 5.1 `openspec validate add-prob-solver --strict` green
- [ ] 5.2 `cargo test` green (orchestrator); suite stays green with the
      ignored oracle test unrun by default
- [ ] 5.3 At archive: close heaven-pzq; heaven-xes (B1) consumes the solver
