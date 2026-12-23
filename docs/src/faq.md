# FAQ

## Can heaven read my `SKILL.md`?

No. You write a TOML net beside it; see [Migrate a skill](examples/migrate.md).

## Does a clean check mean the skill is safe?

No. It means the process you declared cannot break the rules you declared. It
says nothing about steps you left out, or about an agent that ignores the net.
Use `heaven replay` for what the agent did.

## Can an agent fake the log?

Yes, if it writes the log itself. With the [Claude Code hook](gate.md) it does
not: the hook writes the log from the exit codes it observed, outside the
repository. An agent set on forging that log still can, because it can write to
the same files you can.

## Why did a check exit 0 with `outcome: "unknown"`?

It ran out of state budget before finishing, so it neither found a violation nor
proved there is none. Raise `--budget`, or use `--fail-on-unknown` in CI.

## Why exit 6 instead of 3?

Exit 3 is proved. Exit 6 is a hypothesis: heaven found something suspicious but
cannot prove it, such as a retry loop with no draining budget.

## Does heaven write to my repository?

Only if you point `heaven merge --out <path>` there. The Claude Code hook writes
session logs and decision traces outside the repository, under your state
directory (`$XDG_STATE_HOME/heaven` or `~/.local/state/heaven`) or
`--state-dir`. Everything else reads and prints.

## Is the probability from `prob` a measurement?

No. It is exact arithmetic on the `p` values you declared, so it is only as good
as those guesses.

## How do I turn it off?

Remove the `heaven` step from your CI job. For the Claude Code hook, remove the
`heaven` entries from `.claude/settings.json`; you can then delete the session
logs in the state directory. heaven registers no hooks itself and runs no
background process.
