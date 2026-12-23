# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- heaven-193 — Decide podras purpose, focus and roadmap (status: open; priority: 2; age: 0d)
- heaven-2hp — v0.2: genesis DoctorCheck integration (replace doctor stub) (status: in_progress; priority: 2; age: 20d)
- heaven-41o — Refactor reach.rs + replay.rs to pretender limits (kernel files) (status: open; priority: 2; age: 20d)
- heaven-8fc — kernel v0.2: findings surfaced by wave-1 test/fixture work (status: open; priority: 2; age: 20d)
- heaven-cri — Format: account for sketch tables Invariants/Effects/Evidence dropped from v1 table set (status: open; priority: 2; age: 20d)
- heaven-j1l — Roadmap v0.2: prob solver (stochastic reachability with declared p), extract (draft net from SKILL.md), PNML export, markdown authoring format, harness hook enforcement (replay as gate), genesis DoctorCheck integration (replaces doctor stub) (status: open; priority: 2; age: 21d)
- heaven-jru — Human output prints a Rust debug dump (status: open; priority: 2; age: 0d)
- heaven-lnm — Verify MCP 2026-07-28 spec claims + provider free-plan matrix, then draft heaven-mcp openspec proposal (status: open; priority: 2; age: 20d)
- heaven-qzj — v0.2: PNML export — NetDoc to Petri Net Markup Language (status: in_progress; priority: 2; age: 20d)
- heaven-sjx — Implement heaven lint, heaven compile and SKILL.md input (status: open; priority: 2; age: 0d)
- heaven-v26 — v0.2: extract — draft net from SKILL.md (status: open; priority: 2; age: 20d)
- heaven-vqc — retry-loop-checker spec fails strict validation under openspec 2.1.0 (status: open; priority: 3; age: 0d)

## Blocked / waiting

none

## Next / ready

