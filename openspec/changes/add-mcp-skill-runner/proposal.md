# Proposal: add-mcp-skill-runner

## Why

heaven needs its CLI or its hook on the machine where the agent works. An agent
in a chat host has neither. It can only call MCP tools, so today it cannot run a
heaven skill at all (heaven-lnm).

Handing such an agent the whole SKILL.md leaves it to remember the order of the
steps and which of them it did. heaven can hold that for it.

## What Changes

- A hosted MCP server that runs heaven skills. The agent lists skills, starts a
  run, gets the instructions of the steps it may take now, and reports each
  result.
- The server refuses a step the net does not allow, and says what is missing.
- The run travels in a sealed handle. The server stores nothing, and an agent
  that edits the handle is refused.
- Every recorded step says who vouched for it: the agent (`reported`) or a
  person answering a form in the host (`confirmed`). Nothing is called verified.
- Skills are compiled and checked when the server is built. A skill that fails
  `heaven check` cannot ship.

## Capabilities

### New Capabilities

- `mcp-skill-run`: running a skill through MCP tools: catalog, run handle, step
  reporting, and assurance.

### Modified Capabilities

_None._

## Out of scope

- Proving that a step happened. The server cannot see the agent's machine; the
  local hook can.
- Authoring over MCP: `check`, `diagram`, `replay` and `merge` stay in the CLI.
- Private skills, accounts and OAuth. The first server is public.
- Skills supplied by the caller at run time.
- Stored run history, and long-running jobs.

## Impact

- New `mcp/` directory: a Rust crate built to WASM and a TypeScript Worker. It is
  excluded from the published `heaven-cli` crate, which gains no dependency.
- One new function in the `heaven` library: the steps allowed after a log.
- Needs SKILL.md compilation from `add-embedded-markdown-skill-format`
  (heaven-sjx) before it can serve real skills.
- New external service: a Cloudflare Worker with one secret.
