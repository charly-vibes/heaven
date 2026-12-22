# Tasks — add-pnml-export

## 1. Spec

- [x] 1.1 Delta spec for `pnml-export` capability (well-formedness,
      1:1 mapping, escaping, annotations, export-only boundary)

## 2. Implementation

- [ ] 2.1 `src/pnml.rs`: `export_pnml(&NetDoc) -> String` (XML escaping,
      initial marking, toolspecific annotations for kind/capacity/gate/
      evidence/p)
- [x] 2.2 Wire `pub mod pnml;` in `src/lib.rs` (+ CLI wiring by orchestrator:
      `heaven diagram --format pnml`)

## 3. Tests (RED-first)

- [ ] 3.1 `tests/pnml_export.rs`: structural round-trip (id sets 1:1),
      special-char escaping, empty-net minimal PNML

## 4. Gates

- [ ] 4.1 `just ci` green (fmt, clippy -D warnings, tests)
