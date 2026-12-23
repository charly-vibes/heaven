# Gate a live agent

`heaven hook claude-code` blocks a command, such as `git commit`, until your net
allows it. It records evidence only from exit codes it observed, and withdraws
that evidence when files change.

> New and unreleased. Until the next version, install from source:
> `cargo install --locked --git https://github.com/charly-vibes/heaven heaven-cli`.

## The two files

Put both in `.heaven/` in your git repository; the hook needs git to see which
files changed. The net says what must come first:

```toml
{{#include ../../examples/commit-gate.toml}}
```

The binding file, `commit-gate.hook.toml`, says which commands are which steps:

```toml
{{#include ../../examples/commit-gate.hook.toml}}
```

| Key | Meaning |
|---|---|
| `net` | Path to the net, relative to the binding file |
| `change` | The transition to fire when files changed, or a list of them |
| `[observe]` | Commands that produce evidence when they pass |
| `[guard]` | Commands to block until the net allows their transition |

{{#include diagrams/commit-gate.html}}

Read it as a cycle: `run_tests` fills the evidence place `tests_green` (double
circle), and `edit` drains it back into `unverified`. `commit` needs a token in
`tests_green` and puts it back, so you can commit again until something changes.

Replace `cargo test` with your own test command. Every bound transition must be
`det`. An unknown key, an undeclared transition, or an empty command is an error.
So is evidence that cannot go stale: each evidence place an observed command
fills needs a `change` transition that takes only that place back.

## Register the hook

Add this to `.claude/settings.json`:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "heaven",
            "args": ["hook", "claude-code", "--bind", "${CLAUDE_PROJECT_DIR}/.heaven/commit-gate.hook.toml"],
            "onFailure": "block"
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "heaven",
            "args": ["hook", "claude-code", "--bind", "${CLAUDE_PROJECT_DIR}/.heaven/commit-gate.hook.toml"]
          }
        ]
      }
    ],
    "PostToolUseFailure": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "heaven",
            "args": ["hook", "claude-code", "--bind", "${CLAUDE_PROJECT_DIR}/.heaven/commit-gate.hook.toml"]
          }
        ]
      }
    ]
  }
}
```

All three events are needed: the first blocks, the other two report how a
command ended.

`"onFailure": "block"` needs Claude Code 2.1.295 or later. It blocks the call
when the hook cannot start or times out, for example because `heaven` is not on
`PATH`. Errors inside the hook, such as a bad binding file, exit 2, which also
blocks the call.

The hook never approves a command. When it does not block, it prints nothing,
and your own permission rules still apply.

## Start with `--audit`

Add `"--audit"` to the `args` of all three entries. The hook then records what
it would have decided and never blocks because of the net. Errors, such as a bad
binding file, still exit 2. Read the
[decision trace](#read-the-log) after a few sessions, fix the bindings, then
remove the flag.

## What counts as evidence

A run counts only when all of these hold:

- the whole command equals one listed under `[observe]`, ignoring extra spaces;
- it ran inside the project tree, in the foreground, and was not interrupted;
- it reported the exit code the net expects.

| Command | Counts? | Why |
|---|---|---|
| `cargo test` | Yes, if it exits 0 | |
| `cargo test \| tail -5` | No | The shell reports the exit code of `tail`, so a failure looks like a success |
| `cargo test \|\| true` | No | The exit code is always 0 |
| `cargo test` in the background | No | Claude Code reports it when it starts, before there is a result |

Guards match more loosely. `git commit` is also found in
`cargo test && git commit -m x`, `git -C . commit`, and `FOO=1 git commit`, but
not in `echo "git commit"`. The first of these is blocked if the tests have not
already passed: run them as a separate command.

## When evidence goes stale

The hook stores a fingerprint of the working tree with each logged event. It
covers tracked and untracked files and skips ignored ones. If the tree differs
later, the `change` transition fires and the evidence is gone, no matter what
changed the files. `git add` does not change the fingerprint.

A failed run of an observed command also withdraws the evidence.

If an allowed command both changes files and commits, the hook cannot stop it in
time. It tells the agent afterwards to rerun the tests. When the call ends with
another exit code, as in `git commit -am x; grep y z`, the hook cannot tell whether
the commit went through, so it says that it may have.

## Read the log

Each session has one log, outside the repository:
`$XDG_STATE_HOME/heaven/<session>.jsonl`, or
`~/.local/state/heaven/<session>.jsonl` when that variable is not set. Use
`--state-dir <dir>` to put it elsewhere. Decisions go to a separate trace beside
it, `<session>.decisions.jsonl`.

`heaven replay` accepts the log:

```sh
heaven replay .heaven/commit-gate.toml ~/.local/state/heaven/<session>.jsonl
```

A log that contradicts the net makes the gate answer `halted`, and guarded
commands stay blocked.

## Limits

- This guards a cooperative agent against its own shortcuts. It is not a
  sandbox. A command hidden in a script, in `bash -c`, or in a function or
  heredoc body is not recognized, and an agent could edit the log.
- A commit with `-C`, `cd`, or `--git-dir` outside the project is judged on its
  own tree, not on the project's.
- Files marked `--skip-worktree` or `--assume-unchanged` do not make evidence
  stale, and `git commit -a` does not commit them.
- A partly staged commit is judged on the whole working tree, not on what is
  staged.
- Files changed while the tests run are fingerprinted afterwards, so that run
  counts for the changed files.
- A guarded command sent to the background is judged when it starts. If it changes
  files later, the next guarded command is blocked, but no warning is sent.
- Only the Bash tool is guarded and observed.
- `sem` and `prob` steps cannot be bound. The hook cannot tell who vouched.
- For one gate on one command, a git `pre-commit` hook that runs the tests does
  the same job. A net is useful for several ordered steps, or for actions git
  does not see.

## Use another harness

`heaven gate` makes the same decision for any harness. It reads one event from
stdin and never writes the log:

```sh
touch session.jsonl
echo '{"transition": "commit"}' |
  heaven gate examples/commit-gate.toml session.jsonl --phase pre --json
# → exit 3; "decision":"deny", and "reason" names tests_green
```

The log file must exist; an empty one is an empty log. With `--json`, the answer
is under `data`.

Call it with `--phase pre` before an action. Afterwards, call it with
`--phase post` and the observed result, such as
`{"transition": "run_tests", "exit": 0}`. Append the event to the log yourself,
and only when the answer is `allow`.

| Exit | Decision | Meaning |
|---:|---|---|
| 0 | `allow` | The net allows the step, or the completed event meets its contract |
| 3 | `deny` | A step was skipped, or the exit code or judge is wrong |
| 3 | `halted` | The log contradicts the net, or the net fails static checks |
| 5 | `needs-judge` | The step is `sem`; `judges` lists who may vouch for it |
| 2 | none | Usage, parse, or file error |

Treat every exit code other than 0 as "do not proceed".
