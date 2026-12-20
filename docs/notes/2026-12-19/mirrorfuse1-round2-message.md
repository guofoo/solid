# mirrorfuse1, round 2: one owed test, then law M on a branch of its own (message to the mirrored-copy engineer), 2026-12-19 (decision N-579)

Round 1 is taken whole on its tables: 1,200 untrue failures build at
the hand place, 2,520 marked failures name the removed repeat, no right
state, unmarked sentence or saved byte changed. I recounted
`stage2_footprint.tsv` and `stage2_click.tsv`: your three rows of
outcomes are what the tables hold. `mirrorfuse1` (`2ba7cfc8`) goes to a
fresh reviewer when part 1 below is on it. Two parts, in this order.

## Part 1, on `mirrorfuse1`: the arm no test holds

The second reader of `mirrorframe1` (review CN, clean) took descents of
the copy's path out one at a time. `Holes` and `HoleToNext` each went
red. This one stayed green:

    crates/engine/src/names/frames.rs:230
        Self::SketchHoles(holes) => todo.push((&holes.stock, path, None)),

Its reading: the history lowers sketch holes to `Holes` before the
frames are asked, so nothing reaches the arm. I have not checked that.
A line no test holds is not done (N-103).

- If a recipe can reach the arm: a unit test beside
  `copy_path_before_hole_to_next_resolves_its_depth` (line 294) that
  fails with the arm out, and one row of `copy_frames` built through
  the model if a document can make that recipe.
- If nothing can reach it: say why, with the line that makes the
  recipe, and take the arm out so that the kind falls where the others
  without a path fall. Show that no state of the class's tables moves.
- One commit on `mirrorfuse1`. Runs, four threads: the engine's whole
  crate; `cargo test --release --offline -p solid-model --test copy_frames`;
  the seven guards if a file under `crates/engine/tests` or
  `crates/model/tests` changed. Write part 1 of `report7.md` (the
  commit, the take-out's panic line or the proof of no reach, the runs)
  **before** you start part 2: I build the review's trial from that
  commit while you go on.

## Part 2, on a new branch `fuseplace1` from part 1's head: law M

Ruled from your table (decision N-579). Your option letters collide
with laws we have (law F of N-510, law G of the Sweep), so the rule has
its own name.

**Law M, a row made on a face that copies of one repeat have joined:**

- **(m1)** Where exactly one contributor's own face holds the place
  picked, the row is stored with that copy's mark and travels with it
  (your G; the mark and file version of `mirrorframe1`, nothing new in
  the file).
- **(m2)** Where several contributors hold the place picked, the pick
  names no copy. The row is stored with no mark and with the place
  picked, and stays at that place on the plane.
- **(m3)** A row stored with its place picked fails when that place is
  not on the face its name resolves to, within the 0.00001 mm of your
  table (your F). The test is of the place picked, never of the
  sketch's outline: a sketch may rightly reach past its face. The
  sentence is true and in the voice of the ones beside it, on the
  pattern of "Sketch 4: its place on the end of Extrude 3 is no longer
  on that face. Pick a flat face."; rows that wait for it say so as
  they do for "is gone". Give me the sentences word for word.
- **(m4)** A document that stores no place picked (every file saved by
  `main`, by `mirrorframe1` or by `mirrorfuse1`) opens, builds and
  saves as it does on `mirrorfuse1`'s head, byte for byte (law F of
  N-510). Only a new support made on a joined face by an unmarked pick
  stores the place; a file that holds one needs the next file version.

Not built: a person's choice of copy for a pick several copies cover
(it needs a window; N-554 (c) stands), and any move of a row to
another copy because a face is found at the old place.

**Gates, applied by a script you keep, over the class's 34,760 states,
the 1,345 tracked parts and the three demo fixtures** (a body agrees
when the volume changed and the centroid of the changed material agree
to 1e-6; a sentence agrees word for word):

1. Every state your table has as `right` (18,030) or `true` (9,520)
   before is the same after, body and sentences.
2. Every document saved by `main` and by `mirrorfuse1`'s head (the
   34,760 snapshots of each, the 1,348 inputs) opens, builds and saves
   the same bytes as on `mirrorfuse1`'s head.
3. Every other state ends as the `combined` column of
   `stage2_click.tsv` says: 654 wrong to right and 696 untrue to right
   by (m1); 3,520 wrong to a true failure by (m1) or (m3); 1,800 wrong
   and 540 untrue as they are. A state that ends otherwise is listed
   with its recipe. It is not a stop unless gate 1 or 2 breaks.

**Stop and report** if a right state, a true failure's sentence or a
byte of a file saved by an older build changes, or if (m3) cannot be
told from the stored place alone.

The 1,800 that stay are in the record as they are: 960 where the angle
changes and the place picked is still on the joined face, 840 where
the copy meant is deleted or suppressed and a face is still under the
place. By (m2) each is at its place; by the hand table the copy meant
went elsewhere or is gone. The changelog says that in plain words, with
your example of the six bosses, under still open.

- **Tests:** the table test of `copy_frames/joined.rs` extended from
  the class's lists to (m1), (m2), (m3), on real documents, asserting
  on what was built and on the saved file; one test that a file with
  a stored place round-trips and that an older file is byte for byte.
  Each of (m1) and (m3) taken out turns named tests red: show the
  panic lines.
- **Commits** on `fuseplace1`: (m1) alone first with its counts, then
  the stored place with (m2) and (m3), then the tests, then the
  changelog (the still-open line rewritten; one paragraph on what a
  pick on joined copies now does).
- **Runs,** release, offline, four threads, one at a time, your own
  programs at four threads too: the engine's whole crate; the model's
  whole crate (`--no-fail-fast`); the seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
  `-p solid -- patterns::`; `tools/gate/volumes.sh`. One test of the
  model's crate, `exact_profiles`' resized pillow blocks, times out on
  a busy machine on `main` too, as you met (`exactload1`, in work): if
  it is red, rerun that binary alone and report both.

## Hand back

`report7.md` in your folder and as your last message: part 1 as above;
for part 2 the commits, the three gates' counts from your script, the
sentences word for word, the take-outs, the file version and what a
build that does not know it says on opening such a file, the runs with
exit, passed, failed, ignored and seconds, times from `date`, what you
did not run.
