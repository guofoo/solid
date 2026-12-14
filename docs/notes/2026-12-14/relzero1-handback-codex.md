# relzero1: hand-back of the engineer (Codex, gpt-6.3-astra, session 01a27409), 2026-12-14 02:13 to 05:08, head `5404774c`

Saved by the architect from the engineer's last message and its report file, unchanged.

## Last message

**Both faults are repaired on `relzero1`.** The branch is clean at `5404774c7edfc6298065ecba5636805e9382cbb9`. The model and engine commit is `82e857306ed956c47113ff48f683ca2e298f0167`.

[Full hand-back and evidence index](</private/tmp/claude-501/s/283008210176/scratchpad/codex/relzero1/report.md>)

### Findings

I reproduced both faults through commands alone on the unchanged parent. Convert a 45 mm box edge, add its reference dimension, tie a rectangle to it with Equal, extrude 3 mm, increase the box width to 100 mm, then release the reference after the support check. The reference changed from 100 to 45 mm and the body row reported zero. **The v0.34.4 binary also reproduces both faults** on `marked.solid`.

All three code-reading leads were proved. The release used the displayed pose, copied its geometry while retaining the old dimension, and made that dimension driving by removing the reference.

The independent measurement trace found the following.

| Layer | Result before repair |
|---|---|
| Solved sketch | 45 × 12 mm rectangle |
| Extrude profile | One simple closed outline, 540 mm² |
| Facade and kernel | 6 faces, 2 shell records, closed solid, 1,620 mm³ and 1,422 mm² |
| Display worker | Exact, same volume and area |
| Measurement precision | Stored 55 mm discrepancy capped at 1 mm |
| Properties | Volume 0 mm³, area 1,000 mm², centre (0, 0, 0) |

The first false measurement input was the stored sketch discrepancy. It caused rounding to a 10,000 mm³ step. The kernel returned the correct body for the erroneous 45 mm driver. No vendor changes were needed.

### Repairs and regression tests

The shared pose transfer now carries measured dimensions with geometry. The worker measures arc diameters and supplies the solved sketch’s actual residual for body precision. Delete uses the displayed pose for surviving shared points. Properties says “volume unavailable” when no meaningful digit can be reported, including volumes below half the smallest display step.

The generated table covers eight dimension kinds, 16 geometric cases, four repair routes and two movement states. **128/128 passed**, including 96 Undo/Redo sequences and 32 unchanged repicks. Additional tests cover genuinely lost rims and unreadable support faces.

Removing each repair independently produced the expected content failures.

| Repair removed | Failures |
|---|---|
| Pose transfer | 21/128 cells and the lost-rim test |
| Arc diameter | 4/128 cells |
| Solved measurement precision | 64/128 cells and the explicit zero-volume test |
| Delete through displayed pose | 1 app test, 45 instead of 100 |
| Unavailable-volume fallback | 1 app test, zero instead of unavailable |

### Hidden windows

All three fresh starts on `marked.solid` and the command-built part retained **100 mm, 3,600 mm³ and 3,072 mm²** after release.

The early release on `mixed.solid` still gave 45 mm and 1,620 mm³. `editwait1` remains open.

All 13 individually driven windows exited through remote `quit` and were confirmed gone with `pgrep`. The demo processes were also confirmed gone.

### Final verification

| Run | Passed | Seconds |
|---|---:|---:|
| New model tests | 4 | 2 |
| New app tests | 2 | 7 |
| Full model | 881 | 4,855 |
| Full engine | 459 | 365 |
| `combine` | 31 | 14 |
| `patterns` | 68 | 136 |
| `edge_edit::tests::promises` | 10 | 37 |
| `refresh::tests::approx1` | 31 | 269 |
| Additional app checks | 125 | 129 |
| `refresh::tests::health_table` | 43 | 3,476 |
| Demos v0.11, v0.21, v0.22, v0.32, v0.34 | 5 | 249 |
| Recorded volumes | 39/39 unchanged | 154 |

The full model run included all five requested reference suites, 87 tests altogether.

**No final failures.** Four existing model measurements and one app timing measurement remained ignored. I did not run the whole app suite, remaining demos, independent review or separate vendor suite. Development failures and their corrections are recorded in the report.

The v0.34.5 changelog is updated. Nothing was merged or pushed.

## Report

# relzero1 · N-323 · 2026-12-14

Local branch `relzero1` at `5404774c7edfc6298065ecba5636805e9382cbb9` (app and v0.34.5 changelog). Model, engine and their tests are in `82e857306ed956c47113ff48f683ca2e298f0167`. Parent/main for this round was `5dde5c6c9f568acc067422b5ca29ece8448ba1ab`. No vendor changes, merge, tag or push.

