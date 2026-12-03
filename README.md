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
  accidental name clash is refused, never silently merged.
- **Honest UNKNOWN** — exploration is bounded; budget exhaustion reports
  `outcome: "unknown"` with exit 0 and claims *nothing*. Violations carry a
  kind, an epistemic label (`proved`/`hypothesis`), and a witness.
- **Budgets are modeled, not built in** — a retry budget is an ordinary
  place that drains (a capacity bound); the kernel enforces capacities,
  never retry policies.

## Commands

```
heaven check   <net.toml> [--budget N]   # static checks + bounded reachability
heaven diagram <net.toml> [--format dot] # read-only render (dot | mermaid)
heaven replay  <net.toml> <log.jsonl>    # the runtime gate
heaven merge   <a.toml> <b.toml> --out   # glue via declared ports
heaven doctor                            # genesis health checks
```

Exit contract: `0` clean or honest-unknown · `3` violation · `4` malformed
document · `6` hypothesis · `2` usage/parse error. Output is a genesis JSON
envelope when piped, human-readable on a TTY (`--json` / `--human` to force).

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

## Status

v0.1.0 — SkillNet kernel: `check`, `diagram`, `replay`, `merge`, `doctor`.
Roadmap: stochastic `prob` solver, `extract` from SKILL.md, PNML export,
markdown authoring format, harness hook enforcement. Tracked in `.beads/`.

Part of the [charly-vibes](https://github.com/charly-vibes) suite; built on
[genesis-vibes](https://github.com/charly-vibes/genesis).

## License

Apache-2.0
