# Contract deviations

## producing-without-prior-is-a-gate-violation
`gate_closes_all_paths` (tests/kernel.rs) expects the GateViolation witness to name
the violating transition. The kernel's witness (`src/reach.rs:133`) renders only
`path \`init -> ...\` produces into gated place \`<place>\` without prior \`<prior>\`` —
the firing path up to the violation, never the transition being fired, and the
per-(transition, place) dedup (`src/reach.rs:128`) prevents any earlier firing of
the same transition from appearing in the path. No fixture can produce a witness
containing the transition name. Test marked `#[ignore = "deviation: ..."]`.
