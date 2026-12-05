Not clean: held by two faults of holes6 older than the merge (G2: Circular Pattern on a failed Hole row is lost 2 of 3 times, main 3 of 3; G1: the row's left-out copy said twice). F1 to F5 repaired; the merge keeps both sides; no loss of work; no wrong part or number.

# Review R, second replay: `holes6` at d809f865 (the repair 8b469dd5, then the merge of main 1e01e088)

Reviewer R (Claude subagent, Opus 5.5), read-only. Started 07:57 PST 2026-12-05.
Worktree /Users/edwardtan/git/solid-new/.worktrees/tester detached at d809f865, built (release,
offline, CARGO_BUILD_JOBS=6). For comparison, built in my private copy
(reviewR/mutant/src, every file touched before each build so that nothing stale is reused):
main at 1e01e088 (mutant/bin2/main-1e01e088/solid) and the holes6 side before the merge,
8b469dd5 (mutant/bin2/holes6-8b469dd5/solid). Every app was started hidden, with private data
and lock folders, on a copy in the scratch folder, and quit with `solid-remote N quit`; each
probe asserts by pgrep that its pid has gone. One probe run (merge2 on main, waiting on words
main does not say) was stopped by me; its app had already gone (checked by pid).
Probes: reviewR/probes (step2.py, step2e.py, f2.py, replay6.py, merge2.py, merge4.py,
merge5.py, merge6.py, mutants3.py, pngread.py). Logs: reviewR/logs/replay2/.

## Findings, worst first

No loss of work and no wrong part or number found: 27 seat parts and 8 side steps on the hidden
window, 5 F2 parts, 13 reopen-and-save checks with STEP read back, every length said against a
hand figure. F1 to F5 are repaired as ruled, and each repair taken out fails its cells. The
merge keeps both sides (part 5). Two faults of holes6, older than the merge (the same on
8b469dd5), were found by the merge's window checks:

1. **G2. Circular Pattern pressed soon after a failed Hole row is selected makes nothing.**
   2 of 3 presses on d809f865 and 2 of 3 on 8b469dd5 (main 1e01e088: 3 of 3 made). No row in
   the saved file; the status shows the engine's sentence "makes nothing: its copy, Hole copy
   2, lands in an opening of the part and removes nothing (...)": lower case, the copy named as
   before R4, and nothing to say the command did not run (patterns.rs:723-726 returns the
   source build's error message). Part 5, logs/replay2/merge6-*.log.
2. **G1. A settled pattern visit on a failed Hole row says the row's left-out copy twice**,
   with no stop between: "... Row 5 failed. 1 of 2 holes cut. Copy 2 lands ... (...) Row 5: 1
   of 2 holes cut. Copy 2 lands ... (...)" (the second from `report_combination_notices` with
   `change_notice`, which holds `copies_cut` for a failed row). main says "Row 5 and Circular
   Pattern 1 failed. Showing Row 5". Seen 5 of 5 times when the pattern was made.
3. Low, true but not all: a Mirror whose copy's line meets the shaft's axis 2 degrees from
   square is told only "begins inside the part, 0.009143164 mm below the round face along its
   axis"; moved out by that, it would be left out again for its angle.
4. Low: a copy turned 0.0005 degrees is named "The copy turned 0.001°" (three decimals); the
   lengths of the new sentences are written by the engine with nine decimals cut ("0.000001"),
   the closeness distance with nine decimals uncut ("0.000100000").

## 1. Each new sentence on the hidden window, against a hand figure

Shaft r 15 along Y, counterbore 8 x 2 over 4 x 6 seeded at (15,0,0) along X (probes/step2.py,
parts replay2/). The window's words, quoted; hand figure for D beside them.

| Part | Window | Hand D |
| --- | --- | --- |
| s2-lin-into (Linear along X, -1) | "Copy 2 begins inside the part, 1 mm below the round face along its axis: it is left out" | 1 in |
| s2-lin-above (+1) | "Copy 2 begins 1 mm above the round face along its axis: it is left out" | 1 out |
| s2-mir-off-axis (Mirror in x = 1) | "The mirrored copy begins inside the part, 2 mm below the round face along its axis: it is left out" | 2 in |
| s2-circ-offset-0.001 (Circular 4 about (0.001,0,0)) | 90 and 270: "meets the round face 0.001 mm off the seed's line"; 180: "begins inside the part, 0.002 mm below the round face along its axis" | off by e = 0.001; 180: 2e = 0.002 in |
| s2-circ-offset-1e-06 | 90/270: "0.000001 mm off the seed's line"; 180: "0.000002 mm below" | 1e-6; 2e-6 |
| s2-circ-offset-1e-09 | 4 of 4 cut, 27698.2 | under the 1e-8 tolerance: built, volume as hand (27698.200) |
| s2-lin-across (Linear along Z, 5) | "meets the round face 5 mm off the seed's line" | 5 |
| s2-cone-lin-axis (cone r 15 to 5 over 40, seed at r 10, Linear along Y 10) | "meets the cone at radius 7.647058824 mm (seed radius 10 mm)" | line (10+4u, 10+u) meets r = 7.5 - u/4 at u = -10/17: r = 7.647058824 |
| s2-ball-lin (ball r 15, Linear along Y 5) | "meets the round face 5 mm off the seed's line" | 5 |
| s2-round-over-0.01, -1e-6, keyway beside, copy over step | "...its ring crosses the edge of that face: it is left out" | (F4 ending now there) |

Every count and volume as before (logs/replay2/step2-branch.log): 4 of 4 on the cone and ball
about their axes, the rest 1 of n with one hole's volume (about 28130; hand 28130.301).

A D of 1e-6 is written "0.000001". It is not written by the window's number writer
(`show_number`, app/src/fields.rs: three decimals, which would write "0"); the engine writes it
(crates/engine/src/hole_copies.rs `words`, `mm`: nine decimals, trailing zeros cut). The
closeness sentence in the same status writes its distance with nine decimals not cut
("0.000100000 mm"): two writers of millimetres in one status (cosmetic).

## 2. One step to the side for each new sentence (probes/step2e.py)

| Part | Window | Hand |
| --- | --- | --- |
| Off the line and deeper: Circular 4 about (1,0,0) | 90/270: "meets the round face 1 mm off the seed's line"; 180: "begins inside the part, 2 mm below" | 90/270: off 1, and also 0.9666 in (sqrt(224) - 14); only the offset is said. Moving the axis 1 mm removes both: it is the one to act on. |
| A cone turned about an axis 0.001 off its own | 90/270: "0.001 mm off the seed's line"; 180: "meets the cone at radius 9.999882353 mm (seed radius 10 mm)" | 180: on the seed's meridian, 2e in radially; along its normal it meets the cone at r = 10 - 2e/4.25/4 = 9.999882353. True. |
| Seed at 45 deg on the shaft, Linear along Y 10 | 2 of 2, 27986.27 | 27986.267 |
| Seed at 45 deg, Circular 4 about the axis | 4 of 4, 27698.2 | 27698.200 |
| Seed at 45 deg, Linear along X 1 | "Copy 2 meets the round face 0.707106781 mm off the seed's line" | sin 45 = 0.707106781 |
| Shaft tilted 1 deg about X, Mirror in YZ (holds the tilted axis) | 2 of 2, 27986.27 | 27986.267 |
| Shaft tilted 1 deg about X, seed at (15, 5c, 5s), Mirror in XZ (tilted 1 deg from square) | "The mirrored copy meets the round face 0.174497484 mm off the seed's line" | 5 sin 2 deg = 0.174497484 (also 0.001015 out) |
| Shaft tilted 1 deg about Z, radial seed, Mirror in YZ (no longer holds the axis) | "The mirrored copy begins inside the part, 0.009143164 mm below the round face along its axis" | its line passes through the axis, 2 deg from square; meets the face at 15/cos 2 deg: 0.009143164 in. True; it does not say the copy also meets the face at another angle, so moving it out by that much leaves it out again (low: true but not all). |

No copy was built whose seat is not the seed's; every length said is the body's.

## 3. F2 to F5 replayed

- F2 (probes/f2.py, replay6): two copies 1e-4 apart on a radius of 100 (0.0000573 deg): "Copy 2 is
  0.000100000 mm from copy 1, closer than two bores can be told apart: it is left out". Gone.
  A copy turned 0.001 deg on a radius of 5 (chord 8.7e-5): "The copy turned 0.001° is
  0.000087266 mm from copy 1 ...". 0.0004 deg: "Copy 2 is 0.000034907 mm ...". 0.0005 deg:
  "The copy turned 0.001° is 0.000043633 mm ..." (the angle rounded up by `show_number` to three
  decimals; low). A whole turn cannot be written in a document: a pattern angle over 360 is
  refused at open ("must be greater than 0 and at most 360 degrees"), so "Copy N" at 360 is
  held by the app test only (`circular_copy_whose_written_angle_is_a_full_turn_has_a_number`).
- F3: three-points-one-off on the window: "At copy 1, the hole at point 3 lands off the part and
  removes nothing: move the sketch point onto the part. At copy 2, the hole at point 3 lands off
  the part and removes nothing: check the pattern's spacing, count or plane". Gone.
- F4: "...its ring crosses the edge of that face: it is left out". Gone.
- F5: the close cells of `the_volume_bound_and_measure...` assert the volume again
  (38400 - (5 pi 2.25 + extra), within 0.0005) and the count and words; `Table::product` asserts
  each generator's product and `finish(3738)` the whole. Put back wrong: part 4.

## 5. The merge with picks

Read: `git show d809f865` for app/src/combine.rs and app/src/selection.rs, and each file at
8b469dd5 and at 1e01e088; app/src/commands/repair.rs (main's `failure_text`, now with the
hole row's detail) and app/src/selection/words.rs.

- `failure_text` (repair.rs:71): holes6's detail ("Row 5 failed. 1 of 2 holes cut. ...") is
  kept and passed through main's `failure_with_repair`, so the plane and Use Pick orders are
  kept for every row. Nothing of either side dropped.
- `record_failure` (combine.rs:578): holes6's early return for the row's own hole failure,
  before main's `failure_with_repair` for a failure that does not name the feature. The
  failure text it returns already carries the repair order. Kept, not doubled.
- `gesture_status` (selection.rs): main's body (visit picks, properties row) with two holes6
  rules: a selected hole repeater outside a visit, with no face picked, says its failure alone
  (R1: once); a face picked on a body whose row is complete does not add the count. The row
  words of holes6's `selection_words` and main's `picked_status` are each said once.
- The app tests of both sides are there (909 by the engineer; my run, part 7).

On the window, the over-deep-pocket part (a failed Linear row: "1 of 2 holes cut"), on the
merged head, on main 1e01e088 and, where they differ, on 8b469dd5 (probes merge2.py,
merge4.py, merge6.py; tree colours read from the frame, at the row's left margin):

| Step | d809f865 | main 1e01e088 |
| --- | --- | --- |
| Row 5 selected | "Row 5 failed. 1 of 2 holes cut. Copy 2 lands in the opening bounded by the left of Pocket tool and removes nothing (...)", Row 5 blue | "Row 5 failed. makes nothing: its copy, Hole copy 2, lands ...", Row 5 blue |
| Circular Pattern pressed | Circular Pattern 1 made, lit blue | the same |
| left by Escape | nothing lit; status the new row's count ("Circular Pattern 1: 6 of 12 holes cut. At the copy turned 0°, the hole at point 2 of its seed row lands ...") | nothing lit; "Nothing selected" |
| left by another tool (Fillet, then Escape) | "Nothing selected", nothing lit | the same |
| left by a menu command (Top, then Measure) | Measure's "Pick the first point to measure"; Circular Pattern 1 lit | the same |
| Delete, then Cancel (Row 5 selected, Circular Pattern 1 built on it) | "Delete Row 5 and what is built on it: Circular Pattern 1?"; Row 5 blue, Circular Pattern 1 amber; Cancel: "Delete cancelled. Nothing was deleted", Row 5 blue, nothing deleted | the same |
| Row 5 pressed again after each | its words once, Row 5 blue | "Selected Row 5. makes nothing: ..." |
| Hole 3 and the top face of Block (shift), then Linear Pattern | "Row 5 repeats this feature. Insert before its seed or after Row 5"; Block and Hole 3 blue, nothing amber; nothing made | the same |
| Row 5 and the top face, then Linear Pattern | Linear Pattern 1 of Row 5 (X, 13, 3); it alone lit blue; the face is not used; Escape: nothing lit | the same |

The selection rules of picks hold on the merged head as on main. Two things that are not
the merge's (both seen the same on 8b469dd5, built before the merge):

- **G1. A settled pattern visit on a failed Hole row says the row's left-out copy twice.**
  merge5.py, twice, and merge6.py: "Circular Pattern 1: Row 5 repeated 5 times. Tick Whole
  body to copy the part. Row 5 failed. 1 of 2 holes cut. Copy 2 lands in the opening bounded
  by the left of Pocket tool and removes nothing (...) Row 5: 1 of 2 holes cut. Copy 2 lands in
  the opening bounded by the left of Pocket tool and removes nothing (...)". The second
  sentence is `report_combination_notices` (replies.rs:450) giving `change_notice`, which
  since holes6 holds the row's `copies_cut` for a failed row as well; no stop between the two.
  main says "... Row 5 and Circular Pattern 1 failed. Showing Row 5".
- **G2. Circular Pattern pressed soon after a failed Hole row is selected makes nothing, and
  the status shows the engine's sentence.** merge6.py, three presses each: d809f865 2 of 3,
  8b469dd5 2 of 3: no row made (the saved file has none), status "makes nothing: its copy,
  Hole copy 2, lands in an opening of the part and removes nothing (...)", lower case, the copy
  named as before R4, and nothing to say that the command did not run. The source stage of the
  pattern (patterns.rs:723-726) returns the build error's message. main made the row 3 of 3.

## 6. No loss of work (probes/replay6.py on d809f865; parts replay2-6/)

Each archived part copied, opened, its row selected, saved, the bytes compared; then STEP
exported from the command line and read back in the window.

| Part | Hand | Window | Count | Same bytes | STEP read back |
| --- | --- | --- | --- | --- | --- |
| three-deep | 63396.814 | 63396.814 | 8 of 8 | yes | 63396.814 |
| through-stepped | 71497.345 | 71497.345 | 2 of 3 | yes | 71497.345 |
| round-face-circular4 | 27564.698 | 27564.7 | 2 of 4 | yes | 27564.7 |
| three-points-one-off | 22994.690 | 22994.69 | 4 of 6 | yes | 22994.69 |
| cbore-overlap-5 | 17768.487 | 17768.487 | 2 of 2 | yes | 17768.487 |
| seat-over-fillet | 17813.252 | 17813.252 | failed, 1 of 2 | yes | 17813.252 |
| multi-3-14 | 22743.363 | 22743.363 | 5 of 6 | yes | 22743.363 |
| partial-author (Fillet) | 22277.788 | 22277.788 | - | yes | 22277.788 |
| roundseat-cbore-circ4 | 27698.200 | 27698.2 | 4 of 4 | yes | 27698.2 |
| roundseat-cbore-liny | 27986.267 | 27986.27 | 2 of 2 | yes | 27986.27 |
| roundseat-csink-circ4 | 27861.359 | 27861 | 4 of 4 | yes | 27861 |
| close-r5-1e-4-lin | 8992146.018 | 8992146.02 | 1 of 2 | yes | 8992146.02 |
| close-r5-1e-4-circ | 8992146.018 | 8992146.02 | 1 of 2 ("Copy 2 is ...") | yes | 8992146.02 |

No loss of work found.

## 4. The repairs put back, each alone (probes/mutants3.py; private copy of d809f865)

| Repair taken out (edit) | What failed |
| --- | --- |
| F1, one sentence for every copy met differently (round_seat.rs: `if true { SeatOn::OtherAngle }` before the measured reasons) | review_r::seats_on_surfaces_of_revolution: 22 of 54 cells (the engineer: 22 of 54) |
| F1, "inside the part" words alone (bindings.rs: the `InsideRound` arm never taken) | 8 of 54 cells (Into, MirrorBeside, AroundOffset(3) and (6) at 180, plain and sink) |
| F2, "Copy N" for a written 0 or 360 (patterns.rs: `if false`) | app: circular_copy_whose_written_angle_is_zero_has_a_number, ..._is_a_full_turn_has_a_number (53 others of patterns:: pass) |
| F3, the advice by the old test (`own_sketch_point: !repeated && !layout.points.is_empty()`) | the "three sketch points, one off the part, Linear 14 x 2" cell, 1 of 1 |
| F4, the round-edge sentence without its ending | 2 of 54 cells (OverEdge, plain and sink) |
| F5, a close cell's hand figure off by 0.001 mm3 | the_volume_bound_and_measure...: 6 of 9 cells (the two close spacings by three seats) |
| F5, a generator that skips the first member of its list (`&CASES[1..]`) | repeated_drill_table: "round stock: generated 36 of 39 cells", "whole table: generated 3735 of 3738 cells" (reported as "2 of 3735 cells failed") |

Every repair taken out fails something. The F1, F3, F4 and F5 hand-figure faults were run with
the test filtered to the tests that hold them (the whole table was not rerun for each); the
F5 generator fault ran the whole table.

## Probes not run, and why

- The whole table was not rerun under each repair taken out (F1, F1b, F3, F4, F5's figure): the
  tests that hold them were run alone, to keep to the hour; F5's generator fault ran it whole.
- G1 and G2 were not looked for on 606b71a8 (no build of it kept); they are the same on
  8b469dd5, built before the merge.
- Offsets near the 1e-8 tolerance (between 1e-9, built, and 1e-6, left out) were not built.
- A cone's side under a Mirror, and a ball under a turned or tilted pattern, beyond step 2's
  parts, were not built.
- The Delete question was reached with Row 5 selected and Circular Pattern 1 built on it; a
  Delete pressed inside an open Circular Pattern on d809f865 removed only the new row, with no
  question, so there was no Cancel to press there; that step was not tried on main.
- Nothing was judged on a visible GPU window; tree colours were read from the hidden window's
  frames.

## 7. The runs, once, on d809f865 (release, offline, CARGO_BUILD_JOBS=6; the machine shared)

- Engine: 442 passed, 0 failed (858 s user CPU; logs/replay2/test-engine.log).
- hole_copies: 27 passed, 0 failed, the table's 3,738 cells included (1,121 s user CPU).
- patterns 30, holes_from_planes 19, review_h_grid 2, sketch_holes 12: all pass.
- The app's whole crate: 902 + 2 + 5 = 909 passed, 0 failed, 3 ignored (2,082 s user CPU).
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded", exit 0.
- `tools/gate/demos.sh`: "demos: 34 passed, 0 did not", exit 0.

Ended Sat Dec  5 08:47:00 PST 2026.
