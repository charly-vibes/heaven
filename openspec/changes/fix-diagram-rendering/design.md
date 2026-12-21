# Design: fix-diagram-rendering

## Context

`diagram::render_dot` writes `{name} [shape=…, label="{name}"]` and edges
`{p} -> {t}` with no quoting. `render_mermaid` writes `{name}((${name}))`
for ordinary places (the `$` is a literal) and `{name}(({name}))` for
evidence places. Both formats use the declared name as the node id.

## Goals / Non-Goals

**Goals:** output parses for every legal name; labels show names verbatim;
evidence is visible.

**Non-Goals:** layout changes, styling beyond node shape, and PNML (its ids
are already escaped; collisions are closed by `harden-net-validation`).

## Decisions

### D1: DOT quotes every id

Graphviz accepts any double-quoted string as an id. Escape `\` and `"`
inside it. Use the same quoted string for edges. Ids stay the declared
names, keeping DOT output readable and diffable.

### D2: Mermaid uses generated ids

Mermaid has no general quoting for ids, and characters like `-` interact
with link syntax. Assign ids by declaration order (`p0…` for places in
`BTreeMap` order, `t0…` for transitions) and put the name in a quoted
label: `p0((("tests_green")))`. Escape `"` as `#quot;` (mermaid entity
syntax). Output stays deterministic because map order is.

### D3: Verifying parseability without a hard dependency

Tests assert the structural contract: every DOT id is quoted, there is no
unquoted `-` outside `->`, and mermaid ids match `^[pt]\d+$`. A
`dot -Tsvg` smoke test runs only when `dot` is on `PATH` (skipped
otherwise), so CI without Graphviz still passes and local runs catch real
parser rejections.

## Risks / Trade-offs

- [Mermaid ids no longer equal names, so hand-written mermaid edits that
  referenced names break] → the render is documented as a preview, never
  an input.
