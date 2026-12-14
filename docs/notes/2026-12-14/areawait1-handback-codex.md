# areawait1: hand-back of the engineer (Codex, gpt-6.3-astra, session 01a273c0), 2026-12-14 02:05

Saved by the architect from the engineer's last message and its report file, unchanged.

## Last message

**Repaired and committed locally on `areawait1`.** The worktree is clean. No merge or push.

Head `085407b0d80fc68d688d139b808904a21811a310`  
[Full report and inventory](</private/tmp/claude-501/s/283008210176/scratchpad/codex/areawait1/report.md>)

### Route and repair

The temporary trace proved both orders on `mixed.solid`.

| Wrong first reading | Correct first reading |
|---|---|
| File pose returned Ready, 540 mm² | Exact solved pose accepted |
| Exact solved pose accepted, cache cleared | Solved pose returned Ready, 1200 mm² |
| Solved pose returned Ready, 1200 mm² | |

Properties now says **“updating...”** without a figure while the referenced sketch’s projection is pending. Fixed and unreferenced sketches retain their immediate area. A failed solve reports its failure. I found no idle wait requiring a ruling.

### Regression and windows

The table covers mixed, bothlong, bothsplit, unmoved, plain, fixed, conflicting and converted-face sketches, each before and after delivery at Open, Edit, Undo and Redo.

- **64 cells passed.** Removing the repair failed 24 cells on content, including the wrong 540 mm².
- The cache cell exercises an editor-cached 540 mm² before delivery and verifies 1200 mm² afterwards.
- Nine repaired windows yielded 288 readings, including four awaiting readings, with zero wrong figures. All 45 return selections were correct.
- All 90 directly started hidden windows received remote `quit`, exited successfully and were confirmed gone.

### Unrepaired inventory

The report lists all 36 call sites individually, with frames and label text.

| Route | Finding |
|---|---|
| Drawing and fill | Previous geometry can appear while checking |
| Dimensions and Properties | 45 mm can appear for 100 mm and persist after solving |
| Point selection | (−5, −6) can persist until repicked at (22.5, −6) |
| Dimension creation | 5 instead of 22.5 mm, or diameter 20 instead of 75 mm |
| Drag, constraints, copies and drawing tools | Coordinates, state and counts recorded in the inventory |
| Release Reference | Early release produced 1620 instead of 3600 mm³ |
| Release of a dimensioned reference | **Wrong volume of 0 mm³ reproduced on parent and head** |

These findings remain unrepaired and are listed in the untagged changelog.

### Runs

| Check | Passed | Seconds |
|---|---:|---:|
| New regression | 1 | 19 |
| Removal check | Expected failure, 24 cells | 19 |
| `combine` | 31 | 10 |
| `patterns` | 68 | 186 |
| `edge_edit::tests::promises` | 10 | 50 |
| `refresh::tests::approx1` | 31 | 140 |
| `visit::tests::savehand` | 6 | 77 |
| Four requested demos | 4 | 133 |
| Volumes | 39 unchanged | 65 |
| `refresh::tests::health_table` | 43 | 3010 |

No requested run was skipped. Cargo ignored one controller timing test. I did not run the whole suites, other demos, corpus or release check. All runs have finished.

## Report

# areawait1 · N-322

Local head `085407b0d80fc68d688d139b808904a21811a310` on `areawait1`, from
`735e5d9ca5facd47cd682bc44db4c370001afb72`. No merge or push. The only production
change is five lines in `app/src/combine.rs`. The other changes are the app test and
the untagged changelog. No change to drawing, dimensions, model, engine or file format.

## Proof before repair

I traced the two Ready returns and the exact projection accepted by Support::remember.
`trace.diff` is the temporary instrumentation, removed before the repair. These are
two starts of copies of the same mixed.solid on the instrumented parent. Both showed
the Extrude 3 volume of 3600 mm³ before selection of Sketch 3. Times below are the
app's Instant seconds and nanoseconds, to order the events only. Both rows are at
revision 3. Read each column down.

| windows/tracee1-mixed/app.log · PID 82917 | windows/trace0-mixed/app.log · PID 79862 |
|---|---|
| 814321.813848500 Ready profile=file “1 closed outline, area 540 mm2” | 814264.047218041 accepted exact solved=true error=false clear cache |
| 814321.830888500 accepted exact solved=true error=false clear cache | 814264.142860083 Ready profile=solved “1 closed outline, area 1200 mm2” |
| 814321.831101875 Ready profile=solved “1 closed outline, area 1200 mm2” | No earlier Ready |
| sample00.txt 540, sample01.txt and sample31.txt 1200 | sample00.txt and sample31.txt 1200 |

