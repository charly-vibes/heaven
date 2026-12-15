---
tags: [ro5u-review, typesafe:review-required, source:chatgpt-6b117af6]
---

# RO5U review — check of chatgpt conv 6b117af6 "Compare Agent Plans" (investigation report)

Artifact: the 2026-12-03 chat check report of the heaven-as-portable-skill-runtime proposal.
5 stages run; convergence at Stage 5 (severity declining HIGH→MEDIUM/LOW, no CRITICALs;
mechanical new-issue rate inflated by small-N denominator).

Totals: CRITICAL 0, HIGH 1, MEDIUM 3, LOW 4. Verdict NEEDS_REVISION (fixes landed in
research record `../projects/heaven/research/2026-12-03-check-chatgpt-6b117af6-heaven-as-portable-skill-runtime.md`).

## High

1. **CORR-001 — verification scope overstated under "— accurate" header** (TypeSafe
   `jev-1.14.0` verdict `verified` @ confidence 0.27 < gate 0.8 → REVIEW_REQUIRED,
   escalated to human; probabilities verified .45 / contradicted .31 / unsupported .15 /
   fabricated .09). Only transition kinds + per-kind field rules (`src/model.rs:43-139`)
   and CLI verbs (`src/cli.rs`) were grepped; README claims (honest-UNKNOWN budget
   semantics, gates-on-every-path, merge ports, replay gate) were NOT code-verified —
   no read of `reach.rs`/`merge.rs`/`replay.rs`. Fix: scope-bound the claim; move
   README-claim verification into the follow-up ticket.

## Medium

2. **CORR-002 — no explicit heaven-j1l sequencing cross-ref** (UNVERIFIED): "without
   displacing P1/P2" covers displacement but not the v0.2 roadmap relationship. Fix:
   ticket states it explicitly (defer, no displacement).
3. **CORR-003 — zip provenance unpinned** (UNVERIFIED): `heaven-main.zip` (372905 B,
   ledger sha256 prefix `80a81e51229eda0a`) never compared to a repo revision; source
   design is README-at-unknown-date level. Fix: record digest + caveat.
4. **EDGE-001 — volatile external claims unstamped** (UNVERIFIED): MCP 2026-07-28 spec
   details + free-plan matrix are time/geo-sensitive; no check-date in the original
   report. Fix: stamp 2026-12-03; online verification ticket.

## Low

5. **DRAFT-001** header implied full verification (merged into CORR-001's fix).
6. **CLAR-001** A/B/C profile definitions live only in the transcript; record is now
   self-contained.
7. **EDGE-002** transcript duplicates sections 10-13 (harvest artifact); quote-checks
   must use first occurrence.
8. **EXCL-001** chat-only id typo "heaven-qqj" → actual `heaven-qzj`; correct ids used
   in all persisted records.

Measured FP rate: 0 dropped / 1 verified = 0%. UNVERIFIED findings excluded from
arithmetic. Verification request: one parallel choice question (`verify_CORR-001`).
