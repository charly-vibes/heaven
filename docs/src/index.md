# heaven

**heaven** models agent skills as typed Petri nets, checks what the declared
process can and cannot do, and validates an agent's log against it. It is for
people who write agent harnesses or maintain skills.

## Why

A skill is usually prose: instructions an agent is expected to follow. Not
every instruction needs enforcement, but every consequential effect should have
an explicit contract boundary.

A net does not make a skill trustworthy. `heaven check` proves facts about the
*declared* process, such as "nothing reaches `submitted` without
`credentials`". `heaven replay` then rejects a log that contradicts that
process: a skipped gate, a wrong exit code, or an undeclared judge.

## Three kinds of step

| Kind | Declares | Use it for |
|---|---|---|
| `det` | `expect_exit` | A command whose exit code decides the result |
| `sem` | `judges` | A judgment someone named must vouch for |
| `prob` | `p` | A step that may fail, with a declared guess at its success rate |

## What the net enforces

- **Evidence comes from commands.** Only a `det` step may produce into an
  evidence place, so an agent cannot create evidence by claiming it.
- **Gates belong to places.** A gate closes every path into a place, not just
  one step.
- **Unknown is reported as unknown.** Exploration is bounded. If it runs out of
  budget, the outcome is `unknown` and nothing is claimed.
- **Nets join only at declared ports.** An accidental name clash is refused.
- **Budgets are modeled.** A retry budget is an ordinary place that drains;
  the kernel has no built-in retry policy.

## Where to go next

- [Getting started](getting-started.md): check a net and replay a log.
- [Show me how you do that trick](theory/tokens.md): the idea behind heaven, with
  nets you can play in the page, ending with one you build yourself.
- [Migrate a skill](examples/migrate.md): turn a `SKILL.md` into a net, with two
  before-and-after examples.
- [Status](status.md): what is implemented and what is not.
- [Project record](public/index.html) and [research record](research/index.html):
  compiled by [kaya](https://github.com/charly-vibes/kaya).

heaven is part of the
[charly-vibes tool ecosystem](https://charly-vibes.github.io/dulce-de-leche/ecosystem-map.html).
