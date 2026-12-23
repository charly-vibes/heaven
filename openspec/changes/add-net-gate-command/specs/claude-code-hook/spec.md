## ADDED Requirements

### Requirement: Bindings map commands to det transitions

`heaven hook claude-code --bind <file>` SHALL read a TOML file with `net` (a path
relative to the file), `change` (a transition or a list of them), and the tables
`[observe]` and `[guard]`, each mapping a transition to a list of commands.
Unknown keys, undeclared transitions, transitions that are not `det`, and empty
commands SHALL be errors.

#### Scenario: A bad binding fails closed

- **WHEN** a binding names an undeclared or non-`det` transition
- **THEN** the hook exits 2 and stderr names the transition

### Requirement: Observed evidence can always go stale

Every evidence place an observed transition produces into SHALL be the only input
of some `change` transition that produces no evidence. A binding without one
SHALL be an error.

#### Scenario: Evidence that cannot go stale is a binding error

- **WHEN** an observed transition produces into evidence place `lint_green` and
  no `change` transition consumes `lint_green` alone
- **THEN** the hook exits 2 and stderr names `lint_green`

### Requirement: Guarded commands are blocked until the net allows them

Before a Bash call, the hook SHALL deny a command that matches a guard whose
transition the gate does not allow. It SHALL print nothing when it does not
deny, so the user's own permission rules still apply. Matching SHALL cover every
segment of a compound command, leading assignments, and options between words.

#### Scenario: An untested commit is denied

- **WHEN** `git commit` is proposed before the observed tests have passed
- **THEN** the hook answers `permissionDecision: "deny"` and the reason names the
  command that would produce the evidence

#### Scenario: A tested commit passes silently

- **WHEN** the observed tests passed and no file changed since
- **THEN** the hook exits 0 with no output

#### Scenario: Guards see through compound commands

- **WHEN** the command is `cargo test && git commit -m x`, `git -C . commit`, or
  `FOO=1 git commit`
- **THEN** the guard matches, and it does not match `echo "git commit"` or
  `git log commit`

#### Scenario: A nested repository makes evidence stale

- **WHEN** a nested repository inside the project changes after the tests passed
- **THEN** the next guarded command is denied

#### Scenario: A worktree commit is judged on its own tree

- **WHEN** a guarded command runs in a linked worktree whose files differ from
  the project's
- **THEN** the project's evidence does not allow it

#### Scenario: An unaddable file does not block commits

- **WHEN** a file git cannot add sits in the tree, such as an unreadable one
- **THEN** the fingerprint still answers, from git's error output

#### Scenario: The remedy names an enabled producer

- **WHEN** a denial is issued and only some of the commands that could produce
  the missing token are enabled right now
- **THEN** the denial names one of the enabled ones

#### Scenario: A command bound twice is a binding error

- **WHEN** the same command is listed for two observed transitions
- **THEN** the hook exits 2 and says a command must stand for one transition

#### Scenario: A git help or dry run is not a commit

- **WHEN** the command is `git commit --help`, `-h`, or `--dry-run`
- **THEN** no guard matches it

#### Scenario: A state directory inside the worktree is an error

- **WHEN** `--state-dir` resolves inside the project's working tree
- **THEN** the hook exits 2 and names the problem

#### Scenario: A torn last line is recovered

- **WHEN** the log's last line is half written
- **THEN** the next call drops it and works

#### Scenario: A changed net starts a fresh log

- **WHEN** the net file changed since the session's events were written
- **THEN** the old log is kept under a numbered name and the session starts
  empty

#### Scenario: Unbound commands are ignored

- **WHEN** a command matches no binding
- **THEN** the hook exits 0 with no output and writes no log

### Requirement: Evidence comes only from an observed exit code

After a Bash call, the hook SHALL log an observed transition only when the whole
command equals a declared one, ran inside the project tree (its root or a
subdirectory of it) in the foreground without interruption, and reported the
expected exit. Rejected events SHALL NOT be logged.

#### Scenario: A passing run mints evidence

- **WHEN** the declared command finishes with exit 0 inside the project tree
- **THEN** the event is appended with its exit, command, and tree fingerprint

#### Scenario: A failing run mints nothing

- **WHEN** the declared command arrives as `PostToolUseFailure` with
  `Exit code 1`
- **THEN** nothing marks the evidence place, and evidence held before the run is
  withdrawn

#### Scenario: A piped or chained run mints nothing

- **WHEN** the command is `cargo test | tail -5` or `cargo test || true`
- **THEN** no evidence is logged

#### Scenario: A background run mints nothing

- **WHEN** the response carries a `backgroundTaskId`, or the input sets
  `run_in_background`
- **THEN** no evidence is logged

### Requirement: Evidence goes stale when files change

The hook SHALL fire every enabled `change` transition when the working tree
differs from the fingerprint of the last logged event. The fingerprint SHALL cover
tracked and untracked files, skip ignored ones, and leave the repository's index
and object store untouched.

#### Scenario: An edit after the tests blocks the commit

- **WHEN** a file changes by any means after the tests passed
- **THEN** the next `git commit` is denied until the tests pass again

#### Scenario: An edit withdraws the evidence of a later step

- **WHEN** the net requires tests and then lint, both passed, and a file changes
- **THEN** the next `git commit` is denied

#### Scenario: Staging does not make evidence stale

- **WHEN** `git add -A` runs between the tests and the commit
- **THEN** the commit is not denied

### Requirement: Guarded commands are judged again after they ran

The exit a call reports is that of the whole call, so it does not show whether a
guarded command inside it ran. After every call that matches a guard, whatever its
exit, the hook SHALL judge the guarded transition against the current files and
SHALL answer when the net refuses it. It SHALL log the transition only when the
exit is the expected one.

#### Scenario: A commit that changed files is reported

- **WHEN** an allowed command both changes files and commits
- **THEN** the hook answers `decision: "block"` after the call and tells the
  agent to rerun the tests

#### Scenario: A commit with an unknown exit is reported

- **WHEN** an allowed command changes files, commits, and ends with a search that
  finds nothing, so the response carries a `returnCodeInterpretation`
- **THEN** the hook answers `decision: "block"`, says the command may have gone
  through, and withdraws the evidence

#### Scenario: A commit in a failed call is reported

- **WHEN** an allowed command changes files, commits, and then fails, so it
  arrives as `PostToolUseFailure`
- **THEN** the hook answers `decision: "block"` and says the command may have gone
  through

#### Scenario: An unclear commit of tested files is not reported

- **WHEN** a guarded call ends with an unknown or unexpected exit and no file
  changed since the tests passed
- **THEN** the hook prints nothing and logs nothing

### Requirement: The session log is the harness's own record

The hook SHALL keep one log per session outside the repository, under
`--state-dir` or the user's state directory, and SHALL append each decision to a
separate trace. `heaven replay` SHALL accept the log. `--audit` SHALL record
decisions and never block.

#### Scenario: The session log replays clean

- **WHEN** a session has tested, edited, retested, and committed
- **THEN** `heaven replay` accepts its log with exit 0

#### Scenario: Audit records without blocking

- **WHEN** an untested commit is proposed under `--audit`
- **THEN** the hook prints nothing and the trace holds a `deny`

#### Scenario: A hook error blocks the call

- **WHEN** the payload is not JSON, or the session id is not a plain name
- **THEN** the hook exits 2 with the reason on stderr
