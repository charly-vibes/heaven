# pnml-export — export-only PNML serialization (delta)

## ADDED Requirements

### Requirement: Export emits well-formed PNML with 1:1 structure

`export_pnml` SHALL emit a single `<pnml>` root containing one `<net>` whose
children are exactly one `<place>` per declared place, one `<transition>` per
declared transition, and one `<arc>` per (source, target) pair derived from
each transition's `from`/`to` lists. The emitted XML SHALL be well-formed:
every element opened is closed, attributes are quoted, and an empty net
exports as valid minimal PNML (`<pnml><net id="…"/></pnml>` shape with no
child elements).

#### Scenario: Id sets round-trip 1:1

- **WHEN** a net with places, transitions, and arcs is exported and the XML
  is re-scanned for `<place>`, `<transition>`, and `<arc>` identifiers
- **THEN** the place id set, transition id set, and arc (source, target)
  multiset equal the source document's exactly

#### Scenario: Empty net exports minimal valid PNML

- **WHEN** a net with no places and no transitions is exported
- **THEN** the output is well-formed PNML with an empty place/transition/arc
  set

### Requirement: Names are XML-escaped in every position

Author-controlled names and metadata SHALL be XML-escaped wherever they
appear: `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`, `"` → `&quot;` — in both
text content and attribute values.

#### Scenario: Special characters in names survive as entities

- **WHEN** a net declares a place or transition whose name contains `&`,
  `<`, `>`, or `"`
- **THEN** the exported XML contains the escaped entity form and no raw
  occurrence of the unescaped character inside markup

### Requirement: Kernel metadata maps to standard inscriptions or declared toolspecific annotations

Initial marking SHALL use the standard `<initialMarking><text>` inscription.
Fields with no standard PNML equivalent — place `capacity`, `evidence`,
`gate`, `port`, transition `kind`, `expect_exit`, `judges`, and `p` — SHALL
be emitted as `<toolspecific tool="heaven">` annotations or omitted when
absent. The prob `p` annotation carries declared guesswork only; it is not a
stochastic solver contract.

#### Scenario: Initial marking is a standard inscription

- **WHEN** the initial marking assigns N tokens to a place
- **THEN** that place's element contains `<initialMarking><text>N</text>`
  …and places with zero tokens carry no initialMarking element

#### Scenario: Kind metadata is preserved as annotation

- **WHEN** a `det`/`sem`/`prob` transition is exported
- **THEN** its element carries a toolspecific annotation naming the kind and
  its kind-conditioned cell (`expect_exit` / `judges` / `p`)

### Requirement: Export is one-way

`pnml-export` SHALL provide no import path: no parser, no loader, and no
round-trip fidelity promise. Round-trip import is a non-goal for v0.2.

#### Scenario: No import API exists

- **WHEN** the public API of the pnml module is inspected
- **THEN** the only net-directed entry point is `export_pnml(&NetDoc) -> String`
