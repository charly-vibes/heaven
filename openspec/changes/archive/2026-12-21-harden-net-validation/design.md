# Design: harden-net-validation

## Context

`cli::load_net` parses only. `checks::static_checks` runs inside
`commands::check` alone, and the other commands consume unvalidated
`NetDoc`s. `NetDoc::initial_marking` returns the explicit table verbatim,
zero entries included, and `reach`/`replay` seed priors from its keys.
`checks::dangling_declarations` covers gate priors and terminals, but not
initial keys. `NetDoc.port` (top-level) is parsed and unioned by merge, but
never consulted for fusion (`merge.rs:38` reads `place.port`).

## Goals / Non-Goals

**Goals:**
- One loading path that pairs a parsed net with its static findings, plus an
  explicit per-command refusal policy.
- The document invariants that firing relies on are enforced at parse time.

**Non-Goals:**
- Arc weights or multiset semantics (rejected in D1).
- Changing exit 2 vs 4 for schema errors. The frozen `strict_parse`
  constraint keeps parse failures at exit 2.
- Merge semantics (`fix-merge-provenance`).

## Decisions

### D1: Reject duplicate arcs, don't weight them

Chosen by the user (2026-12-21). The kernel spec says firing consumes "one
token per input", and every engine (and the PNML export) assumes set-like
arc lists. Weights would change the enabled predicate in three engines, the
ceiling rule, PNML `<inscription>`, and the skill format's In/Out cells.
Rejecting at parse keeps the model and closes the hole.

### D2: Name collisions are parse errors

Place and transition names share one namespace in witnesses, DOT/mermaid
node ids, and PNML ids. Detecting the collision in `NetDoc::parse` (exit 2)
is consistent with D1 and keeps `diagram` free of findings.

### D3: Remove the top-level port table

It is a second, dead channel for one concept. Removing the field makes
`deny_unknown_fields` reject it. No fixture uses it (audited 2026-12-21).
Alternative: make it the only channel. Rejected because it would force every
port place to be declared twice.

### D4: Zero counts are filtered, not rejected

`initial_marking()` drops zero entries. Explicit mode is still selected by a
non-empty table, so `[net.initial] approved = 0` remains a legal way to say
"explicit seeding; `approved` starts empty". Rejecting zeros would break
nets written to document an initial emptiness, and glued nets that carry it.

### D5: Checked loader + per-command policy

`load_checked_net(path) -> (NetDoc, Vec<Finding>)` runs `static_checks`
once. Policy:

| command | refuses on | outcome / exit |
|---|---|---|
| check | (unchanged: explores unless DanglingArc) | as today |
| replay | any class 3 or 4 static finding | `skipped`, lowest class |
| prob | DanglingArc | `skipped`, 4 |
| merge | DanglingArc in either input | no output, 4 |
| diagram | nothing (raw parse) | 0 |

`prob` and `merge` do not refuse ForgedEvidence: probabilities and glue are
well-defined on such nets, and checking the glued net reports it. Replay is
the runtime gate, and a log cannot conform to a forged process. The replay
envelope gains `outcome: "replayed" | "skipped"` (additive).

The loader lands first as a refactor used by `check` only. The refusals land
as separate RED → GREEN commits.

### D6: Error variants (tidy)

Split `HeavenError` into `Parse` (document and log syntax and validation),
`Io`, and `Serialize` (envelope or TOML emission). All map to exit 2 as
today. This is a refactor commit with no behavior change.

## Risks / Trade-offs

- [Harness users relying on replay of a forged net now get exit 3] → this
  is the intended behavior. Called out as BREAKING in CHANGELOG.
- [Third-party nets with duplicate arcs or top-level ports stop parsing] →
  the exit-2 message names the transition and place, or the field. The
  CHANGELOG gives the migration (drop the duplicate; move the port onto
  the place).
- [Static checks run twice when `check` follows] → they are O(arcs) and
  negligible.
