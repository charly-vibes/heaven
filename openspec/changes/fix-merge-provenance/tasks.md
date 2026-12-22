# Tasks: fix-merge-provenance

## 1. Correspondence wiring

- [x] 1.1 Declare one contract flag per new or changed scenario under
      `.espectacular/changes/fix-merge-provenance/kernel-net-behavior/`;
      verify `ah check --changes fix-merge-provenance` lists them

## 2. Protection union (RED → GREEN)

- [x] 2.1 RED (`tests/kernel_merge.rs`): fixtures
      `tests/fixtures/nets/merge_claim_a.toml` and `merge_evidence_b.toml`
      (TOML in heaven-pn6.3.1's design field; `b`'s `seam` is an evidence
      port) glue to an evidence `seam`, and checking the glued net reports
      ForgedEvidence; differing gates on a fused place give a MergeConflict;
      verify they fail at HEAD
- [x] 2.2 GREEN: union evidence and gate in `merge_places`; add the gate
      conflict to `place_conflicts` (D1); verify 2.1 and `kernel_merge`
      pass; add a CHANGELOG line

## 3. Effective initial marking (RED → GREEN)

- [x] 3.1 RED: explicit `a` plus implicit `b` (`bsrc` auto-source, fused
      input port `seam`) glue to `start = 1, bsrc = 1` with `seam` unseeded,
      and the glued net checks without the `bsrc` deadlock; both-implicit
      glue keeps an empty table; verify they fail at HEAD
- [x] 3.2 GREEN: effective-initial computation (D2); verify 3.1 and
      `kernel_merge` pass
- [x] 3.3 Property (`tests/pbt_laws.rs`): a disjoint-net glue preserves each
      part's findings (D3); verify it passes, and fails when 3.2 is reverted

## 4. Docs and integration

- [x] 4.1 Update the README "Port-only composition" bullet: protection is
      unioned and seeding is preserved; verify the wording matches the
      spec scenarios
- [x] 4.2 `just ci` passes

## Workflow follow-up

- Tracking: epic heaven-pn6.3. 1.1 + 2.x → heaven-pn6.3.1, 3.x + 4.1 →
  heaven-pn6.3.2, 4.2 + archive → heaven-pn6.3.3 (HITL).
- Land after `harden-net-validation` (it removes the top-level port union in
  `merge.rs`).
- Archive after `spec-kernel-net-behavior`. At archive, update the
  `port_only_glue` row in `layer.md` and kernel design D5's pinned edge.
- Known limitation (design D2): seeding is exact for pairwise merges and for
  chains where no shared place is produced into; the associativity property
  narrows only its `net.initial` comparison accordingly.
