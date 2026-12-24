# Tasks: add-mcp-skill-runner

Group 1 can end the change. Nothing after it starts before its results are
written into `design.md`, under "Spike results".

## 1. Spike: do the assumptions hold? (throwaway code)

- [x] 1.1 Build the kernel to WASM and run `gate::decide` for every transition
      in a local Worker; record CPU time per call for a 30-step log against the
      10 ms limit, and compare the decisions with native ones
- [x] 1.2 Serve one hand-written skill with a sealed handle to Claude Code;
      record how often the handle comes back altered in 20 runs of 10 steps or
      more
- [x] 1.3 Show one approval form in Claude Code; record the accept, decline and
      cancel results
- [x] 1.4 Record the results in `design.md` and decide: keep the sealed handle,
      switch to stored runs, or stop
- [ ] 1.5 Deploy the spike to a temporary Worker, with the maintainer's approval;
      record its CPU time per request, and one full run with an approval form in
      a Claude chat; then delete the Worker

## 2. Run core (Rust, `mcp/core`)

- [ ] 2.1 One contract flag per scenario under
      `.espectacular/changes/add-mcp-skill-runner/`; `ah check --changes
      add-mcp-skill-runner` accepts the set
- [ ] 2.2 RED then GREEN: a library function for the steps allowed after a log,
      from one replay; a property test compares it with `gate::decide`. Then the
      run view, over nets in `examples/`
- [ ] 2.3 RED then GREEN: reporting a step; refusals leave the run unchanged
- [ ] 2.4 RED then GREEN: sealed handle; a property test changes every single
      character of a handle and expects a refusal
- [ ] 2.5 RED then GREEN: assurance labels and the summary of a finished run

## 3. Hosted skills and Worker

- [ ] 3.1 RED then GREEN: catalog build from SKILL.md, with one failing fixture
      per build rule. Needs heaven-sjx (lint and compile)
- [ ] 3.2 RED then GREEN: Worker with the four tools, tested through an MCP
      client on protocol 2026-07-28 and on an older one
- [ ] 3.3 RED then GREEN: approval form, including altered, expired and
      mismatched state
- [ ] 3.4 Exclude `mcp/` from the published crate (`cargo package --list` shows
      none of it) and run its tests in `just ci`
- [ ] 3.5 Guide page: connect a host, run a skill, what the labels mean

## 4. Trial

- [ ] 4.1 Same tasks in Claude, once with the whole SKILL.md in the prompt and
      once through the runner; report skipped steps, false claims of completion,
      calls and cost
- [ ] 4.2 Go or no-go call by the maintainer, recorded in `design.md`

## 5. Integration

- [ ] 5.1 `just ci`, `just docs` and `ah check --changes add-mcp-skill-runner
      --run-tests` pass

## Workflow follow-up

- Deploy the Worker after a go, with the maintainer's approval.
- Archive the change after deployment.
