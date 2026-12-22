# EDN elaborated-contract fixtures manifest (heaven-syb, Stage 2A)

Translation of the six elaborated EDN SkillNet contracts from conv
`6b0fa884` (catitas corpus, chatgpt) to heaven TOML nets. One net per
contract; header comment in each fixture names the transcript line and
contract skill id. This file is the syb manifest — `manifest.toml` (nq4)
is not touched.

Tier mapping: `edn-deployment-health` joins **T1** as the 6th
canonical-family net; the other five are **T2** elaborated variants of the
canonical nets (`tests/fixtures/skills/canonical/`).

## Rows

| Fixture | Contract (skill id) | Transcript line | Family | Expected exit | Note |
|---|---|---|---|---|---|
| `edn/edn-deployment-health.toml` | `deployment` (deployment-health, REQ-001/002/003) | ~1967 | deployment (T1) | 0, outcome `exhausted`, no findings | deploy-guard + reconciliation-gate + health-check as gate/guard-arc structure (116 states proved; 42,816 before exploration dedup) |
| `edn/edn-rpi-plan-staleness.toml` | `humanlayer/rpi` (+ plan staleness, SCN-003) | ~2395 | humanlayer (T2) | 0, outcome `exhausted`, no findings | `implemented` gated on `planned`; `invalidate_plan` consumes the plan so a stale plan is unimplementable until `re_plan` (26 states; 167 before exploration dedup) |
| `edn/edn-antithesis-inconclusive-verification.toml` | `antithesis/antithesis-setup` (+ inconclusive verification, SCN-003) | ~2551 | antithesis (T2) | 0, outcome `exhausted`, no findings | three-valued readiness: `verification_unknown` is a terminal structurally unable to reach `reported_ready` (18 states; 42 before exploration dedup) |
| `edn/edn-hamel-change-after-validation.toml` | `hamel/validate-evaluator` (+ evaluator change after validation, SCN-004) | ~2742 | hamel (T2) | 0, outcome `exhausted`, no findings | EDN accept guard (evidence-present ×3) as guard arcs; `stale` reachable only through `accepted` (48 states; 1,031 before exploration dedup) |
| `edn/edn-claude-api-missing-credentials.toml` | `anthropic/claude-api` (+ missing credentials, SCN-002) | ~2954 | provider (T2) | 0, outcome `exhausted`, no findings | `submitted` gated on `auth_resolved`; reconcile-before-any-retry via `mark_uncertain` → `reconcile` → `reconciled` terminal (100 states; 38,334 before exploration dedup) |
| `edn/edn-renew-claim-conflict.toml` | `charly-vibes/incitaciones/renew` (+ claim conflict, SCN-002/SCN-004) | ~3172 | renew (T2) | 0, outcome `exhausted`, no findings | `working_context_ready` gated on `claim_confirmed`; conflict and lost-response routes are terminals that cannot reach the work context (36 states; 206 before exploration dedup) |

## Kernel validation protocol

```
heaven check tests/fixtures/skills/edn/<fixture>.toml
```

- Expected for every row: **exit 0**, envelope `outcome = "exhausted"`,
  `findings: []` (verified against the kernel binary 2026-12-03; re-verified
  2026-12-21 after exploration dedup and failed-prob-attempt exploration,
  heaven-pn6.1.7 — only the state counts changed).
- Budget-exhaustion must never be presented as a pass: a row reporting
  `outcome = "unknown"` (BudgetHit) is an honest UNKNOWN — investigate, do
  not raise the budget silently (the reconciliation-branch explosion is a
  known binary dedup quirk; the fixtures are sized to prove within the
  default 100,000-state budget).
- Negative spot-checks (run in /tmp, not committed): dropping
  `confirm_claim` from the renew net yields `unreachable-terminal`; dropping
  `resolve_auth` from the claude net yields `deadlock` +
  `unreachable-terminal` — the guarantee structure is live, not decorative.

## Translation checklist (EDN prototype semantics → kernel v0.1)

- `:places` → `[place.X]` (capacity 1); evidence-bearing report/credential
  places → `evidence = true` (only `det` transitions may mint evidence).
- `:transitions` consume/produce → `det` with `in`/`out` and `expect_exit = 0`;
  human-judgment steps (`:actor :agent` decisions, reports, accept) → `sem`
  with `judges`, never producing into evidence places.
- `:read` arcs → non-consuming loop arcs (place listed in both `in` and
  `out`), or folded into a merged step where the two reads share one source.
- Requirement invariants / guards → `gate = { requires_prior = X }` on the
  guarded place + the guarded place's only producer consuming the guard arc
  from `X` (guarantee = reachability structure).
- Alternative outcomes (`pass/fail/unknown`, `confirmed/conflict/lost`) →
  separate `det` branches into distinct outcome places; "unknown" outcomes
  are structural (declared, never simulated — no `prob` semantics invented;
  v0.1 `prob` stays declared-only).
- Budget/retry-count structure (drain place + exhaust transition) kept only
  where the contract declares retries (claude-api); renew's contract
  declares no retry budget, so its net carries none.
- Elaboration-only concepts not expressible in v0.1 (versioned artifacts,
  idempotency keys, `:effect :network` scopes) stay in header comments as
  provenance notes, not fabricated semantics.
