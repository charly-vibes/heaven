# Design: add-net-gate-command

## Context

How wai gates (source read 2026-12-23, `../wai`):

- `run_oracle` runs the oracle command itself, with a timeout, and reads its
  exit status. The agent's word is never an input. This is the part to copy.
- `extensions/wai-autonomy` blocks `git commit` until a verification command was
  seen, and later edits make it stale. It marks verification fresh when the
  command *starts*, so a failing run also counts.
- `tests-pass.sh` greps an artifact for phrases such as "tests pass".

heaven takes observed exit codes from the first and staleness from the second.

Claude Code 2.1.352 payloads (captured 2026-12-23) show the traps:

- `make test 2>&1 | tail -5` on a failing suite arrives as `PostToolUse`, a
  success: the pipe hides the exit code.
- A `run_in_background` command arrives as `PostToolUse` at launch, with a
  `backgroundTaskId`, before it has finished.
- A failure arrives as `PostToolUseFailure`, whose `error` begins
  `Exit code N`.

## Decisions

### D1: The gate is a function, the hook is the adapter

`gate::decide(net, log, request)` reads nothing and writes nothing. Any harness
can call `heaven gate`. File access, the shell, and Claude Code's JSON live in
`hook`. Rejected: a daemon that owns the marking; the log already determines it.

### D2: A rejected event never enters the log

Replay advances the marking on an exit-code mismatch, because a finished log
records what happened. Live, a failed test run is ordinary, and logging it as
`run_tests` would mark `tests_green`. The hook appends an event only when the
post decision is `allow`, so a session log always conforms. If it does not, it
was tampered with, and the gate answers `halted`.

### D3: Evidence needs an exact command, guards need a loose one

A false match on evidence mints it. A missed match on a guard lets an action
through. So the two sides differ on purpose:

- `[observe]`: the whole command must equal a declared one after whitespace is
  normalized, run in the project root, in the foreground, uninterrupted.
- `[guard]`: any segment of a compound command may match, across `&&`, `||`,
  `;`, `|`, newlines, and substitutions, ignoring leading `VAR=x` assignments
  and options between the words (`git -C dir commit`).

### D4: Staleness is a working-tree fingerprint, not an edit hook

Files change through Edit, `sed`, generators, and people. The hook hashes the
working tree (tracked plus untracked, not ignored) with git and a temporary
index and object directory, and stores it with each event. When it differs from
the last event's, the bound `change` transition fires. This also covers a log
that lost its tail. Rejected: matching the Edit and Write tools (misses the
shell) and wai's read-only command list (stales evidence on `git add`).

Each evidence place an observed step fills needs its own `change` transition, and
a binding without one is refused. Otherwise an edit after a second step (tests,
then lint) could not withdraw the evidence, and the commit would pass.

A failed run of an observed command also fires `change`: it contradicts the
evidence. A guarded command that changes files itself (`sed -i … && git commit`)
is caught after the fact and reported to the agent, not prevented.

The fingerprint covers submodules and untracked nested repositories by hashing
their contents recursively. Files git cannot add (unreadable, outside a sparse
cone, in an unborn nested repository) are mixed into the hash from `git add`'s
error output, so one odd file cannot block every commit.

### D5: Bindings live beside the net, not in it

A separate TOML file maps transitions to commands. The net stays independent of
any harness, and the kernel's strict document format does not change. A binding
that names an unknown or non-`det` transition is an error.

### D6: Fail closed, never fail permissive

A hook error exits 2, which Claude Code treats as a block, with the reason on
stderr. The hook never answers `allow`: that would skip the user's own
permission prompts. It stays silent instead.

### D7: The log lives outside the repository

Default `$XDG_STATE_HOME/heaven/<session>.jsonl`, else
`~/.local/state/heaven/`. Inside the repository it would change the
fingerprint and sit where the agent works. The agent could still edit it.

### D8: No sequence numbers

heaven-8l9 asked for them to detect truncation. They cannot detect a lost tail,
which is the case that matters, and D4 already does. Writers are serialized by
a file lock.

## Risks / Trade-offs

- Requiring the exact command costs a rerun when an agent pipes its tests. The
  denial says which command to run. The trial measured it: about a fifth of the
  agents paid one extra turn, none got stuck (see `scripts/trial/report.py`).
- Not recognized as guarded: `bash -c "git commit"`, `eval`, `xargs`,
  `timeout`, git aliases, commands held in variables, and a commit inside a
  function or heredoc body.
- `git commit || true` counts as a commit even when it failed, and a commit
  followed by a failing command is not logged. Neither changes the evidence in
  the shipped net.
- A `-C`, `cd`, or `--git-dir` target outside the project is judged on its own
  tree, not on the project's.
- Files marked `--skip-worktree` or `--assume-unchanged` do not make evidence
  stale, and `git commit -a` does not commit them.
- Files changed while the tests run are fingerprinted afterwards, so that run
  counts for the changed tree.
- `git commit` of a partly staged tree is judged on the whole working tree.
- For one gate on one command, a git `pre-commit` hook that runs the tests gives
  the same protection. The net earns its place with several ordered steps or
  with actions git does not see.