The first read computed from the file in display_profile when display_pose was absent.
It was already wrong on its way into the cache. The accepted answer cleared that
entry. The next refresh computed from the solution. Conversely a remote read can
miss a bad Ready entirely, as in traceq0-bothlong. The ordinary watch loop saw no
wrong first sample here. The faster loop acted as soon as the row was available
and pressed Sketch 3 upon reading the right volume with no intervening refresh.
See watch.py, quick.py and early.py, nine starts each. UI text and grabs are separate
remote requests. A grab can be later than its same-named text.

## What waits

In measure_readout, before either the revision/row cache or display_profile, a sketch
with part_curves whose **own ID** is pending in nested_builds returns Updating with
no numbers. The existing state text is “updating...”. An old matching display_pose
can survive a support edit. Absence of a pose would therefore be the wrong test.
OnPlane and OnFace include the document revision, directly or in SketchSource.
refresh_document submits the projection before refreshing Properties. The pending
set belongs to the submitted work, is replaced on a new job and is cleared for a row
on a final reply, including failure, or on installation of its recovered history.
A stale generation cannot finish the current request. A stopped display worker also
returns final answers. No new wait on a missing pose, no state found requiring a
ruling on an idle wait.

The model's part_recipe uses the same nonempty part_curves test. A fixed sketch
on a triangle face has no projected curves or projection job. Its own rectangle
goes into the extrusion unchanged. The plane and face reference paths evaluate
the curves for drawing and placement in engine/src/bindings/sketch.rs. A conflicting
solve gives a sketch error and refuses placement. The existing failure text wins.
The test sees the conflict and the failed body, then the area and volume on repair.
A sketch with no part curves never enters the new branch.

## Regression and removal

`app/src/refresh/tests/sketch_area.rs` builds, serializes and reopens each document.
The app's AnswerGate holds replies. The same selected row is read before and after
release at Open, edge edit, Undo and Redo. Each reading checks the state, number or
absence, words and measure label, including the visible build_state while waiting.
Every successful final result checks current exact Extrude volume divided by depth 3.
The conflict cells have a hand reason for failure. No unknown or recorded area.

| Case | Open and Undo | Edit and Redo |
|---|---|---|
| Mixed | 100 × 12 = 1200 | 45 × 12 = 540 |
| BothLong | 100 × 12 = 1200 | 45 × 12 = 540 |
| BothSplit | 55 × 12 = 660 | 100 × 12 = 1200 |
| Unmoved at open | 100 × 12 = 1200 | 55 × 12 = 660 |
| Plain | 100 × 12 = 1200 | 100 × 12 = 1200 |
| Fixed on square-to-round Loft | 8 × 6 = 48 | 8 × 6 = 48 |
| Conflict on attached face | fixed x=20 to x=30 cannot hold 20 | x=40 restores 20, 12 × 12 = 144 |
| Face, converted rim | 80 × 60 = 4800 | 60 × 60 = 3600 |

The cut is radius 5. Its centre at x=0 leaves 5 to 50 on the right. At x=10 the
nearer part of the split whole line runs from −50 to 5. In Mixed/Open the gate
first lets the real 3600 mm³ body through. Edit Sketch draws and caches the file
area of 540 for that same revision and ID. The readout must still wait, then show
1200 without another selection. The following edits also exercise older solved poses.

Eight cases × four changes × two sides of delivery = 64 cells. The preliminary test
on the parent failed 24 (first-table.txt). With the final test committed I reversed
only repair.diff, checked combine.rs against the parent, and ran the test again.
`ruleout.txt` reports 24 faults, every before cell for the six referenced cases.
“Mixed Open before: 1 closed outline, area 540 mm2 (label 1 closed outline, area 540 mm2, status )”
and “BothSplit Open before: 1 closed outline, area 1200 mm2” are content failures.
No timeout. I reapplied the diff with no build running and verified a clean tree
before rerunning. `area.txt` reports 64 cells, 0 faults.

## Hidden release windows

`early.py repaired` on the repaired release, 1320 × 900, private files, locks and data.
All sample and return UI trees are under windows/repaired{0,1,2}-PART with grabs at
the first reading, changes, last reading and last return. See fixed-windows.txt
and verify.txt. Each start selected Extrude 3 and checked the volume before Sketch 3.

