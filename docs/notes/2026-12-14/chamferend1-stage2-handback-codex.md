# chamferend1, stage 2: hand-back of the engineer (Codex, gpt-6.3-astra, session 01a2732f), 2026-12-14 04:04

Saved by the architect from the engineer's last message, unchanged; its detail file follows.

## Last message

**Stage 2 complete on `chamferend1`.** The Chamfer now reaches the curved wall on the exact solid. All requested final runs passed.

### Corpus before the repair

Both runs opened 1,271 tracked files. There were 465 without root bodies and 829 final body answers, comprising 698 exact, 45 approximate and 86 failed.

**No body changed.** Every volume, approximation reason and failure message matched. All 39 gate bodies matched their record.

Each run recorded 356 pole insertions.

| Surface | Insertions | Near duplicates |
|---|---:|---:|
| Plane | 0 | 0 |
| Cylinder | 0 | 0 |
| Cone | 2 | 0 |
| Sphere | 354 | 0 |
| Torus | 0 | 0 |
| Spline | 0 | 0 |

Every insertion spanned at least half a period.

### Repair and regression tests

`vendor/csg_brep_model/src/tess.rs:225–227` adds two explanation lines and an early return for `is_flat(surface)`.

Without the repair, the facade bevel test lost two of twelve boundary edges. Excluding cones too made the offset-cone test produce 965.138136 mm³ against 1233.378291 by hand. Both tests passed with the plane exclusion alone.

The original Chamfer now removes 22.625482 mm³ against 22.625459 by hand. Nine faces, no cap, bevel area 64.007633 mm².

Of 114 cells, exact results rose from 84 to 90 and misses fell from 29 to 23. Removing the repair reproduced all six misses. The remaining 23 belong to the faceted revolved circle. No other record changed. `tools/gate/volumes.txt` is byte-identical to `main`.

### Runs

Times are real/user/sys seconds.

| Run | Passed | Seconds |
|---|---:|---:|
| Corpus before | 829 bodies | 1221.32/3171.45/26.02 |
| Corpus switched | 829 bodies | 2075.24/3736.78/33.23 |
| Facade | 38 | 2134.45/4328.36/8.72 |
| Engine | 459 | 370.94/639.10/34.66 |
| Model | 878 | 4243.20/5609.21/63.39 |
| Volumes | 39 | 110.78/293.41/2.64 |
| Selected app tests | 82 | 5294.49/11391.33/84.23 |
| Demos | 34 | 1207.22/697.61/84.92 |

Ten facade and four model tests were ignored. Whole app and separate kernel suite not run.

Commits `5e140fd4` facade, `6a0da77e` model, `cb2d6f07` changelog and head. Tree clean. Private target removed. Nothing of mine running.

[Detailed report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferend1/chamferend1-stage2-detail.txt>) · [Private probes](</private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferend1/stage2-probes.diff>)

## Detail

