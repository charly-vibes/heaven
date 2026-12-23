# Net format

heaven has no configuration file. Its input is a net: a TOML document with
places, transitions, and arcs. Unknown fields are rejected.

The diagrams in this book are rendered from the same TOML: a circle is a
place, a double circle is an evidence place, a box is a transition, and an
arrow is an arc. A transition fires when every input place holds a token;
firing takes one token from each and puts one in every output place. You can click
the boxes to play a net. [The theory chapters](theory/tokens.md) explain the idea.

## `[net]`

| Field | Default | Meaning |
|---|---|---|
| `name` | required | Net name |
| `version` | `"0.1.0"` | Net version |
| `terminal` | `[]` | Places where the process may stop cleanly |
| `initial` | see below | Starting tokens, as `[net.initial]` with `place = count` |

Without `[net.initial]`, every place that no transition produces into starts
with one token.

## `[place.<name>]`

| Field | Default | Meaning |
|---|---|---|
| `capacity` | none | Most tokens the place may hold; undeclared places stop at a built-in ceiling, reported as `token_ceiling` |
| `evidence` | `false` | Only `det` transitions may produce here |
| `gate` | none | `{ requires_prior = "<place>" }`: that place must have been marked earlier in the run |
| `port` | none | `{ role = "in" }`, `"out"` or `"io"`: where `merge` may join nets |

## `[transition.<name>]`

| Field | Applies to | Meaning |
|---|---|---|
| `kind` | all, required | `"det"`, `"sem"` or `"prob"` |
| `in`, `out` | all | Places consumed and produced; each may be listed once per side |
| `expect_exit` | `det`, required | Exit code the command must report |
| `judges` | `sem`, required | Who may vouch for the judgment |
| `p` | `prob`, required | Probability of success, from 0 to 1; a declared guess, not a measurement |
| `outcome` | optional | `"unknown"` when the effect may have happened remotely anyway |

A place and a transition cannot share a name.

## Uncertain outcomes

A timeout can hide a remote success, so a retry may repeat the effect. Mark that
step `outcome = "unknown"` and send it to a place that only a reconcile step
consumes:

```toml
{{#include ../../examples/timeout-reconcile.toml}}
```

{{#include diagrams/timeout-reconcile.html}}

`heaven check` exits 6: the end is reachable only through the uncertain step, so
success stays a hypothesis. Remove `reconcile` and the net deadlocks (exit 3).

## Firing logs

`heaven replay` reads one JSON object per line:

| Field | Required for | Meaning |
|---|---|---|
| `transition` | all | The transition that fired |
| `exit` | `det` | The exit code reported |
| `actor` | `sem` | Who vouched; must be a declared judge |
