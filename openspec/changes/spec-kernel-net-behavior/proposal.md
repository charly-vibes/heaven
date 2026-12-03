# Proposal: spec-kernel-net-behavior

## Why

The v0.1 kernel shipped code-first: `openspec/specs/` is empty and
`openspec/changes/archive/` is empty — the kernel never went through
OpenSpec. Its runtime behavior (firing rules, ceilings, gates, evidence
provenance, composition, replay, exit codes) lives only in source and
README prose, while `add-embedded-markdown-skill-format` claims "the
kernel is unchanged as the compilation target" against a contract no spec
states. A rule-of-5 review of the e2e claim found the chain dangling at
exactly this link; the replay log schema — the seam any runtime harness
must produce — is defined only in a struct and a doc comment. The research
corpus (catitas 3c25ea53, 6b0fa884) tested a checker against these
contracts; the spec makes them testable at the repo's usual three layers.

## What changes

- New capability `kernel-net-behavior`: a **retroactive delta spec** of
  the shipped v0.1 kernel — strict parsing with kind-conditioned cells,
  initial-marking rules, enabled/firing/ceiling semantics, bounded
  exploration with honest UNKNOWN, the finding taxonomy (class 3/4/6,
  proved/hypothesis), gates, evidence provenance, the replay log schema
  and its leniency decision, port-only composition, the prob-is-decorative
  decision, and the exit-code/envelope contract.
- No code change: this change specifies what v0.1 already does. Where
  documentation disagreed with code (README's "retry budgets"), the docs
  are corrected to the code's truth.
- Correspondence wiring: one declared contract per scenario
  (espectacular), a specodelic layer projection, cargo flags — same
  three-layer discipline as the skill-format change.

## Capabilities

### spec-kernel-net-behavior

- `kernel-net-behavior` — the shipped kernel's behavioral contract:
  parsing, marking, firing, exploration, findings, replay, composition,
  command envelope.

## Out of scope

- Stochastic `prob` solving (heaven-j1l; the prototype's 0.874329
  hand-check anchor is recorded on that issue).
- Harness-hook enforcement — replay as an automated gate (heaven-j1l).
- Tightening replay-log leniency (`deny_unknown_fields` on log lines) —
  a v0.2 decision that should be argued with real harness evidence (D3).
- Ceiling or budget-value changes; retry-loop-without-budget detection
  (filed separately); `extract`, PNML export.

## Impact

- Spec-only: no kernel semantics change, no exit-code change, no breaking
  change. The skill-format change gains the deployed contract it points
  at; future harness work gains a normative log schema.