```
chamferend1, stage 2
N-319. Keep the solid's bevel at a conical Loft or a revolved arc.

Scope and order

Started on f0a4e69e19756b4233d7e4d62872ed0b3093b2a5. Merged main into chamferend1 at 561c5920ca9d7b663c42d6e2c162861294fdd8f2 and read N-319. The only shipping change is three lines at vendor/csg_brep_model/src/tess.rs:225-227 in Tess::loop_points. No change under vendor/csg_brep. No wider exclusion.

1. Whole corpus before the shipping change

The private copy in two/tree was a git archive of 561c5920, with its own target and the platform link beside it. I checked git ls-files '*.solid' against the original list. They matched. All files were opened independently. The probe took all root bodies as the volumes test does, including those with failed builds. It submitted each document's tagged recipes together to a new DisplayWorker, accepted only the final reply for each root, and waited for worker events up to tools/gate/hang-seconds. Four processing threads, one test run at a time. The reported CPU time includes all its threads. There was no reuse across documents or runs. A reported failure has words and no volume. Opening notes were compared separately. No timeout entries were hidden.

The baseline and the plane switch used the same binary. Instrumentation logged each time the collapsed branch would insert a point, after the existing vertex, parameter and geometric checks. SKIP_PLANE skipped that insertion on is_flat(surface) alone. The production change avoids even looking for poles on planes. Every count is per execution of that branch, including repeated tessellations in one build, rather than per distinct geometric vertex. Both runs finished before changing the worktree sources.

1,271 documents opened in each run. 465 had no root body. The other 806 gave 829 final answers, 698 exact, 45 approximate with reason, 86 failed with words. There were three opening notes. The 39 gate bodies in 37 files are included once in each run. They comprise 36 exact, two approximate and one failure. Those rows match the gate table line for line. The full sorted replies including volume to six decimal places, area to four, and exact topology counts were identical. The lists of paths and root counts and the three notes were also identical. List of changed bodies is empty. No tracked figure needs a new hand check. No pre-existing fixture needs rerecording.

Every insertion was off a plane. In each build of the entire corpus there were 356, with 354 sphere and two cone. Plane, cylinder, torus and spline each had zero. None of the other surface kinds fired. I checked both parameter components for every firing. Both cone pairs spanned 1 in v. Sphere pairs spanned 1 in u (102), about 0.907603 (244), or 0.5 (8). Of the 244 pairs, 16 also occupy the full available domain on a trimmed surface. Every pair is a pole spanning at least half a turn to rounding. None is closer than 1e-6. The complete sets of printed parameters were identical. No evidence here supports changing the other surfaces.

Evidence beside this report

stage2-probes.diff contains the switch and allparts test, relative to the merged base. The input list is two/files. two/compare.sh ran the probe. two/original.txt and two/plane.txt are raw. two/original-bodies.txt and two/plane-bodies.txt have all replies. The companion -paths, -notes, -gate and -hits files have the document counts, notes, gate rows and individual parameter pairs. The gate comparison uses the 39 lines below the header, with the full file compared to main separately. two/count.py and two/results.py check these.

2. Facade and negative tests

A plane's two coordinates are distances. Two ends of adjacent trims at a shared vertex within the collapse tolerance can give slightly different coordinates on a plane. There is no period to restore. Return the single corner already emitted, before looping over the saved ends. A genuine pole may join two widely separated parameters. All earlier handling of explicit collapsed trim edges and all checks on triangles and missing constraints remain.

The new facade test in vendor/csg_brep_model/tests/corners.rs cuts a two-circle Loft from an extrusion. It finds the right top front edge by midpoint and applies ops::chamfer. It checks the nine exact faces, the single +X end, the area of the bevel against the hand value and the triangles of that face against its area. No triangle lies in a cap at x=4.75. The other test offsets a radius 10, height 20 cone inward 1 mm. The base rises by 1, the apex moves down by sqrt(5) and the new radius is half the height. Both the exact volume and the signed mesh volume are checked against pi times the cube of that height divided by 12.

The first private drafts set mesh checks too tight for the sampling requested. At the 0.05 mm display chord the bevel triangles give 64.014006701 vs exact 64.007633119 mm². At the default 0.02 mm cone chord, mesh 1231.467329 vs hand 1233.378291 mm³. I kept the checks and asked for finer meshes. At 0.001 mm the bevel mesh gives 64.008031578. At 0.005 mm the cone gives 1232.884236. The model test uses the normal display worker and its exact face area.

In two/tree with the final facade tests and original tess.rs, the bevel fails because two of twelve boundary edges on face 17 vanish at that finer chord. With planes and all cones excluded instead, only the offset test fails. Its mesh gives 965.138136373 vs 1233.378290823 by hand. With only planes excluded both pass. The three tess.rs versions are two/old.rs, two/wide.rs and two/fixed.rs.

3. Model table and records

The fresh 114 rows came from the final worker replies in the private copy with the repair present, captured before checking the record. Only the four 1 mm conical Loft Chamfers and two 2 mm Chamfers on a widening revolved arc changed. Each gets the exact solid that had already reached the wall. At 1 mm on the original Loft the face reaches x=4.643543736 to 50, its area is 64.007633119 vs 64.007633321 by hand, the cap is gone and the solid has nine faces. The Fillet remains exact, 9.710248785 vs 9.710261762. All 23 remaining deviations belong to the already faceted revolved circle (N-088). It has 24 cells including one within tolerance. There were no changes to these or the other control rows.

With the repair removed in the archive, both final model tests failed. The isolated Chamfer went back to 21.519205624, approximate with the triangle-check reason. All 114 printed rows matched the original record exactly and the six changed cells came back into the list of misses. The following are the only changed figures. Signed errors are calculated before printing, so final-place rounding can differ from subtracting two printed values.

rows when removed 114 match original True
before 114 exact 84 approximate 30 outside tolerance 29 Counter({'torus (circle)': 23, 'conical Loft': 4, 'torus (arc)': 2})
after 114 exact 90 approximate 24 outside tolerance 23 Counter({'torus (circle)': 23})
Same 108
Wall and size | previous | exact | hand | signed error (mm³)
conical Loft, widens below, one end | Chamfer 1 | 21.519206 | 22.625482 | 22.625459 | +0.000023
conical Loft, narrows below, one end | Chamfer 1 | 21.902167 | 22.642185 | 22.642163 | +0.000021
conical Loft, widens below, both ends | Chamfer 1 | 18.038411 | 20.250965 | 20.250919 | +0.000047
conical Loft, narrows below, both ends | Chamfer 1 | 18.804335 | 20.284370 | 20.284327 | +0.000043
torus (arc), widens below, one end | Chamfer 2 | 63.378654 | 66.106295 | 66.106452 | -0.000157
torus (arc), widens below, both ends | Chamfer 2 | 26.757307 | 32.212558 | 32.212904 | -0.000347
total files with root bodies 806 total bodies 829 all replies identical True
gate files 37 bodies 39 Counter({'exact': 36, 'approximate': 2, 'failed:': 1})
fraction of parameter domain Counter({('sphere', 0.907603): 228, ('sphere', 1.0): 118, ('sphere', 0.5): 8, ('cone', 1.0): 2})
original total 356 {'plane': 0, 'cylinder': 0, 'cone': 2, 'sphere': 354, 'torus': 0, 'spline': 0} Counter({('sphere', 0.907603): 244, ('sphere', 1.0): 102, ('sphere', 0.5): 8, ('cone', 1.0): 2})
fraction of parameter domain Counter({('sphere', 0.907603): 228, ('sphere', 1.0): 118, ('sphere', 0.5): 8, ('cone', 1.0): 2})
plane total 356 {'plane': 0, 'cylinder': 0, 'cone': 2, 'sphere': 354, 'torus': 0, 'spline': 0} Counter({('sphere', 0.907603): 244, ('sphere', 1.0): 102, ('sphere', 0.5): 8, ('cone', 1.0): 2})
No hits closer than 1e-6. Both parameter lists identical True

4. Other figures and designer record

No other figure changed in the corpus. I found no other test record of the six former values. The gate table was never written. The gate script compared every entry, including one known failed Fillet and the two approximate bodies. A separate cmp of main's file against the branch succeeded. The change log under v0.34.5 describes the exact Chamfer, the previous approximate answer and its reason. Still open are the faceted finishes on a revolved circle and the conical Loft measurement. For the latter the exact cut read 79131.481101494 against the hand figure 79131.480530976, an excess of 0.000570518 mm³ rounded to 0.0006. The repair does not change that underlying Loft.

5. Commits and runs

561c5920ca9d7b663c42d6e2c162861294fdd8f2  Merge main with N-319
5e140fd4baf0b2ae1f46789e0899917146f553a8  Plane exclusion and two facade tests
6a0da77e54f0d254c38f2083ee6988882237d3d2  Model geometry assertions, DIFFERS and six changed rows
cb2d6f07e3659c4384a224b20c335b3740c78753  Changelog and final tested head

Release, offline, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, one foreground run at a time. Date stamps are from date, December 2026 PST. Real, user and system seconds are from /usr/bin/time -p on the command, including cargo and any compilation. In the table, each name maps to two/<name>.txt. The first private build compiled solid-model. original and plane were the corpus runs. first and second were the unsuccessful coarse mesh drafts described above, fine the successful finer draft. corners-old, corners-wide and corners-fixed ran the final facade tests against the three variants. regenerate was the private record capture with old record checks removed. table-old was the deliberate removal with both final model tests. table-fixed was the focused worktree pass. The following commands ran on the final head via two/suites.sh.

cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast
cargo test --release --offline -p solid-engine --no-fail-fast
cargo test --release --offline -p solid-model --no-fail-fast
tools/gate/volumes.sh
cargo test --release --offline -p solid --no-fail-fast -- refresh::tests::health_table refresh::tests::approx1 edge_edit::tests::promises
cargo build --release --offline -p solid -p solid-remote-client
tools/gate/demos.sh

All final runs passed. The app emitted an existing unused-variable warning for field in app/src/refresh/tests/field_numbers.rs:63. The app groups were run together, so only their combined time is available. The whole app crate, ignored tests, the separate vendor/csg_brep test suite and a manual window inspection were not run. The hidden release demos ran with the gate verdict. No debugger, network, install, push or platform edits. The private target was removed.

Name             Start (PST)     End (PST)         Real/user/sys seconds       Pass/fail/ignored
build            13 23:15:51  to  13 23:18:30            159.20/505.74/11.43      built
original         13 23:18:30  to  13 23:38:51          1221.32/3171.45/26.02      1/0/0
plane            13 23:38:51  to  14 00:13:26          2075.24/3736.78/33.23      1/0/0
first            14 00:13:40  to  14 00:13:42                 2.66/1.31/0.50      0/2/0
second           14 00:14:03  to  14 00:14:05                 1.45/1.28/0.25      1/1/0
fine             14 00:14:09  to  14 00:14:11                 1.51/1.38/0.24      2/0/0
corners-old      14 00:14:37  to  14 00:14:42                 4.84/2.74/0.40      1/1/0
corners-wide     14 00:14:42  to  14 00:14:44                 2.34/2.56/0.36      1/1/0
corners-fixed    14 00:14:44  to  14 00:14:46                 2.32/2.58/0.37      2/0/0
regenerate       14 00:14:56  to  14 00:17:08              132.05/73.43/1.29      2/0/0
table-old        14 00:17:19  to  14 00:19:41              142.44/71.40/1.34      0/2/0
table-fixed      14 00:19:45  to  14 00:21:28              102.70/57.97/1.39      2/0/0
facade           14 00:21:45  to  14 00:57:20           2134.45/4328.36/8.72      38/0/10
engine           14 00:57:20  to  14 01:03:30            370.94/639.10/34.66      459/0/0
model            14 01:03:31  to  14 02:14:14          4243.20/5609.21/63.39      878/0/4
volumes          14 02:14:14  to  14 02:16:05             110.78/293.41/2.64      volumes: 39 bodies compared, 0 not compared, all as recorded
app              14 02:16:05  to  14 03:44:19         5294.49/11391.33/84.23      82/0/0
  App groups {'edge_edit::tests::promises': 9, 'refresh::tests::approx1': 31, 'refresh::tests::health_table': 42} filtered out 1258
binaries         14 03:44:19  to  14 03:44:20                 1.26/0.03/0.09      built
demos            14 03:44:20  to  14 04:04:28           1207.22/697.61/84.92      demos: 34 passed, 0 did not

Ignored by the facade test definitions
test a_cut_on_a_slant_close_to_a_face_holds_its_closed_form ... ignored, fault 5, not repaired: a cut within 2e-5 mm of an edge or vertex over a span
test a_corner_seam_between_two_rounds_lies_on_both_within_the_kernels_tolerance ... ignored, fault 7, not repaired: a corner's side-face cut is fitted to 4e-5 mm, as the ball-fit gate needs
test a_cut_whose_floor_lies_a_hair_past_the_far_face_ends_at_that_face ... ignored, fault 6, not repaired: a cut's floor 2e-5 mm past a face keeps its walls down to the floor
test a_cylinder_drilled_across_holds_its_closed_form ... ignored, fault 2, not repaired: a cylinder through a cylinder is fitted 2.3e-6 mm off
test a_fillet_gets_one_answer_wherever_the_part_stands ... ignored, fault 8, not repaired: a fillet at a boss on a slanted wall builds or is refused by where the part stands
test a_frustum_cut_along_its_axis_holds_its_closed_form ... ignored, fault 3, not repaired: a plane through a cone is fitted, not a hyperbola
test the_crossed_bore_misses_alike_in_every_direction ... ignored, fault 4, not repaired: the miss of a fitted trim counts by z n_z
test one_step_to_the_side ... ignored, a probe: prints the distances one step to the side; run by hand
test record_the_volumes ... ignored, writes the volumes before step3's change; run by hand
test a_fillet_ending_where_the_side_is_a_hair_off_the_boss_builds ... ignored, known problem (kernel2): a boss 4e-11 mm or more proud of the web's side, or off it
Ignored by the model test definitions
test measure_the_designers_new_features ... ignored, a measurement: run alone with --ignored --nocapture
test measure_the_knobs_reversed_hole_to_next ... ignored, a measurement: run alone with --ignored --nocapture
test where_the_time_goes ... ignored
test five_thousand_mapped_gauges ... ignored, 5,000-placement process memory and timing measurement

Demo verdicts
Mon Dec 14 03:44:20 PST 2026
PASS v0.1.1-checks
PASS v0.1
PASS v0.10
PASS v0.11
PASS v0.12
PASS v0.14
PASS v0.15
PASS v0.16
PASS v0.17
PASS v0.18
PASS v0.19
PASS v0.2
PASS v0.20
PASS v0.21
PASS v0.22
PASS v0.23
PASS v0.24
PASS v0.25
PASS v0.26
PASS v0.27
PASS v0.28
PASS v0.29
PASS v0.3
PASS v0.30
PASS v0.31
PASS v0.32
PASS v0.33
PASS v0.34
PASS v0.4
PASS v0.5
PASS v0.6
PASS v0.7
PASS v0.8
PASS v0.9
demos: 34 passed, 0 did not
real 1207.22
user 697.61
sys 84.92
Mon Dec 14 04:04:28 PST 2026

Common final body record, unchanged in both runs (including the gate subset)
File | root #id | answer and reason | volume mm3 | area mm2 | faces and sharp edges where exact
app/src/edge_edit/clamp.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
app/src/export/seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
app/tests/data/exchange-coupon.solid | Exchange coupon #21 | exact | 89970.099768 mm3 | 20260.5464 mm2 | 30 faces | 25 edges
crates/model/tests/digits/knob-v1.solid | Hole 1 #13 | exact | 21954.234546 mm3 | 5722.1272 mm2 | 33 faces | 71 edges
crates/model/tests/digits/knob.solid | Hole 1 #13 | exact | 33409.439438 mm3 | 7855.1101 mm2 | 41 faces | 91 edges
crates/model/tests/fixtures/bracket-slots.solid | Cut 1 #11 | exact | 94200.398495 mm3 | 34806.0309 mm2 | 17 faces | 35 edges
crates/model/tests/fixtures/by-hand-5/cap.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
crates/model/tests/fixtures/by-hand-5/cover-fresh-hole-timeout.solid | Mirror 3 #15 | exact | 50774.977578 mm3 | 30627.9805 mm2 | 55 faces | 100 edges
crates/model/tests/fixtures/by-hand-5/cover-mirror-timeout.solid | Hole 2 #15 | exact | 61755.921458 mm3 | 36645.7768 mm2 | 56 faces | 102 edges
crates/model/tests/fixtures/by-hand-5/cover-planecut-timeout.solid | Hole 2 #15 | exact | 61755.921458 mm3 | 36645.7768 mm2 | 56 faces | 102 edges
crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid | Hole 1 #13 | exact | 21954.234546 mm3 | 5722.1272 mm2 | 33 faces | 71 edges
crates/model/tests/fixtures/coincident-label.solid | Hole 1 #2 | exact | 23803.650459 mm3 | 6917.8097 mm2 | 7 faces | 14 edges
crates/model/tests/fixtures/cover-6x4.solid | Mirror 2 #14 | exact | 90936.681206 mm3 | 38887.5379 mm2 | 59 faces | 108 edges
crates/model/tests/fixtures/cover-v1.solid | Mirror 2 #14 | exact | 50774.977578 mm3 | 30627.9805 mm2 | 55 faces | 100 edges
crates/model/tests/fixtures/knob2.solid | Circular Pattern 1 #13 | exact | 22036.265482 mm3 | 5639.1908 mm2 | 32 faces | 69 edges
crates/model/tests/fixtures/m4-countersink-v0.30.6.solid | Hole 1 #2 | exact | 23649.213429 mm3 | 5439.8978 mm2 | 8 faces | 15 edges
crates/model/tests/fixtures/mirror-touch.solid | Hole 1 #2 | exact | 23803.650459 mm3 | 6917.8097 mm2 | 7 faces | 14 edges
crates/model/tests/fixtures/nested-save-window.solid | Union 1 #6 | exact | 47987.433629 mm3 | 10425.1327 mm2 | 16 faces | 28 edges
crates/model/tests/fixtures/pattern-checkpoint.solid | Linear Pattern 1 #3 | exact | 23981.150444 mm3 | 5237.6991 mm2 | 12 faces | 18 edges
crates/model/tests/fixtures/recheck-border.solid | Hole 3 #17 | exact | 163441.273438 mm3 | 40436.2364 mm2 | 21 faces | 36 edges
crates/model/tests/fixtures/review-missing-line.solid | Fillet 1 #3 | failed: Fillet 1: Extrude 1 edge (Line 2 / top) is gone. The saved pick needs a replacement.
crates/model/tests/lever_fillet/hair-across-1e-8.solid | Fillet 1 #14 | failed: Sketch 3: Extrude 1 edge (Arc 2 / top) has changed its ends.
crates/model/tests/refgone/old-after.solid | Chamfer 1 #3 | failed: Chamfer 1: the edge between the top of Box 1 and the wall of Hole 1 (owner removed) is gone. The saved pick needs a replacement.
crates/model/tests/refgone/old-before.solid | Chamfer 1 #3 | exact | 102803.379721 mm3 | 19127.6892 mm2 | 8 faces | 15 edges
crates/model/tests/seed_off/by-hand-13-a-shaft.solid | Linear Pattern 1 #5 | exact | 28279.781529 mm3 | 6636.6884 mm2 | 8 faces | 11 edges
crates/model/tests/seed_off/by-hand-13-b-flange.solid | Fillet 1 #5 | exact | 103329.313924 mm3 | 25100.0964 mm2 | 22 faces | 25 edges
crates/model/tests/seed_off/by-hand-13-c-link.solid | Mirror 1 #7 | exact | 20318.583772 mm3 | 6720.3538 mm2 | 8 faces | 12 edges
crates/model/tests/seed_off/enclosure-utn.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
crates/model/tests/seed_off/review_ab/C-m1sup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/C-on.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/C-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/C-seedsup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/CM-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
crates/model/tests/seed_off/review_ab/CM-on.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
crates/model/tests/seed_off/review_ab/CM-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/CM-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/D6-allsup.solid | Chamfer 1 #17 | exact | 78183.475602 mm3 | 53031.6549 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/D6-seedsup.solid | Chamfer 1 #17 | exact | 78183.475602 mm3 | 53031.6549 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/F70n-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
crates/model/tests/seed_off/review_ab/F70n-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/F70p-on.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
crates/model/tests/seed_off/review_ab/F70p-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/L-m1sup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/L-on.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/L-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/L-seedsup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/LL-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
crates/model/tests/seed_off/review_ab/LL-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
crates/model/tests/seed_off/review_ab/LL-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/LL-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/LM-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
crates/model/tests/seed_off/review_ab/LM-on.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
crates/model/tests/seed_off/review_ab/LM-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/LM-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/M-m1sup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/M-on.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/M-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/M-seedsup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/seed_off/review_ab/ML-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
crates/model/tests/seed_off/review_ab/ML-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
crates/model/tests/seed_off/review_ab/ML-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/ML-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/MM-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
crates/model/tests/seed_off/review_ab/MM-on.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
crates/model/tests/seed_off/review_ab/MM-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/MM-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/RP-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
crates/model/tests/seed_off/review_ab/RP-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/RPxy-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
crates/model/tests/seed_off/review_ab/RPxy-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
crates/model/tests/seed_off/review_ab/RPxy-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/Y-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
crates/model/tests/seed_off/review_ab/Y-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/allsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
crates/model/tests/seed_off/review_ab/none.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
crates/model/tests/step_round/tour.solid | Hole 1 #19 | exact | 71563.157105 mm3 | 13219.1514 mm2 | 22 faces | 39 edges
crates/model/tests/step_round/tour.solid | Shell 1 #13 | exact | 7152.000000 mm3 | 7432.0000 mm2 | 11 faces | 24 edges
crates/model/tests/step_seams/lever-firstround.solid | Fillet 1 #14 | failed: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.
crates/model/tests/through_ends/box-throughall-23119.999.solid | Cut 1 #4 | exact | 23120.000000 mm3 | 6072.0000 mm2 | 10 faces | 24 edges
crates/model/tests/through_ends/cylinder-slot-through-all.solid | Cut 1 #5 | exact | 13257.166941 mm3 | 4170.6723 mm2 | 7 faces | 14 edges
crates/model/tests/trim_meetings/parts/angle-triangle-before.solid | Extrude 1 #2 | exact | 125.000000 mm3 | 170.7107 mm2 | 5 faces | 9 edges
crates/model/tests/trim_meetings/parts/replace-2-before.solid | Box 1 #1 | exact | 1200.000000 mm3 | 1480.0000 mm2 | 6 faces | 12 edges
crates/model/tests/trim_meetings/parts/replace-8-before.solid | Box 1 #1 | exact | 4800.000000 mm3 | 2320.0000 mm2 | 6 faces | 12 edges
demos/fixtures/history-plate.solid | Shell 1 #13 | exact | 20030.879243 mm3 | 20749.7001 mm2 | 32 faces | 41 edges
demos/fixtures/v034-shaft.solid | Chamfer 1 #3 | exact | 60879.876837 mm3 | 10321.3790 mm2 | 9 faces | 8 edges
demos/fixtures/v034-sheave.solid | Revolve 1 #2 | exact | 61826.543423 mm3 | 19251.6798 mm2 | 12 faces | 12 edges
docs/notes/2026-12-02/by-hand-4/bracket.solid | Mirror 1 #7 | exact | 99074.203824 mm3 | 36509.3956 mm2 | 27 faces | 59 edges
docs/notes/2026-12-02/by-hand-4/cover-6x4.solid | Mirror 2 #14 | exact | 90936.681206 mm3 | 38887.5379 mm2 | 59 faces | 108 edges
docs/notes/2026-12-02/by-hand-4/cover-v1.solid | Mirror 2 #14 | exact | 50774.977578 mm3 | 30627.9805 mm2 | 55 faces | 100 edges
docs/notes/2026-12-02/by-hand-4/cover.solid | Mirror 2 #14 | exact | 90936.681206 mm3 | 38887.5379 mm2 | 59 faces | 108 edges
docs/notes/2026-12-02/by-hand-4/enclosure.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
docs/notes/2026-12-02/by-hand-4/f1.solid | Hole 1 #8 | exact | 61265.376788 mm3 | 20986.7109 mm2 | 14 faces | 31 edges
docs/notes/2026-12-02/by-hand-4/f9.solid | Cut 1 #5 | exact | 60000.000000 mm3 | 15200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-02/by-hand-4/flange.solid | Cut 2 #15 | exact | 255840.376074 mm3 | 45479.3776 mm2 | 30 faces | 34 edges
docs/notes/2026-12-02/by-hand-4/knob-revolve-approx.solid | Revolve 1 #2 | exact | 25564.710214 mm3 | 5246.4597 mm2 | 5 faces | 4 edges
docs/notes/2026-12-02/by-hand-4/knob.solid | Revolve 1 #2 | exact | 25564.710214 mm3 | 5246.4597 mm2 | 5 faces | 4 edges
docs/notes/2026-12-02/by-hand-4/knob2.solid | Circular Pattern 1 #13 | exact | 22036.265482 mm3 | 5639.1908 mm2 | 32 faces | 69 edges
docs/notes/2026-12-02/by-hand-4/pb2.solid | Chamfer 1 #15 | exact | 248503.238908 mm3 | 42856.9523 mm2 | 34 faces | 74 edges
docs/notes/2026-12-02/by-hand-4/pillow-160-approx.solid | Chamfer 1 #15 | exact | 215555.397846 mm3 | 37939.6870 mm2 | 34 faces | 74 edges
docs/notes/2026-12-02/by-hand-4/pillow-h60-approx.solid | Chamfer 1 #15 | exact | 222167.666255 mm3 | 36277.6825 mm2 | 33 faces | 72 edges
docs/notes/2026-12-02/by-hand-4/pillow-v1.solid | Chamfer 1 #15 | exact | 191555.397846 mm3 | 32979.6870 mm2 | 34 faces | 74 edges
docs/notes/2026-12-02/by-hand-4/pillow.solid | Chamfer 1 #15 | exact | 215555.397846 mm3 | 37939.6870 mm2 | 34 faces | 74 edges
docs/notes/2026-12-02/by-hand-5/cap-changed.solid | Hole 2 #16 | exact | 54100.531893 mm3 | 17148.8923 mm2 | 27 faces | 53 edges
docs/notes/2026-12-02/by-hand-5/cap-probe.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-02/by-hand-5/cap-probe2.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-02/by-hand-5/cap-v1.solid | Hole 2 #16 | exact | 54100.531893 mm3 | 17148.8923 mm2 | 27 faces | 53 edges
docs/notes/2026-12-02/by-hand-5/cap.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-02/by-hand-5/channel-changed.solid | Cut 2 #11 | exact | 74448.791571 mm3 | 53252.6353 mm2 | 84 faces | 174 edges
docs/notes/2026-12-02/by-hand-5/channel-touching-slots.solid | Cut 1 #5 | approximate (the sketch outlines touch or cross) | about 75788.524049 mm3 | 53753.0088 mm2
docs/notes/2026-12-02/by-hand-5/channel-v1.solid | Cut 2 #11 | exact | 74448.791571 mm3 | 53252.6353 mm2 | 84 faces | 174 edges
docs/notes/2026-12-02/by-hand-5/channel.solid | Cut 2 #11 | exact | 195020.237840 mm3 | 104952.5997 mm2 | 116 faces | 238 edges
docs/notes/2026-12-02/by-hand-5/cover-fresh-hole-timeout.solid | Mirror 3 #15 | exact | 50774.977578 mm3 | 30627.9805 mm2 | 55 faces | 100 edges
docs/notes/2026-12-02/by-hand-5/cover-fresh.solid | Mirror 3 #15 | exact | 50774.977578 mm3 | 30627.9805 mm2 | 55 faces | 100 edges
docs/notes/2026-12-02/by-hand-5/cover-mirror-timeout.solid | Hole 2 #15 | exact | 61755.921458 mm3 | 36645.7768 mm2 | 56 faces | 102 edges
docs/notes/2026-12-02/by-hand-5/cover-planecut-timeout.solid | Hole 2 #15 | exact | 61755.921458 mm3 | 36645.7768 mm2 | 56 faces | 102 edges
docs/notes/2026-12-02/by-hand-5/cover.solid | Hole 2 #15 | exact | 61755.921458 mm3 | 36645.7768 mm2 | 56 faces | 102 edges
docs/notes/2026-12-02/by-hand-5/encl-f9.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
docs/notes/2026-12-02/by-hand-5/enclosure-utn.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
docs/notes/2026-12-02/by-hand-5/enclosure.solid | Cut 4 #31 | exact | 77379.357421 mm3 | 53199.6638 mm2 | 77 faces | 160 edges
docs/notes/2026-12-02/by-hand-5/knob-hole-timeout.solid | Hole 1 #13 | exact | 21954.234546 mm3 | 5722.1272 mm2 | 33 faces | 71 edges
docs/notes/2026-12-02/by-hand-5/knob-probe.solid | Hole 1 #13 | exact | 33409.439438 mm3 | 7855.1101 mm2 | 41 faces | 91 edges
docs/notes/2026-12-02/by-hand-5/knob-v1.solid | Hole 1 #13 | exact | 21954.234546 mm3 | 5722.1272 mm2 | 33 faces | 71 edges
docs/notes/2026-12-02/by-hand-5/knob.solid | Hole 1 #13 | exact | 33409.439438 mm3 | 7855.1101 mm2 | 41 faces | 91 edges
docs/notes/2026-12-02/by-hand-5/pillow-160-h60.solid | Chamfer 1 #15 | exact | 260909.589783 mm3 | 41059.7360 mm2 | 33 faces | 72 edges
docs/notes/2026-12-02/by-hand-5/pillow.solid | Chamfer 1 #15 | exact | 260909.589783 mm3 | 41059.7360 mm2 | 33 faces | 72 edges
docs/notes/2026-12-03/by-hand-6/cap-n1.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-03/by-hand-6/clevis-changed.solid | Chamfer 1 #14 | exact | 36990.887908 mm3 | 11801.1419 mm2 | 19 faces | 32 edges
docs/notes/2026-12-03/by-hand-6/clevis-v1.solid | Chamfer 1 #14 | exact | 26185.356792 mm3 | 9221.5634 mm2 | 19 faces | 32 edges
docs/notes/2026-12-03/by-hand-6/clevis.solid | Chamfer 1 #14 | exact | 36990.887908 mm3 | 11801.1419 mm2 | 19 faces | 32 edges
docs/notes/2026-12-03/by-hand-6/confuse.solid | 1in #12 | exact | 127048.481965 mm3 | 32800.9973 mm2 | 40 faces | 57 edges
docs/notes/2026-12-03/by-hand-6/cover-n1.solid | Hole 2 #15 | exact | 61755.921458 mm3 | 36645.7768 mm2 | 56 faces | 102 edges
docs/notes/2026-12-03/by-hand-6/fins-changed.solid | Hole 1 #12 | exact | 31658.415945 mm3 | 26460.9947 mm2 | 130 faces | 308 edges
docs/notes/2026-12-03/by-hand-6/fins-probe.solid | Hole 1 #12 | exact | 19738.415945 mm3 | 15300.9947 mm2 | 100 faces | 236 edges
docs/notes/2026-12-03/by-hand-6/fins-v1.solid | Hole 1 #12 | exact | 19738.415945 mm3 | 15300.9947 mm2 | 100 faces | 236 edges
docs/notes/2026-12-03/by-hand-6/fins.solid | Hole 1 #12 | exact | 31658.415945 mm3 | 26460.9947 mm2 | 130 faces | 308 edges
docs/notes/2026-12-03/by-hand-6/hub-changed.solid | Hole 2 #12 | exact | 127220.222363 mm3 | 33004.7319 mm2 | 39 faces | 56 edges
docs/notes/2026-12-03/by-hand-6/hub-final.solid | Hole 2 #12 | exact | 127048.481965 mm3 | 32800.9973 mm2 | 40 faces | 57 edges
docs/notes/2026-12-03/by-hand-6/hub-tapped-utn-fail.solid | Hole 2 #12 | exact | 93529.606868 mm3 | 23138.9965 mm2 | 33 faces | 50 edges
docs/notes/2026-12-03/by-hand-6/hub-v1.solid | Hole 2 #12 | exact | 93529.606868 mm3 | 23138.9965 mm2 | 33 faces | 48 edges
docs/notes/2026-12-03/by-hand-6/hub.solid | Hole 2 #12 | exact | 126834.984564 mm3 | 32698.1541 mm2 | 40 faces | 57 edges
docs/notes/2026-12-03/by-hand-6/knob-n2.solid | Hole 1 #13 | exact | 21954.234546 mm3 | 5722.1272 mm2 | 33 faces | 71 edges
docs/notes/2026-12-03/by-hand-7/axis-drift-after.solid | Revolve 1 #2 | exact | 25132.741229 mm3 | 6283.1853 mm2 | 4 faces | 4 edges
docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid | Revolve 1 #2 | exact | 12566.370614 mm3 | 3141.5927 mm2 | 3 faces | 2 edges
docs/notes/2026-12-03/by-hand-7/axis-drift.solid | Revolve 1 #2 | exact | 25132.741229 mm3 | 6283.1853 mm2 | 4 faces | 4 edges
docs/notes/2026-12-03/by-hand-7/bracket-claims.solid | Hole 2 #15 | exact | 95919.571014 mm3 | 26850.6315 mm2 | 25 faces | 58 edges
docs/notes/2026-12-03/by-hand-7/bracket-v1.solid | Fillet 1 #13 | exact | 59046.987776 mm3 | 18595.3649 mm2 | 23 faces | 53 edges
docs/notes/2026-12-03/by-hand-7/bracket.solid | Fillet 1 #13 | exact | 96115.920555 mm3 | 26732.8218 mm2 | 24 faces | 56 edges
docs/notes/2026-12-03/by-hand-7/clevis-v1.solid | Cut 1 #17 | exact | 32086.763836 mm3 | 10859.6151 mm2 | 21 faces | 39 edges
docs/notes/2026-12-03/by-hand-7/fins-v1.solid | Union 2 #18 | exact | 19801.247798 mm3 | 15464.3575 mm2 | 103 faces | 240 edges
docs/notes/2026-12-03/by-hand-7/hub-utn.solid | Hole 2 #12 | exact | 93529.580383 mm3 | 23142.7662 mm2 | 34 faces | 53 edges
docs/notes/2026-12-03/by-hand-7/probe.solid | Extrude 4 #13 | exact | 84.823002 mm3 | 113.0973 mm2 | 3 faces | 2 edges
docs/notes/2026-12-03/by-hand-7/probe.solid | Hole 1 #11 | exact | 40391.769742 mm3 | 10536.6371 mm2 | 16 faces | 24 edges
docs/notes/2026-12-03/by-hand-7/shaft-v1.solid | Cut 2 #12 | exact | 59154.072018 mm3 | 10955.7415 mm2 | 20 faces | 33 edges
docs/notes/2026-12-03/by-hand-7/shaft.solid | Cut 2 #12 | exact | 108556.383419 mm3 | 16089.7340 mm2 | 20 faces | 33 edges
docs/notes/2026-12-03/by-hand-7/tray-v1.solid | Union 2 #18 | exact | 22440.424627 mm3 | 23282.9025 mm2 | 83 faces | 208 edges
docs/notes/2026-12-03/by-hand-7/tray.solid | Union 2 #18 | exact | 35726.924627 mm3 | 30534.9025 mm2 | 99 faces | 256 edges
docs/notes/2026-12-03/by-hand-8/parts/ad-before.solid | Revolve 1 #2 | exact | 12566.370614 mm3 | 3141.5927 mm2 | 3 faces | 2 edges
docs/notes/2026-12-03/by-hand-8/parts/bracket.solid | Fillet 1 #13 | exact | 96115.920555 mm3 | 26732.8218 mm2 | 24 faces | 56 edges
docs/notes/2026-12-03/by-hand-8/parts/clamp-built-probe.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
docs/notes/2026-12-03/by-hand-8/parts/clamp-built.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
docs/notes/2026-12-03/by-hand-8/parts/clamp-nochamfer.solid | Chamfer 1 #12 | exact | 42412.524030 mm3 | 11383.5791 mm2 | 15 faces | 32 edges
docs/notes/2026-12-03/by-hand-8/parts/clamp-pre-resave.solid | Chamfer 1 #12 | exact | 51127.753896 mm3 | 13093.9292 mm2 | 19 faces | 40 edges
docs/notes/2026-12-03/by-hand-8/parts/clamp.solid | Chamfer 1 #12 | exact | 51127.753896 mm3 | 13093.9292 mm2 | 19 faces | 40 edges
docs/notes/2026-12-03/by-hand-8/parts/fins.solid | Union 2 #18 | exact | 19801.247798 mm3 | 15464.3575 mm2 | 103 faces | 240 edges
docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid | Chamfer 1 #14 | exact | 39761.673310 mm3 | 16011.5434 mm2 | 25 faces | 46 edges
docs/notes/2026-12-03/by-hand-8/parts/plate-delete-only.solid | Chamfer 1 #14 | failed: Sketch 4: Extrude 2 (removed) edge (Circle 1 / top) is gone.
docs/notes/2026-12-03/by-hand-8/parts/plate-pre-resave.solid | Chamfer 1 #14 | exact | 39761.673310 mm3 | 16011.5434 mm2 | 25 faces | 46 edges
docs/notes/2026-12-03/by-hand-8/parts/plate-repair.solid | Chamfer 1 #14 | failed: Sketch 4: Extrude 2 (removed) edge (Circle 1 / top) is gone.
docs/notes/2026-12-03/by-hand-8/parts/plate-saved-before-crash.solid | Chamfer 1 #14 | exact | 62517.530621 mm3 | 20161.3995 mm2 | 25 faces | 46 edges
docs/notes/2026-12-03/by-hand-8/parts/plate.solid | Chamfer 1 #14 | exact | 62517.530621 mm3 | 20161.3995 mm2 | 25 faces | 46 edges
docs/notes/2026-12-03/by-hand-8/parts/probe.solid | Extrude 4 #13 | exact | 84.823002 mm3 | 113.0973 mm2 | 3 faces | 2 edges
docs/notes/2026-12-03/by-hand-8/parts/probe.solid | Hole 1 #11 | exact | 40391.769742 mm3 | 10536.6371 mm2 | 16 faces | 24 edges
docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid | Hole 3 #14 | exact | 53926.874483 mm3 | 20503.2835 mm2 | 24 faces | 38 edges
docs/notes/2026-12-03/by-hand-8/parts/sheave-claims.solid | Hole 3 #14 | exact | 76727.341264 mm3 | 29031.5320 mm2 | 24 faces | 38 edges
docs/notes/2026-12-03/by-hand-8/parts/sheave-pre-resave.solid | Hole 3 #14 | exact | 76727.341264 mm3 | 29031.5320 mm2 | 24 faces | 38 edges
docs/notes/2026-12-03/by-hand-8/parts/sheave-rc2.solid | Hole 3 #14 | exact | 53926.874483 mm3 | 20503.2835 mm2 | 24 faces | 38 edges
docs/notes/2026-12-03/by-hand-8/parts/sheave.solid | Hole 3 #14 | exact | 76727.341264 mm3 | 29031.5320 mm2 | 24 faces | 38 edges
docs/notes/2026-12-03/review-i3-probes/i2window/held-fixed-fixture.solid | Box 2 #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-03/review-i3-probes/i2window/held-fixed-fixture.solid | Union 1 #5 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-03/review-i3-probes/i2window/held-good-fixture.solid | Box 2 #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-03/review-i3-probes/i2window/held-good-fixture.solid | Union 1 #5 | exact | 24037.699112 mm3 | 5237.6991 mm2 | 8 faces | 14 edges
docs/notes/2026-12-03/review-i3-probes/i2window/later-branch-fixture.solid | Union 1 #7 | exact | 47941.150444 mm3 | 10432.6681 mm2 | 15 faces | 27 edges
docs/notes/2026-12-03/review-l-probes/win/face-line-r2.solid | Box 1 #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-03/review-l-probes/win/face-line-w.solid | Box 1 #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-03/review-l-probes/win/face-line.solid | Box 1 #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-03/review-l-probes/win/old-clamp-built.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
docs/notes/2026-12-03/review-l-probes/win/old-plate-built.solid | Chamfer 1 #14 | exact | 39761.673310 mm3 | 16011.5434 mm2 | 25 faces | 46 edges
docs/notes/2026-12-03/review-l-probes/win/old-sheave-built.solid | Hole 3 #14 | exact | 53926.874483 mm3 | 20503.2835 mm2 | 24 faces | 38 edges
docs/notes/2026-12-03/review-l-probes/win/sheave-pattern-w.solid | Circular Pattern 1 #15 | exact | 53772.330010 mm3 | 20656.9333 mm2 | 26 faces | 42 edges
docs/notes/2026-12-03/review-l-probes/win/sheave-pattern.solid | Circular Pattern 1 #15 | exact | 53772.330010 mm3 | 20656.9333 mm2 | 26 faces | 42 edges
docs/notes/2026-12-04/by-hand-9/parts/bg.solid | Chamfer 1 #13 | exact | 41677.635175 mm3 | 15415.6339 mm2 | 26 faces | 47 edges
docs/notes/2026-12-04/by-hand-9/parts/block-built.solid | Chamfer 1 #14 | exact | 54480.030282 mm3 | 16690.5462 mm2 | 39 faces | 73 edges
docs/notes/2026-12-04/by-hand-9/parts/block-changed.solid | Chamfer 1 #14 | exact | 62813.888168 mm3 | 18688.1146 mm2 | 39 faces | 75 edges
docs/notes/2026-12-04/by-hand-9/parts/block.solid | Chamfer 1 #14 | exact | 62813.888168 mm3 | 18688.1146 mm2 | 39 faces | 75 edges
docs/notes/2026-12-04/by-hand-9/parts/bracket.solid | Fillet 1 #13 | exact | 96115.920555 mm3 | 26732.8218 mm2 | 24 faces | 56 edges
docs/notes/2026-12-04/by-hand-9/parts/bushing-built.solid | Chamfer 1 #13 | exact | 41677.635175 mm3 | 15415.6339 mm2 | 26 faces | 47 edges
docs/notes/2026-12-04/by-hand-9/parts/bushing-changed.solid | Chamfer 1 #13 | exact | 49074.200394 mm3 | 19843.4272 mm2 | 21 faces | 41 edges
docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid | Circular Pattern 1 #8 | exact | 42752.590297 mm3 | 15346.3222 mm2 | 14 faces | 19 edges
docs/notes/2026-12-04/by-hand-9/parts/bushing.solid | Chamfer 1 #13 | exact | 49074.200394 mm3 | 19843.4272 mm2 | 21 faces | 41 edges
docs/notes/2026-12-04/by-hand-9/parts/clamp.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
docs/notes/2026-12-04/by-hand-9/parts/hf.solid | Extrude 1 #8 | exact | 5247.894568 mm3 | 1679.0714 mm2 | 3 faces | 2 edges
docs/notes/2026-12-04/by-hand-9/parts/hf.solid | Loft 1 #6 | approximate (a loft between a round and a straight-sided section uses triangles) | about 9718.568201 mm3 | 2854.2262 mm2
docs/notes/2026-12-04/by-hand-9/parts/hf.solid | Sweep 1 #3 | approximate (this sweep needs a straight path for an exact build) | about 2867.609669 mm3 | 1970.0380 mm2
docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid | Fillet 1 #14 | failed: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid | Fillet 1 #14 | exact | 31751.726373 mm3 | 11174.3839 mm2 | 20 faces | 26 edges
docs/notes/2026-12-04/by-hand-9/parts/lever.solid | Fillet 1 #14 | exact | 31751.726373 mm3 | 11174.3839 mm2 | 20 faces | 26 edges
docs/notes/2026-12-04/by-hand-9/parts/lp.solid | Chamfer 1 #14 | exact | 54480.030282 mm3 | 16690.5462 mm2 | 39 faces | 73 edges
docs/notes/2026-12-04/by-hand-9/parts/names.solid | Box 1 #1 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/by-hand-9/parts/names.solid | Cylinder 1 #2 | exact | 28274.333882 mm3 | 5183.6279 mm2 | 3 faces | 2 edges
docs/notes/2026-12-04/by-hand-9/parts/plate-delonly-rib-unmarked.solid | Chamfer 1 #14 | failed: Sketch 4: Extrude 2 (removed) edge (Circle 1 / top) is gone.
docs/notes/2026-12-04/by-hand-9/parts/plate-repaired.solid | Chamfer 1 #14 | failed: Rib is open at its first end: the line does not reach the part.
docs/notes/2026-12-04/by-hand-9/parts/plate.solid | Chamfer 1 #14 | failed: Rib is open at its first end: the line does not reach the part.
docs/notes/2026-12-04/by-hand-9/parts/plate6.solid | Chamfer 1 #14 | exact | 39761.673310 mm3 | 16011.5434 mm2 | 25 faces | 46 edges
docs/notes/2026-12-04/by-hand-9/parts/rb.solid | Chamfer 1 #14 | exact | 54860.180018 mm3 | 16285.9519 mm2 | 39 faces | 80 edges
docs/notes/2026-12-04/by-hand-9/parts/rs-block-built.solid | Chamfer 1 #14 | exact | 54480.030282 mm3 | 16690.5462 mm2 | 39 faces | 73 edges
docs/notes/2026-12-04/by-hand-9/parts/rs-bushing-built.solid | Chamfer 1 #13 | exact | 41677.635175 mm3 | 15415.6339 mm2 | 26 faces | 47 edges
docs/notes/2026-12-04/by-hand-9/parts/rs-bushing-changed.solid | Chamfer 1 #13 | exact | 49074.200394 mm3 | 19843.4272 mm2 | 21 faces | 41 edges
docs/notes/2026-12-04/by-hand-9/parts/rs-lever-built.solid | Fillet 1 #14 | failed: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-04/by-hand-9/parts/sh3.solid | Hole 3 #14 | exact | 53926.874483 mm3 | 20503.2835 mm2 | 24 faces | 38 edges
docs/notes/2026-12-04/by-hand-9/parts/sheave-rc.solid | Hole 3 #14 | exact | 53926.874483 mm3 | 20503.2835 mm2 | 24 faces | 38 edges
docs/notes/2026-12-04/by-hand-9/parts/sheave.solid | Hole 3 #14 | exact | 53926.874483 mm3 | 20503.2835 mm2 | 24 faces | 38 edges
docs/notes/2026-12-04/by-hand-9/parts/two.solid | Box 1 #1 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/by-hand-9/parts/two.solid | Cut 1 #5 | exact | 23300.000000 mm3 | 5540.0000 mm2 | 11 faces | 24 edges
docs/notes/2026-12-04/by-hand-9/parts/up.solid | Chamfer 1 #14 | failed: Sketch 4: Extrude 2 (removed) edge (Circle 1 / top) is gone.
docs/notes/2026-12-04/review-n-work/context-LinearPattern-delete.solid | First #1 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/review-n-work/context-LinearPattern-delete.solid | Second #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/review-n-work/context-LinearPattern-delete.solid | Third #3 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/review-n-work/cutter-skin-flat-context.solid | Stock #1 | exact | 42240.000000 mm3 | 7712.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/review-n-work/cutter-skin-flat-row.solid | Cut pocket #4 | exact | 22376.922433 mm3 | 9922.2049 mm2 | 31 faces | 20 edges
docs/notes/2026-12-04/review-n-work/cutter-skin-flat.solid | Stock #1 | exact | 42240.000000 mm3 | 7712.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-04/review-n-work/cutter-ui.solid | Cut pocket #4 | exact | 22376.922345 mm3 | 9922.2049 mm2 | 31 faces | 20 edges
docs/notes/2026-12-04/review-n-work/minimum-cutter.solid | Cut 1 #3 | exact | 23400.000000 mm3 | 5440.0000 mm2 | 11 faces | 24 edges
docs/notes/2026-12-04/review-n-work/multi-ui.solid | Linear Pattern 1 #4 | exact | 22743.362939 mm3 | 6330.9734 mm2 | 11 faces | 22 edges
docs/notes/2026-12-04/review-n-work/nested-0-1.solid | Fillet 1 #4 | exact | 22277.787747 mm3 | 6133.8583 mm2 | 10 faces | 19 edges
docs/notes/2026-12-04/review-n-work/partial-author.solid | Fillet 1 #4 | exact | 22277.787747 mm3 | 6133.8583 mm2 | 10 faces | 19 edges
docs/notes/2026-12-04/review-n-work/placed-step-0-0.0002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.710238 mm3 | 9275.3807 mm2
docs/notes/2026-12-04/review-n-work/placed-step-1000000-0.0002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.710238 mm3 | 9275.3807 mm2
docs/notes/2026-12-04/review-n-work/seat-command.solid | Linear Pattern 1 #3 | exact | 17742.389402 mm3 | 5575.9292 mm2 | 14 faces | 20 edges
docs/notes/2026-12-04/review-n-work/terrace-command-seed.solid | Hole 1 #5 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-04/review-n-work/terrace-command.solid | Linear Pattern 1 #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-04/review-n-work/tolerance-commands-50.solid | Linear Pattern 1 #3 | exact | 82146018.366022 mm3 | 1678451.3021 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/cbore-overlap-1e-5.solid | Row 3 #3 | exact | 17871.194701 mm3 | 5487.9646 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/cbore-overlap-3.solid | Row 3 #3 | approximate (the exact kernel could not verify this shape) | about 17796.299548 mm3 | 5537.9208 mm2
docs/notes/2026-12-05/review-r-work/parts/cbore-overlap-5.solid | Row 3 #3 | exact | 17768.486959 mm3 | 5547.2679 mm2 | 13 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/circular-37.solid | Row 3 #3 | exact | 63717.256661 mm3 | 11388.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/context-LinearPattern-delete.solid | First #1 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-r-work/parts/context-LinearPattern-delete.solid | Second #2 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-r-work/parts/context-LinearPattern-delete.solid | Third #3 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-r-work/parts/count-60.solid | Row 3 #3 | exact | 63905.752220 mm3 | 11576.9911 mm2 | 126 faces | 132 edges
docs/notes/2026-12-05/review-r-work/parts/csink-overlap-5.solid | Row 3 #3 | exact | 17831.034852 mm3 | 5496.3539 mm2 | 12 faces | 21 edges
docs/notes/2026-12-05/review-r-work/parts/cutter-skin-flat-context.solid | Stock #1 | exact | 42240.000000 mm3 | 7712.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-r-work/parts/cutter-skin-flat-row.solid | Cut pocket #4 | exact | 22376.922433 mm3 | 9922.2049 mm2 | 31 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/cutter-skin-flat.solid | Stock #1 | exact | 42240.000000 mm3 | 7712.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-r-work/parts/cutter-ui.solid | Cut pocket #4 | exact | 22376.922345 mm3 | 9922.2049 mm2 | 31 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/grid-3x2.solid | Grid #3 | exact | 63151.769984 mm3 | 11765.4867 mm2 | 18 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/half-off-edge-through.solid | Row 3 #3 | exact | 63151.769984 mm3 | 11560.6637 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/legacy-block500--1.9.solid | Row 3 #3 | exact | 1599987.433629 mm3 | 126412.5664 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/legacy-block500--10.1.solid | Row 3 #3 | failed: Hole 1: The face is no longer at the stored point. Pick it again.
docs/notes/2026-12-05/review-r-work/parts/legacy-block500--2.1.solid | Row 3 #3 | exact | 1599987.433629 mm3 | 126412.5664 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/legacy-block500--9.9.solid | Row 3 #3 | exact | 1599987.433629 mm3 | 126412.5664 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/legacy-block500-1.9.solid | Row 3 #3 | exact | 1599987.433629 mm3 | 126412.5664 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/legacy-block500-2.1.solid | Row 3 #3 | failed: Hole 1: The face is no longer at the stored point. Pick it again.
docs/notes/2026-12-05/review-r-work/parts/legacy-plate1-1.9.solid | Row 3 #3 | exact | 3187.433629 mm3 | 6652.5664 mm2 | 10 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/legacy-plate1-2.1.solid | Row 3 #3 | failed: Hole 1: The face is no longer at the stored point. Pick it again.
docs/notes/2026-12-05/review-r-work/parts/lens-4.solid | Row 3 #3 | exact | 63637.834633 mm3 | 11381.8151 mm2 | 11 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/main-cbore-overlap-3.solid | Row 3 #3 | approximate (the exact kernel could not verify this shape) | about 17796.299548 mm3 | 5537.9208 mm2
docs/notes/2026-12-05/review-r-work/parts/main-cbore-overlap-5.solid | Row 3 #3 | exact | 17768.486959 mm3 | 5547.2679 mm2 | 13 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/main-csink-overlap-5.solid | Row 3 #3 | exact | 17831.034852 mm3 | 5496.3539 mm2 | 12 faces | 21 edges
docs/notes/2026-12-05/review-r-work/parts/main-lens-4.solid | Row 3 #3 | exact | 63637.834633 mm3 | 11381.8151 mm2 | 11 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/main-seat-over-fillet.solid | Row 4 #4 | exact | 17813.252205 mm3 | 5445.4734 mm2 | 11 faces | 17 edges
docs/notes/2026-12-05/review-r-work/parts/main-seat-tangent-edge.solid | Row 3 #3 | approximate (the exact kernel could not verify this shape) | about 17742.716247 mm3 | 5575.8734 mm2
docs/notes/2026-12-05/review-r-work/parts/main-tangent-6.solid | Row 3 #3 | approximate (the exact kernel could not verify this shape) | about 63576.423090 mm3 | 11482.6536 mm2
docs/notes/2026-12-05/review-r-work/parts/main-three-points-seed.solid | Hole 1 #3 | exact | 23497.345175 mm3 | 5652.3893 mm2 | 8 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/minimum-cutter.solid | Cut 1 #3 | exact | 23400.000000 mm3 | 5440.0000 mm2 | 11 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/mirror-own-axis.solid | Row 3 #3 | exact | 63858.628331 mm3 | 11294.2478 mm2 | 8 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/multi-3-14-reopen.solid | Linear Pattern 1 #4 | exact | 22743.362939 mm3 | 6330.9734 mm2 | 11 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/multi-3-14.solid | Linear Pattern 1 #4 | exact | 22743.362939 mm3 | 6330.9734 mm2 | 11 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/multi-3-20.solid | Linear Pattern 1 #4 | exact | 22994.690351 mm3 | 6104.7787 mm2 | 10 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/multi-4-14.solid | Linear Pattern 1 #4 | exact | 22743.362939 mm3 | 6330.9734 mm2 | 11 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/multi-ui.solid | Linear Pattern 1 #4 | exact | 22743.362939 mm3 | 6330.9734 mm2 | 11 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/nest-cbore-edge.solid | Fillet 1 #4 | exact | 63708.053109 mm3 | 11339.8761 mm2 | 15 faces | 21 edges
docs/notes/2026-12-05/review-r-work/parts/nest-legacy-1.9.solid | Fillet 1 #4 | exact | 63777.168147 mm3 | 11352.4425 mm2 | 13 faces | 19 edges
docs/notes/2026-12-05/review-r-work/parts/nest-pocket.solid | Fillet 1 #6 | exact | 63040.000000 mm3 | 11609.6106 mm2 | 16 faces | 29 edges
docs/notes/2026-12-05/review-r-work/parts/nested-0-1.solid | Fillet 1 #4 | exact | 22277.787747 mm3 | 6133.8583 mm2 | 10 faces | 19 edges
docs/notes/2026-12-05/review-r-work/parts/next-nothing-next.solid | Row 5 #5 | exact | 63024.070811 mm3 | 12270.7964 mm2 | 11 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/nohole-pad-0.solid | Stepped stock #3 | approximate (a dimension is outside the exact size range) | about 48000.012800 mm3 | 9200.0064 mm2
docs/notes/2026-12-05/review-r-work/parts/nohole-pad-1000000.solid | Stepped stock #3 | approximate (a dimension is outside the exact size range) | about 48000.012800 mm3 | 9200.0064 mm2
docs/notes/2026-12-05/review-r-work/parts/nohole-pad-201000.solid | Stepped stock #3 | approximate (a dimension is outside the exact size range) | about 48000.012800 mm3 | 9200.0064 mm2
docs/notes/2026-12-05/review-r-work/parts/nohole-slot-0.solid | Slotted #3 | exact | 47520.000000 mm3 | 9288.0000 mm2 | 10 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/nohole-slot-1000000.solid | Slotted #3 | exact | 47520.000000 mm3 | 9288.0000 mm2 | 10 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/nohole-slot-201000.solid | Slotted #3 | exact | 47520.000000 mm3 | 9288.0000 mm2 | 10 faces | 24 edges
docs/notes/2026-12-05/review-r-work/parts/over-deep-pocket-words-branch.solid | Row 5 #5 | exact | 63137.168147 mm3 | 11582.8319 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/over-deep-pocket-words-main.solid | Row 5 #5 | exact | 63137.168147 mm3 | 11582.8319 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/over-deep-pocket.solid | Row 5 #5 | exact | 63137.168147 mm3 | 11582.8319 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/own-axis-360x4.solid | Row 3 #3 | exact | 63858.628331 mm3 | 11294.2478 mm2 | 8 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/partial-author-reopen.solid | Fillet 1 #4 | exact | 22277.787747 mm3 | 6133.8583 mm2 | 10 faces | 19 edges
docs/notes/2026-12-05/review-r-work/parts/partial-author.solid | Fillet 1 #4 | exact | 22277.787747 mm3 | 6133.8583 mm2 | 10 faces | 19 edges
docs/notes/2026-12-05/review-r-work/parts/placed-step-0-0.0002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.710238 mm3 | 9275.3807 mm2
docs/notes/2026-12-05/review-r-work/parts/placed-step-1000000-0.0002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.710238 mm3 | 9275.3807 mm2
docs/notes/2026-12-05/review-r-work/parts/placed-step-1000000-0.002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.825438 mm3 | 9275.4383 mm2
docs/notes/2026-12-05/review-r-work/parts/placed-step-201000-0.0002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.710238 mm3 | 9275.3807 mm2
docs/notes/2026-12-05/review-r-work/parts/placed-step-201000-0.002.solid | Copies #5 | approximate (a dimension is outside the exact size range) | about 47924.825438 mm3 | 9275.4383 mm2
docs/notes/2026-12-05/review-r-work/parts/round-face-circular4-reopen.solid | Row 3 #3 | exact | 27564.697992 mm3 | 5819.8700 mm2 | 7 faces | 11 edges
docs/notes/2026-12-05/review-r-work/parts/round-face-circular4.solid | Row 3 #3 | exact | 27564.697992 mm3 | 5819.8700 mm2 | 7 faces | 11 edges
docs/notes/2026-12-05/review-r-work/parts/roundseat-cbore-alone.solid | Hole 1 #2 | approximate (a hole on a curved face needs a flat entry for an exact cut) | about 28095.084212 mm3 | 5273.6753 mm2
docs/notes/2026-12-05/review-r-work/parts/roundseat-cbore-circ4.solid | Row 3 #3 | exact | 27698.200650 mm3 | 5556.7384 mm2 | 19 faces | 19 edges
docs/notes/2026-12-05/review-r-work/parts/roundseat-cbore-liny.solid | Row 3 #3 | exact | 27986.266997 mm3 | 5370.1831 mm2 | 11 faces | 12 edges
docs/notes/2026-12-05/review-r-work/parts/roundseat-csink-alone.solid | Hole 1 #2 | approximate (a hole on a curved face needs a flat entry for an exact cut) | about 28135.773294 mm3 | 5243.8163 mm2
docs/notes/2026-12-05/review-r-work/parts/roundseat-csink-circ4.solid | Row 3 #3 | exact | 27861.359323 mm3 | 5436.8069 mm2 | 15 faces | 15 edges
docs/notes/2026-12-05/review-r-work/parts/seat-Counterbore-28.solid | Linear Pattern 1 #3 | exact | 17742.389402 mm3 | 5575.9292 mm2 | 14 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/seat-Countersink-28.solid | Linear Pattern 1 #3 | exact | 17823.547213 mm3 | 5501.7589 mm2 | 12 faces | 18 edges
docs/notes/2026-12-05/review-r-work/parts/seat-before-fillet.solid | Row 4 #4 | exact | 17684.446907 mm3 | 5533.4380 mm2 | 15 faces | 21 edges
docs/notes/2026-12-05/review-r-work/parts/seat-command.solid | Linear Pattern 1 #3 | exact | 17742.389402 mm3 | 5575.9292 mm2 | 14 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/seat-over-fillet-reopen.solid | Row 4 #4 | exact | 17813.252205 mm3 | 5445.4734 mm2 | 11 faces | 17 edges
docs/notes/2026-12-05/review-r-work/parts/seat-over-fillet.solid | Row 4 #4 | exact | 17813.252205 mm3 | 5445.4734 mm2 | 11 faces | 17 edges
docs/notes/2026-12-05/review-r-work/parts/seat-tangent-edge.solid | Row 3 #3 | approximate (the exact kernel could not verify this shape) | about 17742.716247 mm3 | 5575.8734 mm2
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-outside-bore-blind-Linear.solid | Copies #5 | exact | 26156.526569 mm3 | 9917.0796 mm2 | 18 faces | 32 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-outside-bore-next-Linear.solid | Copies #5 | exact | 26142.389402 mm3 | 9907.6549 mm2 | 16 faces | 32 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-outside-sink-blind-Linear.solid | Copies #5 | exact | 26237.684380 mm3 | 9842.9094 mm2 | 16 faces | 30 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-outside-sink-next-Linear.solid | Copies #5 | exact | 26223.547213 mm3 | 9833.4846 mm2 | 14 faces | 30 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-slot-bore-blind-Linear.solid | Copies #7 | exact | 25996.526569 mm3 | 10069.0796 mm2 | 22 faces | 44 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-slot-bore-next-Linear.solid | Copies #7 | exact | 25982.389402 mm3 | 10059.6549 mm2 | 20 faces | 44 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-slot-sink-blind-Linear.solid | Copies #7 | exact | 26077.684380 mm3 | 9994.9094 mm2 | 20 faces | 42 edges
docs/notes/2026-12-05/review-r-work/parts/seatmatrix-slot-sink-next-Linear.solid | Copies #7 | exact | 26063.547213 mm3 | 9985.4846 mm2 | 18 faces | 42 edges
docs/notes/2026-12-05/review-r-work/parts/sink-wider-than-plate.solid | Row 3 #3 | exact | 6764.365819 mm3 | 4353.0171 mm2 | 8 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/spacing-neg20.solid | Row 3 #3 | exact | 63787.942496 mm3 | 11311.3717 mm2 | 11 faces | 22 edges
docs/notes/2026-12-05/review-r-work/parts/tangent-6.solid | Row 3 #3 | approximate (the exact kernel could not verify this shape) | about 63576.423090 mm3 | 11482.6536 mm2
docs/notes/2026-12-05/review-r-work/parts/tapped.solid | Row 3 #3 | exact | 63667.493834 mm3 | 11516.6725 mm2 | 12 faces | 18 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-command-seed.solid | Hole 1 #5 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-command.solid | Linear Pattern 1 #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-face-0-Circular-pattern.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-face-0-Linear-pattern.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-face-0-Mirror-pattern.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Circular-pattern-words-branch.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Circular-pattern.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Linear-pattern-words-branch.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Linear-pattern.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Mirror-pattern.solid | Copies #6 | exact | 47796.601776 mm3 | 9339.3982 mm2 | 13 faces | 26 edges
docs/notes/2026-12-05/review-r-work/parts/three-deep-reopen.solid | Row 5 #5 | exact | 63396.814211 mm3 | 11803.1858 mm2 | 22 faces | 28 edges
docs/notes/2026-12-05/review-r-work/parts/three-deep.solid | Row 5 #5 | exact | 63396.814211 mm3 | 11803.1858 mm2 | 22 faces | 28 edges
docs/notes/2026-12-05/review-r-work/parts/three-points-one-off-reopen.solid | Linear Pattern 1 #4 | exact | 22994.690351 mm3 | 6104.7787 mm2 | 10 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/three-points-one-off.solid | Linear Pattern 1 #4 | exact | 22994.690351 mm3 | 6104.7787 mm2 | 10 faces | 20 edges
docs/notes/2026-12-05/review-r-work/parts/three-points-seed.solid | Hole 1 #3 | exact | 23497.345175 mm3 | 5652.3893 mm2 | 8 faces | 16 edges
docs/notes/2026-12-05/review-r-work/parts/through-stepped.solid | Row 5 #5 | exact | 71497.345175 mm3 | 12852.3893 mm2 | 12 faces | 28 edges
docs/notes/2026-12-05/review-r-work/parts/tilt-x-far.solid | Row 3 #3 | exact | 63575.884992 mm3 | 11482.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-05/review-r-work/parts/tilt-z-far.solid | Row 3 #3 | exact | 63575.884992 mm3 | 11482.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-5-200-0.00000100.solid | Linear Pattern 1 #3 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-5-200-0.00000110.solid | Linear Pattern 1 #3 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-5-200-0.00001000.solid | Linear Pattern 1 #3 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-50-1000-0.00000100.solid | Linear Pattern 1 #3 | exact | 82146018.366022 mm3 | 1678451.3021 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-50-1000-0.00000110.solid | Linear Pattern 1 #3 | exact | 82146018.366022 mm3 | 1678451.3021 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-50-1000-0.00001000.solid | Linear Pattern 1 #3 | exact | 82146018.366022 mm3 | 1678451.3021 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-r-work/parts/tolerance-commands-50.solid | Linear Pattern 1 #3 | exact | 82146018.366022 mm3 | 1678451.3021 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-t-work/blank-built.solid | Extrude 1 #2 | exact | 34749.824304 mm3 | 9836.0142 mm2 | 6 faces | 8 edges
docs/notes/2026-12-05/review-t-work/blank.solid | Extrude 1 #2 | exact | 34749.824304 mm3 | 9836.0142 mm2 | 6 faces | 8 edges
docs/notes/2026-12-05/review-t-work/cap-active-trimmed.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-05/review-t-work/cap-active.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-05/review-t-work/cap-driving-trim.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-05/review-t-work/cap-preview.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-05/review-t-work/cleaned-resized-built.solid | Extrude 1 #2 | exact | 34749.824304 mm3 | 9836.0142 mm2 | 6 faces | 8 edges
docs/notes/2026-12-05/review-t-work/cleaned-resized.solid | Extrude 1 #2 | exact | 34749.824304 mm3 | 9836.0142 mm2 | 6 faces | 8 edges
docs/notes/2026-12-05/review-t-work/construction-reference-window-saved.solid | Box 1 #1 | exact | 48000.000000 mm3 | 12400.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-t-work/construction-reference-window.solid | Box 1 #1 | exact | 48000.000000 mm3 | 12400.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-t-work/face-click-saved.solid | Box 1 #1 | exact | 48000.000000 mm3 | 12400.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-t-work/face-click.solid | Box 1 #1 | exact | 48000.000000 mm3 | 12400.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-t-work/face-probe.solid | Box 1 #1 | exact | 48000.000000 mm3 | 12400.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-t-work/lever-built-branch.solid | Fillet 1 #14 | failed: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-05/review-t-work/lever-built-main.solid | Fillet 1 #14 | failed: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-05/review-t-work/lever.solid | Extrude 1 #2 | exact | 7018.333543 mm3 | 2854.3467 mm2 | 8 faces | 12 edges
docs/notes/2026-12-05/review-t-work/locked-window-branch.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/locked-window-main.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/locked/locked-123.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/locked/locked-231.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/locked/locked-312.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/old-body-window-branch-saved.solid | Extrude 1 #2 | exact | 3141.598676 mm3 | 1256.6389 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/old-body-window-branch.solid | Extrude 1 #2 | exact | 3141.598676 mm3 | 1256.6389 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/old-body-window-main-saved.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/old-body-window-main.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/old-body/tangent-extruded.solid | Extrude 1 #2 | exact | 3141.592654 mm3 | 1256.6371 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-t-work/resized-extrude.solid | Extrude 1 #2 | exact | 7018.333543 mm3 | 2854.3467 mm2 | 8 faces | 12 edges
docs/notes/2026-12-05/review-t-work/semicircle-boss-main.solid | Extrude 1 #2 | exact | 392.699082 mm3 | 335.6194 mm2 | 5 faces | 8 edges
docs/notes/2026-12-05/review-t-work/semicircle-window-branch.solid | Extrude 1 #2 | exact | 392.699082 mm3 | 335.6194 mm2 | 5 faces | 8 edges
docs/notes/2026-12-05/review-t-work/semicircle-window-main-saved.solid | Extrude 1 #2 | exact | 392.699082 mm3 | 335.6194 mm2 | 5 faces | 8 edges
docs/notes/2026-12-05/review-t-work/semicircle-window-main.solid | Extrude 1 #2 | exact | 392.699082 mm3 | 335.6194 mm2 | 5 faces | 8 edges
docs/notes/2026-12-05/review-t-work/side/attached-window.solid | Box 1 #1 | exact | 48000.000000 mm3 | 12400.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-t-work/side/rebuilding-before.solid | Hole 2 #16 | exact | 85877.942330 mm3 | 24683.3243 mm2 | 28 faces | 30 edges
docs/notes/2026-12-05/review-t-work/uninterrupted-lever-built.solid | Extrude 1 #2 | exact | 34749.824304 mm3 | 9836.0142 mm2 | 6 faces | 8 edges
docs/notes/2026-12-05/review-t-work/uninterrupted-lever.solid | Extrude 1 #2 | exact | 34749.824304 mm3 | 9836.0142 mm2 | 6 faces | 8 edges
docs/notes/2026-12-05/review-w-work/parts/all-corner.solid | Feature 2 #2 | exact | 9822.265362 mm3 | 2521.8760 mm2 | 26 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/arc-sweep-hole.solid | Feature 4 #4 | approximate (this sweep needs a straight path for an exact build) | about 1536.761561 mm3 | 963.5514 mm2
docs/notes/2026-12-05/review-w-work/parts/arc-sweep.solid | Feature 3 #3 | approximate (this sweep needs a straight path for an exact build) | about 1578.134807 mm3 | 890.2226 mm2
docs/notes/2026-12-05/review-w-work/parts/ball-bore.solid | Feature 3 #3 | approximate (a ball inside a combination is built from triangles) | about 6045.382580 mm3 | 2271.6344 mm2
docs/notes/2026-12-05/review-w-work/parts/ball-trim-axial.solid | Feature 4 #4 | exact | 7092.210435 mm3 | 1986.5884 mm2 | 2 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/ball-trim-oblique.solid | Feature 4 #4 | exact | 7092.210469 mm3 | 1986.5884 mm2 | 2 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/ball-trim-pole.solid | Feature 4 #4 | exact | 7147.237504 mm3 | 1899.3505 mm2 | 2 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/ball-trim-transverse.solid | Feature 4 #4 | exact | 7092.210578 mm3 | 1986.5884 mm2 | 2 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/boolean-1e-5.solid | Feature 4 #4 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 18 edges
docs/notes/2026-12-05/review-w-work/parts/boolean-3e-5.solid | Feature 4 #4 | exact | 164291.976732 mm3 | 31926.1171 mm2 | 9 faces | 18 edges
docs/notes/2026-12-05/review-w-work/parts/breakout.solid | Feature 3 #3 | exact | 23015.943286 mm3 | 5260.0660 mm2 | 8 faces | 18 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0004-at-1000000.solid | thin spline box #1 | exact | 0.080000 mm3 | 400.0240 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0004-at-10000000.solid | thin spline box #1 | exact | 0.080000 mm3 | 400.0240 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0004-world-1000000.solid | thin spline box #1 | exact | 0.080000 mm3 | 400.0240 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0004-world-10000000.solid | thin spline box #1 | exact | 0.080000 mm3 | 400.0240 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0004.solid | thin spline box #1 | exact | 0.080000 mm3 | 400.0240 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0009-at-1000000.solid | thin spline box #1 | exact | 0.180000 mm3 | 400.0540 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0009-at-10000000.solid | thin spline box #1 | exact | 0.180000 mm3 | 400.0540 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0009-world-1000000.solid | thin spline box #1 | exact | 0.180000 mm3 | 400.0540 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0009-world-10000000.solid | thin spline box #1 | exact | 0.180000 mm3 | 400.0540 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0009.solid | thin spline box #1 | exact | 0.180000 mm3 | 400.0540 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0011-at-1000000.solid | thin spline box #1 | exact | 0.220000 mm3 | 400.0660 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0011-at-10000000.solid | thin spline box #1 | exact | 0.220000 mm3 | 400.0660 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0011-world-1000000.solid | thin spline box #1 | exact | 0.220000 mm3 | 400.0660 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0011-world-10000000.solid | thin spline box #1 | exact | 0.220000 mm3 | 400.0660 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.0011.solid | thin spline box #1 | exact | 0.220000 mm3 | 400.0660 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.002-at-1000000.solid | thin spline box #1 | exact | 0.400000 mm3 | 400.1200 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.002-at-10000000.solid | thin spline box #1 | exact | 0.400000 mm3 | 400.1200 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.002-world-1000000.solid | thin spline box #1 | exact | 0.400000 mm3 | 400.1200 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.002-world-10000000.solid | thin spline box #1 | exact | 0.400000 mm3 | 400.1200 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.002.solid | thin spline box #1 | exact | 0.400000 mm3 | 400.1200 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.02-at-1000000.solid | thin spline box #1 | exact | 4.000000 mm3 | 401.2000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.02-at-10000000.solid | thin spline box #1 | exact | 4.000000 mm3 | 401.2000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.02-world-1000000.solid | thin spline box #1 | exact | 4.000000 mm3 | 401.2000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.02-world-10000000.solid | thin spline box #1 | exact | 4.000000 mm3 | 401.2000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.02.solid | thin spline box #1 | exact | 4.000000 mm3 | 401.2000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.2-at-1000000.solid | thin spline box #1 | exact | 40.000000 mm3 | 412.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.2-at-10000000.solid | thin spline box #1 | exact | 40.000000 mm3 | 412.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/chart-0.2.solid | thin spline box #1 | exact | 40.000000 mm3 | 412.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/circle-square-loft-hole.solid | Feature 4 #4 | approximate (a loft between a round and a straight-sided section uses triangles) | about 1807.762644 mm3 | 1040.3014 mm2
docs/notes/2026-12-05/review-w-work/parts/circle-square-loft.solid | Feature 3 #3 | approximate (a loft between a round and a straight-sided section uses triangles) | about 1870.514779 mm3 | 920.9528 mm2
docs/notes/2026-12-05/review-w-work/parts/coax-intersection0.solid | Feature 5 #5 | approximate (the exact kernel could not verify this shape) | about 164311.903553 mm3 | 31924.3234 mm2
docs/notes/2026-12-05/review-w-work/parts/coax-intersection1.solid | Feature 5 #5 | exact | 164291.973900 mm3 | 31926.1176 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/coax-opposed-through-1.solid | Feature 3 #3 | exact | 164291.974214 mm3 | 31926.1179 mm2 | 9 faces | 15 edges
docs/notes/2026-12-05/review-w-work/parts/coax-opposed-through-100.solid | Feature 3 #3 | exact | 164292.005316 mm3 | 31926.1116 mm2 | 9 faces | 15 edges
docs/notes/2026-12-05/review-w-work/parts/coax-opposed-through-199.solid | Feature 3 #3 | exact | 164292.036418 mm3 | 31926.1054 mm2 | 9 faces | 15 edges
docs/notes/2026-12-05/review-w-work/parts/coax-opposed-through-50.solid | Feature 3 #3 | exact | 164291.989608 mm3 | 31926.1148 mm2 | 9 faces | 15 edges
docs/notes/2026-12-05/review-w-work/parts/coax-union0.solid | Feature 5 #5 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/coax-union1.solid | Feature 5 #5 | approximate (the exact kernel could not verify this shape) | about 164311.966305 mm3 | 31924.3114 mm2
docs/notes/2026-12-05/review-w-work/parts/concentric-blind.solid | Feature 3 #3 | exact | 164292.008458 mm3 | 31926.1110 mm2 | 8 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/concentric-tools.solid | Feature 4 #4 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/concentric.solid | Feature 3 #3 | failed: The hole axis no longer meets the body.
docs/notes/2026-12-05/review-w-work/parts/cone-apex-bore.solid | Feature 4 #4 | exact | 1334.129680 mm3 | 958.7426 mm2 | 3 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/cone-bore.solid | Feature 3 #3 | approximate (a pointed cone inside a combination is built from triangles) | about 1332.436995 mm3 | 958.1053 mm2
docs/notes/2026-12-05/review-w-work/parts/cone-cross-0.solid | Feature 3 #3 | exact | 2056.730763 mm3 | 1117.6566 mm2 | 4 faces | 5 edges
docs/notes/2026-12-05/review-w-work/parts/cone-cross-2.2.solid | Feature 3 #3 | exact | 2067.840370 mm3 | 1103.4908 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/conical-tool-cross.solid | Feature 3 #3 | exact | 4858.555065 mm3 | 1835.5897 mm2 | 4 faces | 5 edges
docs/notes/2026-12-05/review-w-work/parts/conical-tool.solid | Feature 3 #3 | exact | 5194.099854 mm3 | 2271.9012 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/cross-block.solid | Feature 4 #4 | exact | 45317.533702 mm3 | 9240.4778 mm2 | 8 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/cross-near-axis.solid | Feature 4 #4 | exact | 45350.055997 mm3 | 9225.3944 mm2 | 9 faces | 19 edges
docs/notes/2026-12-05/review-w-work/parts/cross-near-touch.solid | Feature 4 #4 | exact | 45141.150685 mm3 | 9413.7167 mm2 | 8 faces | 16 edges
docs/notes/2026-12-05/review-w-work/parts/decision-0.009.solid | Feature 3 #3 | exact | 1000000.000388 mm3 | 60000.0000 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/decision-0.01.solid | Feature 3 #3 | exact | 1000000.000350 mm3 | 60000.0000 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/decision-0.012.solid | Feature 3 #3 | exact | 1000000.000262 mm3 | 60000.0000 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/decision-0.015.solid | Feature 3 #3 | exact | 1000000.000100 mm3 | 60000.0000 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/decision-0.018.solid | Feature 3 #3 | exact | 999999.999902 mm3 | 60000.0000 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/decision-0.023.solid | Feature 3 #3 | exact | 999999.999492 mm3 | 60000.0000 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/decision-stock.solid | Feature 1 #1 | exact | 1000000.000550 mm3 | 60000.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/draft-pocket.solid | Feature 4 #4 | exact | 17594.784014 mm3 | 4354.4810 mm2 | 8 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/fillet-axial-bore.solid | Feature 4 #4 | exact | 23188.333005 mm3 | 5360.6802 mm2 | 9 faces | 19 edges
docs/notes/2026-12-05/review-w-work/parts/fillet-with-bore.solid | Feature 4 #4 | approximate (the exact kernel could not verify this shape) | about 23620.699808 mm3 | 5332.4235 mm2
docs/notes/2026-12-05/review-w-work/parts/frustum-bore.solid | Feature 3 #3 | exact | 1393.689041 mm3 | 1042.7748 mm2 | 3 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/grazing.solid | Feature 3 #3 | exact | 23999.915698 mm3 | 5200.0000 mm2 | 8 faces | 18 edges
docs/notes/2026-12-05/review-w-work/parts/hundred-metres.solid | Feature 3 #3 | exact | 39999999996.858406 mm3 | 20001600010.9956 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/import-export-ball.solid | replay-ball #1 | exact | 4188.790205 mm3 | 1256.6371 mm2 | 1 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/import-export-cross.solid | replay-cross #1 | exact | 12316.306495 mm3 | 3365.1273 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/import-export-frustum.solid | replay-cone #1 | exact | 816.814090 mm3 | 515.8288 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/import-hand-bracket.solid | bracket #1 | exact | 96115.920923 mm3 | 26732.8219 mm2 | 24 faces | 56 edges
docs/notes/2026-12-05/review-w-work/parts/inclined-15-2.solid | Feature 3 #3 | approximate (the exact surface failed its triangle check) | about 36706.873215 mm3 | 9005.4227 mm2
docs/notes/2026-12-05/review-w-work/parts/inclined-30-0.solid | Feature 3 #3 | exact | 37198.983013 mm3 | 8615.2102 mm2 | 4 faces | 5 edges
docs/notes/2026-12-05/review-w-work/parts/inclined-30-4.solid | Feature 3 #3 | exact | 37241.724889 mm3 | 8566.8056 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/inclined-30-7.99999.solid | Feature 3 #3 | approximate (the exact surface failed its triangle check) | about 37365.027309 mm3 | 8330.1082 mm2
docs/notes/2026-12-05/review-w-work/parts/inclined-45-11.98.solid | Feature 3 #3 | exact | 37699.103915 mm3 | 8168.1425 mm2 | 4 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/inclined-45-8.solid | Feature 3 #3 | approximate (the exact kernel could not verify this shape) | about 37448.869627 mm3 | 8281.7330 mm2
docs/notes/2026-12-05/review-w-work/parts/inclined-67-6.solid | Feature 3 #3 | exact | 37483.439027 mm3 | 8346.0464 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/inclined-67-8.00001.solid | Feature 3 #3 | approximate (the exact surface failed its triangle check) | about 37495.794515 mm3 | 8254.6584 mm2
docs/notes/2026-12-05/review-w-work/parts/inclined-90-9.25.solid | Feature 3 #3 | exact | 37617.014865 mm3 | 8196.3380 mm2 | 5 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-1.5.solid | Feature 3 #3 | exact | 23858.628331 mm3 | 5374.3584 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-1.solid | Feature 3 #3 | exact | 23937.168147 mm3 | 5319.3805 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-2.5.solid | Feature 3 #3 | exact | 23607.300918 mm3 | 5474.8894 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-2.75.solid | Feature 3 #3 | exact | 23524.834111 mm3 | 5498.0586 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-2.solid | Feature 3 #3 | exact | 23748.672588 mm3 | 5426.1947 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-3.1.solid | Feature 3 #3 | exact | 23396.185892 mm3 | 5529.1761 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-3.2.solid | Feature 3 #3 | exact | 23356.601825 mm3 | 5537.7840 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-3.25.solid | Feature 3 #3 | exact | 23336.338552 mm3 | 5542.0409 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-3.3.solid | Feature 3 #3 | exact | 23315.761120 mm3 | 5546.2663 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-3.5.solid | Feature 3 #3 | exact | 23230.309800 mm3 | 5562.8540 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-4.5.solid | Feature 3 #3 | exact | 22727.654975 mm3 | 5638.2522 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-4.solid | Feature 3 #3 | exact | 22994.690351 mm3 | 5602.1239 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-5.5.solid | Feature 3 #3 | exact | 22099.336445 mm3 | 5701.0840 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/million-radius-5.solid | Feature 3 #3 | exact | 22429.203673 mm3 | 5671.2389 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/mirror-cross.solid | Feature 4 #4 | exact | 24632.612983 mm3 | 6730.2546 mm2 | 8 faces | 8 edges
docs/notes/2026-12-05/review-w-work/parts/mirror-fillet.solid | Feature 3 #3 | exact | 12463.318935 mm3 | 3658.4819 mm2 | 8 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/mirror-pole.solid | Feature 5 #5 | exact | 14294.475009 mm3 | 3798.7010 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/mirror-round.solid | Feature 2 #2 | exact | 5541.769441 mm3 | 2199.1149 mm2 | 6 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/near-cross--1e-05.solid | Feature 4 #4 | exact | 45350.055997 mm3 | 9225.3944 mm2 | 9 faces | 19 edges
docs/notes/2026-12-05/review-w-work/parts/near-cross-0.0001.solid | Feature 4 #4 | exact | 45350.055997 mm3 | 9225.3944 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/near-cross-0.001.solid | Feature 4 #4 | exact | 45350.055987 mm3 | 9225.3944 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/near-cross-0.01.solid | Feature 4 #4 | exact | 45350.055049 mm3 | 9225.3949 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/near-cross-0.1.solid | Feature 4 #4 | exact | 45349.961140 mm3 | 9225.4407 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/near-cross-1e-06.solid | Feature 4 #4 | exact | 45350.055997 mm3 | 9225.3944 mm2 | 9 faces | 19 edges
docs/notes/2026-12-05/review-w-work/parts/nurbs-loft-hole.solid | Feature 2 #2 | exact | 1865.525984 mm3 | 946.0726 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/nurbs-loft.solid | circle to square NURBS loft #1 | exact | 1876.808021 mm3 | 921.0155 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/opposed-1e-5.solid | Feature 3 #3 | failed: The hole axis no longer meets the body.
docs/notes/2026-12-05/review-w-work/parts/opposed-3e-5.solid | Feature 3 #3 | failed: The hole axis no longer meets the body.
docs/notes/2026-12-05/review-w-work/parts/opposed-blind.solid | Feature 3 #3 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 8 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/parted.solid | Feature 3 #3 | exact | 21600.000000 mm3 | 6000.0000 mm2 | 12 faces | 24 edges
docs/notes/2026-12-05/review-w-work/parts/pattern-cross.solid | Feature 4 #4 | exact | 36948.919474 mm3 | 10095.3820 mm2 | 12 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/pattern-fillet.solid | Feature 3 #3 | exact | 18694.978402 mm3 | 5487.7229 mm2 | 12 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/pattern-pole.solid | Feature 5 #5 | exact | 21441.712513 mm3 | 5698.0515 mm2 | 6 faces | 6 edges
docs/notes/2026-12-05/review-w-work/parts/pattern-round.solid | Feature 2 #2 | exact | 5089.380099 mm3 | 2375.0440 mm2 | 9 faces | 6 edges
docs/notes/2026-12-05/review-w-work/parts/ph-spline-cut.solid | Feature 3 #3 | exact | 3174.861360 mm3 | 1644.0043 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/ph-spline-end-hole.solid | Feature 2 #2 | exact | 3162.857419 mm3 | 1665.6365 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/ph-spline-hole.solid | Feature 2 #2 | approximate (a hole on a curved face needs a flat entry for an exact cut) | about 3170.883386 mm3 | 1643.2966 mm2
docs/notes/2026-12-05/review-w-work/parts/ph-spline.solid | PH spline sweep #1 | exact | 3200.000000 mm3 | 1600.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/placed-million.solid | Feature 3 #3 | exact | 23434.513322 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/placed-zero.solid | Feature 3 #3 | exact | 23434.513322 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/primitive-torus-bore.solid | Feature 3 #3 | approximate (a torus inside a combination is built from triangles) | about 1171.264193 mm3 | 1273.9884 mm2
docs/notes/2026-12-05/review-w-work/parts/quarter-1mm.solid | Feature 2 #2 | exact | 706.858347 mm3 | 1520.8406 mm2 | 5 faces | 9 edges
docs/notes/2026-12-05/review-w-work/parts/quarter-thin.solid | Feature 2 #2 | approximate (a sketch detail is smaller than the exact surface tolerance) | about 14.125158 mm3 | 1414.6581 mm2
docs/notes/2026-12-05/review-w-work/parts/replay-ball.solid | Feature 1 #1 | exact | 4188.790205 mm3 | 1256.6371 mm2 | 1 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/replay-box.solid | Feature 1 #1 | exact | 6000.000000 mm3 | 2200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/replay-cone.solid | Feature 1 #1 | exact | 816.814090 mm3 | 515.8288 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/replay-cross.solid | Feature 3 #3 | exact | 12316.306491 mm3 | 3365.1273 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/replay-fillet.solid | Feature 2 #2 | exact | 23965.663706 mm3 | 5163.9469 mm2 | 7 faces | 13 edges
docs/notes/2026-12-05/review-w-work/parts/rib.solid | Rib 1 #5 | exact | 219357.887519 mm3 | 36605.0608 mm2 | 17 faces | 36 edges
docs/notes/2026-12-05/review-w-work/parts/round-rim-chamfer.solid | Feature 2 #2 | exact | 6165.899181 mm3 | 1806.1383 mm2 | 4 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/round-rim-fillet.solid | Feature 2 #2 | exact | 6231.659467 mm3 | 1829.2410 mm2 | 4 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-0.0001.solid | Feature 4 #4 | exact | 44822.749633 mm3 | 9302.2299 mm2 | 8 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-0.001.solid | Feature 4 #4 | exact | 44822.749541 mm3 | 9302.2300 mm2 | 8 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-0.01.solid | Feature 4 #4 | exact | 44822.743562 mm3 | 9302.2317 mm2 | 8 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-0.1.solid | Feature 4 #4 | exact | 44822.328111 mm3 | 9302.3553 mm2 | 8 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-0.solid | Feature 4 #4 | exact | 44822.749540 mm3 | 9302.2300 mm2 | 10 faces | 23 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-1.0.solid | Feature 4 #4 | exact | 44799.081815 mm3 | 9310.1721 mm2 | 8 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/saddle-1e-05.solid | Feature 4 #4 | approximate (the exact kernel could not verify this shape) | about 44826.564348 mm3 | 9302.1705 mm2
docs/notes/2026-12-05/review-w-work/parts/same-pattern-1e-5.solid | Feature 3 #3 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/same-pattern-3e-5.solid | Feature 3 #3 | exact | 164292.036732 mm3 | 31926.1057 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/seat-0.002.solid | Feature 2 #2 | exact | 17352.834176 mm3 | 4535.8980 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/seat-0.02.solid | Feature 2 #2 | exact | 17352.903425 mm3 | 4528.5625 mm2 | 9 faces | 20 edges
docs/notes/2026-12-05/review-w-work/parts/seat-1e-05.solid | Feature 2 #2 | exact | 17352.831914 mm3 | 4539.0520 mm2 | 9 faces | 21 edges
docs/notes/2026-12-05/review-w-work/parts/shallow-0.001.solid | Feature 1 #1 | exact | 50267.995773 mm3 | 7540.0737 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/shallow-1e-05.solid | Feature 1 #1 | exact | 50265.507590 mm3 | 7539.8249 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/shallow-1e-07.solid | Feature 1 #1 | exact | 50265.482709 mm3 | 7539.8224 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/shelled-fillet.solid | Feature 3 #3 | exact | 2337.569251 mm3 | 4679.3273 mm2 | 52 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x-10.solid | Feature 4 #4 | exact | 142.418780 mm3 | 289.0264 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x-11.9.solid | Feature 4 #4 | exact | 0.375943 mm3 | 15.0482 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x-3.solid | Feature 4 #4 | exact | 2290.221754 mm3 | 1102.6991 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x0.solid | Feature 4 #4 | exact | 3619.114737 mm3 | 1357.1680 mm2 | 2 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x10.solid | Feature 4 #4 | exact | 7095.810694 mm3 | 1796.9911 mm2 | 2 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x11.9.solid | Feature 4 #4 | exact | 7237.853530 mm3 | 1809.5260 mm2 | 2 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x3.solid | Feature 4 #4 | exact | 4948.007720 mm3 | 1555.0882 mm2 | 2 faces | 3 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y-10.solid | Feature 4 #4 | exact | 142.418867 mm3 | 289.0265 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y-11.9.solid | Feature 4 #4 | exact | 0.375944 mm3 | 15.0482 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y-3.solid | Feature 4 #4 | exact | 2290.221044 mm3 | 1102.6990 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y0.solid | Feature 4 #4 | exact | 3619.114737 mm3 | 1357.1680 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y10.solid | Feature 4 #4 | exact | 7095.810607 mm3 | 1796.9910 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y11.9.solid | Feature 4 #4 | exact | 7237.853530 mm3 | 1809.5260 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-y3.solid | Feature 4 #4 | exact | 4948.008429 mm3 | 1555.0884 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z-10.solid | Feature 4 #4 | exact | 142.418125 mm3 | 289.0264 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z-11.9.solid | Feature 4 #4 | exact | 0.375884 mm3 | 15.0482 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z-3.solid | Feature 4 #4 | exact | 2290.221132 mm3 | 1102.6991 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z0.solid | Feature 4 #4 | exact | 3619.114737 mm3 | 1357.1680 mm2 | 2 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z10.solid | Feature 4 #4 | exact | 7095.811349 mm3 | 1796.9911 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z11.9.solid | Feature 4 #4 | exact | 7237.853590 mm3 | 1809.5260 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z3.solid | Feature 4 #4 | exact | 4948.008342 mm3 | 1555.0882 mm2 | 2 faces | 1 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-revolved-bore.solid | Feature 4 #4 | exact | 6066.016172 mm3 | 2274.7561 mm2 | 2 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-void-0.solid | Feature 5 #5 | exact | 6714.630698 mm3 | 2123.7166 mm2 | 2 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/sphere-void-45.solid | Feature 5 #5 | exact | 6714.630698 mm3 | 2123.7166 mm2 | 2 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/step-near.solid | Feature 3 #3 | exact | 18000.000000 mm3 | 4200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/tangent.solid | Feature 3 #3 | approximate (the exact kernel could not verify this shape) | about 22431.196631 mm3 | 5671.2388 mm2
docs/notes/2026-12-05/review-w-work/parts/tiny.solid | Feature 1 #1 | approximate (a dimension is outside the exact size range) | about 0.000001 mm3 | 0.0006 mm2
docs/notes/2026-12-05/review-w-work/parts/torus-arcs-bore.solid | Feature 4 #4 | exact | 1179.014611 mm3 | 1276.0982 mm2 | 2 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/torus-bore.solid | Feature 4 #4 | approximate (revolving a circle uses triangles) | about 1175.953144 mm3 | 1274.9865 mm2
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x-12.solid | Feature 4 #4 | approximate (the exact kernel could not verify this shape) | about 155.945780 mm3 | 226.9654 mm2
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x-3.solid | Feature 4 #4 | exact | 894.355515 mm3 | 654.6754 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x0.solid | Feature 4 #4 | exact | 1065.917275 mm3 | 767.1602 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x10.solid | Feature 4 #4 | exact | 1761.182396 mm3 | 1295.4538 mm2 | 3 faces | 6 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x12.solid | Feature 4 #4 | exact | 1974.728086 mm3 | 1380.3128 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x14.99.solid | Feature 4 #4 | exact | 2131.832444 mm3 | 1421.2226 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x14.solid | Feature 4 #4 | exact | 2111.940470 mm3 | 1416.9220 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x3.solid | Feature 4 #4 | exact | 1237.479035 mm3 | 883.5616 mm2 | 4 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/torus-plane-x9.solid | Feature 4 #4 | exact | 1652.276922 mm3 | 1212.7087 mm2 | 4 faces | 6 edges
docs/notes/2026-12-05/review-w-work/parts/torus-revolved-arcs.solid | Feature 2 #2 | exact | 2131.834551 mm3 | 1421.2230 mm2 | 2 faces | 0 edges
docs/notes/2026-12-05/review-w-work/parts/torus-side-inner.solid | Feature 4 #4 | exact | 2114.357677 mm3 | 1448.7608 mm2 | 3 faces | 4 edges
docs/notes/2026-12-05/review-w-work/parts/torus-side-outer.solid | Feature 4 #4 | exact | 2113.250487 mm3 | 1451.4782 mm2 | 3 faces | 8 edges
docs/notes/2026-12-05/review-w-work/parts/torus-side-seam.solid | Feature 4 #4 | exact | 2113.537288 mm3 | 1450.7493 mm2 | 3 faces | 8 edges
docs/notes/2026-12-05/review-w-work/parts/translate-case-1000.solid | Feature 3 #3 | exact | 23434.513322 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/translate-case-100000.solid | Feature 3 #3 | exact | 23434.513322 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/translate-case-1000000-plus.solid | Feature 3 #3 | exact | 23434.513682 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/translate-case-10000000.solid | Feature 3 #3 | approximate (the exact surface failed its triangle check) | about 23435.231147 mm3 | 5520.3946 mm2
docs/notes/2026-12-05/review-w-work/parts/translate-case-million-fraction.solid | Feature 3 #3 | exact | 23434.513682 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/translate-case-minus-million.solid | Feature 3 #3 | exact | 23434.513682 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/translate-case-size-twin.solid | Feature 3 #3 | exact | 23434.513682 mm3 | 5520.4425 mm2 | 7 faces | 14 edges
docs/notes/2026-12-05/review-w-work/parts/trihedral-ball-patch.solid | Feature 2 #2 | exact | 23830.692428 mm3 | 5077.0464 mm2 | 10 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/two-radii-chain.solid | Feature 3 #3 | exact | 23781.191033 mm3 | 5037.9492 mm2 | 12 faces | 11 edges
docs/notes/2026-12-05/review-w-work/parts/two-roots.solid | Feature 1 #1 | exact | 1320.000000 mm3 | 724.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-05/review-w-work/parts/two-roots.solid | Feature 2 #2 | exact | 282.743339 mm3 | 245.0442 mm2 | 3 faces | 2 edges
docs/notes/2026-12-05/review-w-work/parts/wall-near-inside.solid | Feature 3 #3 | exact | 22429.203676 mm3 | 5670.4389 mm2 | 8 faces | 18 edges
docs/notes/2026-12-05/review-w-work/parts/wall-near-outside.solid | Feature 3 #3 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-06/by-hand-10/parts/box-throughall-23119.999.solid | Cut 1 #4 | exact | 23120.000000 mm3 | 6072.0000 mm2 | 10 faces | 24 edges
docs/notes/2026-12-06/by-hand-10/parts/bush1.solid | Chamfer 1 #13 | exact | 41677.635175 mm3 | 15415.6339 mm2 | 26 faces | 47 edges
docs/notes/2026-12-06/by-hand-10/parts/clamp.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
docs/notes/2026-12-06/by-hand-10/parts/cover-before-resave.solid | Fillet 1 #14 | exact | 71686.580090 mm3 | 20889.0097 mm2 | 37 faces | 53 edges
docs/notes/2026-12-06/by-hand-10/parts/cover-built.solid | Fillet 1 #14 | exact | 59299.619328 mm3 | 17587.4456 mm2 | 30 faces | 41 edges
docs/notes/2026-12-06/by-hand-10/parts/cover-changed.solid | Fillet 1 #14 | exact | 71686.580090 mm3 | 20889.0097 mm2 | 37 faces | 53 edges
docs/notes/2026-12-06/by-hand-10/parts/cover.solid | Fillet 1 #14 | exact | 71686.580090 mm3 | 20889.0097 mm2 | 37 faces | 53 edges
docs/notes/2026-12-06/by-hand-10/parts/lever-ch.solid | Fillet 1 #14 | exact | 31751.726373 mm3 | 11174.3839 mm2 | 20 faces | 26 edges
docs/notes/2026-12-06/by-hand-10/parts/link-before-resave.solid | Chamfer 1 #15 | exact | 58387.077496 mm3 | 18375.0047 mm2 | 28 faces | 32 edges
docs/notes/2026-12-06/by-hand-10/parts/link-built.solid | Chamfer 1 #15 | exact | 40690.892475 mm3 | 13937.0650 mm2 | 28 faces | 32 edges
docs/notes/2026-12-06/by-hand-10/parts/link-r2-fails.solid | Chamfer 1 #15 | exact | 58176.469139 mm3 | 18441.9923 mm2 | 28 faces | 32 edges
docs/notes/2026-12-06/by-hand-10/parts/link-redraw-broken.solid | Chamfer 1 #15 | failed: Sketch 4: Extrude 1 edge (Arc 1 / top) has changed its ends.
docs/notes/2026-12-06/by-hand-10/parts/link.solid | Chamfer 1 #15 | exact | 58163.491290 mm3 | 18388.0634 mm2 | 31 faces | 40 edges
docs/notes/2026-12-06/by-hand-10/parts/lt1.solid | Extrude 1 #2 | exact | 40990.439418 mm3 | 11349.6629 mm2 | 6 faces | 8 edges
docs/notes/2026-12-06/by-hand-10/parts/plate-before-resave.solid | Chamfer 1 #16 | exact | 94148.331622 mm3 | 27502.6722 mm2 | 46 faces | 80 edges
docs/notes/2026-12-06/by-hand-10/parts/plate-built.solid | Chamfer 1 #16 | exact | 79118.331622 mm3 | 22981.8194 mm2 | 47 faces | 80 edges
docs/notes/2026-12-06/by-hand-10/parts/plate-changed.solid | Chamfer 1 #16 | exact | 94148.331622 mm3 | 27502.6722 mm2 | 46 faces | 80 edges
docs/notes/2026-12-06/by-hand-10/parts/plate.solid | Chamfer 1 #16 | exact | 94148.331622 mm3 | 27502.6722 mm2 | 46 faces | 80 edges
docs/notes/2026-12-06/by-hand-10/parts/plate1.solid | Chamfer 1 #14 | failed: Rib is open at its first end: the line does not reach the part.
docs/notes/2026-12-06/by-hand-10/parts/plate6.solid | Chamfer 1 #14 | failed: Rib is open at its first end: the line does not reach the part.
docs/notes/2026-12-06/by-hand-10/parts/probe2.solid | Cut 1 #4 | exact | 23120.000000 mm3 | 6072.0000 mm2 | 10 faces | 24 edges
docs/notes/2026-12-06/by-hand-11/parts/big800.solid | Hole 1 #5 | exact | 184174601.836606 mm3 | 2487704.8623 mm2 | 11 faces | 26 edges
docs/notes/2026-12-06/by-hand-11/parts/box-blind.solid | Cut 1 #4 | exact | 23119.999120 mm3 | 6072.0010 mm2 | 10 faces | 24 edges
docs/notes/2026-12-06/by-hand-11/parts/box1.solid | Cut 3 #13 | exact | 20216.000000 mm3 | 8888.0000 mm2 | 24 faces | 72 edges
docs/notes/2026-12-06/by-hand-11/parts/box2.solid | Hole 1 #8 | exact | 21721.814241 mm3 | 7147.3318 mm2 | 13 faces | 30 edges
docs/notes/2026-12-06/by-hand-11/parts/bracket.solid | Fillet 1 #13 | exact | 96115.920555 mm3 | 26732.8218 mm2 | 24 faces | 56 edges
docs/notes/2026-12-06/by-hand-11/parts/clamp.solid | Chamfer 1 #12 | exact | 42349.601075 mm3 | 11312.9075 mm2 | 19 faces | 40 edges
docs/notes/2026-12-06/by-hand-11/parts/confuse.solid | Chamfer 1 #12 | exact | 7339.228467 mm3 | 6463.6555 mm2 | 30 faces | 70 edges
docs/notes/2026-12-06/by-hand-11/parts/confuse2.solid | Fillet 1 #12 | exact | 70537.102609 mm3 | 11959.2739 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-11/parts/cyl.solid | Hole 2 #9 | exact | 11925.969101 mm3 | 4882.9255 mm2 | 14 faces | 32 edges
docs/notes/2026-12-06/by-hand-11/parts/enc.solid | Cut 4 #31 | exact | 77379.357421 mm3 | 53199.6638 mm2 | 77 faces | 160 edges
docs/notes/2026-12-06/by-hand-11/parts/hinge-a.solid | Chamfer 1 #12 | exact | 14324.385823 mm3 | 9624.9307 mm2 | 37 faces | 99 edges
docs/notes/2026-12-06/by-hand-11/parts/hinge-built.solid | Chamfer 1 #12 | exact | 7636.894370 mm3 | 6392.8919 mm2 | 30 faces | 70 edges
docs/notes/2026-12-06/by-hand-11/parts/hinge-changed.solid | Chamfer 1 #12 | exact | 14324.385823 mm3 | 9624.9307 mm2 | 37 faces | 99 edges
docs/notes/2026-12-06/by-hand-11/parts/hinge.solid | Chamfer 1 #12 | exact | 14324.385823 mm3 | 9624.9307 mm2 | 37 faces | 99 edges
docs/notes/2026-12-06/by-hand-11/parts/holes-built.solid | Circular Pattern 1 #7 | exact | 57926.548849 mm3 | 16670.2654 mm2 | 20 faces | 40 edges
docs/notes/2026-12-06/by-hand-11/parts/holes-m2.solid | Circular Pattern 1 #7 | exact | 57926.548849 mm3 | 16670.2654 mm2 | 20 faces | 40 edges
docs/notes/2026-12-06/by-hand-11/parts/holes-seedoff.solid | Circular Pattern 1 #7 | exact | 59434.513322 mm3 | 15463.8938 mm2 | 8 faces | 16 edges
docs/notes/2026-12-06/by-hand-11/parts/holes.solid | Circular Pattern 1 #7 | exact | 59434.513322 mm3 | 15463.8938 mm2 | 8 faces | 16 edges
docs/notes/2026-12-06/by-hand-11/parts/link-r2.solid | Chamfer 1 #15 | exact | 58176.469139 mm3 | 18441.9923 mm2 | 28 faces | 32 edges
docs/notes/2026-12-06/by-hand-11/parts/link-redraw.solid | Chamfer 1 #15 | failed: Sketch 4: Extrude 1 edge (Arc 1 / top) has changed its ends.
docs/notes/2026-12-06/by-hand-11/parts/link-redraw2.solid | Chamfer 1 #15 | exact | 58163.491290 mm3 | 18388.0634 mm2 | 31 faces | 40 edges
docs/notes/2026-12-06/by-hand-11/parts/shaft-a.solid | Fillet 1 #12 | exact | 70537.102609 mm3 | 11959.2739 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-11/parts/shaft-built.solid | Fillet 1 #12 | exact | 48083.398321 mm3 | 9398.3985 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-11/parts/shaft-changed.solid | Fillet 1 #12 | exact | 70537.102609 mm3 | 11959.2739 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-11/parts/shaft-com.solid | Fillet 1 #12 | exact | 70537.102609 mm3 | 11959.2739 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-11/parts/shaft.solid | Fillet 1 #12 | exact | 70537.102609 mm3 | 11959.2739 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-11/parts/slant.solid | Cut 1 #6 | exact | 21156.000000 mm3 | 5684.7149 mm2 | 11 faces | 30 edges
docs/notes/2026-12-06/by-hand-11/parts/small2.solid | Cut 1 #4 | exact | 7.520000 mm3 | 29.1200 mm2 | 10 faces | 24 edges
docs/notes/2026-12-06/by-hand-11/parts/small5.solid | Cut 1 #4 | exact | 117.500000 mm3 | 182.0000 mm2 | 10 faces | 24 edges
docs/notes/2026-12-06/by-hand-11/parts/twofail.solid | Fillet 2 #5 | failed: The face of Box 2 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/by-hand-11/parts/twofail.solid | Hole 1 #3 | failed: The face of Box 1 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/by-hand-12/parts/channel.solid | Extrude 1 #2 | exact | 12688.218786 mm3 | 5484.5226 mm2 | 15 faces | 37 edges
docs/notes/2026-12-06/by-hand-12/parts/lb-face.solid | Extrude 1 #2 | exact | 8834.336294 mm3 | 4109.6991 mm2 | 9 faces | 19 edges
docs/notes/2026-12-06/by-hand-12/parts/lbracket-70-slanted.solid | Extrude 1 #2 | exact | 9360.000000 mm3 | 3984.3106 mm2 | 8 faces | 18 edges
docs/notes/2026-12-06/by-hand-12/parts/lbracket-orig.solid | Extrude 1 #2 | exact | 7360.000000 mm3 | 3472.0000 mm2 | 8 faces | 18 edges
docs/notes/2026-12-06/by-hand-12/parts/lbracket.solid | Extrude 1 #2 | exact | 8834.336294 mm3 | 4109.6991 mm2 | 9 faces | 19 edges
docs/notes/2026-12-06/by-hand-12/parts/lclick.solid | Extrude 1 #2 | exact | 7820.000000 mm3 | 3574.5862 mm2 | 8 faces | 18 edges
docs/notes/2026-12-06/by-hand-12/parts/link.solid | Extrude 1 #2 | exact | 23928.086768 mm3 | 7280.7692 mm2 | 6 faces | 8 edges
docs/notes/2026-12-06/by-hand-12/parts/o-bracket-60-gone.solid | Fillet 1 #13 | exact | 106177.725883 mm3 | 29571.3439 mm2 | 26 faces | 56 edges
docs/notes/2026-12-06/by-hand-12/parts/o-bracket.solid | Fillet 1 #13 | exact | 106177.725883 mm3 | 29571.3439 mm2 | 26 faces | 56 edges
docs/notes/2026-12-06/by-hand-12/parts/o-enc.solid | Cut 4 #31 | exact | 77379.357421 mm3 | 53199.6638 mm2 | 77 faces | 160 edges
docs/notes/2026-12-06/by-hand-12/parts/o-hinge-built.solid | Chamfer 1 #12 | exact | 7636.894370 mm3 | 6392.8919 mm2 | 30 faces | 70 edges
docs/notes/2026-12-06/by-hand-12/parts/o-holes-built.solid | Circular Pattern 1 #7 | exact | 57926.548849 mm3 | 16670.2654 mm2 | 20 faces | 40 edges
docs/notes/2026-12-06/by-hand-12/parts/o-link-r2.solid | Chamfer 1 #15 | exact | 58176.469139 mm3 | 18441.9923 mm2 | 28 faces | 32 edges
docs/notes/2026-12-06/by-hand-12/parts/o-shaft-built.solid | Fillet 1 #12 | exact | 48083.398321 mm3 | 9398.3985 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-12/parts/o-shaft-changed.solid | Fillet 1 #12 | exact | 70537.102609 mm3 | 11959.2739 mm2 | 21 faces | 22 edges
docs/notes/2026-12-06/by-hand-12/parts/plate.solid | Extrude 1 #2 | exact | 91315.553214 mm3 | 23855.6327 mm2 | 17 faces | 37 edges
docs/notes/2026-12-06/by-hand-12/parts/shaft12-axis-tilts.solid | Revolve 1 #2 | exact | 64884.360272 mm3 | 11133.9366 mm2 | 8 faces | 7 edges
docs/notes/2026-12-06/by-hand-12/parts/shaft12.solid | Revolve 1 #2 | exact | 64884.360272 mm3 | 11133.9366 mm2 | 8 faces | 7 edges
docs/notes/2026-12-06/by-hand-12/parts/stair.solid | Cut 2 #11 | exact | 195020.237840 mm3 | 104952.5997 mm2 | 116 faces | 238 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-1.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-12.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-13.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-2.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-23.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-3.solid | R3 #12 | exact | 1199198.893875 mm3 | 140471.2389 mm2 | 16 faces | 22 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/A-none.solid | R3 #12 | exact | 1198633.407198 mm3 | 140848.2300 mm2 | 24 faces | 30 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-1.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-12.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-13.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-2.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-23.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-3.solid | R3 #12 | exact | 1199198.893875 mm3 | 140471.2389 mm2 | 16 faces | 22 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/B-none.solid | R3 #12 | exact | 1198633.407198 mm3 | 140848.2300 mm2 | 24 faces | 30 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-1.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-12.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-13.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-2.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-23.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-3.solid | R3 #12 | exact | 1199198.893875 mm3 | 140471.2389 mm2 | 16 faces | 22 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/C-none.solid | R3 #12 | exact | 1198633.407198 mm3 | 140848.2300 mm2 | 24 faces | 30 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-1.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-12.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-13.solid | R3 #12 | exact | 1199623.008882 mm3 | 140188.4956 mm2 | 10 faces | 16 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-2.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-23.solid | R3 #12 | exact | 1199481.637213 mm3 | 140282.7433 mm2 | 12 faces | 18 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-3.solid | R3 #12 | exact | 1199198.893875 mm3 | 140471.2389 mm2 | 16 faces | 22 edges
docs/notes/2026-12-06/review-ab-work/parts-mid/D-none.solid | R3 #12 | exact | 1198633.407198 mm3 | 140848.2300 mm2 | 24 faces | 30 edges
docs/notes/2026-12-06/review-ab-work/parts-p4/flange-nonotch.solid | Bolt circle #5 | exact | 75523.887392 mm3 | 19754.3346 mm2 | 9 faces | 14 edges
docs/notes/2026-12-06/review-ab-work/parts-p4/flange-saved.solid | Bolt circle #5 | exact | 72026.542217 mm3 | 19603.5382 mm2 | 12 faces | 24 edges
docs/notes/2026-12-06/review-ab-work/parts-p4/flange.src.solid | Bolt circle #5 | exact | 72026.542217 mm3 | 19603.5382 mm2 | 12 faces | 24 edges
docs/notes/2026-12-06/review-ab-work/parts-p4/plate.src.solid | Mirror 1 #6 | exact | 55995.752281 mm3 | 16182.6548 mm2 | 23 faces | 40 edges
docs/notes/2026-12-06/review-ab-work/parts-p4/why.solid | Mirror 1 #6 | failed: Hole 1: the top of Plate has split. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-side/boss-m1.solid | Mirror 2 #6 | exact | 1200164.380551 mm3 | 140254.2478 mm2 | 13 faces | 26 edges
docs/notes/2026-12-06/review-ab-work/parts-side/boss-on.solid | Mirror 2 #6 | exact | 1201364.380551 mm3 | 140734.2478 mm2 | 28 faces | 62 edges
docs/notes/2026-12-06/review-ab-work/parts-side/boss-placed-m1.solid | Mirror 2 #6 | exact | 1200164.380551 mm3 | 140254.2478 mm2 | 13 faces | 26 edges
docs/notes/2026-12-06/review-ab-work/parts-side/boss-placed-on.solid | Mirror 2 #6 | exact | 1201364.380551 mm3 | 140734.2478 mm2 | 28 faces | 62 edges
docs/notes/2026-12-06/review-ab-work/parts-side/boss-placed-seed.solid | Mirror 2 #6 | exact | 1199764.380551 mm3 | 140094.2478 mm2 | 8 faces | 14 edges
docs/notes/2026-12-06/review-ab-work/parts-side/boss-seed.solid | Mirror 2 #6 | exact | 1199764.380551 mm3 | 140094.2478 mm2 | 8 faces | 14 edges
docs/notes/2026-12-06/review-ab-work/parts-side/cut-m1.solid | Mirror 2 #6 | exact | 1199564.380551 mm3 | 140174.2478 mm2 | 13 faces | 26 edges
docs/notes/2026-12-06/review-ab-work/parts-side/cut-on.solid | Mirror 2 #6 | exact | 1198964.380551 mm3 | 140414.2478 mm2 | 28 faces | 62 edges
docs/notes/2026-12-06/review-ab-work/parts-side/cut-placed-m1.solid | Mirror 2 #6 | exact | 1199564.380551 mm3 | 140174.2478 mm2 | 13 faces | 26 edges
docs/notes/2026-12-06/review-ab-work/parts-side/cut-placed-on.solid | Mirror 2 #6 | exact | 1198964.380551 mm3 | 140414.2478 mm2 | 28 faces | 62 edges
docs/notes/2026-12-06/review-ab-work/parts-side/cut-placed-seed.solid | Mirror 2 #6 | exact | 1199764.380551 mm3 | 140094.2478 mm2 | 8 faces | 14 edges
docs/notes/2026-12-06/review-ab-work/parts-side/cut-seed.solid | Mirror 2 #6 | exact | 1199764.380551 mm3 | 140094.2478 mm2 | 8 faces | 14 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/C-m1sup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/C-on.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/C-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/C-seedsup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/CM-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/CM-on.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/CM-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/CM-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/D6-allsup.solid | Chamfer 1 #17 | exact | 78183.475602 mm3 | 53031.6549 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/D6-seedsup.solid | Chamfer 1 #17 | exact | 78183.475602 mm3 | 53031.6549 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/F70n-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/F70n-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/F70p-on.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/F70p-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/L-m1sup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/L-on.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/L-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/L-seedsup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/LL-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/LL-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/LL-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/LL-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/LM-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/LM-on.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/LM-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/LM-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/M-m1sup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/M-on.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/M-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/M-seedsup.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ab-work/parts-v2/ML-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/ML-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/ML-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/ML-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/MM-m1sup.solid | Chamfer 1 #17 | exact | 78150.488880 mm3 | 53133.7567 mm2 | 67 faces | 142 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/MM-on.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/MM-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/MM-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/RP-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/RP-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/RPxy-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/RPxy-seedfail.solid | Chamfer 1 #17 | failed: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ab-work/parts-v2/RPxy-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/Y-on.solid | Chamfer 1 #17 | exact | 78091.584018 mm3 | 53228.0045 mm2 | 69 faces | 144 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/Y-seedsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/allsup.solid | Chamfer 1 #17 | exact | 78209.393742 mm3 | 53039.5089 mm2 | 65 faces | 140 edges
docs/notes/2026-12-06/review-ab-work/parts-v2/none.solid | Chamfer 1 #17 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 1.
docs/notes/2026-12-06/review-ad-work/files-two-brackets.solid | Fillet 1 #13 | failed: The face of Extrude 1 is 10 mm wide beside this edge. A 15 mm chamfer needs 15 mm.
docs/notes/2026-12-06/review-ad-work/files-two-brackets.solid | Fillet 1 copy #27 | failed: The face of Extrude 4 is 10 mm wide beside this edge. A 15 mm chamfer needs 15 mm.
docs/notes/2026-12-06/review-ad-work/files-two-parts.solid | Fillet 1 #13 | failed: The face of Extrude 1 is 10 mm wide beside this edge. A 15 mm chamfer needs 15 mm.
docs/notes/2026-12-06/review-ad-work/files-two-parts.solid | Fillet 2 #16 | failed: The face of Box 1 is 20 mm wide beside this edge. Two 50 mm fillets need 100 mm.
docs/notes/2026-12-06/review-af-2-parts/channel-chain20-head.solid | Cut 2 #11 | exact | 195020.237840 mm3 | 104952.5997 mm2 | 116 faces | 238 edges
docs/notes/2026-12-06/review-af-2-parts/channel-head-stair-touching.solid | Cut 2 #11 | failed: Sketch 3: could not verify the side of Extrude 1 along Line 2.
docs/notes/2026-12-06/review-af-3-parts/channel-chain20-head.solid | Cut 2 #11 | exact | 195020.237840 mm3 | 104952.5997 mm2 | 116 faces | 238 edges
docs/notes/2026-12-06/review-af-6-parts/channel-staircase-head.solid | Cut 2 #11 | exact | 195020.237840 mm3 | 104952.5997 mm2 | 116 faces | 238 edges
docs/notes/2026-12-06/review-af-6-parts/designer-after-merge.solid | Revolve 1 #2 | exact | 49008.845396 mm3 | 8953.5391 mm2 | 7 faces | 6 edges
docs/notes/2026-12-06/review-ag-parts/h0-as-made.solid | Fillet 1 #8 | exact | 78675.944061 mm3 | 13695.2867 mm2 | 13 faces | 31 edges
docs/notes/2026-12-06/review-ag-parts/h1-left-cut-away.solid | Fillet 1 #8 | failed: Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ag-parts/h2-right-cut-away.solid | Fillet 1 #8 | exact | 41687.767865 mm3 | 7833.7396 mm2 | 8 faces | 16 edges
docs/notes/2026-12-06/review-ag-parts/h3-end-cut-shorter.solid | Fillet 1 #8 | failed: Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ag-parts/h4-hole-deleted.solid | Fillet 1 #8 | exact | 79414.159265 mm3 | 13612.4425 mm2 | 11 faces | 25 edges
docs/notes/2026-12-06/review-ag-parts/r1a-left-line-redrawn.solid | Fillet 1 #8 | failed: Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ag-parts/r1b-redrawn-then-left-cut-away.solid | Fillet 1 #8 | failed: Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ag-parts/r2-0-notch.solid | Fillet 1 #9 | exact | 78184.528134 mm3 | 13503.8708 mm2 | 11 faces | 25 edges
docs/notes/2026-12-06/review-ag-parts/r2-1-notch-redrawn-wider.solid | Fillet 1 #9 | failed: Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ag-parts/t1-two-holes-first-deleted.solid | Chamfer 1 #9 | failed: Chamfer 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
docs/notes/2026-12-06/review-ah-parts/corner-C5R3-chain-r2.solid | Fillet 2 #4 | exact | 47153.666830 mm3 | 8521.0146 mm2 | 14 faces | 15 edges
docs/notes/2026-12-06/review-ah-parts/slantcyl-R1.solid | Fillet 1 #4 | exact | 6264.264365 mm3 | 1894.1823 mm2 | 4 faces | 1 edges
docs/notes/2026-12-06/review-ah-parts/slanted-boss15-R1-lean10.solid | Fillet 1 #6 | exact | 30276.830673 mm3 | 11587.4243 mm2 | 14 faces | 29 edges
docs/notes/2026-12-06/review-ai-parts/bracket-draft80.solid | Fillet 1 #13 | failed: Plane 1: could not verify the end of Extrude 1.
docs/notes/2026-12-06/review-ai-parts/fivefail.solid | Fillet 1 #2 | failed: The face of Box 1 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/review-ai-parts/fivefail.solid | Fillet 2 #4 | failed: The face of Box 2 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/review-ai-parts/fivefail.solid | Fillet 3 #6 | failed: The face of Box 3 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/review-ai-parts/fivefail.solid | Fillet 4 #8 | failed: The face of Box 4 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/review-ai-parts/fivefail.solid | Fillet 5 #10 | failed: The face of Box 5 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm.
docs/notes/2026-12-06/review-ai-parts/lone-draft60.solid | Extrude 1 #2 | failed: This draft closes or crosses an outline before the full height. Use a smaller angle or height.
docs/notes/2026-12-07/review-af-8-parts/w-f4d-head.solid | Extrude 1 #2 | failed: Sketch 1 has no closed outline
docs/notes/2026-12-07/review-af-9-parts/w-edge2.solid | Box 1 #1 | exact | 24000.000000 mm3 | 5200.0000 mm2 | 6 faces | 12 edges
docs/notes/2026-12-07/review-ag-2-parts/b0-bracket-circle-50.solid | Fillet 1 #13 | exact | 95889.725884 mm3 | 26827.0696 mm2 | 25 faces | 58 edges
docs/notes/2026-12-07/review-ag-2-parts/b1-bracket-circle-60.solid | Fillet 1 #13 | exact | 105951.531212 mm3 | 29665.5917 mm2 | 27 faces | 58 edges
docs/notes/2026-12-07/review-ag-2-parts/p1-1-block-left-end-past-hole.solid | Fillet 1 #4 | exact | 35162.230077 mm3 | 6840.5133 mm2 | 7 faces | 13 edges
docs/notes/2026-12-07/review-ag-2-parts/s1-h0-left-line-dragged-to-6.solid | Fillet 1 #8 | exact | 34662.230077 mm3 | 6940.5133 mm2 | 11 faces | 25 edges
docs/notes/2026-12-07/review-ag-2-parts/t0-two-holes-rebuilt.solid | Chamfer 1 #9 | exact | 78414.186938 mm3 | 13652.6897 mm2 | 11 faces | 27 edges
docs/notes/2026-12-07/review-ag-3-parts/h1-link-curve5-redrawn-says-ends-elsewhere.solid | Chamfer 1 #15 | exact | 58163.491290 mm3 | 18388.0634 mm2 | 31 faces | 40 edges
docs/notes/2026-12-07/review-ag-4-parts/f1-bracket-sketch4-after-replace-reference.solid | Fillet 1 #13 | exact | 105951.531212 mm3 | 29665.5917 mm2 | 27 faces | 58 edges
docs/notes/2026-12-07/review-ag-4-parts/f2-w0-web-20.solid | Fillet 1 #6 | exact | 28622.007563 mm3 | 7700.8047 mm2 | 12 faces | 27 edges
docs/notes/2026-12-07/review-ag-4-parts/f2-w1-web-40.solid | Fillet 1 #6 | exact | 47089.110403 mm3 | 11702.4711 mm2 | 9 faces | 13 edges
docs/notes/2026-12-07/review-ag-4-parts/f3-pc0-copy-8-apart.solid | Fillet 1 #7 | exact | 21490.412710 mm3 | 9894.2252 mm2 | 11 faces | 21 edges
docs/notes/2026-12-07/review-ag-4-parts/f3-pc1-copy-12-apart.solid | Fillet 1 #7 | exact | 21572.519454 mm3 | 10021.6878 mm2 | 11 faces | 15 edges
docs/notes/2026-12-07/review-ag-5-parts/tc0-left.solid | Fillet 1 #6 | exact | 78423.836819 mm3 | 13660.0815 mm2 | 11 faces | 25 edges
docs/notes/2026-12-07/review-ag-5-parts/tc0-middle.solid | Fillet 1 #6 | exact | 78422.762010 mm3 | 13657.9374 mm2 | 11 faces | 25 edges
docs/notes/2026-12-07/review-ag-5-parts/tc1-left-left-circle-deleted.solid | Fillet 1 #6 | exact | 79200.650909 mm3 | 13607.2939 mm2 | 9 faces | 19 edges
docs/notes/2026-12-07/review-ag-5-parts/tc1-middle-left-circle-deleted.solid | Fillet 1 #6 | failed: Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.
samples/bracket.solid | Chamfer 1 #13 | exact | 116586.567629 mm3 | 27622.6628 mm2 | 19 faces | 28 edges
samples/flange.solid | Union 1 #10 | exact | 77851.393468 mm3 | 21652.7899 mm2 | 20 faces | 46 edges
samples/handle-and-funnel.solid | Extrude 1 #8 | exact | 5247.894568 mm3 | 1679.0714 mm2 | 3 faces | 2 edges
samples/handle-and-funnel.solid | Loft 1 #6 | approximate (a loft between a round and a straight-sided section uses triangles) | about 9718.568201 mm3 | 2854.2262 mm2
samples/handle-and-funnel.solid | Sweep 1 #3 | approximate (this sweep needs a straight path for an exact build) | about 2867.609669 mm3 | 1970.0380 mm2
samples/plate.solid | Union 1 #5 | exact | 39001.150324 mm3 | 13698.7609 mm2 | 18 faces | 29 edges
tools/gate/parts/bracket-session8.solid | Fillet 1 #13 | exact | 96115.920555 mm3 | 26732.8218 mm2 | 24 faces | 56 edges
tools/gate/parts/bracket.solid | Mirror 1 #7 | exact | 99074.203824 mm3 | 36509.3956 mm2 | 27 faces | 59 edges
tools/gate/parts/cover-6x4.solid | Mirror 2 #14 | exact | 90936.681206 mm3 | 38887.5379 mm2 | 59 faces | 108 edges
tools/gate/parts/cover-v1.solid | Mirror 2 #14 | exact | 50774.977578 mm3 | 30627.9805 mm2 | 55 faces | 100 edges
tools/gate/parts/cover.solid | Mirror 2 #14 | exact | 90936.681206 mm3 | 38887.5379 mm2 | 59 faces | 108 edges
tools/gate/parts/enclosure.solid | Chamfer 1 #17 | exact | 77973.774294 mm3 | 53416.5000 mm2 | 73 faces | 148 edges
tools/gate/parts/f1.solid | Hole 1 #8 | exact | 61265.376788 mm3 | 20986.7109 mm2 | 14 faces | 31 edges
tools/gate/parts/f9.solid | Cut 1 #5 | exact | 60000.000000 mm3 | 15200.0000 mm2 | 6 faces | 12 edges
tools/gate/parts/flange.solid | Cut 2 #15 | exact | 255840.376074 mm3 | 45479.3776 mm2 | 30 faces | 34 edges
tools/gate/parts/knob-revolve-approx.solid | Revolve 1 #2 | exact | 25564.710214 mm3 | 5246.4597 mm2 | 5 faces | 4 edges
tools/gate/parts/knob.solid | Revolve 1 #2 | exact | 25564.710214 mm3 | 5246.4597 mm2 | 5 faces | 4 edges
tools/gate/parts/knob2.solid | Circular Pattern 1 #13 | exact | 22036.265482 mm3 | 5639.1908 mm2 | 32 faces | 69 edges
tools/gate/parts/pb2.solid | Chamfer 1 #15 | exact | 248503.238908 mm3 | 42856.9523 mm2 | 34 faces | 74 edges
tools/gate/parts/pillow-160-approx.solid | Chamfer 1 #15 | exact | 215555.397846 mm3 | 37939.6870 mm2 | 34 faces | 74 edges
tools/gate/parts/pillow-h60-approx.solid | Chamfer 1 #15 | exact | 222167.666255 mm3 | 36277.6825 mm2 | 33 faces | 72 edges
tools/gate/parts/pillow-v1.solid | Chamfer 1 #15 | exact | 191555.397846 mm3 | 32979.6870 mm2 | 34 faces | 74 edges
tools/gate/parts/pillow.solid | Chamfer 1 #15 | exact | 215555.397846 mm3 | 37939.6870 mm2 | 34 faces | 74 edges

Opening notes in both runs
docs/notes/2026-12-04/by-hand-9/parts/plate-repaired.solid | - | opened with a note: Sketch 4 uses its stored point for a pick whose name could not be read
docs/notes/2026-12-04/by-hand-9/parts/plate.solid | - | opened with a note: Sketch 4 uses its stored point for a pick whose name could not be read
docs/notes/2026-12-06/by-hand-10/parts/plate1.solid | - | opened with a note: Sketch 4 uses its stored point for a pick whose name could not be read

Final checks
Mon Dec 14 04:05:03 PST 2026
## chamferend1
Head, current main, gate blob on head and gate blob on main
cb2d6f07e3659c4384a224b20c335b3740c78753
7677a29c4e700c7dcfef48662eee8f86ec6ae458
350e6edead6b163690ab2337cdbbe448a4f232b7
350e6edead6b163690ab2337cdbbe448a4f232b7
Whitespace check passed
 CHANGELOG.md                            | 14 +++++++
 crates/model/tests/chamferend.rs        | 53 +++++++++---------------
 crates/model/tests/chamferend/cells.txt | 12 +++---
 vendor/csg_brep_model/src/tess.rs       |  3 ++
 vendor/csg_brep_model/tests/corners.rs  | 73 +++++++++++++++++++++++++++++++++
 5 files changed, 115 insertions(+), 40 deletions(-)
All sessions collected. No matching test or app process. Private target removed.
```
