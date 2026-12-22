# Design: clarify-check-outcomes

## Context

`FindingKind::class` maps kinds to exit classes. `retry.rs:200` reuses
`UnreachableTerminal` for loop hypotheses (a v1 shortcut recorded as D1 of
`add-retry-loop-checker`: "splitting is a one-arm addition later").
`reach::explore` labels every dead non-terminal marking `proved`, but the
enabled predicate also disables transitions whose outputs sit at
`TOKEN_CEILING`. `commands::check` and `commands::prob` return 0 for
`unknown` outcomes. `Label::Sampled` exists only as a declaration.

## Goals / Non-Goals

**Goals:**
- Kind, label, and exit each mean one thing.
- Exit-code-only consumers can refuse undecided runs.

**Non-Goals:**
- Changing the default exit for `unknown`. The user chose opt-in
  (2026-12-21), keeping the frozen exit contract.
- A sampling engine (the reason `sampled` was reserved).

## Decisions

### D1: New kinds rather than label-dependent classes

`CeilingDeadlock` and `UncontrolledLoop` are new `FindingKind`s with class
6. Alternative: keep `Deadlock` and derive class 6 from label `hypothesis`.
Rejected because class would then depend on two fields, and every consumer
that switches on `kind` would still see "deadlock" for a non-fact.

### D2: Ceiling-induced classification is local to the dead marking

At a dead marking, for each transition whose inputs are all marked, collect
output places `p` with no declared `capacity` and `count(p) ==
TOKEN_CEILING`, excluding self-loop outputs. If any transition is blocked
only by such places, the marking is ceiling-induced. The witness appends
`(implicit ceiling 8 on `p`[, ...])`. Uses `semantics::enabled` and
`semantics::ceiling` from `fix-kernel-exploration`. Alternative: rerun
exploration with a higher ceiling to confirm. Rejected because it is
unbounded in the same way and doubles cost.

User decision (2026-12-21): hypothesis/exit 6, not "proved, annotated".

### D3: `--fail-on-unknown` maps only the undecided outcome

The flag is a per-command boolean. Exit 5 applies only when `outcome ==
"unknown"`; `skipped` keeps 4, and decided runs keep the min-class rule.
Exit 5 is unused by the current contract (0/2/3/4/6), so no existing meaning
collides. Applies to `check` and `prob`, the two commands with bounded
outcomes.

### D4: Remove `Label::Sampled` (tidy)

Deleting an unemitted variant changes no output. It lands as a refactor
commit, together with the doc fix that lists `unknown` as emitted.

## Risks / Trade-offs

- [Consumers keyed on `unreachable-terminal` for loops miss the new kind] →
  CHANGELOG BREAKING entry. The new kind keeps class 6, so exit codes are
  unchanged.
- [Nets whose real deadlock coincides with a full implicit-ceiling place are
  downgraded to a hypothesis] → only when the ceiling-blocked transition
  exists. Declaring a capacity restores the proved finding (spec scenario).
  This is the honest reading: the fact depends on an undeclared bound.
- [`gen.toml`-style nets now exit 6 instead of 3] → intended. Listed in the
  corpus audit.