The old release made a measured length drive the sketch with the file's 45 mm. A separate error in the precision calculation hid the resulting 1,620 mm³ body behind a zero. Both faults occur through commands alone. After the check, the repaired release keeps 100 mm, 3,600 mm³ and 3,072 mm².

## How to reach it from a new part

I built the unchanged parent in release mode and kept its executables in `base/`. The driver uses the hidden 1320 × 900 window and its remote client. The complete sequence is in `reach`, `upstream`, `commands`, `cmd` and `drive.py`. See `base7.txt` and `windows/base7/` for individual UI trees and frames. No input part was read or saved on this route.

1. Box, change width 40 to 45. The row settles at 45 × 20 × 30 mm and 27,000 mm³. Sketch Front, Pick, wait for “Pick a support edge”. Click (800,376), Convert. Line 1 measures 45 mm. Dimension answers “Dimension added (reference). Sketch 1 is fully constrained” with “Length 1 = 45 mm (reference)”.
2. Escape, Pick (800,604), Convert. Line 2 measures 45 mm. This keeps another projection active when the first one is released. Draw a rectangle (536,672) to (764,809), area 240 mm². Pick (764,745), Dimension, Length 2 = 12 mm. Escape, Pick (700,672), Shift-click (800,376), Equal. Lines 5 and 1 both measure 45 mm, area 540 mm², 2 degrees of freedom.
3. Finish Sketch, Sketch 1, Extrude. At depth 10 the volume is 5,400 mm³. Set depth to 3 for 45 × 12 × 3 mm, 1,620 mm³, 1,422 mm². Change Box 1 width 45 to 100. Box 1 is 60,000 mm³. Extrude 1 is 100 × 12 × 3 mm, 3,600 mm³, 3,072 mm², centre (0, −12, 1.5).
4. Sketch 1, Edit Sketch, wait for area 1200 mm2, click (800,377). Line 1 and reference Length 1 both read 100 mm. Release Reference. On the parent the line still reads 100 on that frame, the driving Length 1 reads 45, degrees of freedom go 2 to 5. Finish Sketch, Extrude 1 gives 45 × 12 × 3 mm, volume 0 mm³, Mass 0 g, area 1000 mm², centre (0, 0, 0). Sketch 1 then gives one outline of 540 mm².

On copies of marked.solid both the parent (`base1`) and the preserved v0.34.4 binary (`tag1`) do the same. Sketch 3, Edit Sketch, wait for 1,200 mm², click (822,615). Line 5 and reference Length 2 both read 100. Release leaves the line at 100 on the immediate frame and changes Length 2 to 45, 2 to 5 degrees of freedom. Finish, Extrude 3 gives the same wrong row as step 4. Sketch 3 gives 540 mm².

## Pre-repair measurement and the three leads

The temporary diagnostic on the unchanged parent is preserved in `trace.diff`. Output is in `trace2.txt`. The test opened a private copy, waited for the display worker, selected curve 5 on sketch id 6, saved the released document from the test (`released.solid`, `released.json`), and rebuilt it in memory. I removed the diagnostic before implementing the repairs.

* **Command lead proved.** The result of the actual State::part_command(Release) serialised identically to a snapshot run through edit_on_part with display_pose and release_part_edge(6, 5).
* **Pose transfer lead proved.** File Length(5, 44.99999999999999) measured a line from (50, −20) to (5, −20). The display pose had Length(5, 100), endpoints (50, −20) to (−50, −20) and a rectangle spanning x = −77.5 to 22.5, y = ±6. Inside the edit before release the points had moved, the length remained 45, the row was a reference, the miss was 55.00000000000001 mm.
* **Classification lead proved.** The list went from [(5, Some(5)), (6, Some(7))] to [(6, Some(7))]. The unchanged length then tested as driving. The old command left the 100 mm seed coordinates and 45 mm driver together.

| Layer of the released document | Observed result |
| --- | --- |
| Engine sketch at build | Length 45. Line 5 ran from (22.5, −20) to (−22.5, −20). Equal gave x = −50 to −5, y = −6 to 6. |
| Profile sent to Extrude | One rectangular path with corners (−50, −6), (−5, −6), (−5, 6), (−50, 6). Simple, check_buildable_outlines Ok, area 45 × 12 = 540 mm². |
| Facade body and kernel | 6 faces, 2 shell records. Closed, check_solid Ok. volume_area at 1e−9 returned 1620.0000000000005 mm³ and 1422.0000000000005 mm². Hand check 45 × 12 × 3 = 1620 and 2 × (540 + 135 + 36) = 1422. |
| Display worker | Exact, same volume and area. Bounds (−50, −6, 40) to (−5, 6, 43), centre (−27.5, 0, 41.5) to displayed precision. |
| Precision supplied to the row | **First false measurement input.** Document::sketch_miss used the stored 55 mm discrepancy capped to 1 mm for the solved body. This produced errors 1422.0000000000166 mm³, 480.000001422 mm² and 81.93010571348225 mm for its centre. |
| measure_readout through State::measure, and mass_note | The steps were 10000, 1000 and 1000 respectively, each the smallest power of ten at least twice the error. “45 x 12 x 3 mm, volume 0 mm3” and “area 1000 mm2, centre (0, 0, 0)”. |

