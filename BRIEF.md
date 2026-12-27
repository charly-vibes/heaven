# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- heaven-193 — Decide podras purpose, focus and roadmap (status: open; priority: 2; age: 4d)
- heaven-2hp — v0.2: genesis DoctorCheck integration (replace doctor stub) (status: in_progress; priority: 2; age: 24d)
- heaven-41o — Refactor reach.rs + replay.rs to pretender limits (kernel files) (status: open; priority: 2; age: 24d)
- heaven-8fc — kernel v0.2: findings surfaced by wave-1 test/fixture work (status: open; priority: 2; age: 24d)
- heaven-cri — Format: account for sketch tables Invariants/Effects/Evidence dropped from v1 table set (status: open; priority: 2; age: 24d)
- heaven-j1l — Roadmap v0.2: prob solver (stochastic reachability with declared p), extract (draft net from SKILL.md), PNML export, markdown authoring format, harness hook enforcement (replay as gate), genesis DoctorCheck integration (replaces doctor stub) (status: open; priority: 2; age: 25d)
- heaven-jru — Human output prints a Rust debug dump (status: open; priority: 2; age: 4d)
- heaven-lnm — Verify MCP 2026-07-28 spec claims + provider free-plan matrix, then draft heaven-mcp openspec proposal (status: open; priority: 2; age: 24d)
- heaven-qzj — v0.2: PNML export — NetDoc to Petri Net Markup Language (status: in_progress; priority: 2; age: 24d)
- heaven-sjx — Implement heaven lint, heaven compile and SKILL.md input (status: open; priority: 2; age: 4d)
- heaven-v26 — v0.2: extract — draft net from SKILL.md (status: open; priority: 2; age: 24d)
- heaven-vqc — retry-loop-checker spec fails strict validation under openspec 2.1.0 (status: open; priority: 3; age: 4d)

## Blocked / waiting

none

## Next / ready

