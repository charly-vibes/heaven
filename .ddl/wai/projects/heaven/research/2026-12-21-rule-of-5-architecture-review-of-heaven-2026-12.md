# Rule-of-5 architecture review of heaven (2026-12-21)

Scope: `src/` (25 files, 4,170 lines), README, `openspec/changes/*` at HEAD 9c1de58.
Method: universal Rule of 5 (draft, correctness, clarity, edge cases, excellence),
converged at iteration 2. CRITICAL/HIGH findings were verified by TypeSafe
(`jev-1.14.0`): all 9 `verified`, severities `confirmed`, measured false-positive
rate 0%. CORR-001 (0.72) and CORR-007 (0.73) fell below the 0.8 confidence gate
and were marked REVIEW_REQUIRED; their reproductions below are the evidence.
Verdict: NEEDS_REVISION. Tracked as beads epic `heaven-pn6`, implemented by
seven openspec changes.

Each finding gives: ID, severity, location, the falsifier that reproduced it at
HEAD with `target/debug/heaven`, then the change or ticket that fixes it.

## Draft (architecture)

- DRAFT-001 HIGH. `src/reach.rs:28-33,136-211`, `src/prob/engine.rs:10-73`,
  `src/replay.rs:124-136`. The firing rule (ceiling, enabled predicate,
  consume/produce) is implemented three times and kept in sync only by "same
  rule as reach::explore" comments. Fix: shared semantics module
  (fix-kernel-exploration D1; heaven-pn6.1.1, .1.5, .1.6).
- DRAFT-002 HIGH. `src/cli/mod.rs:78-81`. `load_net` only parses; static checks
  run only in `check`. Replay, prob and merge consume unvalidated nets. Fix:
  checked-net loader plus a per-command refusal policy (harden-net-validation
  D5; heaven-pn6.2.2).
- DRAFT-003 MEDIUM. `src/skill` and `src/pnml.rs` are library-only, with no CLI
  subcommand. Fix: heaven-pn6.9 (PNML wiring) and heaven-pn6.10 (skill-format
  decision).
- DRAFT-004 MEDIUM. The top-level `[port.*]` table (`model.rs:16`) is parsed and
  unioned by merge, but fusion only reads `place.port`. Fix: heaven-pn6.2.5.
- DRAFT-005 LOW. `openspec/specs/` is empty, all changes are unarchived, and
  tasks.md checkboxes are stale. Fix: heaven-pn6.8.

## Correctness

- CORR-001 CRITICAL. `src/reach.rs:103,222`. `visited` is inserted only at pop and
  checked only at push, so explored states equal firing sequences. n
  independent det transitions give 65 states for 16 markings (n=4), 1,957 for
  64 (n=6) and 109,601 for 256 (n=8). The n=8 net returns `outcome: "unknown"`,
  exit 0, at the default budget. A diamond net reports its Deadlock twice. Fix:
  dedup at enqueue (heaven-pn6.1.2).
- CORR-002 HIGH. `in = ["a","a"]` fires with a=1: the second consume is a silent
  no-op in reach, the prob engine and replay. Check and replay both exit 0. Fix:
  reject duplicate arcs at parse (heaven-pn6.2.3).
- CORR-003 HIGH. Replay accepts a net in which a `sem` transition produces into
  an evidence place: check exits 3 with forged-evidence, replay of a
  judge-vouched event exits 0. Fix: heaven-pn6.2.8.
- CORR-004 HIGH. `heaven prob` on a net with an undeclared terminal `z` reports
  `outcome: "solved"`, probability `1`, exit 0. Check reports DanglingArc and
  `skipped`. Fix: heaven-pn6.2.9.
- CORR-005 HIGH. `merge.rs:116` unions explicit `[net.initial]` only. When `a` is
  explicit and `b` relies on auto-sources, `b` loses its starting tokens: `b`
  checks clean alone, `a+b` deadlocks. Fix: heaven-pn6.3.2.
- CORR-006 HIGH. `merge.rs:73-78` keeps `a`'s declaration of a fused port and
  drops `b`'s `evidence = true` and gate. Forged evidence goes undetected after
  merge. Fix: heaven-pn6.3.1.
- CORR-007 HIGH. `[net.initial] approved = 0` makes `approved` a gate prior: no
  GateViolation in check or replay. Fix: heaven-pn6.2.6.
- CORR-008 MEDIUM. An undeclared `[net.initial]` key is accepted and enters the
  marking. Fix: heaven-pn6.2.7.
- CORR-009 MEDIUM. DOT ids are unquoted: `tests-green` makes Graphviz fail with
  "syntax error near '-'". A place and a transition with the same name merge
  into one node. Fix: heaven-pn6.6.1, heaven-pn6.2.4.
- CORR-010 LOW. Mermaid renders ordinary places as `name(($name))`, and evidence
  places get the same single circle. Fix: heaven-pn6.6.2.
- CORR-011 MEDIUM. `doctor.rs:30` hardcodes `.beads/issues.jsonl`; beads moved
  to `.ddl/beads`, so `heaven doctor` exits 1 in this repo. Fix: heaven-pn6.7.1
  and heaven-pn6.7.2.

## Clarity

- CLAR-001 MEDIUM. Retry-loop hypotheses are emitted as `unreachable-terminal`.
  Fix: heaven-pn6.5.2.
- CLAR-002 MEDIUM. Exit 0 means both "clean" and "unknown". Fix:
  `--fail-on-unknown` (heaven-pn6.5.4).
- CLAR-003 LOW. `HeavenError::Parse` is used as a catch-all. Fix: heaven-pn6.2.1.
- CLAR-004 LOW. `Label::Sampled` is never constructed. Fix: heaven-pn6.5.1.
- CLAR-005 LOW. Replay witnesses are 0-based ("event 0"), while log errors are
  1-based ("log line 1"). Fix: heaven-pn6.4.1.

## Edge cases

- EDGE-001 MEDIUM. `gen: in=[s] out=[s,acc]` reports a "proved" Deadlock that
  only exists because of the implicit ceiling of 8. Fix: heaven-pn6.5.3.
- EDGE-002 MEDIUM. Replay ignores declared capacities: a `capacity = 1` place
  filled three times exits 0. Fix: heaven-pn6.4.2.
- EDGE-003 MEDIUM. Check treats `prob` transitions as always firing; prob models
  a failed attempt. A p=0.5 net: check reports no findings, prob gives 1/2. Fix:
  heaven-pn6.1.3.
- EDGE-004 LOW. Replay accepts logs that never reach a terminal. Fix:
  `--require-terminal` (heaven-pn6.4.3).

## Excellence

- EXCL-001 LOW. Gate-relevant priors are recomputed for every state, and every
  queued entry clones its path. Fix: heaven-pn6.1.4.
- EXCL-002 LOW. State-count tests assert only `>=`, which let CORR-001 through.
  Fix: property test in heaven-pn6.1.2.

## Decisions taken with the user (2026-12-21)

Reject duplicate arcs, not weights. `--fail-on-unknown` is opt-in (exit 5).
Replay reports declared-capacity overflow as ReplayMismatch and still advances
the marking. Check explores failed prob attempts. Ceiling-induced dead markings
are `ceiling-deadlock` hypotheses (exit 6).

