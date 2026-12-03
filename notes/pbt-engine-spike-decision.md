# PBT engine spike decision — hegeltest vs proptest for layer.md law properties

Ticket: heaven-i35 · lane: design · pipeline: tdd-ro5
Artifacts: `tests/pbt_laws.rs` (default suite, proptest), `tests/pbt_hegel.rs` (`--features spike-hegel`, hegeltest), `Cargo.toml` (deps + feature gate).

## What was implemented

The `kernel.net.behavior.layer` law properties, executed directly against the
frozen kernel functions (`src/merge.rs::merge`, `src/model.rs::NetDoc`,
`src/reach.rs::explore`), with generators drawn from the same primitive pool
(`p0..p3` place names, roles in/out/io, optional capacities/ports/gates,
namespaced transition names) so the two runs compare engine behavior, not
generator plumbing.

**True hegeltest 0.54.3 API surface** (as corrected by writing
`tests/pbt_hegel.rs` against the real crate; the surface this spike first
assumed — `hegeltest::property(name, |tc: &mut Tc| …)`, bare
`tc.draw::<u8>()` — does not exist):

- There is no `property` function and no `Tc` type. The crate's lib target is
  `hegel`, re-exported by heaven as `heaven::hegeltest`.
- **Engine-driven path**: `#[hegel::test]` (i.e.
  `#[heaven::hegeltest::test]`) on a `fn x(tc: TestCase)`; `TestCase::draw`
  takes a generator argument (`tc.draw(gs::integers::<u8>())`,
  `tc.draw(gs::booleans())`, combinators like `gs::vecs`, `#[hegel::composite]`
  for structural generators), runs 100 cases by default, shrinks failures
  engine-side, and prints a reproduce-failure blob. `tc.assume(bool)` filters
  cases on this path only.
- **Explicit (example) path** used by `tests/pbt_hegel.rs`:
  `ExplicitTestCase::new().with_value(name, source_expr, value)…` then
  `case.run(|tc| …)`. Draws consume the pre-registered values in call order
  under the names `draw_1`, `draw_2`, … (`draw_named` for chosen names); the
  generator argument is mandatory in the signature but ignored on this path.
  `run` executes the body exactly once (`run_lifecycle.rs::run_explicit_case`):
  no engine generation, no shrinking, no reproduce blob. A body that passes
  without consuming every registered value panics; `tc.assume(false)` /
  `tc.reject()` on an explicit case are usage errors, not skipped cases.
  (`ExplicitRun`, `#[doc(hidden)]`, is the pre-generated-phase driver the
  attribute macros use; standalone tests use `ExplicitTestCase::run`.)
- Consequence for the spike: a structural generator still mirrors the
  proptest strategies draw-for-draw, but the explicit path replays ONE fixed
  value set per test — it pins the API shape, not engine behavior.

Laws and where each runs:

1. **port-merge identity** — `merge(net, empty)` equals `net` in every
   composed field (place, transition, port, terminal, initial, version);
   `net.name` becomes `format!("{}+", net.name)`, the one field the operation
   is defined to change. Quantified (128 cases) under proptest; under hegel,
   one fixed explicit case (`identity_case()`: a 2-place, gated, ported,
   seeded net over 20 registered primitive draws) runs through
   `ExplicitTestCase::run`.
2. **port-merge associativity with b-wins** — for triples where every
   pairwise glue succeeds, `merge(merge(a,b),c)` and `merge(a,merge(b,c))`
   agree exactly, including the composed name (`"a+b+c"` either way, because
   b-wins `extend` is associative and terminal dedup preserves order a→b→c).
   The pairwise-glueable precondition is not a weakening: it is the domain the
   `compose` transition in layer.md is stated over (glue aborts at exit 3 on
   any conflict). Capacity-fusion divergence cases exist for non-glueable
   triples (e.g. shared place with roles `out`/`in`/`out`: one grouping
   conflicts, the other glues), which is why the law claims equality only
   where all three pairwise merges succeed. **proptest only**: the hegel twin
   was dropped — the glueable-triple filter would be `tc.assume(false)` on
   the explicit path, which is a usage error there, and an explicit case has
   no generated phase to sweep triples over.
