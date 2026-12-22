# heaven

> *"El cielo es para los audaces"*
> — Dicho popular

SkillNet for the charly-vibes suite: **model, check, and enforce agent
skills as typed Petri nets.**

**heaven** enables **agent-harness authors and skill maintainers** to
**gate consequential agent effects behind explicit process contracts** by
**describing each skill as a net with deterministic (`det`), probabilistic
(`prob`), and semantic (`sem`) transitions; proving structural facts with
bounded state-space exploration; and validating live agent behavior with
`replay`** — instead of instructions an agent is merely expected to follow.

## Why

Every agent skill today is prose: instructions an agent is expected to
follow. The central SkillNet thesis (from the 2026-12-02 research
conversations): **not every instruction needs enforcement, but every
consequential effect should have an explicit contract boundary.**

Petri nets do not make skills trustworthy — they prove that a *declared
process* cannot enter forbidden states, and `heaven replay` refuses runtime
logs that contradict the declared process (forged evidence, skipped gates,
exit-code lies).

## How it works

A skill's net splits into three cooperating layers:

| Layer | Transition kind | What the net enforces |
|---|---|---|
| Deterministic process | `det` (declared `expect_exit`) | ordering, gates, terminal states |
| Probabilistic execution | `prob` (declared `p` — a guess, not a measurement) | explicit uncertainty |
| Semantic evaluation | `sem` (declared `judges`) | a judge must vouch; the agent cannot vouch for itself |

Key contracts:

- **Token provenance** — evidence places may only be produced by `det`
  transitions. An agent cannot mint evidence by claiming it.
- **Place gates** — `gate = { requires_prior = "..." }` closes every path
  into a place, not just one transition.
- **Port-only composition** — nets glue only through declared ports; an
  accidental name clash is refused, never silently merged. Evidence flags,
  gates and each side's seeding survive the glue (exact for pairwise
  merges; a chained merge sharing a later-produced place can depend on
  grouping).
- **Honest UNKNOWN** — exploration is bounded; budget exhaustion reports
  `outcome: "unknown"` with exit 0 and claims *nothing*. Violations carry a
  kind, an epistemic label (`proved`/`hypothesis`), and a witness.
- **Budgets are modeled, not built in** — a retry budget is an ordinary
  place that drains (a capacity bound); the kernel enforces capacities,
  never retry policies. `replay` reports overflow of a declared capacity.

## Commands

```
heaven check   <net.toml> [--budget N] [--fail-on-unknown]  # static checks + bounded reachability
heaven prob    <net.toml> [--budget N] [--fail-on-unknown]  # exact terminal probabilities
heaven diagram <net.toml> [--format dot|mermaid|pnml]       # read-only render
heaven replay  <net.toml> <log.jsonl> [--require-terminal]  # the runtime gate
heaven merge   <a.toml> <b.toml> [--out path]               # glue via declared ports
heaven doctor                                               # genesis health checks
```

Exit contract: `0` clean or honest-unknown · `2` usage/parse error (also
duplicate arcs, name clashes, `[port.*]`) · `3` violation · `4` malformed
document (`prob`/`merge` also refuse nets with dangling references) ·
`5` unknown with `--fail-on-unknown` · `6` hypothesis. Output is a genesis
JSON envelope when piped, human-readable on a TTY (`--json` / `--human` to
force).

Check finding kinds include `deadlock` (proved), `ceiling-deadlock`
(hypothesis: dead only because a capacity ceiling blocks it),
`uncontrolled-loop` (hypothesis: retry loop with no draining budget),
`dangling-arc`, `forged-evidence`, gate violations and unreachable
terminals. `check` explores failed `prob` attempts, so `prob` nets can
report deadlock. `replay`, `prob` and `merge` refuse nets with dangling
references or failed static checks. Replay witnesses cite 1-based log line
numbers. `heaven doctor` resolves the beads directory from `BEADS_DIR`.

## Example

```toml
# verification-before-completion — evidence only from det runs.
[net]
name = "verification"
version = "0.1.0"
terminal = ["verified"]

[net.initial]
implemented = 1

[place.implemented]
[place.tests_green]
evidence = true
[place.self_claim]
[place.verified]

[transition.run_tests]
kind = "det"
expect_exit = 0
in = ["implemented"]
out = ["tests_green"]

[transition.claim_done]
kind = "sem"
judges = ["human", "independent-evaluator"]
in = ["tests_green"]
out = ["self_claim"]

[transition.sign_off]
kind = "det"
expect_exit = 0
in = ["self_claim"]
out = ["verified"]
```

```sh
$ heaven check examples/verification.toml
$ heaven replay examples/verification.toml agent-log.jsonl   # exit 3 on forgery
```

### Worked example: timeout → reconcile

A timeout can hide a remote success, so a retry may duplicate the effect.
Mark the transition `outcome = "unknown"` (its local exit is still declared)
and route it into a place only a reconcile step consumes:

```toml
[net]
name = "timeout-reconcile"
version = "0.1.0"
terminal = ["settled"]

[net.initial]
request = 1

[place.request]
[place.in_doubt]
[place.settled]

# A timeout (local exit 124) may hide a remote success.
[transition.send]
kind = "det"
expect_exit = 124
outcome = "unknown"
in = ["request"]
out = ["in_doubt"]

# No duplicative retry: the only way forward is to reconcile.
[transition.reconcile]
kind = "det"
expect_exit = 0
in = ["in_doubt"]
out = ["settled"]
```

```sh
$ heaven check timeout_reconcile.toml   # exit 6
unreachable-terminal [unknown]: terminal place `settled` is reached only through
outcome-unknown transition `send` (path `init -> send -> reconcile`)
```

The terminal is reachable only through the uncertain firing, so `check`
reports an `unknown`-labelled hypothesis (exit 6), never a clean pass and
never a violation. Omit `reconcile` and the net deadlocks (exit 3): an
uncertain outcome with no reconciliation path is a modeling bug.

## Status

v0.1.0 — SkillNet kernel: `check`, `diagram`, `replay`, `merge`, `doctor`.
Roadmap: stochastic `prob` solver, `extract` from SKILL.md, PNML export,
markdown authoring format, harness hook enforcement. Tracked in `.beads/`.

Part of the [charly-vibes](https://github.com/charly-vibes) suite; built on
[genesis-vibes](https://github.com/charly-vibes/genesis).

## License

Apache-2.0
