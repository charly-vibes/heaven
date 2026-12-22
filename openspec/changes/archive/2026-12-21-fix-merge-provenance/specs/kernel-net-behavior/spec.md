# kernel-net-behavior: composition preserves provenance and seeding (delta)

## MODIFIED Requirements

### Requirement: Composition glues only through declared ports

`heaven merge` SHALL fuse same-named places exactly when both documents
declare them as ports with compatible roles (one side produces and the other
consumes, `out` + `in`, or either is `io`) and compatible capacities (one
unset, or equal), and, when both declare a gate, the same `requires_prior`.
Duplicate transition names SHALL conflict. Any conflict SHALL abort the glue
entirely, reporting every conflict at exit 3; an accidental name clash is
refused, never silently merged. A fused place SHALL be an evidence place when
either side declares it one, and SHALL carry a gate when either side declares
one; it otherwise keeps `a`'s declaration (capacity backfilled from `b`). A
successful glue unions terminals and names the result `a+b` with `a`'s
version. Its initial marking SHALL seed exactly what each side seeds on its
own: when both sides seed implicitly the glued net seeds implicitly;
otherwise it declares explicit counts holding each side's explicit counts
(shared keys take `b`'s value), plus, for an implicitly seeded side, one
token in each of that side's places that has no incoming arc in the glued
net. Merge is binary; N nets chain invocations.

#### Scenario: Compatibility rules

- **WHEN** two same-named ports are compared
- **THEN** roles are compatible when one side produces and the other consumes
  (`out` + `in`) or either is `io`; capacities are compatible when one is
  unset or both are equal; and when both declare a gate the `requires_prior`
  places must be equal

#### Scenario: Successful glue shape

- **WHEN** a glue succeeds
- **THEN** `a`'s place declarations are kept (capacity backfilled from `b`,
  evidence and gate protection added from either side), terminals are
  unioned, the initial marking seeds what each side seeds on its own, and the
  result is named `a+b` with `a`'s version; merge is binary, N nets chain
  invocations

#### Scenario: Undeclared seam is refused

- **WHEN** both documents declare a place of the same name and not both
  declare it as a port
- **THEN** merge reports a MergeConflict and exits 3 without producing output

#### Scenario: Complementary roles glue

- **WHEN** both documents declare a same-named place as ports with roles
  `out` and `in`
- **THEN** merge emits the glued TOML; the fused place keeps `a`'s
  declaration apart from the protection either side adds

#### Scenario: Evidence protection survives fusion

- **WHEN** `b` declares the port place `seam` with `evidence = true`, `a`
  does not, and `a` has a `sem` transition producing into `seam`
- **THEN** the glued `seam` is an evidence place and checking the glued net
  reports ForgedEvidence for `a`'s transition

#### Scenario: Conflicting gates refuse the glue

- **WHEN** both sides gate the fused place on different `requires_prior`
  places
- **THEN** merge reports a MergeConflict naming the place and both priors,
  and exits 3

#### Scenario: An implicitly seeded side keeps its starting tokens

- **WHEN** `a` declares `[net.initial] start = 1`, `b` declares no initial
  counts and has an auto-source place `bsrc`, and `b` checks clean on its own
- **THEN** the glued net seeds `start = 1` and `bsrc = 1`, does not seed the
  fused port place, and checking it reports no Deadlock caused by `bsrc`
