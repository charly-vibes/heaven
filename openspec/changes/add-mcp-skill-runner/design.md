# Design: add-mcp-skill-runner

## Context

Evidence and sources: `.wai/projects/heaven/research/`, the note of 2026-12-23
tagged `mcp`. The facts that shape this design:

- MCP 2026-07-28 has no sessions. State between calls is a handle the server
  mints and the model passes back as an ordinary argument.
- `gate::decide(net, log, request)` is public and pure, and it gives the same
  answers in WASM as natively (see Spike results).
- A SKILL.md transition can cite the prose that explains it
  (`Step` = `[[STEP-001]]`).
- The agent may have a shell, a browser, or no other tool. The server cannot
  see which, or what they returned.

## Goals / Non-Goals

**Goals:**

- An agent that has only this MCP server can finish a skill, using nothing but
  what the tools return.
- A person who reads the final result can tell what was claimed from what was
  confirmed.
- A run can continue after the host compacts its context, or in another host.

**Non-Goals:**

- Stopping an agent that lies about a result.
- Replacing the hook where a hook can run.

## Decisions

### D1: Four tools, all without side effects

| Tool | Input | Returns |
|---|---|---|
| `list_skills` | none | id, version and statement of each skill |
| `start_run` | `skill` | a run view |
| `report_step` | `run`, `step`, `exit` or `judge`, and `summary` for a judge | a run view, plus `accepted` and `reason` |
| `get_run` | `run` | a run view |

A run view is the same shape everywhere:

```json
{
  "run": "<handle>",
  "skill": "verification-before-completion",
  "version": "0.1.0",
  "status": "running",
  "next": [
    {
      "step": "claim-done",
      "title": "Claim completion",
      "instructions": "Assert done, naming a declared judge who ...",
      "report": { "judge": ["human", "independent-evaluator"] }
    }
  ],
  "done": [{ "step": "run-tests", "assurance": "reported" }]
}
```

`start_run` and `get_run` add `overview`: the skill's introduction and its
Requirements. `get_run` exists for an agent that lost its context but kept the
handle.

`next` holds every transition that `gate::decide` would allow in the `pre` phase,
so no separate "may I?" tool is needed. Asking `decide` once per transition
replays the log each time, so the library gains one function that answers for all
of them from a single replay. Tools only: resources, prompts and the Skills
extension are not available on every host.

Rejected: `check`, `replay`, `gate` and `diagram` as tools, the shape suggested
before this design. They serve someone writing a net, not an agent following
one.

### D2: The run lives in a sealed handle, not in a database

The handle holds the skill id, a digest of the compiled skill, the accepted
steps in order, and an HMAC over all of it. The server replays the steps on each
call.

| | Sealed handle | Run stored in a database |
|---|---|---|
| Agent edits the history | refused | impossible |
| Agent goes back to an older handle | not noticed | refused by revision |
| Length the model must copy | grows with the run | constant |
| Server state, retention, abuse surface | none | all three |
| Same call sent twice | same answer | needs an idempotency key |

Going back matters only when the server knows something the agent does not want
known. Here every result except a person's approval comes from the agent, which
could as easily misreport it the first time. So the cheaper option loses
nothing yet. Once the server observes steps itself, that changes, and stored
runs should be reconsidered.

Each step costs two characters, and a run is limited to 200 steps. A handle for
30 steps has 98 characters. In the spike, models returned 246 handles of up to 168
characters without one mistake. If chat hosts turn out worse, a stored run with a
short id replaces the handle behind the same four tools.

The handle is not secret: it grants access to nothing, and it contains no text
from the user. It has no expiry. It stops working when that version of the skill
leaves the server, with an error that says to start again.

### D3: Assurance is recorded, never implied

Each accepted step carries one of two labels:

- `reported`: the agent said so. This covers every `det` and `prob` step, and
  most judges.
- `confirmed`: a person answered the host's form (D4).

Under a hook, exit 0 was observed. Here it is a claim, yet the kernel treats both
as evidence. Refusing reported evidence would make most skills impossible to run
over MCP. Accepting it silently would break the promise that evidence comes from
a real run. So the server accepts it and labels it, and a finished run states
which steps rest on the agent's word. No response uses the word "verified" for a
run.

The maintainer approved this on 2026-12-23. The label belongs to the runner. The
net format and the kernel's rules do not change.

### D4: Only a person can answer for `human`, when the host allows it

When a step is reported with the judge `human` and the call declares form
elicitation, the server does not take the agent's word. It answers
`input_required` with a yes-or-no form. The host shows it to the user, and the
model does not see or fill it. The server first checks that the net allows the
step, so nobody is asked about a step that would be refused anyway.

The form shows the step's title and the agent's `summary` of what is to be
approved, marked as the agent's words. Without it the person sees only a step
name: in the spike, Claude Code asked for approval of criteria it had not shown.
The server refuses a report that would open a form but has no summary.

- Accept with yes: the step is recorded as `confirmed`.
- Decline or no: the step is refused, and the reason says the person declined.
- Cancel: the step is refused as unanswered, and the agent may ask again.

`requestState` seals the handle, the step, a digest of the summary, and an expiry
ten minutes ahead. An approval therefore cannot be moved to another text.

