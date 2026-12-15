---
tags: [pipeline-run:tdd-ro5-2026-12-02-heaven-skillnet-cli-model-check-and-enforce-agent-skills-as-petri-nets, pipeline-step:plan]
---

heaven v0.1 — SkillNet kernel CLI on genesis-vibes.

DESIRED BEHAVIOR (from catitas convs 6b0fa3cb/3c25ea53/6b0fa884/6b107020):
- Strict TOML net format: places (capacity, evidence flag, gate.requires_prior), transitions (kind det|prob|sem; det=>expect_exit, sem=>judges, prob=>p), arcs, ports for composition.
- check: static findings (dangling arc, forged evidence = non-det producing into evidence place, gate violation) each with kind+epistemic label+witness; bounded reachability (deadlock detection; budget exhaustion => honest UNKNOWN, exit 0).
- diagram: read-only dot/mermaid render, never a finding.
- replay: validate agent firing log (enabledness, det exit match); refuses forged completion.
- merge: glue via declared ports only; undeclared name clash refused.
- CLI: genesis envelope (--json/--human TTY autodetect), --version --json pre-parse, doctor. Exit codes: 0 clean/unknown, 2 usage, 3 violation, 4 malformed doc, 6 hypothesis.

OUT OF SCOPE v0.1: prob solver, extract from SKILL.md, PNML, markdown table authoring, hook enforcement, W3C mapping.

TESTS (red first, unit under src/* + integration tests/cli_check.rs):
1 parse valid minimal net; 2 parse rejects unknown field/det-without-exit/sem-without-judges/prob-without-p; 3 dangling arc finding; 4 forged-evidence violation+witness; 5 gate violation; 6 clean net reachability exit 0; 7 deadlock reachable violation+witness; 8 tiny budget => outcome unknown exit 0; 9 dot render shapes; 10 replay: valid log passes, disabled firing refused, forged completion refused; 11 merge glue ok / clash refused; 12 --version --json envelope + check --json envelope shape.

NARROW TEST CMD: cargo test <module>
FULL VERIFY: just ci (fmt, clippy -D warnings, test)
FILES: Cargo.toml, src/{lib,main,model,checks,reach,diagram,replay,merge,cli}.rs, tests/cli_check.rs, justfile, README.md, AGENTS.md, .gitignore
