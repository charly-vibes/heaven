---
id: prob.solver.layer
kind: intent
statement: "WHEN a net is solved for stochastic reachability, THE prob solver SHALL compute exact declared-p reach probabilities over the kernel's bounded markings and refuse to claim any number it could not decide."
---

<!-- Error labels are file-id-namespaced (error-contract): a failure label
here reads `prob.solver.layer.<variant_head>(field, …)`. -->

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| maximal_step | invariant | `one step = every transition enabled at step start attempts once, canonical name order, re-checked against the evolving marking; prob fires w.p. p (consume+produce) else fails w.p. 1−p (consume only); non-prob p = 1; step weights sum to 1` | [[prob.solver.layer]] |
| kernel_markings | invariant | `states = reachable markings under initial_marking + ceilings (capacity else 8) + enabled/firing rule; dedup on marking alone; terminal-marked state is absorbing success` | [[prob.solver.layer]] |
| exact_rational | invariant | `all arithmetic exact reduced rational (i128, checked); p = shortest round-trip decimal of the parsed f64; render n / n/d, decimal only when terminating` | [[prob.solver.layer]] |
| bounded_honest | invariant | `build ≤ STATE_BUDGET (4096) states ∧ elimination ≤ op limit else outcome unknown with all probabilities None, exit 0; no partial numbers ever` | [[prob.solver.layer]] |
| target_first_terminal | invariant | `report = per declared terminal (declaration order) P(ever mark), first-contact attribution; guarantee target = first declared terminal; no terminal → null target, no invented probability` | [[prob.solver.layer]] |
| cli_exit_contract | invariant | `heaven prob <net> [--budget N] → genesis envelope, exit 0 solved-or-unknown, exit 2 parse/validation (p ∉ [0,1] names the transition); outcome solved \| unknown` | [[prob.solver.layer]] |
| oracle_disposition | invariant | `glued-4 fixture (9-state) yields exactly 1 by hand derivation (0.9/(1−0.1)); research anchor 0.874329 belongs to the 64-state research net — kept as an ignored contract test; fixture never tuned` | [[prob.solver.layer]] |
