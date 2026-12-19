# loftmatch1, stage 2: the joining. The brief, 2026-12-18 (decision N-467)

For the engineer who made the stage 1 measurement, in the same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, branch `loftmatch1`,
brought up to `main`; this brief and your stage 1 report are in it under
`docs/notes/2026-12-18/`). The rules of stage 1 stand. This stage changes
source and commits.

## What was ruled (N-467)

Your measurement found three faults. Two are one fault of the joining and
are repaired now; the third (the doubt's own arithmetic on a Loft's sides)
is a piece of its own, later, because another branch in review is changing
`crates/engine/src/digits.rs` and `display.rs`. **Do not touch those two
files.**

**The law: one Loft, one solid.** The Loft a person sees before the exact
answer, the Loft that stays when no exact answer comes, and the exact Loft
are the same solid wherever two of them exist; and two straight-sided
outlines with the same number of corners are joined corner to corner.

(a) Two neighbouring sections whose outlines are closed chains of straight
    lines with the same number of corners n (a rectangle counts as four
    lines; a corner is a real corner, not a point on a straight run):
    corner i of the first is joined to corner i+k of the second, both
    counter-clockwise in the common frame. k is the shift of least turn:
    the one that makes the sum of the squared distances between joined
    corners smallest, taken with the two centroids brought together (so
    moving a section off centre never changes the joining).
(b) A tie between two shifts (a square turned by exactly 45 degrees): the
    counter-clockwise one, by a rule written down in one place and held by
    a test. Say in the hand-back how wide the band is in which rounding
    could choose either way.
(c) Each pair of joined sides is sampled along the side, whole side to
    whole side, not at fractions of the whole perimeter.
(d) Three or more sections: pair by pair, the shift of each pair chosen
    against the section before it.
(e) Every other pair (an arc in either outline, or different numbers of
    corners) keeps today's rule: the seam right of the centroid and
    fractions of the perimeter. Circles and circle-to-lines Lofts do not
    move.

Not chosen: (B), a wider doubt (it needs the other solid's volume, and
with that known the joining is cheaper and the picture is right too); your
(C)'s second half now (Simpson's figure as the shown value, creases at
middle sections treated as sharp): that is the later piece.

## Measure first, then commit

Build the rule, then make your stage 1 table again with it, in your
folder, before committing any source. **Go on without asking when all six
hold; if one does not, stop, commit nothing, and hand back the table:**

1. Every row that has an exact body: the approximate solid's volume
   equals the exact volume to 1e-6 of it for straight outlines, and no
   worse than today for circles; the largest distance between the two
   surfaces is under 1e-6 mm for straight outlines.
2. Every turned-square row, centred and off centre, at 1, 5, 10, 20, 30
   and 44 degrees: the mesh's own solid is 7500 (2 + cos t) to 1e-6 of
   it. At 45 degrees the same figure, with the joining rule (b) names.
   At 0 and 90 degrees a prism, as today.
3. The three-section rows: three turned squares and three rectangles
   equal your hand figures pair by pair.
4. Your 1700 grid cells agree both ways as before, and the counts that
   `crates/model/tests/loft_grids.rs` asserts are unchanged.
5. The ten tracked Loft files build to the same volumes as before, and
   `tools/gate/volumes.sh` says 39 as recorded.
6. Every test that exists today passes unchanged: the unit tests in
   `crates/engine/src/sections.rs`, `crates/engine/tests/loft_frames.rs`,
   `loft_names.rs`, the model's `loftnames`, `loftsides`, `loftcopies`.
   If one of them asserts today's joining for a straight pair, that is a
   stop, not an edit.

For every row also write down the shown value and the shown doubt and
whether the doubt holds the true figure. Rows where it does not are not
yours to repair in this stage: list them, with the cause, for the next
piece.

## Then

- The joining in `crates/engine/src/sections.rs`, in a commit of its own.
  Nothing under `vendor/`; nothing in `exact/recipe/loft.rs` unless the
  table shows the two cannot agree otherwise (then stop and say so).
- Tests, in a commit of their own, built from the lists that define the
  class (pairs of outlines by turn, by offset, by proportion; two and
  three sections), each cell asserting on what was built: the volume
  against the hand figure, the place of a side crease (corner to corner),
  and, where an exact body exists, the two builds against each other.
  The reviewer's case (a 30 mm square to the same square turned 20
  degrees) is one of the cells.
- The take-out: with the joining put back to today's, the tests fail on
  content. Show the panic lines.
- The changelog's piece, last: what changes for a person (a Loft between
  turned straight outlines joins corner to corner; the picture no longer
  moves when the exact body of a Loft between rectangles of different
  proportions arrives); that a saved part with a turned straight Loft
  opens with the new shape, with no word in the window; and under "Still
  open": outlines with arcs keep the old joining, and the rows where the
  shown doubt still does not hold the part.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release.
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- the model's Loft tests:
  `cargo test --release --offline -p solid-model --test loft_grids --test loftnames --test loftsides --test loftcopies --test sweep_loft_draft`,
  and the two corpus tests:
  `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes`
- `tools/gate/volumes.sh`
- the app's guards, which read the engine's test folder:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::`
- The model's whole crate, the app's whole crate and the demos on the
  merged tree are the architect's, on another machine.

## Hand back

Your last message is the report. First lines: whether the six conditions
held. Then the table's summary (the whole of it in your folder); what
changed by file and commit; the tests and what was red before; the
take-out; the rows where the doubt does not hold; the runs (exit, passed,
failed, ignored, seconds); **what you did not run**; `git status --short`
(empty) and `git log --oneline main..loftmatch1`. Times from `date`.