| Part | Volume mm³ | First area by start, mm² | Final in all three | Five returns per start |
|---|---:|---|---:|---|
| mixed | 3600 | 1200, 1200, updating... | 1200 | all 1200 |
| bothlong | 3600 | updating..., 1200, updating... | 1200 | all 1200 |
| bothsplit | 1980 | updating..., 660, 660 | 660 | all 660 |

288 samples in nine starts. Four showed only “updating...” in the measure slot,
189 showed 1200, 95 showed 660. All 45 returns were right. Zero wrong figures.

## All direct callers and what reaches a person

`calls.txt` lists all 36 calls at this head, excluding definitions. Numbers are
line numbers under app/src. Each evidence stem below is relative to windows/ and
has both a .png frame and the associated .txt remote UI. For the editor, I used a
copy of mixed with one measuring length on converted construction Line 5 added in
the file (parts/marked.solid, inventory.py). The unchanged driving length is 12.
These are hidden release windows with no instrumentation. I entered Edit Sketch
as soon as the row was available. “Checking support edges” and “updating...” show
the outstanding request. For commands which edit, the click can start another
request. A post-click updating label by itself does not date the input pose.
An edit receipt describes the resulting document. A count or a state listed here
does not imply it was wrong.

| Caller and line | Before the projection arrives, with evidence where observed |
|---|---|
| combine.rs 515 measure_readout | Repaired. No profile read while pending. “updating...” in repaired2-mixed/sample00.txt. |
| part_sketch.rs 157 display_geometry | Supplies the file or last matching geometry to picks, editor and tools below. No label of its own. |
| part_sketch.rs 164 pick_geometry | Pick targets and ordering, then the selected object's name and measure. fast-point/pic1 “Selected Point 2”, “Point 2 at (-5, -6)”. |
| part_sketch.rs 177 display_profile | Supplies the filled loops to the two drawing routes and settled area. No label of its own. |
| part_sketch.rs 243 part_command | Convert and Replace need support edges. Release can act now. release-before/last “Released the curve. It can now be edited in the sketch.” and “Line 5, 45 mm”. |
| part_sketch.rs 331 dimension_to_source | Needs picked edges still in the support catalogue. No fresh support pick or measured distance on this opening while checking. Kept edges can be reused on a sketch-only edit. |
| sketch_ui.rs 239 refresh_edited_sketch | Lines, points, labels and marks. inv1/0566,520 shows (45) and 12. The view changes to (100). |
| sketch_ui.rs 241 refresh_edited_sketch | Fill and cached area from the same profile. inv1/0566,520 shows the short rectangle but “updating...” in the area slot. |
| sketch_ui.rs 301 refresh_sketches | Idle sketch outline and fill in the scene. No text. |
| sketch_ui.rs 303 refresh_sketches | Loose curves and points in that idle sketch. No text. |
| sketch_ui.rs 357 lit_curves | Highlight of curves under the pointer. See fast-line/pic1. |
| sketch_ui.rs 401 blank_snap_points | Point snap targets for the view, also used for a cue giving snapped position or length. No independent measure. |
| sketch_ui.rs 656 apply_drawing_effect | Starting pose for drawing, join and point commits. inv-draw/1536,685 “Point added”, fast-line/last “2 corners”. |
| sketch_presentation.rs 61 Presentation::idle | Large passive sketch drawn on a worker. Can retain a previous picture pending new lines and fill. No text. |
| dimensions.rs 477 constrain_picked | Pose for a relation or dimension. inv-fix/1Fix “Fix added. Sketch 3 is fully constrained”. A datum pick measures from this pose too. |
| dimensions.rs 511 constrain_picked | Non-datum picks measure distances, lengths and angles. fast-dim/last “The driving dimension is redundant. Sketch 3 has 2 degrees of freedom left. Point 1 can still move”. |
| dimensions.rs 630 sketch_panel | Constraint rows, picked line length, radius or diameter, point coordinates and fields. inv1/0566,520 “Line 1, 45 mm”, inv-label/0822,581 “Length 2 = 45 mm (reference)”, fast-point/pic1 “Point 2 at (-5, -6)”. |
| dimensions.rs 751 begin_point_drag | Grabs the displayed point and seeds the preview. No new number before movement. |
| dimensions.rs 768 preview_point_drag | Preview, coordinates, fixed state or freedom. try-left/pic1 “Point 4 at (-58, 14). Sketch 3 has 2 degrees of freedom left. Point 1 can still move”. |
| dimensions.rs 798 end_point_drag | Compares against the displayed point on release. Can say “Point unchanged” with state, or the new position. |
| dimensions.rs 803 end_point_drag | Chooses the geometry to move. try-left/last shows the same (-58, 14) and two degrees after release. |
| dimensions.rs 821 sketch_fillet | Corner edit. inv-fillet/1Sketch_Fillet “Corner rounded at 2 mm. Change Value to resize it”. Its automatic size uses document geometry separately. |
| dimensions/tool.rs 92 axis_placement | Point or line end and guide for a radius or diameter. centreFalse/cue “Click to place the label, across the axis for Diameter or on the near side for Radius.” |
| dimensions/tool.rs 112 place_axis_dimension | Computes the placed radius or diameter. centreFalse/result “Diameter 1 = Ø20 mm” and centreTrue/result “Diameter 1 = Ø75 mm”. |
| dimensions/tool.rs 117 place_axis_dimension | Commits on that pose. centreFalse/result “Diameter 1 = Ø20 mm. Sketch 3 has 5 degrees of freedom left. Point 1 can still move”. |
| dimensions/tool.rs 197 dimension_click | Empty click checks whether the earlier pick is a line, then finishes dimensioning. fast-dim/last gives the redundancy refusal. |
| dimensions/tool.rs 239 dimension_click | Line type controls the prompt alone. inv-dim/1520,527 “Dimension: click another line, a point, a support edge or empty space for length.” |
| fields.rs 331 FieldExit::finish_displayed | Commits outline, point, dimension and round-measure edits. inv-field2/1field,-5,-6 “Point 2 at (-6, -6). Sketch 3 has 2 degrees of freedom left. Point 1 can still move”. |
| dimension_edit.rs 126 start_dimension_edit | Direct large sketch dimension edit on the worker. large/done “Length 1 = 14 mm. Sketch 3 has 234 degrees of freedom left. Point 1 can still move” after entering 14 for 12 during the check. |
| sketch_copies.rs 81 apply_copy | Offset, mirror, row and ring use this geometry. fast-copy/last “Created 1 linked sketch curve”. Count is of created members. |
| sketch_copies/panel.rs 177 apply_pattern_fields | Existing pattern edit uses this pose, gives updated row or ring, unchanged settings or a refusal. Count and spacing are form inputs. |
| sketch_trim.rs 24 trim_at | Hit ranking and resulting geometry. fast-trim/last begins “Trimmed Line 1 between Line 4 and Line 2”. Numbers are names here. |
| sketch_tools/path.rs 203 prepare_typed_join | Tests the join on a copy for the typed end cue. Controls whether the cue offers a join, no separate measurement. |
| sketch_tools/on_curve.rs 33 drop_point_on | Tied point result. try-tied/last “Point 4 at (-57, 0), on the Horizontal axis, at (-57, 0). Sketch 3 has 1 degree of freedom left. Point 1 can still move”. |
| sketch_tools/on_curve.rs 62 on_curve_for_drag | Drag target and tie words. try-tied/pic1 gives (-57, 0), two degrees before release, and the Horizontal axis. |
| sketch_tools/on_curve.rs 78 on_curve_at | Hover or click target and cue. fast-line/pic1 “Segment 26 mm, vertical, 1 corner. The point goes on Line 1, at (-24, -6)” followed by the Alt hint. |

