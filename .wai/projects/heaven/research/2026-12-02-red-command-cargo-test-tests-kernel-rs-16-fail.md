---
tags: [pipeline-run:tdd-ro5-2026-12-02-heaven-skillnet-cli-model-check-and-enforce-agent-skills-as-petri-nets, pipeline-step:red]
---

RED: command='cargo test' (tests/kernel.rs 16 fail, tests/cli_check.rs 7 fail). Expected failures = todo!() 'not implemented (RED)' panics in model/checks/reach/diagram/replay/merge + missing --json global flag in CLI (unexpected-argument). Not setup breakage: crate compiles, deps resolve (genesis-vibes 0.16 from crates.io); the 2 passing CLI tests (version-json envelope via genesis pre-parse, malformed-net nonzero exit) are pre-existing plumbing contracts, all behavior tests fail.
