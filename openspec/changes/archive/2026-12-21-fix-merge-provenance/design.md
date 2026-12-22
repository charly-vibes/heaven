# Design: fix-merge-provenance

## Context

`merge::merge_places` builds a fused place as `Place { capacity:
pa.capacity.or(pb.capacity), ..pa.clone() }`, which drops `pb.evidence` and
`pb.gate`. `merge_maps(&a.net.initial, &b.net.initial)` unions explicit
tables only. Since `NetDoc::initial_marking` treats any non-empty table as
replacing auto-seeding, an implicit side loses its tokens as soon as the
other side is explicit. Kernel spec D5 recorded "keeps `a`'s declaration" as
the pinned edge. This change amends it.

## Goals / Non-Goals

**Goals:**
- Gluing never weakens a protection either side declared.
- Gluing never changes which places either side seeds.

**Non-Goals:**
- Port-role rewriting after fusion. The fused place keeps `a`'s port so
  chained merges behave as today.
- N-ary merge, and merging of `[net]` metadata beyond the current rules.

## Decisions

### D1: Protection is unioned; conflicting gates refuse

`evidence = pa.evidence || pb.evidence`, and `gate = pa.gate.or(pb.gate)`
when only one side declares a gate. When both declare gates with different
`requires_prior`, `place_conflicts` emits a MergeConflict. Alternatives:
keep `a`'s gate (silently weakens `b`), or require both priors (the gate
model has one prior per place; extending it is out of scope).

### D2: Effective initial marking per side

Let `G` be the glued place and transition sets.
- If both `a.net.initial` and `b.net.initial` are empty, emit an empty
  table. The auto-sources of `G` are exactly the union of each side's
  auto-sources minus fused ports produced by the other side, which matches
  each side's own seeding.
- Otherwise, emit `explicit(a) ∪ explicit(b)` (`b` wins on shared keys),
  plus, for each implicit side `X`, every place of `X` with no incoming arc
  in `G`.

A fused input port such as `seam` is produced by the other side in `G`, so
it is correctly not seeded. Seeding `b.initial_marking()` verbatim would
seed it, and was rejected for that reason. Also rejected:
- requiring explicit `[net.initial]` whenever ports are declared (breaks
  existing single-net authoring);
- MergeConflict on mixed modes (refuses valid compositions).

### D3: A property guards the contract

Property: gluing a net with a place-disjoint, transition-disjoint net (one
whose seeding is implicit and one explicit, in both orders) leaves each
part's static and exploration findings unchanged, up to state counts. This
catches any future seeding or protection regression.

### Known limitation: seeding is exact for pairwise merges

Seeding is exact for pairwise merges and for chains where no place shared by
two of the nets is produced into by any of them. A seed baked into an
explicit table by the first merge is indistinguishable from an author-written
count in the second, and "no incoming arc in the glued net" depends on the
grouping, so `(a+b)+c` and `a+(b+c)` can seed a fused, later-produced place
differently. Removing this needs provenance (a schema field), which is out of
scope. The associativity property in `tests/pbt_laws.rs` therefore compares
`net.initial` only when seeding is compositional; every other field is
compared exactly.

## Risks / Trade-offs

- [Glued TOML gains an explicit `[net.initial]` table where it had none] →
  only when one side is explicit. The output is still a valid input to a
  further merge.
- [Existing glued artifacts checked into other repos differ] → re-run
  merge. The CHANGELOG lists both behavior changes.
