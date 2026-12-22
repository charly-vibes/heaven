# Proposal: fix-merge-provenance

## Why

`heaven merge` can change what its inputs mean (architecture review
2026-12-21):

- **CORR-006**: a fused port place keeps only `a`'s declaration, so `b`'s
  `evidence = true` (and its gate) are silently dropped. Gluing a net whose
  `sem` transition produces into `b`'s evidence port yields a net in which
  `check` no longer reports ForgedEvidence. Composition strips provenance,
  the guarantee merge exists to preserve.
- **CORR-005**: initial counts are unioned only from explicit
  `[net.initial]` tables. When `a` is explicit and `b` relies on
  auto-sources, `b`'s starting tokens vanish. `b` checks clean on its own,
  but `a+b` deadlocks.

## What Changes

- A fused place carries the union of both sides' protection:
  - evidence if either side declares it;
  - a gate if either side declares one;
  - a MergeConflict (exit 3) when the two sides declare different
    `requires_prior` places.
- The glued net preserves each side's effective initial marking:
  - when both sides seed implicitly, the glued net stays implicit;
  - otherwise the glued `[net.initial]` is written explicitly. It holds `a`'s
    and `b`'s explicit counts, plus, for an implicitly seeded side, that
    side's places with no incoming arc in the glued net. Shared explicit
    keys still take `b`'s value.
- **BREAKING**: glued output changes for these two cases only. Other merges
  are byte-identical.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `kernel-net-behavior`: "Composition glues only through declared ports"
  (protection union, gate conflict, effective initial marking).

## Impact

- Code: `src/merge.rs`. Tests: `tests/kernel_merge.rs` plus a property test
  in `tests/pbt_laws.rs`.
- Depends on `harden-net-validation`, which removes the top-level port
  table that `merge.rs` currently unions. Land that first to avoid
  conflicting edits.
- Ordering: archive after `spec-kernel-net-behavior`.
