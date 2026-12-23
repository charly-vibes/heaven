# CLI reference

Every command accepts `--json` and `--human`. Without either, output is a JSON
envelope when piped and human-readable on a terminal.

## Commands

| Command | What it does |
|---|---|
| `heaven check <net>` | Static checks, then bounded exploration of every reachable state |
| `heaven replay <net> <log>` | Validates a firing log against the net |
| `heaven gate <net> <log> --phase pre\|post` | Decides one proposed or completed event, read as JSON from stdin; never writes the log |
| `heaven hook claude-code --bind <file>` | Claude Code hook: blocks guarded commands and writes the session log |
| `heaven prob <net>` | Exact probability of reaching each terminal, from the declared `p` values |
| `heaven diagram <net>` | Renders the net; never reports findings |
| `heaven merge <a> <b>` | Joins two nets at their declared ports |
| `heaven doctor` | Checks the repository's own setup |

`gate` and `hook` are new and unreleased. See [Gate a live agent](gate.md).
`hook` reads the hook payload from stdin and answers in Claude Code's own JSON,
or prints nothing when it does not block.

## Flags

| Flag | Commands | Effect |
|---|---|---|
| `--budget <N>` | `check` (default 100000), `prob` (default 4096) | Most states to explore |
| `--fail-on-unknown` | `check`, `prob` | Exit 5 instead of 0 when the outcome is `unknown` |
| `--require-terminal` | `replay` | Exit 3 when the log ends outside every terminal |
| `--phase pre\|post` | `gate`, required | `pre` for a proposed event, `post` for a completed one |
| `--bind <file>` | `hook claude-code`, required | The file that maps commands to transitions |
| `--state-dir <dir>` | `hook claude-code` | Where session logs go; by default `heaven/` under `$XDG_STATE_HOME` or `~/.local/state` |
| `--audit` | `hook claude-code` | Record decisions without blocking on them; errors still exit 2 |
| `--format dot\|mermaid\|pnml` | `diagram` | Output format, `dot` by default |
| `--out <path>` | `merge` | Write the joined net to a file |

## Exit codes

| Code | Meaning |
|---:|---|
| 0 | Clean, or `unknown` without `--fail-on-unknown`; `gate` answered `allow` |
| 2 | Usage, parse, or file error; for `hook`, Claude Code blocks the call |
| 3 | Violation; `gate` answered `deny` or `halted` |
| 4 | Malformed net, such as a reference to an undeclared place |
| 5 | `unknown` with `--fail-on-unknown`; `gate` answered `needs-judge` |
| 6 | Hypothesis: something looks wrong but is not proved |

## Findings

Each finding has a `kind`, a `label` (how strong the claim is), and a `witness`
(the path or fact behind it).

| Kind | Exit | Meaning |
|---|---:|---|
| `deadlock` | 3 | The process can get stuck before a terminal |
| `gate-violation` | 3 | A gated place is reached without its prior |
| `forged-evidence` | 3 | A `sem` or `prob` step produces evidence |
| `replay-mismatch` | 3 | The log contradicts the net |
| `merge-conflict` | 3 | Two nets clash outside their declared ports |
| `dangling-arc` | 4 | A reference to an undeclared place |
| `ceiling-deadlock` | 6 | Stuck only because a place with no declared capacity hit the built-in token ceiling |
| `uncontrolled-loop` | 6 | A retry loop with no draining budget |
| `unknown-outcome` | 6 | A replayed step may have taken effect remotely and is not reconciled |
| `unreachable-terminal` | 6 | A terminal was not reached, or only through an uncertain step |

`replay`, `prob`, and `merge` refuse nets with dangling references or failed
static checks. `gate` answers `halted` for a net that fails static checks.

## Reading diagrams

`heaven diagram --format dot` emits Graphviz DOT; the
[net format](configuration.html) page shows the documented nets rendered
from it. For a quick sketch in the terminal, pipe the DOT through
[`gently`](https://crates.io/crates/gently), which draws the same graph
with ASCII boxes:

```sh
heaven diagram examples/commit-gate.toml | gently --from dot
```

```text
  +-------------------+
  v                   |
+-------------+     +------------+
| tests_green | --> |   commit   |
+-------------+     +------------+
  ^
  +--------------------------------------+
  v                                      |
+-------------+     +------------+     +-----------+
|    edit     | --> | unverified | --> | run_tests |
+-------------+     +------------+     +-----------+
```

The mermaid format is a flowchart any mermaid renderer can draw, including
a GitHub Markdown fence.

## `merge` and grouping

Evidence flags, gates, and each side's starting tokens survive a merge. This is
exact for two nets. When you chain merges that share a place produced later, the
result can depend on the order you group them.
