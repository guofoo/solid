# sweepdoubt1, round 3: main in, both doubts kept (message to the same engineer), 2026-12-19 (decision N-588)

Round 2 is in, whole (`35ad3cdb`): D keeps the correction and puts a
floor under the doubt of each arc's tangent crossings; 3,972 cells on
each of three routes and 288 thin bars hold the estimate and one
written step; no mesh, count, later pick, saved byte or tracked digit
moves. I recounted `round2_summary.tsv` (option d: none outside the
estimate, none outside one step, 642 written changes) and your logs
(engine 481, model 927 and 4 ignored, guards 43, 39 volumes).

It cannot be given to its reviewer as it is: **`main` moved under it
and the two no longer merge.** `git merge-tree` of `main` (`648009d1`)
with `35ad3cdb` conflicts in seven places, three in
`crates/engine/src/digits.rs` and four in
`crates/engine/src/mesh_engine.rs`. A conflict with substance goes to
the engineer who wrote one side, with the other side described.

## The other side

`aboutdigits1` was merged into `main` at 16:16 today (`ba2b65b1`),
after your base (`68e7360d`). It carries the doubt of a Fillet or
Chamfer built of triangles (N-412), in the same places your round 2
uses:

- `crates/engine/src/finish_spread.rs`: `FinishSpread { volume, area,
  span }`, measured while the stock's and the result's triangles both
  exist, kept on the evaluation and never in the document; `key()`
  gives `[u64; 5]`.
- `Facets` (in `digits.rs`) has `finish: FinishSpread` and `sag: P3`
  where yours has `tangent: TangentError`.
- The volume's doubt **adds** it: `a.2 + b.2 + self.walls.spread +
  self.finish.volume` (`digits.rs:118` on `main`); yours takes the
  larger: `(a.2 + b.2 + self.walls.spread).max(self.tangent.volume)`.
- The area's error adds `facets.finish.area` (`:356`); yours takes
  `facets.area_size.max(facets.tangent.area)`. The size adds
  `facets.finish.span[i]` (`:344`).
- In `mesh_engine.rs` the picks carry `spread: FinishSpread` where
  yours carry `tangent`; the mesh cache's key ends in
  `picks.spread.key()` (`[u64; 5]`, `:207`) where yours ends in the
  three bits of the tangent error; and `f.finish = picks.spread` is
  set where you set `facets.tangent`.

## What is asked

1. **Merge `main` into `sweepdoubt1`** (a merge commit, nothing
   rebased) and resolve the seven places so that **both doubts are
   kept**: the fields, the picks, both in the cache's key (identical
   triangles with a different finish spread or a different tangent
   error are different entries), both set on the facets.
2. **How the two combine is decided by a table, not by me.** The
   finish spread is a cause of its own and is added on `main`; your
   floor is under the Sweep's own facets. A bent Sweep with a later
   Fillet or Chamfer of triangles has both. Add that group to your
   table, from lists: your short arcs and chains (a selection that
   keeps every radius, angle and section) with a later Chamfer and a
   later Fillet of triangles at two sizes, on the three routes. The
   gates are the round's: every cell within its estimate and within
   one written step, volume, area and centre, against your hand
   figures (the section integral less the finish by hand). Report the
   forms you tried and the counts for each, as you did for A to D.
3. **Everything round 2 held, held again on the merged head:** the
   3,972 cells a route, the 288 thin bars, the 474 counts, the 577
   later rows, the 572 saved byte sequences, the tracked readings and
   the fixture readings, v0.10's 700 and 826.
4. **And what `main` held:** `aboutdigits1`'s own tests are in the
   engine's and the model's crates and must stay green; a measure of
   a body with a triangle finish and no Sweep is written as on `main`,
   digit for digit (take a sample of its tests' documents and compare
   before and after).
5. The two short-arc tests red with your repair out of the merged
   head: panic lines. The changelog: your entry as it is, placed where
   the merge puts it; no line of `main`'s lost (count them).

Do not stop on what the table shows: if no form holds every cell,
report the best one, its misses by name, and commit it.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a
time: the engine's whole crate; the model's test binaries that read a
measure of a Sweep or of a triangle finish (list them in the report;
`sweep_measures` and `exact_profiles` among them); the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`. **Not the model's whole crate this round:**
you ran it two hours ago on your head, four such runs at once
overloaded the machine today, and the trial's whole run has it.

## Rules

Your sandbox is as before: builds, test binaries, the volume gate and
commits; no app window, no demo script, no process listing. Commits on
`sweepdoubt1`; nothing under `vendor/`, `app/`, `docs/`, `tools/` or
`demos/` except what the merge brings from `main`, unchanged. `patch`
in this shell fetches from the network: `git apply` or
`/usr/bin/patch`. Nothing is pushed. `sweepfaces1` stage 2 stays
paused.

## Hand back

`report8.md` in your folder and as your last message: the merge
commit and how each of the seven places was resolved; the table of
the new group with the forms tried; item 3's counts; item 4's sample;
the take-out; `git diff --stat 35ad3cdb HEAD -- crates CHANGELOG.md`
against what `main` brought; the runs with exit, passed, failed,
ignored, seconds; times from `date`; every probe not run.
