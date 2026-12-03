Your seven items are what was asked, and you kept the order and said what you cut. Thank
you. One step is left, and it is the merge round, because another version landed in the
files you share while you worked. Two questions come with it.

`git merge main` on `sketchhabits`. What landed, so that you can resolve each conflict with
both sides' intent:

- **v0.31 "Hole positions"** (decision N-080): a Hole can take its positions from the
  free-standing points of a sketch. In the files you share: a **Point** tool in the sketch
  (`app/src/sketch_tools.rs`, `sketch_tools/relations.rs`, `sketch_ui.rs`, two button lines
  in `layout.rs`), "Edit points" and "Sketch points" on a Hole's panel (`actions.rs`,
  `commands.rs`, `fields.rs`, `refresh.rs`, `finish/hole_points.rs`), dimensions from a
  point to an edge (`dimensions.rs`), the model's `document/sketch.rs` (`sketch_add_point`,
  `sketch_remove_points`, `sketch_hole_points`) and `file.rs` (**file version 30**; yours is
  31 and stays 31, on top of it). Its tests: `crates/model/tests/sketch_holes.rs`,
  `many_holes.rs`, `demos/v0.31.sh`. Your rules meet its tool in three places, and all
  must hold together: a Point clicked on the origin gets your Coincident relation; where a
  free-standing point and a curve are both under the pointer the point is picked; a Sketch
  Row or Ring whose picked items include a free-standing point either repeats the point
  (then each copy is a hole position, which a designer would like for a bolt circle) or
  refuses in your words: do the first if it is thin, and say which you did.
- **The repairs for review E**: a test `tests::clocks` fails when a test waits on a deadline
  in literal seconds (use `GATE_WAIT`); a test that runs itself in a child process fails
  when the child ran no test; a sketch is shown while its feature has failed; the panel's
  readouts are taller (`layout.rs`).
- **A table of volumes** (decision N-085): `tools/gate/volumes.sh` rebuilds every sample,
  fixture and by-hand part and compares with `tools/gate/volumes.txt`. Run it after the
  merge. Several of those parts open "with a note: Sketch N was adjusted to meet its
  dimensions": if your change to snaps or rows alters how an older sketch opens, a line
  will differ, and you explain it. Do not write the table anew.
- **The changelog**: `main` now has `## v0.31 "Hole positions"` at the top and below it
  `## v0.30.7: the repairs for review E`. Your bullets move to a new heading at the very
  top, above v0.31: `## v0.31.1: the repairs for the fourth by-hand session (2026-12-02)`
  (create it if it is not there; another engineer may have created it: then add yours).

No test of either side is deleted, weakened or ignored. If two cannot both be true, stop
and tell me which.

**Two questions, to answer in the hand-back:**

1. You changed seven demo scripts (v0.3, v0.4, v0.5, v0.7, v0.8, v0.10, v0.15). The demo
   scripts are the regression net. For each: what line changed, why the old line no longer
   holds, and that the script still checks what it checked before (nothing removed, no
   expected value loosened). If one of them changed because a person's steps changed (an
   extra click, a field that is gone), say what a person now does differently: I must
   decide whether that is wanted.
2. "Legacy pattern migration was left out": what does a person see who opens an older file
   with a Sketch Row and selects one of its copies? If the answer is "no Count and Spacing,
   and no word why", add the word.

The rules are the ones of your brief. Then, on a release build: `demos/v0.25.sh`,
`demos/v0.30.sh` and `demos/v0.31.sh` three times each, every other `demos/*.sh` once,
`cargo test --release --offline --no-fail-fast`, the model's tests once more with
`SOLID_SKETCH_COMPARE=1`, and `tools/gate/volumes.sh`. Commit on `sketchhabits`. Hand back
in at most 250 words, as your last message and in `report-merge.md` in your report folder,
leading with "Can this be merged: Yes" or "No".
