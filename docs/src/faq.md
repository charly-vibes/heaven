# FAQ

## Can heaven read my `SKILL.md`?

No. You write a TOML net beside it; see [Migrate a skill](examples/migrate.md).

## Does a clean check mean the skill is safe?

No. It means the process you declared cannot break the rules you declared. It
says nothing about steps you left out, or about an agent that ignores the net.
Use `heaven replay` for what the agent did.

## Can an agent fake the log?

Yes, if it writes the log itself. Have the harness record each step.

## Why did a check exit 0 with `outcome: "unknown"`?

It ran out of state budget before finishing, so it neither found a violation nor
proved there is none. Raise `--budget`, or use `--fail-on-unknown` in CI.

## Why exit 6 instead of 3?

Exit 3 is proved. Exit 6 is a hypothesis: heaven found something suspicious but
cannot prove it, such as a retry loop with no draining budget.

## Does heaven write to my repository?

Only `heaven merge --out <path>` writes a file. Everything else reads and prints.

## Is the probability from `prob` a measurement?

No. It is exact arithmetic on the `p` values you declared, so it is only as good
as those guesses.

## How do I turn it off?

Remove the `heaven` step from your CI job or hook. heaven installs no hooks and
runs no background process.
