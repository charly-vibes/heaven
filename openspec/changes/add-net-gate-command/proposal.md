# Proposal: add-net-gate-command

## Why

heaven promises to "gate consequential agent effects behind explicit process
contracts" and to validate live agent behavior. Today `heaven replay` judges a
log after the fact, and nothing produces that log from a real session. An agent
can commit untested work and heaven never hears about it (heaven-8l9).

Two things are missing: a decision an agent harness can ask for before an
action, and one harness that asks for it and writes the log itself.

## What changes

- New `heaven gate <net> <log> --phase pre|post`: a pure decision over a net, a
  log, and one proposed or completed event read from stdin. It answers
  `allow`, `deny`, `needs-judge`, or `halted`, and never writes.
- New `heaven hook claude-code --bind <file>`: a Claude Code hook that maps
  shell commands to transitions, asks the gate, blocks denied commands, and
  writes the session log from observed exit codes.
- Evidence goes stale when files change. The hook compares a fingerprint of the
  working tree with the one stored beside the last event.
- `--audit` records every decision without blocking.

## Capabilities

### New Capabilities

- `gate-command`: the decision contract.
- `claude-code-hook`: command binding, evidence rules, staleness, session log.

### Modified Capabilities

_None._

## Out of scope

- Other harnesses. They can call `heaven gate` directly.
- Judge transitions in the hook. It cannot establish who vouched, so it refuses
  to bind them.
- Containing a hostile agent. A command hidden in a script or `bash -c` is not
  recognized; this guards a cooperative agent against its own shortcuts.