The solver obeyed the erroneous driver and the body was correct for that driver. The zero first appeared in rounding. No folded profile or vendor fault was found. I left profile validation and the kernel alone.

## Changes

* Sketch::take_part_pose carries the measured rows with the points and curves on entry to an edit and on a successful repick. Existing validation permits a changed value only for a reference. A surviving row can now become a driver with its displayed value. The worker also measures a diameter on an arc, which previously retained 10 when the radius had grown from 5 to 8.
* The app's Delete of curves and labels now enters the same edit with display_pose. A drawn line can keep a converted endpoint alive, leaving a distance that becomes driving. A failed mixed deletion discards the candidate as a unit.
* Document::sketch_miss counts sketches built as stored. For sketches solved against a support, the worker takes the largest miss of the settled driving rows before restoring measured dimensions, and carries it through Bindings to the mesh. Mesh::sketch_spread takes the larger of those two sources. The precision bound follows what was built.
* If the volume cannot supply a meaningful digit, Properties keeps the size and says “volume unavailable”. It suppresses mass and the accompanying area/centre row. This includes a nonfinite bound or result, a result that rounds to zero under its uncertainty, and a volume below half the smallest 0.001 mm³ display step. I made this fallback explicit and tested it separately.

## Table and evidence that the tests hold each repair

`crates/model/tests/release_reference.rs` builds actual documents. Sketch::relation_kinds filtered by dimension_value, checked by is_reference_dimension, supplies 8 kinds and the following 16 cases. The part starts with a bottom edge x = −20 to 25, y = −20, right edge rising to (25, 20), and radius 5. It grows to bottom x = −20 to 80, top right (28, 20), radius 8.

| Kind | Cases | Hand calculation after movement |
| --- | ---: | --- |
| Length | 1 | 80 + 20 = 100 |
| Distance | 2 | Endpoints 100, top to Origin √(28² + 20²) |
| DistanceToLine | 1 | Corner to left edge 100 |
| DiameterToLine | 1 | 2 × 100 = 200 |
| Angle | 1 | atan2(40, 52) in degrees |
| Radius | 2 | Circle and arc each 8 |
| Diameter | 2 | Circle and arc each 2 × 8 = 16 |
| DistanceToRound | 6 | Point and line by RoundMeasure::ALL. Centre distance √(28² + 20²) or 2160 / √(40² + 52²). Nearest subtracts 8 and farthest adds 8. |

Document::lost_curve_repairs supplies Release, Replace and Delete. The fourth route is release_part_links. Each has both unchanged and moved stock. **16 × 4 × 2 = 128 cells, all passed**. Release keeps the measured value as a driver. Delete drops dependent rows except the two point distances and three point-to-round distances whose operands survive on drawn geometry. Releasing a relation removes its row and any unused construction. Repicking the same edge preserves a reference. Releasing a rim with a distance to it is also checked for atomic refusal.

Each cell checks the solved pose and surviving dimensions, builds and checks exact volume and area and their displayed values, checks the precision contribution, then saves and reopens the part. Equal gives 45 or 100 × 12, with depth 3. The moved answers are 100 × 12 × 3 = 3600 and 2 × (1200 + 300 + 36) = 3072. The other answers are 1620 and 1422 as above. All 96 edits passed Undo and Redo. All 32 identical repicks left the document unchanged and created no undo entry. No hand figure was omitted.

Additional probes cover a genuinely lost bore, two movement states × three repairs, with Undo back to the missing edge, Redo and disk reopen. A new radius 9 gives diameter 18 on replacement. The reader also has a fallback for an unreadable support face, which clears its links. Two cases check the stored pose of 45, 1620 mm³ and a second round trip. There is no prior window pose or undo step on that file-read path. A separate test deliberately reconstructs the old release, so it detects the zero even with pose transfer fixed.

I removed each change alone, ran the tests and restored the clean head before the next run. See `ruleouts`, `drop-*.diff` and `drop-*.txt`. All five failures were on content, exit 101.

| Removed | Test failures | Observed mismatch | Seconds |
| --- | --- | --- | ---: |
| Pose transfer | 2 of 4 model tests, 21/128 cells (16 Release, 5 Delete) and the lost-rim test | 45 where 100 was expected, repicked 10 where 18 was expected | 6 |
| Arc diameter measurement | 1 of 4, 4/128 cells | 10 where 16 was expected | 8 |
| Solved precision | 2 of 4, 64/128 cells and the independent volume test | “volume 0 mm3, expected 1620”, value 1620.0000000000002, error 1422.0000000000161 | 12 |
| App Delete using display pose | 1 of 2 app tests | Distance(1, 2, 45.0) instead of 100 | 17 |
| Volume fallback | 1 of 2 app tests | “45 x 12 x 3 mm, volume 0 mm3” instead of “volume unavailable” | 7 |

