# claude-api

## Before

The original is
[anthropics/skills `claude-api`](https://github.com/charly-vibes/heaven/blob/main/tests/fixtures/vendor/anthropics/skills/skills/claude-api/SKILL.md)
(Apache-2.0). It is mostly reference material: models, SDKs, caching, pitfalls.
The net covers one path through it, sending a request.

## After

```toml
{{#include ../../../tests/fixtures/skills/canonical/claude-api.toml}}
```

![The claude-api net](../diagrams/claude-api.svg)

| In the net | Why |
|---|---|
| `credentials`, an evidence place | The skill's authentication section says to resolve credentials with a command, not by assumption |
| `request_validated` | A modeling choice: the skill's parameter and pitfall advice becomes one check before sending |
| the gate on `submitted` | Sending is the consequential effect |
| `api_response`, an evidence place | A response counts only if the call actually returned |
| `retry_budget` | A declared budget that can drain |

**Not modeled:** model choice, SDK differences, caching, streaming, and the rest
of the reference material. The net also has no retry step: the budget drains,
but nothing spends it on a second attempt. A
[variant with missing credentials and reconciliation](https://github.com/charly-vibes/heaven/blob/main/tests/fixtures/skills/edn/edn-claude-api-missing-credentials.toml)
goes further.

## What the check shows

The net exits 0 after exploring all 24 states: nothing reaches `submitted`
without `credentials`.

Each broken copy below is in
[`tests/fixtures/skills/mutants/`](https://github.com/charly-vibes/heaven/tree/main/tests/fixtures/skills/mutants)
and runs in the test suite.

| Change | Exit | Finding |
|---|---:|---|
| Add a step that submits directly | 3 | `gate-violation` |
| `submit` stops consuming its guards | 3 | `gate-violation` |
| A human vouches for `credentials` instead of a command | 3 | `forged-evidence` |
| Delete `retry_budget` but keep the step that uses it | 4 | `dangling-arc` |
| Delete `submit` | 6 | `unreachable-terminal` |
