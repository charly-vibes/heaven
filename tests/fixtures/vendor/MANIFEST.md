# Vendored skills corpus — tests/fixtures/vendor/

Provenance: T3 corpus, research conversation `3c25ea53` ("Modeling AI skills with
petri nets", 2026-12-02). The conversation cloned the 8 repos behind the top-25
of the skills.sh leaderboard (Skillselion mirror, refreshed 1 Dec 2026) and found
144 SKILL.md files, ~118 unique after removing duplicates and fixtures. Three
top-25 entries (`lark-doc`, `lark-shared`, `lark-drive`, from `open.feishu.cn`)
were never cloned and are not vendored; counts here are normalized to the
acquired set.

Acquisition date: 2026-12-03. No pinned SHAs are recorded in the conversation,
so every repo is vendored at `HEAD-at-acquisition` (shallow clone, default
branch). Vendored content is SKILL.md files only, preserving each file's path
within its repo, plus one `LICENSE.attribution` per repo (verbatim copy of the
repo's license file; for `anthropics/skills`, which has no repo-level LICENSE,
the per-skill Apache-2.0 `LICENSE.txt` shipped with each skill is used).

| org/repo | SHA at acquisition | SKILL.md | License |
|---|---|---|---|
| anthropics/skills | HEAD-at-acquisition `6e83444ffacecd38b93d1be8381967de84a427f6` | 20 | Apache-2.0 (README declaration; per-skill `LICENSE.txt`; `skills/doc-coauthoring` has no individual file) |
| heygen-com/hyperframes | HEAD-at-acquisition `d9140658f49838e5f694fc7adc1c9f496257dca3` | 29 | Apache-2.0 |
| mattpocock/skills | HEAD-at-acquisition `1f8d61cb8488f474a657391d7d7bdb78a36642d7` | 40 | MIT |
| obra/superpowers | HEAD-at-acquisition `22f0b463e7a5e579904dd6211a520321035526f7` | 15 | MIT |
| vercel-labs/agent-browser | HEAD-at-acquisition `6b86f23e8e453a7a4cc1a773824f32f628812881` | 12 | Apache-2.0 |
| vercel-labs/skills | HEAD-at-acquisition `48b26c69ffee94fe2208b77230204f5200d76a80` | 5 | MIT |
| **Total vendored** | | **121** | |

## Exclusions

| org/repo | SHA at acquisition | SKILL.md in repo | Reason |
|---|---|---|---|
| remotion-dev/skills | HEAD-at-acquisition `10b5cd071dbddba63e0cf14f651a0dea529eae53` | 14 | No LICENSE file, no license field in `package.json`, no license declaration in README — license unclear; content excluded entirely. |
| vercel-labs/agent-skills | HEAD-at-acquisition `5a37a6329fbad3666c3207392a6a7c0110e92efb` | 9 | No LICENSE file, no license field in `package.json`, no license declaration in README — license unclear; content excluded entirely. |

Uncloned, never vendored: the three Lark/Feishu skills referenced from
`open.feishu.cn` (not present as a cloned repo in the source conversation).

## Integrity

`files.sha256` contains one `<sha256>  <relative-path-under-vendor/>` line per
vendored file (SKILL.md + LICENSE.attribution). Verify with:

    cd tests/fixtures/vendor && sha256sum -c files.sha256
