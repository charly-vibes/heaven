# Who gets to say so?

In a classical Petri net, every transition is the same kind of thing. A box
fires; tokens move. That is fine for chemistry, where a reaction can't lie about
whether it happened.

An agent can. So heaven makes every step declare **who says it happened**.

| Kind | Who says so | Example |
|---|---|---|
| `det` | A command, through its exit code | `cargo test` exits 0 |
| `sem` | A named judge | The release manager approves |
| `prob` | Nobody, in advance; it may fail | A flaky download |

## Evidence can't be talked into existence

Mark a place `evidence = true`, and only a `det` step may put a token there. Try
to let an agent vouch for the tests in the deploy net, by making `test` a `sem`
step, and the check refuses the net before anything runs:

```text
transition `test` (sem) produces into evidence place `tests_green`; only det
transitions may mint evidence
```

heaven calls this `forged-evidence`. It is the point of the whole design:
"the tests pass" as an *opinion* and as an *observation* become different types,
and one can't stand in for the other.

Judgment still has a place. Some questions have no exit code: is this release
note clear, is this the right trade-off? Use `sem`, and name who may answer.
When a log says the agent approved its own work, `heaven replay` answers:

```text
log line 3: sem `approve` vouched by `agent` who is not a declared judge
["release-manager"]
```

## When nobody knows

You send a payment. The connection times out. Did it go through?

"It failed" is a guess, and retrying on that guess can charge someone twice.
Fire `send`, and look for a way to send again:

{{#include ../diagrams/timeout-reconcile.html}}

There isn't one. The only way out of `in_doubt` is to go and find out. The step
is declared `outcome = "unknown"`, and heaven won't call a finish that depends on
it proved:

```text
terminal place `settled` is reached only through outcome-unknown transition
`send` [...]: the remote outcome is unresolved, so terminal success is not proved
```

That is exit 6, a hypothesis. In this net it is also the right answer.

## A good bet is a bad proof

This step works nine times in ten, and you have three tries. Each click rolls
the dice:

{{#include ../diagrams/three-tries.html}}

Is that safe? It depends on which question you ask.

```sh
heaven prob --json examples/theory/three-tries.toml    # "probability":"999/1000"
heaven check --json examples/theory/three-tries.toml   # exit 3
```

`prob` computes the odds: 1 − 0.1³, exactly 999/1000. `check` asks whether it
*can* go wrong, and answers with the path:

```text
init -> attempt (failed) -> attempt (failed) -> attempt (failed) reaches a
deadlock (no enabled transitions)
```

Both are correct. If the 1-in-1000 case matters, the net is missing a step: what
happens when the tries run out? Also remember where the 0.9 came from. You typed
it. The arithmetic is exact, and the input is still your guess.

## What the theory can't do for you

A net is a map of a process, and a proof about a map says nothing about the
ground until someone checks the two match.

- **It proves what you drew.** A shortcut you left out is a shortcut heaven
  can't see.
- **It trusts the log.** `heaven replay` compares a log with the net. If the
  agent writes that log, it can write fiction. Let the harness write it.
- **It has no idea what `cargo test` tests.** An exit code of 0 from an empty
  test suite is still a 0.

Closing the gap between map and ground is a job for
[the live gate](../gate.md), which watches real exit codes and real files. It has
gaps of its own, and [we measured them](../trial.md).

Enough theory. [Build one](build.md).