The panel's “Under-constrained: 2 degrees of freedom” is read from doc.sketch_state
before the display_geometry call, the same in inv-label/0822,581 and inv-label/1ready.
The Width field uses doc.sketch_outline, also separate. inv-width/0566,527,
inv-width/1ready and inv-width/2566,527 show line length 45, 45 and 100. Width stays
45 even after the new pick. The label row can stay at 45 after the area becomes
1200 (inv-label/1ready). A further pick refreshes the panel but the status can
keep the old label (inv-label/2822,581). fast-point/pic1, pic2 and last show
(-5, -6) before and after the area updates, then (22.5, -6) when picked again.

The difference can affect an edit. In try-axisfinal, choose Dimension, Point 2
at (619,528), vertical datum at (650,675). pic1 and last show “Distance Point 2 to
Vertical axis = 5 mm”, still 5 after area 1200. In try-axischeck, wait first and
pick Point 2 at its new place (791,528) and the same datum. last shows 22.5 mm.
This is the datum path in constrain_picked, distinct from the centreline tool.
I did not edit any of these callers.

## Additional measured findings, out of repair scope

- Centreline. extras.py adds a construction line at x=−15 in guide.solid.
  side.py selects Point 2, then the line, then places the label across it.
  The diameter becomes 2 × (−5 + 15) = 20 before the projection or
  2 × (22.5 + 15) = 75 after. Compare centreFalse/cue and result with centreTrue/cue
  and result. The initial guideTrue attempt missed the moved point and dimensioned
  the guide itself. The corrected clicks are in side.py. large.solid instead adds
  58 construction lines to reach 64 curves and exercise the large edit path.
