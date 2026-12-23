---
tags: [mcp, cloudflare, heaven-lnm, date-checked:2026-12-23]
---

Running a skill through MCP only: hosting, protocol and host support (checked 2026-12-23)

## Question

Can an agent that has only an MCP connection, with no heaven CLI and no hook,
run a heaven skill? Follows 2026-12-03-check-chatgpt-6b117af6 (heaven-lnm).

## Sources

ChatGPT conversations in the catitas corpus (`data/raw/_conversations/chatgpt/`):

- `6b289769-068c-83b5-b4e8-a38f48d92835`, "Investigate Cloudflare MCP Usage":
  static MCPs on Workers, WASM, MCP 2026-07-28. Does not mention heaven. Not
  cited by the earlier research.
- `6b117af6-4aa0-83e8-a50d-82f2808fc11a`, "Compare Agent Plans": the heaven-mcp
  design (Workers, D1, R2, six tools).
- `6b0cdb3c-1e60-83e9-8c8b-185e004fce9b`, "Compare Tailscale Cloudflare":
  Workers for public read-only MCPs, Tailscale for private ones.

6b289769 recommends one stateless Worker, no database at first, a Rust kernel in
WASM behind a TypeScript adapter, and versioned data. 6b117af6 starts with D1
and R2 instead.

## Claims checked against primary sources

| Claim | Verdict | Source |
|---|---|---|
| Sessions and `initialize` are removed; requests are self-contained | verified | modelcontextprotocol.io/specification/2026-07-28/changelog, major 1 and 2 |
| MRTR: `input_required`, `requestState`, `inputResponses` | verified | same, major 7; basic/patterns/mrtr |
| Tasks moved to extension `io.modelcontextprotocol/tasks` | verified, Beta | same, major 6; extensions/overview |
| MCP Apps is an official extension | verified, Stable | extensions/overview |
| Roots, sampling and logging are deprecated | verified | changelog, Deprecated 1 |
| `ping` is deprecated | contradicted: it is removed | changelog, major 5 |
| Rust SDK support is beta | outdated: stable, Tier 1 | rust-sdk README; docs/sdk |
| Cross-call state uses server-minted handles passed as arguments | verified | changelog, major 1; server/tools "Stateful Tools" |
| `createMcpHandler` builds a fresh server per request, no Durable Object | verified | developers.cloudflare.com/agents, handler-api |
| Workers Free: 100,000 requests a day, 10 ms CPU, 128 MB | verified | developers.cloudflare.com/workers/platform/limits |
| Workers Paid: from $5 a month, 30 s default CPU | verified | workers/platform/pricing, limits |

`requestState` is attacker-controlled input: a server must protect its integrity
when it affects business logic (mrtr, server requirement 4).

## Hosts

| Host | Custom MCP server | Source |
|---|---|---|
| Claude | every plan; Free gets one connector | support.claude.com 11175166 |
| ChatGPT | Business, Enterprise and Edu, web only | help.openai.com 12584461 |
| Gemini app | personal accounts, 18 or over, US, English | support.google.com/gemini 17209137 |

- Claude shows elicitation forms in chat, only on protocol 2026-07-28 and only
  when the call declares `elicitation`. A form can be cancelled after about 90
  seconds. `claude -p` and Cowork show none
  (claude.com/docs/connectors/building/elicitation).
- Elicitation in ChatGPT and Gemini: not checked.
- Skills over MCP (Beta) gives Claude a whole skill as files. In chats it needs
  a paid plan. It delivers text and tracks nothing
  (claude.com/docs/connectors/building/skills).

## In this repository

- `cargo check --lib --target wasm32-unknown-unknown` passes with no source
  change. No module was linked or run.
- `gate::decide(net, log, request)` is public and pure. Asking it about every
  transition yields the legal next steps.
- `src/skill` parses SKILL.md, and a Transitions row can cite its instructions
  (`Step` = `[[STEP-001]]`). It extracts anchors, not the text below them, and
  no code compiles a SkillDoc to a net (heaven-sjx).
- Nothing in the kernel says who observed an exit code. The hook observes it;
  an agent that has only MCP reports it.

## Unknown

- CPU time of the kernel in a Worker, against the 10 ms limit.
- How reliably a model copies a run handle between calls.
- Whether step-by-step delivery beats handing over the whole SKILL.md.

