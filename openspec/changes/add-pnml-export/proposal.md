# Proposal: add-pnml-export

## Why

heaven v0.2 adds PNML export for interop with external Petri-net tools and
model checkers (heaven-qzj, discovered from heaven-j1l roadmap item). The
kernel already renders DOT and Mermaid (`src/diagram.rs`) — both are
approximations; PNML is the standard interchange format for Petri nets, so a
lossless-as-possible mapping of places, transitions, arcs, initial marking,
and kind metadata lets external tools reason about compiled SkillNet
documents.

## What changes

- New module `src/pnml.rs` (export-only): `NetDoc` → PNML XML
  (`<pnml><net id=…>` with `<place>`, `<transition>`, `<arc>` elements).
  Mapping is 1:1 for structure:
  - places ↔ `<place id=…>`; transitions ↔ `<transition id=…>`;
    `t.from`/`t.to` arcs ↔ one `<arc>` per (source, target) pair.
  - Initial marking (`NetDoc::initial_marking`) as `<initialMarking><text>`
    inscriptions.
  - Place `capacity` as standard `<capacity>` toolspecific-free inscription
    is NOT standard PNML — emitted as `<toolspecific>` annotation.
  - Transition `kind` (`det`/`sem`/`prob`), `expect_exit`, `judges`, and
    `p` have no standard PNML equivalent — emitted as `<toolspecific
    tool="heaven">` annotations. The `p` probability additionally appears
    as a `<rate>`-style note inside the same annotation; it is **declared
    guesswork** (kernel decision: prob is decorative), not a stochastic
    solver contract.
  - Gates and evidence flags: `<toolspecific>` annotations on places.
  - All names/attribute values are XML-escaped.
- New capability `pnml-export` with a delta spec.
- Round-trip structure test (`tests/pnml_export.rs`): re-parse the emitted
  XML with std-only checks (no new dependencies) and assert the
  place/transition/arc id sets match the source `NetDoc` 1:1; special
  characters are escaped; an empty net exports valid minimal PNML.

## Capabilities

### add-pnml-export

- `pnml-export` — export-only serialization of a compiled `NetDoc` to
  well-formed PNML.

## Out of scope

- PNML **import / round-trip load** — export-only for v0.2 (heaven-qzj
  boundary). Import is a non-goal and is explicitly NOT promised.
- Stochastic `prob` solving — `p` is exported as annotation metadata only.
- Schema (XSD) validation in-repo: the test suite asserts well-formedness
  and structural 1:1 correspondence via std string checks; no new
  dependencies.
- CLI surface changes beyond the wiring line owned by the orchestrator.

## Impact

- Additive: one new module, one new test file, one module declaration.
  No kernel semantics change, no exit-code change, no breaking change.
  `src/diagram.rs` and the frozen v0.1 behavior are untouched.
