# Proposal: fix-diagram-rendering

## Why

`heaven diagram` emits output its target tools reject or misdraw
(architecture review 2026-12-21):

- **CORR-009**: DOT node ids are written unquoted. A TOML-legal place name
  such as `tests-green` makes Graphviz fail
  (`syntax error in line 4 near '-'`).
- **CORR-010**: mermaid labels of ordinary places render as `$name`, the
  result of a stray `$` in the format string. Evidence places draw as the
  same single circle as ordinary places, so the provenance distinction the
  render is meant to show is lost.

## What Changes

- DOT output quotes and escapes every node id and label, so any declared
  name produces a parseable graph. Evidence places stay `doublecircle`.
- Mermaid output gives nodes generated ids (`p0…`, `t0…`) with quoted,
  escaped labels carrying the declared name. Ordinary places render as
  circles `((…))`, evidence places as double circles `(((…)))`.
- Place/transition name collisions are rejected at parse time by
  `harden-net-validation`, so the two namespaces never share an id.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `kernel-net-behavior`: new requirements: diagram renders are valid for
  every declared name, and evidence places are visually distinct in both
  formats.

## Impact

- Code: `src/diagram.rs`. Tests: a new `tests/diagram_render.rs`.
- The output text of both formats changes (ids are quoted or generated).
  Anyone diffing renders sees the change once.
- Ordering: archive after `spec-kernel-net-behavior`.
