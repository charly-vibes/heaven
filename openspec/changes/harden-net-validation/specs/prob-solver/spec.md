# prob-solver: no probability for a malformed net (delta)

## ADDED Requirements

### Requirement: heaven prob refuses nets with dangling references

`heaven prob` SHALL run the static well-formedness checks before building
the chain. When any DanglingArc is present, it SHALL report the findings with
`outcome: "skipped"`, no `probability`, and exit 4. It never computes a
number for a ghost place.

#### Scenario: Undeclared terminal yields no probability

- **WHEN** a net declares `terminal = ["z"]` and a transition producing into
  `z`, but no `[place.z]`
- **THEN** `heaven prob` reports two DanglingArc findings, `outcome:
  "skipped"`, `probability: null`, and exits 4
