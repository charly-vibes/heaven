# SkillNet test register + T2 selection (heaven-tm0, Stage 2C)

Reconstructed from catitas conversation `6b0fa884` (chatgpt, "Model Skills With
Petri Nets (1)"), per `notes/experiments-benchmarks.org` Stage 2 step 2C.
Corpus path:
`~/para/areas/dev/gh/ak/ryan/archive/catitas/data/raw/_conversations/chatgpt/6b0fa884-7754-83e9-a5b2-736a91066736/`
(read-only; never edit `raw/`). The original `skillnet_test_register.csv` was
created inside that conversation but never archived to disk; the §1 tool
output renders all 70 rows (`test_id`, `corpus`, `skill_name`, `priority`)
verbatim via a pandas listing. Every row was cross-checked against the
conversation artifact `artifacts/skillnet_evaluation_results.csv`
(sha256 `bb7922cda6034eb2`, manifest-recorded): 70/70 ids matched, 0 name or
priority mismatches.

## skillnet_test_register.csv

70 data rows. Column accounting (mirrors the conversation's executive table):

| kind | rows | rows |
|---|---:|---|
| `individual` | 58 | SK-001..SK-032, SK-035..SK-060 |
| `composed` | 6 | SK-065..SK-070 (derived workflow chains, no standalone artifact) |
| `unresolved` | 4 | SK-061..SK-064 (earlier benchmark labels, no repo/pin) |
| `adapter` | 2 | SK-033 (`llm-mcp-client`), SK-034 (`llm-tools-edit`) |

The conversation's own accounting is 58 individual/candidate + 6 composed +
4 unresolved **plus 2 adjacent plugin/adapter rows** = 70 (report §1 exec
table, row "Rows classified as adjacent plugin/tool adapters | 2"; report §2.5
reclassifies `llm-tools-edit`/`llm-mcp-client` out of the Agent Skill
denominator). The `kind` column therefore carries a fourth value `adapter`;
collapsing it into `individual` would overcount (60) and into `unresolved`
would misstate source status (both are the two best source-resolved rows,
`SOURCE_REVIEWED_PLUGIN_NOT_AGENT_SKILL`).

`provenance` is `transcript-verbatim` for all 70 rows: id, skill_name, family
and priority are all present in the §1 rendering (nothing had to be inferred;
the register rendered completely, so no `inferred` rows exist).
`provenance_note` marks rows whose *classification* comes from elsewhere in
the same transcript (report §2.5/§5) rather than the §1 listing.

### Fidelity gaps (rows not fully recoverable from the transcript alone)

1. Only 4 of the original register's 9 columns render in §1. The other five
   (`primary_contract`, `test_focus`, `test_status`, `source_status`, `notes`)
   survive only as an echo inside the derived evaluation-results artifact
   (register columns read + 8 classification columns appended, unmodified).
   They are deliberately not reproduced here; consult the artifact if needed.
2. SK-020 `antithesis-query-logs`: referenced by `antithesis-triage` as a
   follow-up capability but absent from the 12-skill installer list (report
   §5.2) — related candidate, inventory unresolved.
3. SK-044 `openrouter-model-provider-skills`: family placeholder, not one
   pinned skill (report §5.3).
4. SK-061..064 (`grilling`, `agent-browser`, `lark-approval`,
   `diagnosing-bugs`): no repository URL, version or entrypoint anywhere in
   the conversation (report §5.4) — labels only, not reproducible subjects.
5. SK-033/034 plugin classification is report-derived (§2.5), not stated in
   the §1 listing itself.
6. All behavioral columns in the source conversation are `NOT_TESTED` /
   `UNKNOWN` — this register records candidates, never verified behavior.

## t2-selection.csv — selection protocol

Target: the T2 fleet (~25 family-representative skills, Stage 2 step 1) for
contract-derived property nets, weighted toward the conversation's "good P2
candidate" traits (§2.1: "ordering, preconditions, budgets, run concurrency,
and artifact availability"; §2.2: typed artifact tokens, ordering, calibration
gates).

### 1. Trait weights (fixed)

| trait | weight | transcript grounding |
|---|---:|---|
| `ordering` | 3 | §2.1 ordering; §2.2 "enforce ordering" (launch-after-validation; no validated label before calibration artifacts) |
| `preconditions` | 3 | §2.1 external prerequisites/gates; §2.2 reference data before validation |
| `artifact_handoffs` | 3 | §2.1 handoffs between stages; §2.2 typed artifact tokens |
| `budgets` | 2 | §2.1 mutation run budget, ephemeral/resumable runs |
| `concurrency` | 2 | §2.1 run concurrency / concurrent-run limit; §2.3 concurrent ticket claims |

`selection_score` = sum of weights of matched traits (max 13). Trait matches
are per-skill, grounded in the report's per-family assessments and
recommended first tests (§2.1–§2.6), not wholesale family scores.

### 2. Stratification quotas (fixed)

Every register family contributes ≥ 1 row; quotas scale with each family's
§2-assessed P2 richness:

| family | quota |
|---|---:|
| Antithesis (§2.1, strongest explicit process contracts) | 5 |
| AI Evals / Hamel Husain (§2.2, evaluator lifecycle) | 5 |
| charly-vibes / incitaciones — session lifecycle (§2.3) | 4 |
| Derived workflow benchmarks (§1: handoffs/joins/freshness/state continuity) | 3 |
| HumanLayer (§2.4, approval/control loops) | 2 |
| charly-vibes / incitaciones — frequently used (§2.3) | 2 |
| Provider / credentials (§2.6, credential decision gates) | 2 |
| Simon Willison / llm ecosystem (§2.5, adapters) | 1 |
| Earlier benchmark skills (unresolved; floor for stratification) | 1 |
| **total** | **25** |

### 3. Ranking and tie-breaks (deterministic)

Within a family, take rows in this order until the quota is filled:

1. higher `selection_score`;
2. higher register priority (`P0` before `P1`) — P0 rows carry the strongest
   declared contracts;
3. lower `id` (earlier row wins).

The output file is then sorted globally by `selection_score` desc, then `id`
asc, so the same register + weights + quotas always regenerate the identical
25-row manifest. Composed rows are selected as composition tests (their value
is exactly the P2 handoff/join machinery, report §1 finding); constituent
skills are selected individually per §1's next-test note ("run each
constituent skill individually before end-to-end workflow execution").

### 4. Selection caveats

- SK-034 `llm-tools-edit` scores floor (3): §2.5's recommended tests are
  effect/state guards (path traversal, exact-match replace, create-existing)
  outside the scored trait set. Included as the adapters-stratum
  representative, not as a P2 showcase.
- SK-063 `lark-approval` is an unresolved benchmark label; its single
  `ordering` trait is inferred from the name (approval-gated sequence) and is
  the weakest row in the manifest — kept only to satisfy the every-family
  floor. If T2 requires pinned sources (report §7), drop this row first and
  promote the next in-family candidate by the tie-break order (none exists —
  the family has only these 4 labels; then re-flow the freed slot to
  Antithesis `antithesis-triage`, next by §2.1 assessment).
- SK-020/SK-044 (non-concrete individual rows) were eligible but not selected
  — both lost within-family ranking to concrete skills.
