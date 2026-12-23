# verification-before-completion

## Before

From
[obra/superpowers](https://github.com/charly-vibes/heaven/blob/main/tests/fixtures/vendor/obra/superpowers/skills/verification-before-completion/SKILL.md)
(MIT), excerpt:

```text
NO COMPLETION CLAIMS WITHOUT FRESH VERIFICATION EVIDENCE

1. IDENTIFY: What command proves this claim?
2. RUN: Execute the FULL command (fresh, complete)
3. READ: Full output, check exit code, count failures
4. VERIFY: Does output confirm the claim?
5. ONLY THEN: Make the claim
```

An agent can read this and still say "done" without running anything.

## After

```toml
{{#include ../../../examples/verification.toml}}
```

![The verification-before-completion net](../diagrams/verification.svg)

`tests_green` (double circle) is the only evidence place: claiming done
requires a token there, and the only transition that fills it is the test
run. `edit` withdraws it, so any file change between test and claim
forces a rerun.

| In the prose | In the net |
|---|---|
| Run the command and check the exit code | `run_tests`, `det` with `expect_exit = 0` |
| Fresh verification evidence | `tests_green`, an evidence place |
| No claim without evidence | the gate on `self_claim`, and `claim_done` consuming `tests_green` |
| Don't trust the agent's own report | `claim_done`, `sem` with declared `judges` |

**Not modeled:** choosing the right command, reading the full output, the list
of excuses, and whether the evidence is fresh. Those stay in the prose. The
named judges and the final `sign_off` step are additions; the original has
neither.

## What the check shows

`heaven check --json examples/verification.toml` exits 0 after exploring all 4
states: no path reaches `self_claim` without `tests_green`.

Now let `claim_done` consume `implemented` instead of `tests_green`. The check
exits 3 with a `gate-violation`: `claim_done` produces into `self_claim` without
the prior `tests_green`.

## What replay rejects

These logs are in
[`examples/logs/`](https://github.com/charly-vibes/heaven/tree/main/examples/logs).

| Log | Exit | First finding |
|---|---:|---|
| `verification-honest.jsonl` | 0 | none |
| `verification-skipped-run.jsonl` | 3 | `claim_done` is not enabled (no token in `tests_green`) |
| `verification-failed-run.jsonl` | 3 | `run_tests` expects exit 0, the log reports 1 |
| `verification-self-approved.jsonl` | 3 | `claim_done` vouched by `agent`, who is not a declared judge |

Replay trusts the log. If the agent writes its own log, it can lie in it, so the
harness should write it.