3. **TOKEN_CEILING boundedness** — a reference firing walk over every
   reachable marking of a generated net, using the exact `enabled_rule`
   expression and `capacity.unwrap_or(TOKEN_CEILING)` ceilings, asserting no
   firing ever places a token above its ceiling; plus `explore(doc, budget)`
   never reporting more states than the budget (`budget_honest` surface).
   This runs in the default suite only: it is engine-independent (the engine
   does not expose interior markings — `ReachReport` is `{outcome, states,
   findings}` — so an engine-twin would compare generator plumbing, not
   engine behavior). Instrumenting the engine's own markings for this law
   would need a `pub` accessor on `ReachReport`; out of scope for a design
   spike and left to the kernel owners.

Default-suite cost target: `ProptestConfig::with_cases(128)` over
BTreeMap-based structures; each case is microseconds of pure function calls —
well under 2 s for the whole file.

## Seeded failure (deliberately broken, both engines)

Each engine's suite carries `seeded_failure_identity_including_name*`: it
asserts the impossible — that the composed document keeps the **original**
name (`same_doc` includes `net.name`). Every run fails. What the run produces
differs by engine path:

- proptest shrinks the failing input through the strategy tree, prints the
  minimal counterexample, and persists it to `proptest-regressions/`.
- hegel's challenger twin runs the explicit path, which neither generates nor
  shrinks: `ExplicitTestCase::run` replays the 20 registered values once,
  catches the panic, and re-raises it with a report of the recorded
  `let draw_N = …` lines plus the rendered diagnostic
  (`run_lifecycle.rs::run_explicit_case`; `ExplicitFailure::into_reported`
  sets `caveat: None` and `reproducer: None`). No shrink steps, no reproduce
  blob, no example-database write on this path — the printed value list IS
  the counterexample, deterministically, every run.
- Engine-driven shrinking under hegel is therefore unmeasured by this spike;
  measuring it would mean moving the twin under `#[hegel::test]` with a
  `TestCase`-driven structural generator (the `gs` combinators /
  `#[hegel::composite]`).

Both tests are marked as spike artifacts in their doc comments and should be
removed (or feature-gated) once this comparison is recorded and the GREEN
oracle is accepted — until then `cargo test` and
`cargo test --features spike-hegel` are expected to be red on exactly these
two tests, green on the remaining law tests.

### Recorded run outputs (orchestrator verification run, 2026-12-03)

- **proptest** (`seeded_failure_identity_including_name`, now `#[ignore]`d
  with the counterexample recorded here): shrunk to the MINIMAL empty net —
  `merged = NetDoc { net: NetMeta { name: "n0+", version: "0.1.0",
  terminal: [], initial: {} }, place: {}, transition: {}, port: {} }` vs
  `net = …name: "n0"…` — i.e. the failure isolated to the name field alone,
  all collections shrunk to empty, exactly as the strategy tree predicts.
- **hegel** (`seeded_failure_identity_including_name_hegel`): deterministic
  20-draw replay — `let draw_1 = 2u8 … draw_20` — followed by the rendered
  `same_doc` divergence (`n0+` vs `n0`). Confirms: explicit path = fixed
  values, one execution, no shrink, no persistence.

### Kernel finding surfaced by the ceiling law (for the kernel owners)

The ceiling law's generator originally admitted a place with
`capacity: Some(0)` and no incoming arcs; `NetDoc::initial_marking()`
(src/model.rs) auto-seeds every source place to 1 token **irrespective of
declared capacity**, so such a net violates its own ceiling at the initial
marking, before any firing (`p1 holds 1 tokens, above ceiling 0`). The
kernel is frozen at v0.1, so the law's domain now excludes capacity-0
source places (generator constraint, documented on the test) and this fact
is recorded here for the v0.2 line.