- heaven-193 — Decide podras purpose, focus and roadmap (status: open; priority: 2; age: 0d)
- heaven-41o — Refactor reach.rs + replay.rs to pretender limits (kernel files) (status: open; priority: 2; age: 20d)
- heaven-8fc — kernel v0.2: findings surfaced by wave-1 test/fixture work (status: open; priority: 2; age: 20d)
- heaven-cri — Format: account for sketch tables Invariants/Effects/Evidence dropped from v1 table set (status: open; priority: 2; age: 20d)
- heaven-j1l — Roadmap v0.2: prob solver (stochastic reachability with declared p), extract (draft net from SKILL.md), PNML export, markdown authoring format, harness hook enforcement (replay as gate), genesis DoctorCheck integration (replaces doctor stub) (status: open; priority: 2; age: 21d)
(5 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 7710af5189e8d00132108c357224c89f5bbc4644 chore(record): capture scheduled snapshot (2026-12-23T02:40:13Z)
- 813b6e04a3a9f05a77062dadb0297da3d9ebf136 fix(ci): keep the record job from skipping its capture (heaven-945.3) (2026-12-23T02:39:41Z)
- 06428e716dd8073e2e18365e775db5dd077268c9 chore(record): capture scheduled snapshot (2026-12-23T02:39:02Z)
- 513be343dd593c4aaefa5e48d23e401be29d7064 chore(record): capture fleet conformance snapshot (2026-12-23T02:32:44Z)
- 5d889d71c1e085b8b6ecaace29d8c5a2117b6cc2 chore(beads): close the fleet conformance epic and refresh status (heaven-945) (2026-12-23T02:32:36Z)
(75 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 20 commits in the 14-day window link no tracker id or open work-item path: 0114b940bb4a16ee49e7dd6d9de9ca8c466d2f73 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); 06428e716dd8073e2e18365e775db5dd077268c9 (chore(record): capture scheduled snapshot); 069d56bfb568718b97474d6ea781f9b3526c86d4 (docs+spec: README/CHANGELOG for review fixes; contract flags for every scenario; reconcile tasks.md); 0a1a34f10672914cde0296f887bfd5e6f7dfdac7 (build: exclude agent tooling, CI, and dev-gate files from the published crate); 14613cbf8ef3200524c9784085a5929c564aee5b (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 1978d83ffdb5f29badff1d76f9f6e4d0a13e3c6a (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); 1fa259fd9aa2cc8f8f9d484530c047ff93aff131 (fix: wave 4 — corpus audits, diagram --format pnml, skill-format feature gate); 27fa6645b1017ec8d0e3b60a3789b2b005cf2c58 (fix: wave 1 — shared semantics module, parse-time invariants, diagram quoting, doctor BEADS_DIR); 43ae825cf187ff710801032cda7cb6769eeea836 (chore(spec): archive the five base changes and the seven review-fix changes; deployed specs validate strict); 513be343dd593c4aaefa5e48d23e401be29d7064 (chore(record): capture fleet conformance snapshot); 6e9db418fbe980f7f32e6aff152d5f08cc927b83 (fix: wave 2 — explore each state once, failed prob attempts, checked-net loader, merge provenance); 7710af5189e8d00132108c357224c89f5bbc4644 (chore(record): capture scheduled snapshot); 870969c8b842efbed396f3cd7bf2c1a2ec293ab3 (docs(openspec): propose fixes for the 2026-12-21 architecture review); 98f6b1148d1934cb035fb2d3eb13d3a7800c433a (fix(reach): GateViolation witness names the violating transition); c20a9bf98738e4f95f7d3814af36d829a8923c23 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); d0c4437e6019cc63270943a1de50f10df8428e1e (chore: micro-pass follow-up - add .wai symlink for released wai); d86fddc7b42073053ab6e882f74658dbc0bf7f06 (fix: wave 3 — ceiling-deadlock, parent-pointer witnesses, replay gate, --fail-on-unknown); db8052e7671a59ba85aa8adf83c90df2e4e34f21 (chore(release): 0.2.0); f294ee99892eb3a2f4e107c54a9aa178943e2893 (chore(beads): anchor review tickets and apply issue-review fixes); fe88e8b357c9a6a2d5094803d52849923f68a696 (chore: bump ddl to 0.14.3 and guard the bootstrap against rust-cache shadowing); spec_change_without_bead: openspec changes link no tracker id: `add-embedded-markdown-skill-format` changed 1 days ago, `add-net-gate-command` changed 0 days ago, `add-pnml-export` changed 1 days ago
- signal: orphan commits — 20 commits in the 14-day window link no tracker id or open work-item path: 0114b940bb4a16ee49e7dd6d9de9ca8c466d2f73 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); 06428e716dd8073e2e18365e775db5dd077268c9 (chore(record): capture scheduled snapshot); 069d56bfb568718b97474d6ea781f9b3526c86d4 (docs+spec: README/CHANGELOG for review fixes; contract flags for every scenario; reconcile tasks.md); 0a1a34f10672914cde0296f887bfd5e6f7dfdac7 (build: exclude agent tooling, CI, and dev-gate files from the published crate); 14613cbf8ef3200524c9784085a5929c564aee5b (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 1978d83ffdb5f29badff1d76f9f6e4d0a13e3c6a (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); 1fa259fd9aa2cc8f8f9d484530c047ff93aff131 (fix: wave 4 — corpus audits, diagram --format pnml, skill-format feature gate); 27fa6645b1017ec8d0e3b60a3789b2b005cf2c58 (fix: wave 1 — shared semantics module, parse-time invariants, diagram quoting, doctor BEADS_DIR); 43ae825cf187ff710801032cda7cb6769eeea836 (chore(spec): archive the five base changes and the seven review-fix changes; deployed specs validate strict); 513be343dd593c4aaefa5e48d23e401be29d7064 (chore(record): capture fleet conformance snapshot); 6e9db418fbe980f7f32e6aff152d5f08cc927b83 (fix: wave 2 — explore each state once, failed prob attempts, checked-net loader, merge provenance); 7710af5189e8d00132108c357224c89f5bbc4644 (chore(record): capture scheduled snapshot); 870969c8b842efbed396f3cd7bf2c1a2ec293ab3 (docs(openspec): propose fixes for the 2026-12-21 architecture review); 98f6b1148d1934cb035fb2d3eb13d3a7800c433a (fix(reach): GateViolation witness names the violating transition); c20a9bf98738e4f95f7d3814af36d829a8923c23 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); d0c4437e6019cc63270943a1de50f10df8428e1e (chore: micro-pass follow-up - add .wai symlink for released wai); d86fddc7b42073053ab6e882f74658dbc0bf7f06 (fix: wave 3 — ceiling-deadlock, parent-pointer witnesses, replay gate, --fail-on-unknown); db8052e7671a59ba85aa8adf83c90df2e4e34f21 (chore(release): 0.2.0); f294ee99892eb3a2f4e107c54a9aa178943e2893 (chore(beads): anchor review tickets and apply issue-review fixes); fe88e8b357c9a6a2d5094803d52849923f68a696 (chore: bump ddl to 0.14.3 and guard the bootstrap against rust-cache shadowing)
- signal: spec change without bead — openspec changes link no tracker id: `add-embedded-markdown-skill-format` changed 1 days ago, `add-net-gate-command` changed 0 days ago, `add-pnml-export` changed 1 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-23T05:27:24Z | fresh | none |
| git | present | 2026-12-23T02:40:13Z | fresh | none |
| openspec | present | 2026-12-23T04:09:01Z | fresh | none |
| whisper | present | 2026-12-23T02:17:57Z | fresh | none |
| curation | present | 2026-12-23T02:26:00Z | fresh | none |

Curation: updated_at 2026-12-23T02:26:00Z; confirmed_at none.

Freshness: generated_at 2026-12-23T05:27:31Z; per-source observed_at and staleness are listed above.
