# Every possible future

You played the deploy net by clicking. You picked one order, reached `live`, and
it worked. That is what a test does: it runs one story and reports how it ended.

`heaven check` reads every story.

## The map

Start from the first marking. Fire everything that can fire, and write down each
marking you land on. Repeat from those. Stop when nothing new turns up.

For the deploy net, this is the whole map. Each box lists the places that hold a
token:

{{#include ../diagrams/deploy-states.html}}

Six markings. The diamond in the middle is "tests and approval, in either
order": two routes that meet again. heaven counts that meeting point once,
because it asks where you can *be*, not how you got there.

```sh
heaven check --json examples/theory/deploy.toml
```

```json
{"budget":100000,"findings":[],"outcome":"exhausted","states":6,"token_ceiling":8}
```

`exhausted` is the word to look for. It means the list above is complete, so an
empty `findings` is a statement about every order in which this process can run.

## Three questions to ask a map

| Question | On the map | If the answer is bad |
|---|---|---|
| Can it get stuck? | A box with no way out that isn't an ending | `deadlock` |
| Can it do something forbidden? | An arrow into a gated place without its prior | `gate-violation` |
| Can it ever finish? | No path to an ending | `unreachable-terminal` |

A bad answer comes with a **witness**, the exact path that gets there. Take
`tests_green` out of what `deploy` needs, and heaven replies:

```text
init -> build -> approve -> deploy: transition `deploy` produces into gated
place `live` without prior `tests_green`
```

You don't have to trust the tool. Follow the path yourself.

## Gates remember, tokens forget

A marking says what is true *now*. In the classical theory, that's all there is.
heaven adds one piece of memory: for a gate, it also tracks which places have
*ever* held a token.

That gives you two guards, and they are not the same:

| You write | It guarantees |
|---|---|
| `gate = { requires_prior = "tests_green" }` | The tests were green **at some point** before this |
| `in = ["tests_green"]` | The tests are green **now**, and this step uses that fact |

If evidence can go stale, a gate alone isn't enough. Consume the token, and add a
step like `edit` that takes it away. The gate then works as a tripwire. It
catches the day someone adds a shortcut that skips the token.

## Where the map runs out

Now the awkward part. A step that makes two tokens out of one can run forever,
and the map never ends.

Mathematicians know this territory well. Whether a net can reach a given marking
is [decidable](https://epubs.siam.org/doi/10.1137/0213029): an algorithm always
finishes with the right answer. It is also
[not primitive recursive](https://cnrs.hal.science/hal-03863832/document), which
means the worst cases outgrow any tower of exponentials you care to write down.

heaven doesn't fight that. It sets limits and tells you about them:

- **A token ceiling.** A place without a declared `capacity` holds at most 8
  tokens during a check. The output reports it as `token_ceiling`. The result
  covers everything up to that ceiling, and nothing past it.
- **A state budget.** A check visits at most 100,000 states, or `--budget`.

Give the six-state net a budget of three, and you get this:

```json
{"budget":3,"findings":[],"outcome":"unknown","states":3,"token_ceiling":8}
```

`findings` is empty here too, and it means nothing. The map is half drawn.
**An `unknown` is not a pass.** In CI, use `--fail-on-unknown`, so that a check
that couldn't finish can't look like one that did.

This gives heaven three kinds of answer:

| Exit | heaven is saying |
|---:|---|
| 3 | I can prove this is broken. Here is the path. |
| 6 | This looks wrong, but I can't prove it. |
| 0 | I found nothing. Read `outcome` to see whether I looked everywhere. |

The map is only as honest as the tokens on it. So, who is allowed to
[put one there](evidence.md)?
