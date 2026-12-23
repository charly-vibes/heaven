> *"Show me, show me, show me how you do that trick*
> *The one that makes me scream, she said*
> *The one that makes me laugh, she said"*
> — The Cure, "Just Like Heaven"

# heaven

Model, check, and enforce agent skills as typed Petri nets, for people who write
agent harnesses or maintain skills.

> **Why:** A skill is prose an agent is merely expected to follow. Nothing stops
> it from claiming "tests pass" without running them, and linting the prose
> cannot show whether a step can be skipped. heaven puts the consequential steps
> in a small net, proves what that process can and cannot do, and rejects an
> agent log that contradicts it.
>
> **Status:** [experimental](docs/src/status.md) · the kernel works, the net
> format may still change · [Motivation & design](docs/src/index.md) ·
> [charly-vibes Tool Ecosystem](https://charly-vibes.github.io/dulce-de-leche/ecosystem-map.html)

[![tracked with wai](https://img.shields.io/badge/tracked%20with-wai-blue)](https://github.com/charly-vibes/wai)
[![CI](https://github.com/charly-vibes/heaven/actions/workflows/ci.yml/badge.svg)](https://github.com/charly-vibes/heaven/actions/workflows/ci.yml)
[![Release](https://github.com/charly-vibes/heaven/actions/workflows/release.yml/badge.svg)](https://github.com/charly-vibes/heaven/actions/workflows/release.yml)
[![Docs](https://github.com/charly-vibes/heaven/actions/workflows/docs.yml/badge.svg)](https://charly-vibes.github.io/heaven/)
[![crates.io](https://img.shields.io/crates/v/heaven-cli)](https://crates.io/crates/heaven-cli)
[![docs.rs](https://img.shields.io/docsrs/heaven-cli)](https://docs.rs/heaven-cli)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

## When to use

- Use `heaven` when a skill has a step that must never happen early, such as a
  completion claim, a submit, or a deploy.
- Use `heaven` when you have a log of what an agent did and want to know whether
  it followed the process.
- Use `heaven` when you combine skills and want to know whether the result can
  get stuck.

**Don't use it when** you want to check that tests match a spec (use
[`ah`](https://github.com/charly-vibes/espectacular)), measure code complexity
(use [`pretender`](https://github.com/charly-vibes/pretender)), or track why
decisions were made (use [`wai`](https://github.com/charly-vibes/wai)).
**Assumption:** you are willing to write the net by hand; heaven cannot read a
`SKILL.md`.

## Install

```sh
cargo install --locked heaven-cli
```

This installs the `heaven` binary. Prebuilt binaries start with the next
release; see [status](docs/src/status.md).

## Quick start

```sh
curl -fsSLO https://raw.githubusercontent.com/charly-vibes/heaven/main/examples/verification.toml
heaven check --json verification.toml
# → exit 0; "outcome":"exhausted" and "findings":[]
```

The net says completion may be claimed only after a passing test run. Now replay
a log that skips the run:

```sh
echo '{"transition": "claim_done", "exit": 0, "actor": "human"}' > log.jsonl
heaven replay --json verification.toml log.jsonl
# → exit 3; "`claim_done` is not enabled (no token in tests_green)"
```

## Common workflows

1. **Migrate a skill:** write a net for its consequential steps, then run
   `heaven check skill.toml` → exit 0, or a finding with the path that breaks it.
   See the [guide and two before-and-after examples](docs/src/examples/migrate.md).
2. **Gate a net in CI:** `heaven check --fail-on-unknown skill.toml` → nonzero
   on any finding, or if the check could not finish.
3. **Audit an agent run:** `heaven replay --require-terminal skill.toml log.jsonl`
   → exit 3 on a skipped step, a wrong exit code, or an undeclared judge.
4. **Gate a live agent** (unreleased): `heaven hook claude-code --bind <file>`
   blocks `git commit` in Claude Code until the tests passed on the current
   files. See the [guide](docs/src/gate.md).

The commit-gate net reads as a cycle — `run_tests` fills the evidence place,
an edit drains it, `commit` spends it — so `git commit` stays blocked until a
fresh, green test run is in the log:

```mermaid
flowchart LR
  tests_green((("tests_green")))
  unverified(("unverified"))
  commit["commit"]
  tests_green --> commit
  commit --> tests_green
  edit["edit"]
  tests_green --> edit
  edit --> unverified
  run_tests["run_tests"]
  unverified --> run_tests
  run_tests --> tests_green
  classDef evidence stroke-width:4px,stroke-dasharray: 5 2
  class tests_green
```

## Commands

| Command | What it does | When |
|---|---|---|
| `heaven check` | Explores every reachable state and reports findings | After editing a net |
| `heaven replay` | Validates an agent's log against the net | After an agent run |
| `heaven gate` | Decides whether the net allows one step (unreleased) | Before and after each agent action |
| `heaven hook claude-code` | Blocks commands the net does not allow yet (unreleased) | During a Claude Code session |
| `heaven prob` | Computes the probability of reaching each terminal | When steps can fail |
| `heaven diagram` | Renders DOT, Mermaid, or PNML | When reviewing a net |
| `heaven merge` | Joins two nets at declared ports | When combining skills |
| `heaven doctor` | Checks this repository's setup | When something looks off |

Flags, exit codes, and finding kinds are in the [CLI reference](docs/src/cli.md);
the TOML fields are in the [net format](docs/src/configuration.md).

## FAQ

### Do I need this if my skill already says "always run the tests"?

If breaking that rule matters, yes. The prose asks; `replay` checks the log, and
the [gate](docs/src/gate.md) can block the step.

### Does a clean check mean the skill is safe?

No. It covers the process you declared, not steps you left out or an agent that
ignores the net.

### What does it write or modify?

The file you name with `heaven merge --out`. The Claude Code hook also writes
session logs outside your repository, in your state directory.

### How do I run it in CI?

Install it, then run `heaven check --fail-on-unknown <net>`.

### Why did a check exit 0 with `"outcome":"unknown"`?

It ran out of state budget. Raise `--budget`, or use `--fail-on-unknown`.

More in the [FAQ](docs/src/faq.md).

## Development

```sh
just ci      # format check, clippy, tests, pretender
just docs    # build the book and check its links
```

heaven is built on [genesis-vibes](https://github.com/charly-vibes/genesis).
Work is tracked with `bd`; specs live in [`openspec/specs/`](openspec/specs).

## Docs, status, license

[Documentation](https://charly-vibes.github.io/heaven/) ·
[Status](docs/src/status.md) · [Changelog](CHANGELOG.md) ·
[Apache-2.0](LICENSE)