Some hosts declare forms and then cancel them because nobody is there;
`claude -p` does. Such a run stops at the human step, and its handle can be
continued in a host with a person. A cancelled form never counts as approval.

When the call declares no elicitation, the server cannot reach the person. It
accepts the judge as `reported`. Refusing would strand the run on hosts without
forms. Other judge names are always `reported`: the server cannot know who an
`independent-evaluator` is.

### D5: A refused step changes nothing

`report_step` answers `accepted: false`, the reason, and the same run. A wrong
exit code is an ordinary event in a live run and never enters the history, as in
`add-net-gate-command` D2. The agent can fix the cause and report again, or take
another step in `next`.

An invalid handle is a tool error, because there is no run to return.

### D6: Skills are compiled into the server

The build turns each hosted SKILL.md into a net and its step texts, and stops if:

- lint fails, or `check` reports any finding or `unknown`;
- a transition cites no step, so an agent would get no instructions;
- a step or resource points at a file outside the document. The agent cannot
  open `tests/run.sh`; a code block that cites the resource is accepted, and is
  delivered with the step.

The Worker therefore carries no Markdown parser and never explores a state
space, the one kernel operation that could take far longer than the 10 ms of CPU
the free plan allows.

Rejected: a TOML net with a separate file of instructions. It is available
sooner, but it is the second source of truth that the skill format exists to
remove.

### D7: Rust decides, TypeScript speaks MCP

- `mcp/core`: a Rust crate that depends on the `heaven` library. It holds the
  handle, the run view and the step rules, and is tested natively.
- `mcp/worker`: a small TypeScript Worker around Cloudflare's
  `createMcpHandler`. It holds the tool schemas and the elicitation exchange,
  and no rule about nets.

Older clients are served from the same endpoint in the handler's stateless
compatibility mode. They get no forms.

Rejected: the whole server in Rust. The Rust SDK is stable, but Cloudflare
maintains the TypeScript handler, with its origin checks and compatibility mode.

### D8: It must beat handing over the text

A host can already be given the whole SKILL.md, by pasting it or, on some plans,
through Skills over MCP. The runner costs a call per step. Task 4 compares the
two on the same tasks. If the runner does not reduce skipped steps and false
claims of completion, it does not launch.

## Spike results

Run on 2026-12-23 with throwaway code: a local Worker (workerd) with the four
tools, and a hand-written 12-step skill that needs no other tool.

**Kernel in WASM.** The module has no imports; it is 582 KB, 195 KB compressed.
All 260 calls compared gave the same result as the native build, refusals
included. CPU time for a report on a 30-step run:

| Build | Kernel, per call | Whole MCP request |
|---|---:|---:|
| `decide` per transition, optimized for size | 4.3 to 6.3 ms | about 8 ms |
| One replay for all, optimized for speed | 1.2 to 1.5 ms | about 5.5 ms |

The second column subtracts the cost of an empty request on the same local
server. The limit is 10 ms. Cloudflare's machines may be slower than the one used
here, so only a deployed Worker can settle this.

**Handles.** 20 headless Claude Code runs, 5 each with Haiku 5.5 and Sonnet 5.5
at two handle lengths (up to 68 and up to 168 characters). All 20 finished the
skill. Of 246 handles sent back, none was altered and none was out of date. Cost:
$1.20. Six reports were refused: two were honest failures, and four had prose in
`judge` instead of a declared name. Haiku put prose in `judge` on most `det` steps
too, which is another reason to offer `summary`.

**Forms.** In interactive Claude Code, the form appeared; cancel and decline were
refused, and the agent asked again; approval was labeled `confirmed`. A protocol
client confirmed the same, and that clients without forms, old or new, fall back
to `reported`.

**Not covered.** Claude's web and mobile chat, long conversations, other vendors'
hosts, and CPU time on Cloudflare.

**Decision.** Keep the sealed handle. Task 1.5 can still reverse it.

## Risks / Trade-offs

- [CPU time on Cloudflare exceeds the free plan] → Measured in task 1.5 before
  the real build. The paid plan costs $5 a month and removes the problem.
- [The agent's summary hides something] → The form marks it as the agent's words.
  The person can decline and ask to see more.
- [An agent reports steps it never did] → Not prevented. The labels say so in
  every result, and D8 measures how often it happens.
- [A model miscopies the handle] → The HMAC refuses it, and the error asks for
  the last handle exactly. Did not happen in the spike.
- [An agent submits all steps in a burst without working] → Not prevented.
  Instructions arrive only when a step becomes possible, so it cannot skip
  reading them, only ignore them.
- [Editing a skill breaks open runs] → The error names the version change. Runs
  are short; old versions are not kept.
- [The secret leaks] → Handles can be forged, which gains no more than
  misreporting, except that `confirmed` could be faked. Rotate the secret; the
  server accepts the previous one during rotation.
- [The public endpoint is flooded] → Inputs are bounded, nothing is stored, and
  the free plan stops at 100,000 requests a day instead of billing.
- [Few hosts qualify] → Claude on every plan, ChatGPT on business plans, Gemini
  in the US. Claude is the target of the first trial.

## Migration Plan

Nothing existing changes. The Worker is deployed by hand after the trial and
removed by deleting it; no data is left behind.
