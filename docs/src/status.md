# Status

**Status:** experimental. The kernel works and is specified, but the net format
and finding kinds may still change; see the
[changelog](https://github.com/charly-vibes/heaven/blob/main/CHANGELOG.md). The
version this book was built from is on [Release status](release.md).

## Implemented

| Command | Status | Notes |
|---|---|---|
| `heaven check` | Implemented | Static checks and bounded exploration |
| `heaven replay` | Implemented | Trusts the log; the harness must write it |
| `heaven gate` | Implemented, new and unreleased | Decides one event against a net and a log; never writes the log |
| `heaven hook claude-code` | Implemented, new and unreleased | [Gates a live agent](gate.md) through Claude Code's Bash tool; no other harness has a hook. A [252-run trial](trial.md) with real agents measured what it catches and what slips |
| `heaven prob` | Implemented | Exact, from declared probabilities |
| `heaven diagram` | Implemented | DOT, Mermaid, and PNML (export only) |
| `heaven merge` | Implemented | Joins two nets at declared ports |
| `heaven doctor` | Implemented | Repository checks |

## In progress

| Feature | State |
|---|---|
| `SKILL.md` as heaven input | Designed, with a parser behind the off-by-default `skill-format` feature. `heaven lint` and `heaven compile` do not exist, so [migration](examples/migrate.md) is manual |
| Drafting a net from a `SKILL.md` (`extract`) | Not started |

## Mapped to specs

| Area | Spec |
|---|---|
| Net format, `check`, `replay`, `diagram`, `merge`, exit codes | [Kernel net behavior](specs/kernel-net-behavior.md) |
| `prob` | [Probability solver](specs/prob-solver.md) |
| `uncontrolled-loop` | [Retry-loop checker](specs/retry-loop-checker.md) |
| `doctor` | [Doctor checks](specs/doctor-checks.md) |

## Deviations from the ecosystem standard

- **No prebuilt binaries yet (§1).** Versions 0.1.0 and 0.2.0 were published to
  crates.io only. The release workflow now builds the five standard targets with
  checksums and provenance, starting with the next tag. Until then, install with
  `cargo install --locked heaven-cli`.
- **The Homebrew formula is not usable yet.** It pins a checksum for a moving
  branch archive. The first release with binaries replaces it.

## Dogfooding

- heaven's CI runs `ah`, `pretender`, `spk`, and `kaya` on this repository, with
  versions pinned in `.ddl/tools.toml`.
- `ddl` installs heaven and reports its health.
- No other repository gates its skills with heaven yet.
