# Build one yourself

Your team has a release rule, written the way such rules always are:

> Test every build. Get approval from the release manager. Then deploy.

You will turn it into a net, get it wrong, and let heaven show you how. You need
[heaven installed](../getting-started.md) and a copy of the repository:

```sh
git clone https://github.com/charly-vibes/heaven && cd heaven
```

## 1. Start from the disaster

Don't start by listing steps. Ask what must **never** happen, and work backwards.

Here it is "an untested build goes live". That one sentence gives you three
things:

- a place for the disaster: `live`;
- a place for what must come first: `tests_green`, an evidence place, because an
  exit code can settle it;
- a gate between them.

Now add the steps from the rule. A first draft:

{{#include ../diagrams/deploy-draft.html}}

It looks right: test it, approve it, deploy it. **Before you read on, break it.**
There are two different ways to fail. Click until you find both, using Reset in
between.

## 2. Let heaven find them

```sh
heaven check --json examples/theory/deploy-draft.toml
```

It exits 3, with two findings:

| Finding | Witness |
|---|---|
| `gate-violation` | `init -> approve -> deploy`: `deploy` produces into `live` without prior `tests_green` |
| `deadlock` | `init -> test` reaches a deadlock |

The first is the disaster itself: approve, deploy, and nobody ran a test. The
second is odder. If you *do* run the tests, you can never ship.

Both have the same cause. `test` and `approve` draw from the same circle, so they
compete for one token. The rule says "test **and** approve". The net says "test
**or** approve". That is the fork-and-choice mix-up from the
[first chapter](tokens.md#four-shapes-to-recognize), and the prose never showed
it.

## 3. Fix the shape

"And" is a fork. Let `build` hand out two tokens, one per obligation, and make
`deploy` collect both results:

```toml
{{#include ../../../examples/theory/deploy.toml}}
```

Try to break this one:

{{#include ../diagrams/deploy.html}}

```sh
heaven check --json examples/theory/deploy.toml
```

Exit 0, `exhausted`, 6 states. You couldn't break it, and now you know that isn't
because you gave up too early.

## 4. Break it on purpose

A clean check can also mean your net guards nothing. Find out: in a copy, remove
`"tests_green"` from the inputs of `deploy` and check again.

It exits 3 with a `gate-violation`. The gate is live. If you break a net and
heaven stays quiet, the rule you had in mind isn't in the net.

## 5. Hold a real run against it

A log is one JSON object per line. This one skips the tests:

```sh
cat > run.jsonl <<'LOG'
{"transition": "build", "exit": 0}
{"transition": "approve", "actor": "release-manager"}
{"transition": "deploy", "exit": 0}
LOG
heaven replay --json examples/theory/deploy.toml run.jsonl
```

```text
log line 3: `deploy` is not enabled (no token in tests_green)
```

The same net that you checked before anything ran now judges what did run. To
stop a step *before* it happens, connect the net to a
[live agent](../gate.md).

## Questions that shape a net

| Ask | If yes | In the net |
|---|---|---|
| Must it never happen early? | It is a consequential effect | A place with a `gate` |
| Can an exit code settle it? | It is evidence | `evidence = true`, filled by a `det` step |
| Does it take judgment? | Someone must own the answer | A `sem` step with named `judges` |
| Can it become false again? | Evidence goes stale | A step that takes the token back, like `edit` |
| Are both needed? | It is a fork | One step with two places in `out` |
| Is it one or the other? | It is a choice | Two steps with the same place in `in` |
| Can you repeat it? | It needs a budget | A place with a few tokens that the loop consumes |
| Could it have worked even though it timed out? | The outcome is unknown | `outcome = "unknown"`, then a reconcile step |
| Is it only advice? | It isn't a rule | Leave it in the prose |

The last row matters as much as the others. A net with forty places is one more
document nobody reads. Model the steps you would be angry to see skipped.

## Where to go next

- [Migrate a skill](../examples/migrate.md): do this with a real `SKILL.md`.
- [Net format](../configuration.md): every field.
- [Gate a live agent](../gate.md): enforce a net while the agent works.
