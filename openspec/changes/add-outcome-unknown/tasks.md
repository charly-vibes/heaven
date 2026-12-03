# Tasks — add-outcome-unknown

## 1. Kernel implementation

- [x] 1.1 `src/model.rs`: optional `Transition.outcome` cell (default
      absent = v0.1-identical parse), validated to `"unknown"` at parse
      (exit 2 naming the transition), `Transition::outcome_unknown()`
      helper; `deny_unknown_fields` intact
- [x] 1.2 `src/reach.rs`: uncertainty bit in path state and dedup key
      `(marking, gate-priors, uncertain)`; terminal reached only via
      uncertain paths → `UnreachableTerminal` class 6, label `unknown`,
      provenance witness; clean paths still prove; BudgetHit discards all
      exploration findings (exit 0 unchanged)
- [x] 1.3 `src/checks.rs` + `src/replay.rs`: `UnknownOutcome` finding kind
      (appended; class 6, kebab-case `unknown-outcome`); replay records the
      fact for events that fire an outcome-unknown transition, marking
      still advances
- [x] 1.4 `tests/outcome_unknown.rs`: 8 contracts bound 1:1 to the delta
      scenarios (RED-first under v0.1: the cell is an unknown field and the
      uncertain terminal was a false clean pass)
- [x] 1.5 PBT strategies patched for the new field (`outcome: None,` in
      pbt_ceiling / pbt_hegel / pbt_laws — exhaustive struct literals)

## 2. Gates

- [ ] 2.1 `just ci` green: fmt, clippy -D warnings, all tests including the
      22 existing contract tests (backward compatibility gate)

## 3. Docs and archive

- [ ] 3.1 Format primer worked example: timeout → reconcile idiom (uncertain
      `det` producing into a reconciliation place consumed by a reconcile
      transition) in the README primer — owner: format-primer change
- [ ] 3.2 At archive: sync `kernel-net-behavior` main spec — the
      `unknown` label is now emitted (supersedes spec-kernel D2's
      "never emitted at v1"), `outcome` joins the strict-parse cell list,
      `UnknownOutcome` joins the class-6 list
- [ ] 3.3 At archive: close heaven-78l