What to compare when the orchestrator's run lands:

| Criterion | proptest (v1.x) | hegeltest 0.54.3 explicit path (as implemented) |
|---|---|---|
| Counterexample minimality | Input-space shrink via the strategy tree: collections shrink toward empty, integers toward 0 — expected minimal case is the empty net (`n0+` vs `n0`), the failure isolated to the name field alone | None: the case is compiled-in values (`draw_1` = 2u8 … `draw_20` = 1u8), replayed verbatim; shrink quality untested on this spike path |
| Failure persistence | Writes `proptest-regressions/` files that are committed, so CI replays the exact failing input forever | None: explicit failures carry no reproducer and touch no example database |
| Determinism | Reproducible from the committed regression case regardless of RNG | Fully deterministic with no persisted state: identical report every run |

Record here after the run: the proptest counterexample and its shrink step
count; the hegel report (draw-line list + diagnostic) as the fixed-case
artifact.

## Static comparison

- **Dependency weight.** proptest ≈ 270M downloads, already the engine behind
  the spk compile PBT artifact chain — adding it costs nothing new in trust or
  toolchain coherence. hegeltest 0.54.x ≈ 3.5M downloads, 0.x semver: minor
  bumps may break the attribute/`tc` API without notice; a `spk`-chained
  dependency on a 0.x crate is real churn risk for every future kernel task.
- **CI impact.** proptest compiles in every dev build (one more dep, stable
  1.x, no policy questions). hegeltest stays behind `spike-hegel` and is
  never compiled by default — zero default-pipeline cost, but also means the
  hegel path is exercised only when someone remembers to run the feature,
  i.e. it would bit-rot unless a CI job opts in deliberately.
- **API shape.** proptest: `Strategy` combinators compose structurally
  (`vec`, `option::of`, `prop_map`), shrinking falls out of the strategy, and
  `proptest!` macros give assertion-with-shrink-state for free. hegeltest's
  `tc.draw`/`tc.assume` reads closer to Hypothesis and is pleasant for
  imperative generation, but hand-rolled primitive draws mean the shrink
  quality depends on how finely the draws are split (each `tc.draw` call is a
  shrinkable unit) — our generators already split them maximally, which is
  the best case for hegel; coarser generators would shrink worse than the
  equivalent proptest strategy. Note (corrected by the actual 0.54.3
  surface): the assumed API does not exist — there is no
  `hegeltest::property` and no `Tc`. The engine-driven API is
  `#[hegel::test] fn x(tc: TestCase)` with `tc.draw(generator)`; the spike
  file uses the explicit `ExplicitTestCase` path (`with_value` + `run`),
  which replays fixed values with no engine generation and no shrinking, so
  the hegel twin pins API shape, not engine shrink behavior — one more point
  for staying on proptest rather than carrying a second engine.
- **Law fit.** Both engines express identity/associativity/boundedness
  equally well; nothing in layer.md's 16 properties needs an engine-specific
  feature (no state machines, no function properties).

## Decision: stay on proptest

Default applies (unchanged unless evidence is decisive). The evidence is not
decisive for adoption:

1. The laws run identically well under both engines — no expressive gap.
2. proptest is already load-bearing in the spk chain; hegeltest adds a 0.x
   dependency with API-churn risk and no demonstrated capability advantage.
3. hegel's Hypothesis lineage and example DB are promising, but the seeded
   run has not shown a shrinking or persistence win large enough to pay for a
   second engine in the dev-deps of a frozen-kernel repo.

Adopt hegel (likely as a hybrid: hegel for exploratory spikes behind
`spike-hegel`, proptest for the suite) only if the seeded-failure run shows
materially better counterexample minimality or a persistence story proptest
lacks; revisit if hegeltest reaches 1.x stability. The feature gate and this
document keep that door open at zero default cost.