- Original mixed.solid, without the additional measuring constraint. In the early
  edit, pick the front converted Line 5 at (822,615), press Release Reference,
  Finish Sketch, then select Extrude 3. early-mixed/select, release, built and
  sketch show the 45 mm line released before the check, 1620 mm³, area 540 mm².
  Wait for 1200 first and do the same in head-mixed. The 100 mm line gives 3600 mm³
  and 1200 mm². These are different results for an edit made at different stages.
- With the added reference dimension, releasing Line 5 **after** it reads 100 mm
  gave “45 x 12 x 3 mm, volume 0 mm3”, “area 1000 mm2, centre (0, 0, 0)” and
  a sketch area of 540 mm². The volume contradicts 45 × 12 × 3 = 1620. See
  release-after/built, repeat0True, repeat1True and head-marked. In the two repeats
  all 32 samples and the return read 0. The early controls release-before,
  repeat0False and repeat1False gave 1620. I rebuilt the parent's production code
  by reversing repair.diff alone and checking combine.rs against 735e5d9c. The
  parent-marked window reproduced 0, and parent-mixed gave 3600. Restored and
  rebuilt the clean head before head-marked and head-mixed. This is an existing
  wrong number on a different route. No cause claimed and no repair attempted.
  These experiments were on unsaved private copies. No check of their persistence
  after saving or reopening.

The new section of the untagged entry lists the measured editor differences.
An unchanged constraint count, a correct edit receipt or an entered value is
catalogued here without calling it a fault. I did not reproduce every possible
gesture. Specifically I did not produce a large passive drawing, force a typed
join, change an existing pattern layout, pick a new support edge before the
catalogue existed, exercise all round-curve variants, or test the retained-edge
case after a sketch-only edit. The first Point 2 drag attempts did not move it.
The Point 4 windows did exercise both release paths.

## Runs

All are serial, release, offline, CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4.
Elapsed seconds come from date in runs.txt. The code and tests are in fe9260a5.
085407b0 adds only the later measurements to CHANGELOG.md. I checked that the
trees agree outside that file. The health table was started last on 085407b0.

| Run | Result | Seconds |
|---|---|---:|
| trace build | app and remote | 23 |
| trace-windows, quick-windows, early-windows | 9 starts each | 11, 9, 9 |
| preliminary parent table | expected failure, 24 of 64 | 45 |
| development table with editor cache | 1 passed, 64 cells | 22 |
| final removal | expected failure, 24 of 64 | 19 |
| final refresh::tests::sketch_area | 1 passed, 64 cells | 19 |
| combine | 31 passed, 1 ignored | 10 |
| patterns | 68 passed | 186 |
| edge_edit::tests::promises | 10 passed | 50 |
| refresh::tests::approx1 | 31 passed | 140 |
| visit::tests::savehand | 6 passed | 77 |
| app and remote release build | passed | 1 |
| tools/gate/demos.sh | v0.11, v0.21, v0.32, v0.34, 4 passed | 133 |
| tools/gate/volumes.sh | 39 compared, 0 skipped, all as recorded | 65 |
| fixed-windows | 9 starts, 288 samples and 45 returns | 13 |
| inv0, inv1, inventory, inventory2 | 1, 1, 12, 9 starts | 1, 1, 8, 6 |
| fastinv, drags, released, extras | 9, 6, 2, 7 starts | 4, 4, 3, 7 |
| parentbuild, parentwin, restored, headwin, earlyrelease | builds and 2, 4, 1 starts | 4, 4, 3, 6, 1 |
| refresh::tests::health_table | 43 passed, 0 failed, 0 ignored | 3010 |

No requested run skipped. Cargo ignored combine::time_row_selection_and_one_box_edit
(controller timing). I did not override that, run the whole app, model, engine or
kernel suites, other demos, the corpus or a release check. Cargo warned about
the existing unused field variable at app/src/refresh/tests/field_numbers.rs line 63.
No failing test outside the two intentional red runs. The additional Release
Reference result above is a failed hand check, seen on parent and head.

verify.txt matches each of 90 directly started hidden apps to its remote quit
in app.log, process exit 0 and individual pgrep absence. The four gate demos used
their own hidden window and quit helpers. pgrep found no demo app from this worktree
afterward (serial.txt). No process was killed. All tests have finished.
