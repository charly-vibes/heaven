# Proposal: add-embedded-markdown-skill-format

## Why

The v0.1 kernel accepts hand-written TOML nets. That contradicts the format
decision from the 2026-12-02 research conversations (catitas 6b0fa884):
**skills stay fully embedded markdown** — the format humans and agents
already read — with the Petri net expressed as tables inside the skill file
itself, in the style of charly-vibes/specodelic (fixed tables, stable IDs,
typed references, linter-checked). Hand-maintained TOML sidecars are a
second source of truth that will drift from the prose; the conversation's
central finding was that the *relationship between prose and contract* is
the thing worth checking.

## What changes

- SKILL.md becomes the canonical skill artifact: YAML frontmatter + prose
  with stable ID anchors + a fixed table set (Requirements, Places,
  Transitions, Ports, Scenarios, Resources) that fully embeds the net.
- New `heaven lint` command: format-layer linter (referential integrity,
  closed vocabularies, step anchors, code inventory, coverage) — findings
  with kind, epistemic label, witness; same exit-code discipline.
- New `heaven compile` command: SKILL.md → kernel NetDoc TOML (derived
  artifact, digest-stamped, never hand-maintained).
- `check` / `diagram` / `replay` / `merge` accept SKILL.md directly
  (compile-then-act, one execution path). TOML remains accepted as the
  machine interchange for compiled output.
- The kernel (v0.1) is unchanged as the compilation target.

## Capabilities

### add-embedded-markdown-skill-format

- `skill-format` — the embedded markdown skill format: schema, lint
  contract, compilation, and command integration.

## Out of scope

- Cross-file `[[wiki-links]]` (v0.2; v1 is single-file).
- Read/inhibitor arcs, stochastic `prob` solving, PNML export.
- Merged markdown output from `merge` (v1 emits TOML; splicing deferred
  with cross-file links — design D13).
- Advisory (non-blocking) lint rules — D12 reserves the kernel's class-6
  slot; admission is argued when a genuine smell rule appears.
- Modeling heaven's own dev workflow as a SKILL.md (design D15: the
  tdd-ro5 pipeline contract owns that process; two sources of truth
  would be the anti-pattern this format kills).
- Progressive-disclosure table (declared in the research as needed; v1
  keeps the table set tight).
- Self-hosting: heaven's own spec written in the heaven format (v0.2 goal;
  specodelic precedent).

## Impact

- New capability `skill-format`; existing `check`/`diagram`/`replay`/`merge`
  gain SKILL.md input without changing kernel semantics or exit codes.
- No breaking change: TOML input stays valid everywhere.
