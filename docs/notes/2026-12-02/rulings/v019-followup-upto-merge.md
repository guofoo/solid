Your Up to Next is what was asked: the end found in the gap along the tool's own profile,
round faces by formula, the oil hole following its boss. Thank you. One step is left, and it
is the merge round, because another version landed while you worked.

`git merge main` on `upto`. Git reports one textual conflict (`crates/engine/src/bindings.rs`,
where you changed `self.prepare(solid, hints, build)` to take `stop`), but the tree does not
compile after it: `main` has gained new callers of functions whose signatures you changed
(four errors in `solid-engine`: "this method takes 4 arguments but 3 arguments were
supplied", and a closure that is `FnMut` where you expect `Fn`). What landed, so that you
can resolve it with each side's intent:

- **v0.31 "Hole positions"** (decision N-080): a Hole can take its positions from the
  free-standing points of a sketch. In `crates/engine/src/bindings.rs` each hole of such a
  sketch is named by its point (`sketch_hole_points`, `hole_instances`), right after
  `prepare`; in `exact/recipe.rs` and `exact/names.rs` named holes up to 32 get a cutter
  each and more than 32 are cut in exact groups of 32, one after another; a new
  `hole_shape.rs`; the model's `sketch_holes.rs`; file version 30. Its tests:
  `crates/model/tests/sketch_holes.rs`, `many_holes.rs`, `demos/v0.31.sh`.
- **The repairs for review E**: when the kernel cannot join a feature's copies into one
  cutter, the exact build combines the part with each copy in turn (`exact.rs`,
  `exact/recipe.rs`, `combination.rs`, `mesh_engine.rs`); "pieces that do not touch" is said
  only when the result has more pieces than the stock had; a pattern's step below
  0.000001 mm is refused; a test `tests::clocks` fails when a test waits on a deadline in
  literal seconds; a test that runs itself in a child process fails when the child ran no
  test.
- **A table of volumes** (decision N-085): `tools/gate/volumes.sh` rebuilds every sample,
  fixture and by-hand part (they are in `tools/gate/parts/`) and compares with
  `tools/gate/volumes.txt`. Run it after the merge. Every line that differs is explained in
  your hand-back: a body that was exact keeps its numbers. Do not write the table anew.
- **The changelog**: `main` now has `## v0.31 "Hole positions"` at the top and below it
  `## v0.30.7: the repairs for review E`. Your bullets move to a new heading at the very
  top, above v0.31: `## v0.31.1: the repairs for the fourth by-hand session (2026-12-02)`
  (create it if it is not there).

No test of either side is deleted, weakened or ignored. If two cannot both be true, stop
and tell me which. A Hole at sketch points on a plane above the part, and Up to Next from a
plane above the part, now both exist: say in one line whether they agree on where the part
is first met.

The rules are the ones of the last message. Then, on a release build: `demos/v0.23.sh` and
`demos/v0.31.sh` three times each, every other `demos/*.sh` once,
`cargo test --release --offline --no-fail-fast`, and `tools/gate/volumes.sh`. Commit on
`upto`. Hand back in at most 150 words, as your last message and in `report-upto-merge.md`
in your report folder, leading with "Can this be merged: Yes" or "No", with how you
resolved it and the lines of the table that differ.
