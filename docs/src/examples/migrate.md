# Migrate a skill

Migration is manual today: you read the `SKILL.md` and write a TOML net beside
it. The prose stays the agent's instructions; the net is the contract you check.

> heaven cannot read `SKILL.md` files. A markdown format that embeds the net in
> the skill is designed but not implemented; see [Status](../status.md).

## Steps

1. **Find the consequential effects.** Look for what must never happen early: a
   completion claim, a submit, a deploy. Each becomes a place. Leave advice and
   reference material in the prose.
2. **Find the evidence.** Whatever must exist first becomes a place with
   `evidence = true`.
3. **Type each step.** Use `det` if a command's exit code decides it, `sem` if
   someone must judge it, and `prob` if it can fail and you want that explored.
4. **Gate the effect.** Put `gate = { requires_prior = "<evidence>" }` on the
   effect's place, and have the step that produces it consume the evidence.
5. **Declare where it may stop** in `[net] terminal`.
6. **Run `heaven check`.** Fix the net until it exits 0, or until you can explain
   every remaining hypothesis.
7. **Break it on purpose.** Remove the guard and check again. If nothing is
   reported, the net does not enforce what you thought.
8. **Replay real logs** with `heaven replay`.

## Worked examples

| Skill | What the net protects |
|---|---|
| [verification-before-completion](verification.md) | No completion claim without a passing run and a judge |
| [claude-api](claude-api.md) | No request submitted without credentials and validation |

Both originals are vendored in
[`tests/fixtures/vendor/`](https://github.com/charly-vibes/heaven/tree/main/tests/fixtures/vendor)
with their licenses. More nets, without a vendored original beside them, are in
[`tests/fixtures/skills/canonical/`](https://github.com/charly-vibes/heaven/tree/main/tests/fixtures/skills/canonical).
