# Tasks — spec-kernel-net-behavior

## 1. Correspondence wiring

- [ ] 1.1 Implement the 22 declared contract tests (names in
      `.espectacular/changes/spec-kernel-net-behavior/kernel-net-behavior/`);
      `ah check --changes spec-kernel-net-behavior --run-tests` stays green
      from the first slice — the flags are the executable truth for this
      retroactive spec
- [ ] 1.2 Keep `spk lint` green on the layer (14 constraints, 16 properties)

## 2. Documentation truth fixes (shipped with this change)

- [x] 2.1 README det-layer row drops "retry budgets" (no such kernel
      machinery); Key contracts gains the budget-as-draining-place idiom
      (D1/D6, rule-of-5 CORR-003)

## 3. Gates

- [ ] 3.1 `just ci` green (fmt, clippy -D warnings, tests)

## 4. Issue lifecycle

- [ ] 4.1 At archive: close heaven-3tt (this change is its ask) and the
      e2e-seam issue (its five items land across this change and the
      skill-format change); keep the retry-loop detector issue open
      (separate feature)