## Hidden release windows

`windows.txt` contains the automatic row checks. In each of `head1`, `head2`, `head3` on marked.solid, and `headcommands` from blank, the reference 100 became driving 100. The line stayed 100 and 2 degrees of freedom became 5. Finish gave 100 × 12 × 3 mm, volume 3600 mm³, Mass 3.6 g, area 3072 mm², sketch area 1200 mm². Centre (−27.5, 0, 41.5) on marked, (0, −12, 1.5) on the blank-start part.

`headearly` on mixed.solid intentionally omitted the wait. It read Line 5 at 45 before and after release, sketch 540 mm², body 45 × 12 × 3, 1620 mm³, 1422 mm², centre (−27.5, 0, 41.5). This remains editwait1. I made no change to when edits are accepted.

The 13 individually driven windows used private data and lock folders. All returned from remote quit with exit 0 and a successful pgrep absence check, recorded in each transcript. PIDs were 25709 (tag), 26046, 26271, 26535, 26817, 26964, 27178, 27691 (parent), 34127, 34297, 34500, 34713 and 35020 (head). UI trees and captures are under `windows/`.

## Runs

Release, offline, serial with CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. Seconds are differences of date +%s, including builds. See `times` for commands and the matching .txt files for output. Some checks overlap in coverage and the figures should not be added.

* Parent build 24 s, tag and parent marked 3 s each. Five development starts for the command path took 0, 1, 2, 4 and 5 s, the complete parent run 5 s. The first diagnostic failed compilation on a private sketch accessor (10 s). Corrected trace 1 passed in 25 s.
* A builder probe first failed compilation on an Arc name collision (7 s), then 1 passed in 2 s. The initial 120-cell table failed 22 cells and the separate zero test failed (2 failed in 3 s). With only the dimension changes, 1 passed and the zero still failed (11 s). Both passed in 14 s with the precision fix.
* The first app tests both failed (19 s), including an incorrect test setup for the shared endpoint. With setup corrected both failed on content (4 s) then both passed with repairs (7 s). An expanded table initially expected an identical repick to write a new raw value even when the item was unchanged (16 cells, 1 failed, 2 passed in 2 s). I checked the solved value and absence of an undo step for those no-ops. Then 3 passed in 2 s and 4 passed in 7 s with the reader cases.
* Final new model tests 4 passed in 2 s, new app tests 2 passed in 7 s. App and remote release build passed in 6 s. The five final starts took 3, 2, 2, 5 and 2 s, 14 s together. The app tests report the existing unused variable warning in refresh/tests/field_numbers.rs.
* tools/gate/volumes.sh passed in 154 s, 39 compared, 0 skipped, all as recorded. tools/gate/demos.sh passed v0.11, v0.21, v0.22, v0.32 and v0.34 in 249 s, 5 passed, 0 failed. I included v0.22 for sketching on the part. The scripts used their own remote quit and wait, and pgrep confirmed no remaining demo window.
* Full solid-model passed in 4855 s, 881 passed, 0 failed, 4 marked ignored. This includes refsay 1, refgone 32, part_references 35, replace_reference_parts 9, delete_references 10 and release_reference 4. The ignored cases are in command_time (2), exact_time (1) and imported_step (1).
* Full solid-engine passed in 365 s, 459 passed, 0 failed, 0 ignored. App combine passed 31 with 1 ignored in 14 s, patterns 68 in 136 s, edge_edit::tests::promises 10 in 37 s.
* App refresh::tests::approx1 passed 31 in 269 s. The additional app run passed 125 in 129 s with filters dimensions::tests, part_sketch::tests, mass_properties::, tests::seam, tests::temp_places, tests::clocks. The one ignored combine case is time_row_selection_and_one_box_edit.
* App refresh::tests::health_table ran last because Delete changed the entry to a sketch edit. 43 passed, 0 failed, 0 ignored in 3476 s. The worktree is clean, git diff --check across both commits passed, and final pgrep checks confirmed all 13 recorded window PIDs and the demo processes gone.

## What remains outside this run

All requested runs passed on this head. I did not force the five pre-existing ignored measurement tests. No unrelated failure needed a separate parent rerun. I did not run the whole app or workspace, the remaining demos, a separate vendor suite or an independent review. No vendor failure required an ignored facade reproduction. Early editing remains open as editwait1. I tested the early case on mixed.solid. The three checked starts used marked.solid. The transient diagnostic and its saved part stay here in the report folder.