- heaven-193 — Decide podras purpose, focus and roadmap (status: open; priority: 2; age: 4d)
- heaven-41o — Refactor reach.rs + replay.rs to pretender limits (kernel files) (status: open; priority: 2; age: 24d)
- heaven-8fc — kernel v0.2: findings surfaced by wave-1 test/fixture work (status: open; priority: 2; age: 24d)
- heaven-cri — Format: account for sketch tables Invariants/Effects/Evidence dropped from v1 table set (status: open; priority: 2; age: 24d)
- heaven-j1l — Roadmap v0.2: prob solver (stochastic reachability with declared p), extract (draft net from SKILL.md), PNML export, markdown authoring format, harness hook enforcement (replay as gate), genesis DoctorCheck integration (replaces doctor stub) (status: open; priority: 2; age: 25d)
(5 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 45ea163d6e8659f0663656166cb5874fc698f9b3 fix(release): drop colon-named wai spawn logs from tracking (heaven-v3k) (2026-12-27T21:32:10Z)
- 2787d1ab7a92aeeb5beeb31216d4e4e502a18852 fix(release): stop tracking wai pipeline run state (heaven-v3k) (2026-12-27T21:32:02Z)
- 8aea1b32b56104542eae818d27ebdc0431c33469 chore(release): 0.3.0 (2026-12-27T21:14:12Z)
- 0a0a798ba243b01a1341264f8337074283f18ce8 chore(wai): session-end handoff after heaven-cuh/heaven-pv7 fixes (2026-12-27T21:11:31Z)
- f1dd2b972d52a1c04b6b62a18b9962df95b0e78a chore(status): refresh brief render and tracker export after heaven-cuh/heaven-pv7 closes (2026-12-27T21:10:45Z)
(105 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 43 commits in the 14-day window link no tracker id or open work-item path: 0114b940bb4a16ee49e7dd6d9de9ca8c466d2f73 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); 06428e716dd8073e2e18365e775db5dd077268c9 (chore(record): capture scheduled snapshot); 069d56bfb568718b97474d6ea781f9b3526c86d4 (docs+spec: README/CHANGELOG for review fixes; contract flags for every scenario; reconcile tasks.md); 0a1a34f10672914cde0296f887bfd5e6f7dfdac7 (build: exclude agent tooling, CI, and dev-gate files from the published crate); 0e345849a3e3eb6a535d4703a3cc3d4c15e9cd03 (chore(record): capture scheduled snapshot); 14613cbf8ef3200524c9784085a5929c564aee5b (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 1fa259fd9aa2cc8f8f9d484530c047ff93aff131 (fix: wave 4 — corpus audits, diagram --format pnml, skill-format feature gate); 2784525f8e71c02f12f327c9d509b05161222c0d (docs(theory): explain the nets with chapters you can play); 27fa6645b1017ec8d0e3b60a3789b2b005cf2c58 (fix: wave 1 — shared semantics module, parse-time invariants, diagram quoting, doctor BEADS_DIR); 2b039dbe147ea430e508b035351f8fc5fbffbaf5 (chore(record): capture the theory chapters and docs correction); 35717c36aad94461e021d1990a01b4233d064bbd (Merge pull request #3 from charly-vibes/feat/standard-gate-enroll); 370c80a8700bb10b803d3acd2e473ba365b757b2 (chore(wai): session-end handoff after grounding eval tickets); 43ae825cf187ff710801032cda7cb6769eeea836 (chore(spec): archive the five base changes and the seven review-fix changes; deployed specs validate strict); 466174ec33933fc8741db5822dce60ce2434393b (chore(record): capture the diagram commit into the kaya record); 49a7fa125c85dcb91409350cfdcc365c26ca43dc (spec(gate): delta specs and contract tests for the commit gate); 4aed0032834b13177c64e2ed970934d12a3fdb82 (fix(hook): warn when a commit sits in a call with an unclear exit); 513be343dd593c4aaefa5e48d23e401be29d7064 (chore(record): capture fleet conformance snapshot); 5d166a63feec69f1ba2d9aceaf02b97360bfba2e (docs(openspec): record the MCP spike and close the approval gap); 6e9db418fbe980f7f32e6aff152d5f08cc927b83 (fix: wave 2 — explore each state once, failed prob attempts, checked-net loader, merge provenance); 750f671c2ccdfad308bf85c6a6a584a2d41d72d2 (chore(status): refresh brief render and tracker export after journal commit); 76a7a30be590e99908c0ac44519234a158f2e1f8 (feat(docs): diagrams for the documented nets); 76fe3ffb1cb16e7679b1b87829ae0087d22efdc7 (Merge pull request #1 from charly-vibes/feat/ddl-5f0m-env-rollout); 7710af5189e8d00132108c357224c89f5bbc4644 (chore(record): capture scheduled snapshot); 870969c8b842efbed396f3cd7bf2c1a2ec293ab3 (docs(openspec): propose fixes for the 2026-12-21 architecture review); 89b23e9745242b753f57b8be067a38c928fbf778 (chore(record): capture the hook fix); 8aea1b32b56104542eae818d27ebdc0431c33469 (chore(release): 0.3.0); 98f6b1148d1934cb035fb2d3eb13d3a7800c433a (fix(reach): GateViolation witness names the violating transition); 9c1de58699ff78b24eb1375ad6cf89f516b0c029 (Merge pull request #2 from charly-vibes/feat/fleet-pass-0.15.0); ac4168db127550285d49540beb8dc92dcf404326 (chore(whisper): commit orphaned session journal entries (enrollment prep)); ae7cc90896e441ab3f6ced2dd4c88c332d2eaa1a (trial: measure the commit gate against real agents); c20a9bf98738e4f95f7d3814af36d829a8923c23 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); c282f705188c84ab2757ae34b66b1fa4b506b7f6 (fix(docs): restore generated mermaid ids and correct wrong claims); c5c6a07175c4565f90768095bcbfd0e41668692f (docs(site): front door, changelog and agent indexes for the gate); ccb6a2a95753f9fe90f1717f30b5e3edf437c61c (docs(openspec): propose a skill runner for agents with only MCP); d0c4437e6019cc63270943a1de50f10df8428e1e (chore: micro-pass follow-up - add .wai symlink for released wai); d475e6f95771c987783d9361b85d901e10fdf1f1 (feat(hook): gate live agents through Claude Code); d5e0a11856061555646de3fbb6ac97e4c8681561 (chore(record): capture the gate commits into the kaya record); d86fddc7b42073053ab6e882f74658dbc0bf7f06 (fix: wave 3 — ceiling-deadlock, parent-pointer witnesses, replay gate, --fail-on-unknown); db8052e7671a59ba85aa8adf83c90df2e4e34f21 (chore(release): 0.2.0); ee03922113154bdd0a9ee7fa391a2929aad4e3d4 (test(examples): check the commit-gate nets against the gatelint rules); f294ee99892eb3a2f4e107c54a9aa178943e2893 (chore(beads): anchor review tickets and apply issue-review fixes); f4a51ebc6075be14c493b0cf1b8508b97f2a5909 (chore(record): refresh the kaya record and ddl status); fe88e8b357c9a6a2d5094803d52849923f68a696 (chore: bump ddl to 0.14.3 and guard the bootstrap against rust-cache shadowing); spec_change_without_bead: openspec changes link no tracker id: `add-embedded-markdown-skill-format` changed 5 days ago, `add-mcp-skill-runner` changed 3 days ago, `add-net-gate-command` changed 4 days ago, `add-pnml-export` changed 5 days ago
- signal: orphan commits — 43 commits in the 14-day window link no tracker id or open work-item path: 0114b940bb4a16ee49e7dd6d9de9ca8c466d2f73 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); 06428e716dd8073e2e18365e775db5dd077268c9 (chore(record): capture scheduled snapshot); 069d56bfb568718b97474d6ea781f9b3526c86d4 (docs+spec: README/CHANGELOG for review fixes; contract flags for every scenario; reconcile tasks.md); 0a1a34f10672914cde0296f887bfd5e6f7dfdac7 (build: exclude agent tooling, CI, and dev-gate files from the published crate); 0e345849a3e3eb6a535d4703a3cc3d4c15e9cd03 (chore(record): capture scheduled snapshot); 14613cbf8ef3200524c9784085a5929c564aee5b (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 1fa259fd9aa2cc8f8f9d484530c047ff93aff131 (fix: wave 4 — corpus audits, diagram --format pnml, skill-format feature gate); 2784525f8e71c02f12f327c9d509b05161222c0d (docs(theory): explain the nets with chapters you can play); 27fa6645b1017ec8d0e3b60a3789b2b005cf2c58 (fix: wave 1 — shared semantics module, parse-time invariants, diagram quoting, doctor BEADS_DIR); 2b039dbe147ea430e508b035351f8fc5fbffbaf5 (chore(record): capture the theory chapters and docs correction); 35717c36aad94461e021d1990a01b4233d064bbd (Merge pull request #3 from charly-vibes/feat/standard-gate-enroll); 370c80a8700bb10b803d3acd2e473ba365b757b2 (chore(wai): session-end handoff after grounding eval tickets); 43ae825cf187ff710801032cda7cb6769eeea836 (chore(spec): archive the five base changes and the seven review-fix changes; deployed specs validate strict); 466174ec33933fc8741db5822dce60ce2434393b (chore(record): capture the diagram commit into the kaya record); 49a7fa125c85dcb91409350cfdcc365c26ca43dc (spec(gate): delta specs and contract tests for the commit gate); 4aed0032834b13177c64e2ed970934d12a3fdb82 (fix(hook): warn when a commit sits in a call with an unclear exit); 513be343dd593c4aaefa5e48d23e401be29d7064 (chore(record): capture fleet conformance snapshot); 5d166a63feec69f1ba2d9aceaf02b97360bfba2e (docs(openspec): record the MCP spike and close the approval gap); 6e9db418fbe980f7f32e6aff152d5f08cc927b83 (fix: wave 2 — explore each state once, failed prob attempts, checked-net loader, merge provenance); 750f671c2ccdfad308bf85c6a6a584a2d41d72d2 (chore(status): refresh brief render and tracker export after journal commit); 76a7a30be590e99908c0ac44519234a158f2e1f8 (feat(docs): diagrams for the documented nets); 76fe3ffb1cb16e7679b1b87829ae0087d22efdc7 (Merge pull request #1 from charly-vibes/feat/ddl-5f0m-env-rollout); 7710af5189e8d00132108c357224c89f5bbc4644 (chore(record): capture scheduled snapshot); 870969c8b842efbed396f3cd7bf2c1a2ec293ab3 (docs(openspec): propose fixes for the 2026-12-21 architecture review); 89b23e9745242b753f57b8be067a38c928fbf778 (chore(record): capture the hook fix); 8aea1b32b56104542eae818d27ebdc0431c33469 (chore(release): 0.3.0); 98f6b1148d1934cb035fb2d3eb13d3a7800c433a (fix(reach): GateViolation witness names the violating transition); 9c1de58699ff78b24eb1375ad6cf89f516b0c029 (Merge pull request #2 from charly-vibes/feat/fleet-pass-0.15.0); ac4168db127550285d49540beb8dc92dcf404326 (chore(whisper): commit orphaned session journal entries (enrollment prep)); ae7cc90896e441ab3f6ced2dd4c88c332d2eaa1a (trial: measure the commit gate against real agents); c20a9bf98738e4f95f7d3814af36d829a8923c23 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); c282f705188c84ab2757ae34b66b1fa4b506b7f6 (fix(docs): restore generated mermaid ids and correct wrong claims); c5c6a07175c4565f90768095bcbfd0e41668692f (docs(site): front door, changelog and agent indexes for the gate); ccb6a2a95753f9fe90f1717f30b5e3edf437c61c (docs(openspec): propose a skill runner for agents with only MCP); d0c4437e6019cc63270943a1de50f10df8428e1e (chore: micro-pass follow-up - add .wai symlink for released wai); d475e6f95771c987783d9361b85d901e10fdf1f1 (feat(hook): gate live agents through Claude Code); d5e0a11856061555646de3fbb6ac97e4c8681561 (chore(record): capture the gate commits into the kaya record); d86fddc7b42073053ab6e882f74658dbc0bf7f06 (fix: wave 3 — ceiling-deadlock, parent-pointer witnesses, replay gate, --fail-on-unknown); db8052e7671a59ba85aa8adf83c90df2e4e34f21 (chore(release): 0.2.0); ee03922113154bdd0a9ee7fa391a2929aad4e3d4 (test(examples): check the commit-gate nets against the gatelint rules); f294ee99892eb3a2f4e107c54a9aa178943e2893 (chore(beads): anchor review tickets and apply issue-review fixes); f4a51ebc6075be14c493b0cf1b8508b97f2a5909 (chore(record): refresh the kaya record and ddl status); fe88e8b357c9a6a2d5094803d52849923f68a696 (chore: bump ddl to 0.14.3 and guard the bootstrap against rust-cache shadowing)
- signal: spec change without bead — openspec changes link no tracker id: `add-embedded-markdown-skill-format` changed 5 days ago, `add-mcp-skill-runner` changed 3 days ago, `add-net-gate-command` changed 4 days ago, `add-pnml-export` changed 5 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-27T21:32:52Z | fresh | none |
| git | present | 2026-12-27T21:32:10Z | fresh | none |
| openspec | present | 2026-12-24T03:06:39Z | fresh | none |
| whisper | present | 2026-12-24T11:39:17Z | fresh | none |
| curation | present | 2026-12-23T02:26:00Z | fresh | none |

Curation: updated_at 2026-12-23T02:26:00Z; confirmed_at none.

Freshness: generated_at 2026-12-27T21:32:52Z; per-source observed_at and staleness are listed above.
