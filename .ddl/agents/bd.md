## Primary Objective

**heaven** will enable **agent-harness authors and skill maintainers** to
**gate consequential agent effects behind explicit process contracts** by
**describing each skill as a typed Petri net with `det`/`prob`/`sem`
transitions, proving structural facts with bounded exploration, and
validating live behavior with `replay`** — compared to **the pre-heaven
baseline of skills as prose an agent is merely expected to follow**.

## Beads Issue Tracker

This project uses **bd (beads)** for issue tracking. Run `bd prime` for full
workflow context and commands.

### Quick Reference

```bash
bd ready              # Find available work
bd show <id>          # View issue details
bd update <id> --claim  # Claim work
bd close <id>         # Complete work
```

### Rules

- Use `bd` for ALL task tracking — do NOT use TodoWrite, TaskCreate, or markdown TODO lists
- Run `bd prime` for detailed command reference and session close protocol
- Use `bd remember` for persistent knowledge — do NOT use MEMORY.md files
- After any `bd` issue change: `bd export -o .beads/issues.jsonl && git add -f .beads/issues.jsonl && git commit`

## Development

- CLI built on [genesis-vibes](https://github.com/charly-vibes/genesis):
  JSON envelope output (`Output::emit`), `CliFormat` (`--json`/`--human` with
  TTY autodetect), `--version --json` pre-parse, error envelopes for agents.
- Repo layout follows the dulce-de-leche tool pattern.
- TDD via wai tdd-ro5 pipeline: RED → GREEN → REFACTOR → review → fixes → ship.

---

<!-- ddl-guide-provenance
generator=ddl agents sync
tool=bd
source=captured
sha=7fa4c773c599c3215112820d12c51d5e462cfe18e8aa4e618ad923f8d634dc1e
-->
