# Design — add-pnml-export

## Mapping decisions

PNML (ISO/IEC 15909) core model: a net has places, transitions, and arcs.
heaven's `NetDoc` maps 1:1 onto the core model; everything else is metadata.

| NetDoc | PNML |
|---|---|
| `net.name` / `net.version` | `<net id="name">` (+ `<name><text>` label; version in toolspecific) |
| `place` map | `<place id="p">` |
| `place.capacity` | `<toolspecific tool="heaven" version="0.2"><capacity>N</capacity>` (no standard core inscription) |
| `place.evidence` | toolspecific `<evidence>true</evidence>` |
| `place.gate.requires_prior` | toolspecific `<gate requires_prior="…">` |
| `place.port` | toolspecific `<port role="…">` |
| `transition` map | `<transition id="t">` |
| `transition.kind` | toolspecific `<kind>det|sem|prob</kind>` |
| `expect_exit`, `judges` | toolspecific children |
| `p` (prob) | toolspecific `<p>` — declared guesswork, NOT a rate/solver contract |
| `t.from`/`t.to` | one `<arc id source target>` per pair |
| `initial_marking()` | `<initialMarking><text>N</text></initialMarking>` (standard) |

Zero-weight/absent initial marking is simply omitted (PNML default 0/1
conventions vary; explicit is safer).

## Escape discipline

Names are author-controlled identifiers: `&`, `<`, `>`, `"` are escaped in
text and attribute positions via one shared `escape()` helper (used in both
positions; conservative). Well-formedness beats minimal escaping.

## Round-trip test strategy (no new deps)

The test re-parses the emitted XML with a minimal std-only scan of
start tags (`<place `, `<transition `, `<arc `), extracting `id`/`source`/
`target` attributes, and asserts set equality with the source document. No
quick-xml; no XSD validation in-suite (GREEN gate: well-formedness asserts +
structure).

## Boundary

Export-only. No import path, no loader, no `FromStr`. v0.2 explicitly does
not promise round-trip fidelity (proposal).
