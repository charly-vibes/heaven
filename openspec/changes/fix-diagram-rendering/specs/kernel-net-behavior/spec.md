# kernel-net-behavior: renders parse in their target tools (delta)

## ADDED Requirements

### Requirement: Diagram renders are valid for every declared name

`heaven diagram` SHALL emit DOT and mermaid text that its target tool
parses for any net that parses, whatever characters the place and
transition names contain (hyphens, spaces, quotes, non-ASCII). Each node's
visible label SHALL be the declared name verbatim.

#### Scenario: A hyphenated name renders as valid DOT

- **WHEN** a net declares the place `tests-green` and diagram renders DOT
- **THEN** the output declares the node as `"tests-green"` and Graphviz
  `dot -Tsvg` parses it with exit 0

#### Scenario: Quotes in names are escaped

- **WHEN** a declared name contains a double quote
- **THEN** both renders escape it, and the label shows the name verbatim

#### Scenario: Mermaid ids are independent of declared names

- **WHEN** diagram renders mermaid for a net with hyphenated names
- **THEN** every node id is generated (`p<n>` for places, `t<n>` for
  transitions) and every label is the quoted declared name, with no `$`
  prefix

### Requirement: Evidence places are visually distinct

Both render formats SHALL draw evidence places differently from ordinary
places: DOT as `doublecircle` versus `circle`, mermaid as a double circle
`(((…)))` versus a circle `((…))`.

#### Scenario: Mermaid distinguishes an evidence place

- **WHEN** a net declares evidence place `tests_green` and ordinary place
  `implemented`
- **THEN** the mermaid render draws `tests_green` with `(((` `)))` and
  `implemented` with `((` `))`
