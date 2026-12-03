# Tasks — add-embedded-markdown-skill-format

## 1. Format model and parser

- [ ] 1.1 Add `pulldown-cmark` + `serde_yaml` deps; define `SkillDoc`
      (frontmatter, anchors, tables, fenced blocks with roles pending)
- [ ] 1.2 Frontmatter parsing + EARS statement validation (`frontmatter` rule)
- [ ] 1.3 Table extraction for the six v1 tables; unknown section ignored,
      unknown column in known table = error
- [ ] 1.4 Anchor extraction (`### [STEP-002] ...`, `**[REQ-001]**`,
      `<a id="..."></a>`) and fenced-code-block inventory (a block cites a
      declared Resources row in its body); Resource Reference `#anchor`
      cells resolve against the anchor inventory
- [ ] 1.5 Unit fixtures: complete skill, missing frontmatter field,
      non-EARS statement, unknown column, unparseable cell in an
      invariant-bearing column (exit 4), malformed table and malformed
      frontmatter YAML (exit 2), pipe-escaped `|` in a Judges cell,
      Evidence cell outside {yes, no}

## 2. Lint rules (each: rule module + fixture + witness)

> TDD order for §2: `heaven lint` command wiring is Slice-7-style CLI
> work — RED first (integration test per rule), then rule modules.

- [ ] 2.1 `unique_id` + `total_refs` (referential integrity)
- [ ] 2.2 Closed vocabularies (transition/requirement kinds, port roles,
      resource roles) + row-shape invariants (det→expect_exit etc.) —
      rule names `vocab` and `row_shape`
- [ ] 2.3 `step_anchors` (Step targets exist as prose anchors)
- [ ] 2.4 `resource_roles` (every fenced block cites a declared Resource
      row)
- [ ] 2.5 `coverage` (sem scenarios, evidence assertions, requirement
      implements-or-non-mechanical-kind)
- [ ] 2.6 `heaven lint` command wiring (envelope, exit codes 0/4/2;
      parse failures and non-markdown input are usage errors, exit 2)

## 3. Compilation

- [ ] 3.1 `SkillDoc → NetDoc` mapping (tables → places/transitions/ports;
      In/Out lists; Ports row → inline `port` on its named place; Guard
      `[[REQ]]` → comment on gate/expects; Scenario coverage data
      retained for replay reporting)
- [ ] 3.2 Deterministic TOML emission + SHA-256 digest + format version
      header; byte-identical rerun test; prose-only edit test
- [ ] 3.3 `heaven compile` command (envelope, `--out`)
- [ ] 3.4 Provenance findings: kernel findings on compiled nets surfaced
      with markdown row IDs (evidence provenance, gates)

## 4. Command integration

- [ ] 4.1 Input detection (frontmatter presence) in
      `check`/`diagram`/`replay`/`merge`; compile-then-act, one path
- [ ] 4.2 Equivalence tests: `check skill.md` ≡ `check compiled.toml`
      (identical outcome/states/findings — compile preserves row IDs as
      net names) and `merge a.md b.md` ≡ `merge a.toml b.toml`
      (byte-identical merged TOML)
- [ ] 4.3 UNKNOWN passthrough test on markdown input

## 5. Worked examples and docs

- [ ] 5.1 Port `examples/verification.toml` to
      `examples/skills/verification/SKILL.md` (fully embedded, coverage
      complete)
- [ ] 5.2 Model the five conversation skills as fixture skills: HumanLayer
      RPI, antithesis setup, hamel evaluator, provider API, incitaciones
      renew (condensed, lint-clean, check-clean)
- [ ] 5.3 docs: format primer (front-door README section + `docs/`),
      format reference table; note append-only revision policy for the
      format (future table types grow under new revisions)

## 6. Gates

- [ ] 6.1 `just ci` green (fmt, clippy -D warnings, tests)
- [ ] 6.2 README front-door updated (SKILL.md is canonical; TOML is
      interchange)
- [ ] 6.3 `just ci` smoke gates: `heaven lint` + `heaven check` on
      `examples/skills/verification/SKILL.md` (D15)

## 7. Correspondence wiring

- [ ] 7.1 Implement the 28 declared contract tests (names in
      `.espectacular/changes/add-embedded-markdown-skill-format/skill-format/`);
      `ah check --changes add-embedded-markdown-skill-format --run-tests`
      must stay green from slice 2 onward — specodelic layer.md properties
      and espectacular contracts are the same fixtures seen twice
- [ ] 7.2 At archive: prune heaven-j1l (drop "markdown authoring format"
      — shipped here; D14)
