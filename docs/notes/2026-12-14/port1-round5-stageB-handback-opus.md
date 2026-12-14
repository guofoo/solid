# port1 round 5, stage B: hand-back of the engineer (Opus 5.5), 2026-12-14 03:39

Saved by the architect from the engineer's hand-back message, unchanged. The engineer's
detail file follows it.

## The message

port1 round 5, stage B is done, with one red test on the merged head. That test fails the same way with my repairs taken out. Head `940aff92` on `port1r5` (my commits 4f928f4b, 559aeb2a and f351e4f4, then `main` merged with no conflict). The tree is clean and nothing of mine is running. The detail is in /private/tmp/claude-501/s/283008210176/scratchpad/port1r5/port1-round5-detail.txt.

**The red test:** model crate on the merged head: 885 passed, 1 failed. In `refgone::the_designers_parts_edited_every_everyday_way_build_as_the_table_says`, 2 of 96 cells differ: on link.solid, Fillet 1's failure names the Circle 1 edge at Extrude 1 "bottom" where main's new record says "top", and the reverse. The volumes are equal. With B1 and B6 both taken out it fails the same way, so it is not from this round. I suspect the port's platform, unproven. Not repaired, record not remade.

**B1.** Both draw-route places call `built_profile`. Taking B1 out fails `follows_as_tag` (4 of 7 rows, failed at open) and the app cell `part_sketch::follows_tests` (row "Sketch 1 (failed)"). tied, ledge and pr615 still pass with B1 out.

**B2.** It does write the stored points, and it is older than the port. Steps: my hand-made tab, Box narrowed 40 to 10 (the follow fails "cannot follow…"), Edit Sketch, Release Reference on the right edge. It stores x=20 where the edge is now at 5. The tag and the head save the same bytes.

**B3.** `follows_as_tag` has 7 rows: ref, refmove, ref2, tied, ledge, pr615 and B6's third try. For the Box parts, the release file is the tag's byte for byte, except B6's row, which differs in the last bit of Point 8 (5.0 here, 4.999999999999999 on the tag). A second test holds the changelog's three limits. My 48 parts first sat under `tests/fixtures`, which broke opens_as_main and volumes. I moved them to `tests/shown-as-tag`.

**B4.** CHANGELOG: tracked parts are 1,335 now (439 of 446 product files save their own bytes at the first save), with AQ's 1,283 and 387 of 394 kept as the round-4 figures. "With the sketch as read" now names what each table holds. "Still open" has the three limits, plus B2 and the last-bit release. The roundtrip message now says what it checks.

**B5.** Shown 0. The guard has 83 entries: Gesture 24, Door 6, Promise 2, AtRest 6, AsRead 12, Inner 30, NotAtZero 3. Windows over 56 parts: 0 differ at open, 0 with a row selected (state, readout and area), 5 after Edit/Finish. Those 5 are promise lines only (holepts, rib, rib2, ribpts, turn). Each refuses Extrude with "Two sides of the outline overlap." and the rows unchanged. The fill was read only as the readout's area; pixels not compared. The in-process `features::shown_tests` checks 62 rows against the tag's words. Rule-outs: summary 25 rows fail, state note 30, fill 29. The readout rule-out does not fail: no row has an area of exactly 0.

**B6.** Clause in solver.rs. Rule-out: the engine follow test fails "cannot follow the changed part edges". Tries:
- (1) ref at 50.1: tag follows; ee908578 marks the sketch failed but builds; head = tag.
- (2) two opposite edges: tag and head both refuse with "part references conflict" (my construction, cause not found).
- (3) distance to an edge: ee fails, head = tag; now a B3 row.

Clause out altogether in a private copy: 1343 passed, 3 failed, none from the clause. My new 1e-10 collapse case then fails, so N-189's reason now shows in a test. By reading, the clause would not unfreeze gesture edits: model sketch.rs:516 validates at the zero.

**Runs (real/user/sys s):** merged head: engine 468/0 (360/659/35); app filters 120/0 (191/518/52); volumes 39 as recorded (255/308/3). Before the merge: model with `SOLID_SKETCH_COMPARE=1` 879/0 (4200/5577/41).

**Not run:** the app's whole crate and the demos; `SOLID_SKETCH_COMPARE` after the merge; the B5 windows after the merge.

## The detail file

```
port1 round 5 (N-314), fresh engineer. Started Sun Dec 13 21:23:38 PST 2026

Worktree /Users/edwardtan/git/solid-new/.worktrees/new/reviewP, branch port1r5, cut from ee908578.
Head at hand-back: 183cda33 (one commit: the A1 guard). Stage B NOT started: the brief's first
stop condition is met (A1 found callers other than the draw route whose refusal changes what is
shown and said with no gesture made), measured on windows below.

== A1. Every caller that judges at the zero (app/src/tests/zero_callers.rs holds the table) ==
84 calls outside tests, from the code's own list (Judge::AtZero; Outline::validate;
ReferenceSketch::profile; validate_loft_sections; refused_at_zero_alone; sketch_door;
sketch_buildable; overlap_reason; extrude_warning; mesh_profile and its wrappers sketch_mesh and
SketchFillCache::mesh; check_endpoints and the solves that reach it with zero != 0: inspect,
inspect_drag_holding, probe_points, solve_edit, solve_edit_holding, solve_typed_dimension,
solve_relation_holding, solve_in_place, solve_sketch).
  Gesture 24 (refuses the gesture, leaves all as it was): model sketch.rs solve_with(false) and
    the settle of a taken edit; the edit solves (drag x3, edit solves x8, notices of a taken
    edit); loops.rs (new outline; a file's read takes stored=true, the tag's test);
    references.rs:565 repick; relations.rs:88 tie; app typed outline field (features.rs:608),
    drawing tools (sketch_tools.rs:165,585; next.rs:179,340; tangent.rs:49), tie probe
    (relations.rs:443).
  Door 6 (refuses the command, nothing made): features.rs:462 (Extrude/Cut/Revolve/Revolve Cut),
    sketch_inputs.rs:55, revolve_axis/editor.rs:25, sections.rs:93 (Sweep), :94 (Loft),
    model sections.rs:105 (Loft command, validate_loft_sections).
  Shown 11 (no gesture made; the refusal changes what is shown or said):
    engine bindings/sketch.rs:50 and :76, SketchPlaneUse::Draw (the finding): drops the resolved
      pose (editor shows/edits stored points; a later Release writes them) and marks the sketch's
      history row failed. Roads: open, every rebuild, the history, the nested display, the editor.
    app combine.rs:18 (extrude_warning) and :513 (sketch_mesh) - the selected sketch's readout:
      "<check>: Extrude will refuse this sketch" in place of "1 closed outline, area A mm2".
      Road: selecting the sketch row (no gesture on the sketch).
    app features.rs:304 (extrude_warning) - Finish Sketch's summary, also when Edit Sketch is
      entered and left with nothing done.
    app dimensions.rs:445-446 (sketch_buildable + extrude_warning in build_note/state_note) - the
      sketch state note after Finish and in with_state messages.
    app sketch_ui.rs:21 (sketch_mesh) - the sketch drawn in the view: no fill.
    app sketch_ui.rs:144 (overlap_reason) - Finish's note on an under-constrained sketch.
    app dimensions/display.rs:215-216 (fill cache / sketch_mesh) - the editor's fill and area.
  Inspection 6 (endpoint test at the zero, Purpose::Inspect, on a stored pose; refuses only if a
    solve moves a line's ends and leaves them within the zero; no instance found, see A2):
    part_reference/solve.rs:288 (ReferenceSketch::evaluate: both the draw route and the build of
      a referenced sketch's feature; a refusal would drop the pose or FAIL THE FEATURE) and :304
      (its blame, words only); model sketch.rs:780 sketch_state, inspection.rs:72 and :99 (panel
      state, free motion: "Sketch constraints could not be inspected"); app refresh.rs:505
      (large sketch on a worker).
  Inner 34 (definitions and wrappers; roads are their callers'). Not at zero 3 (solver.rs:249
    zero 0; history.rs:137 is Option::inspect; document.rs:1034 volume_of, tests only).
  Against the previous list by kind (port1-handback-opus-4.md): it put bindings/sketch.rs:50/76
  among gestures (wrong: shown); it put overlap_reason/extrude_warning/mesh_profile under "a hint"
  without saying the hint replaces the area readout and Finish's words over a sketch whose
  feature builds; it did not list the endpoint test inside ReferenceSketch::evaluate (Inspect
  purpose, zero != 0) nor Sketch::inspect.
  Guard: tests::zero_callers, 2 tests pass (19.42/28.26/2.74 s real/user/sys incl. build).
  Rule-out: a new `o.validate()` in app/src/sketch_ui.rs fails it ("a call that judges at the
  zero, not in the table ... app/src/sketch_ui.rs:998"), 4.68 s real; tree restored.
  Source guards together (temp_places, clocks, seam, sources, zero_callers, demo_lines):
  25 passed, 4.85/3.68/1.11 s.

== A2 (a). Referenced sketches resolved as the draw route does ==
Probe crates/model/tests/r5_a2a.rs (kept in a2a/, not committed), on the body table's inputs
(review-port1/third: list of 1269 originals + 1289 tag saves) + 56 extra (8 builds-as-tag,
46 review AQ old-make-*, old-refmove, old-rel-edge); run on the head and with an uncommitted
env switch making both Draw places ask built_profile; tree restored after (git status clean but
the guard files).
  files 2614, sketches 4056, referenced 1033, draw-route errors on head 126.
  profile refuses, built_profile takes: 3 - old-make-ref, old-make-ref2, old-refmove (review AQ's
  parts made to test this). None in the corpus made for another purpose -> second stop not met.
  The other 123 errors identical both ways (support edge gone / could not verify / chamfer etc.;
  3 are "Two sides of the outline overlap." the same both ways).
  Sketch::inspect fails on 0 of 4056 sketches; no draw-route error is the endpoint test.
  Runs: head 107.74/106.85/0.67 s; built 116.62/111.83/0.51 s (no recompile).
  With built_profile old-refmove's Point 3 resolves to (-25,-10), Points 9 and 10 to
  (-15,-5) and (-25,-5) (to 1e-9), as on the tag.

== A2 (b). Hidden windows, frozen v0.34.3 vs head (ee908578 binary) ==
Driver a2b/win.py; 56 parts x 2 = 112 windows, all exit 0, no file changed on disk, quit by
remote and confirmed gone. Per part: rows and bar at open, the root's final answer, each sketch
row selected (panel), Edit Sketch entered and left with nothing done (bar, rows). Whole
comparison: a2b/compare.txt; raw: a2b/results.jsonl.
  At open (rows, bar): 3 parts differ - ref, ref2, refmove: head "Sketch 1 (failed)" and
    "Sketch 1 failed. Sketch 1: Two sides of the outline overlap" (the draw route). Root answers
    (volume, approximation words): 0 of 56 differ.
  A sketch row selected: 30 parts differ. 27: the hint in place of the area readout, e.g.
    tab-500 tag "1 closed outline, area 50 mm2", head "Two sides of the outline overlap: Extrude
    will refuse this sketch"; flat-2500/200 "A path needs at least three different corners: ...";
    lobes "The outline crosses itself: ...". 3 (ref, ref2, refmove): "Press Use Pick, then click
    the new flat face".
  Edit Sketch entered and left with nothing done: 30 parts differ: tag "Sketch 1: 1 closed
    outline. Its feature uses this sketch" (or "Extrude makes a body from it" etc.), head adds
    "<check>: Extrude will refuse this sketch"; ref/ref2/refmove stay failed.
  26 parts identical (f1c, flat-1000, arcs 1-8, converted, gaps, ledges, pr615, micro, newpath,
    paths, slot, straight, tied).
  Windows ran 21:32 to 21:41 (three chunks; two chunks stopped by me on a wait my driver could
  not meet - an empty document, a sketch Finish removed as empty - fixed and rerun).

== Stop ==
Brief: "If A1 finds a caller, other than the draw route, whose refusal changes what is shown,
kept or written with no gesture made: stop and report it to me before you change it." Met by the
hint and fill callers (combine.rs:18/513, features.rs:304, dimensions.rs:445-446, sketch_ui.rs:21
/144, dimensions/display.rs:215-216), measured on 27 tag-made parts. Latent, not measured in any
file: the endpoint test at the zero inside ReferenceSketch::evaluate (draw AND build of a
referenced feature) and Sketch::inspect.

== Not run ==
Stage B entirely (B1 repair, B2, B3 fixtures and app cell, B4 record). The engine's and model's
whole crates, SOLID_SKETCH_COMPARE, volumes.sh, door_tests, close_tests, part_sketch: not run
(no code that ships changed; the only commit is a test module). App whole crate, demos: not run
(as the brief says).
Ended Sun Dec 13 21:47:51 PST 2026

== Stage B (N-317), started Sun Dec 13 21:55:15 PST 2026 ==
Copied the ee908578 binary (target/release/solid, 20:51) to bin-ee908578/ before any rebuild.

-- B1 (the draw route) --
crates/engine/src/bindings/sketch.rs: both SketchPlaneUse::Draw places (a sketch on a face; a
plane sketch with projected references) call refs.built_profile(&g) (the tag's tests), as the
placement does. Held by crates/model/tests/follows_as_tag.rs and app/src/part_sketch/
follows_tests.rs. Rule-out (both places back to refs.profile, 22:27:43): follows_as_tag "4 of 7
rows" fail at open "Sketch 1 failed: Sketch 1: Two sides of the outline overlap." (ref, refmove,
ref2, B6's third try); tied, ledge1010_456_edit and pr615_395_ex do not fail with B1 out (they
did not differ at open on ee908578 either). App cell with B1 out (22:28:46): "the tag marks no
row failed: [\"Sketch 1 (failed)\"]". Tree restored each time (cmp, git status).

-- B2 (measured, not repaired) --
A follow the tag's own test refuses: B6's hand-made tab (first corner fixed, the step's far end
5 from the right edge), Box narrowed 40 -> 10. On the tag (v0.34.3) and the head, hidden windows
(b3/rel.py narrow, 22:26:53): bar "Width 10 mm. Sketch 1 failed. Sketch 1: The sketch cannot
follow the changed part edges while holding Length 1 = 10 mm, Length 2 = 2 mm, Distance Point 6
to Line 10 = 5 mm, Length 4 = 0 mm, ..."; the editor shows the stored pose (frame
b3/dist-narrow-edit.png: the projected edges at x = +-20 where the Box's are at +-5); Release
Reference on the right edge, Finish, Save: stored points 11 (20, 10), 12 (20, -10): the stored
points written. Tag and head saved the same bytes (cmp: EQUAL). Older than the port. Steps: open
the part, Box 1, Width 10, Front, Fit, Sketch 1 (failed), Edit Sketch, Pick, click the right edge
at (1055, 480), Release Reference, Finish Sketch, Union 1, Save.

-- B3 (follows as the tag) --
Release files made on the tag's window (b3/rel.py, 22:06 to 22:07): Box 1, Width 50, Front,
Fit, Sketch 1, Edit Sketch, Pick, the centreline (446, 504; ref2 at 545, where 504 picks its Line
9), Release Reference, Finish Sketch, Union 1, Save. The tag's ref release equals review AQ's
rel-edge byte for byte (cmp: REF-REPRODUCES). Head: ref, ref2, tied EQUAL to the tag;
ee908578: ref, ref2 DIFFER (at open "Sketch 1 failed. Sketch 1: Two sides of the outline
overlap"; the pick selects "4 support edges"), tied EQUAL.
Side finding: ref2 with the click at 504 picks Line 9; the tag "Released the relation to the
part.", the head "Outline 1: Two sides of the outline overlap." (the listed limit).
Rows (follows_as_tag, 7): ref, refmove (ref saved at 50 on the tag), ref2, tied, B6's third
try, ledge1010_456_edit, pr615_395_ex. Each: no failed sketch row at open; for the Box parts,
Box 40 -> 50, the draw route's point (Point 3 at (-25,-10) / (-25, 0.9999999998749995); Point 6
at (20,-8)), the top face's x range (-25..-10, -25..-14.999999999500002, -10..20), Release
Reference, the saved file the tag's byte for byte (B6's row: to one unit in the last place:
Point 8 x 5.0 here, 4.999999999999999 on the tag). App cell: ref, Width 50, Edit Sketch, Point
3 = (-25,-10), Release, Finish, the save equal to the tag's.
Parts: 48 of review AQ's tag-made parts copied to crates/model/tests/shown-as-tag/
(names without old-make-), 3 files to follows-as-tag/ (two tag releases, B6's part and its tag
release). every_tracked_part_round_trips with them staged: "446 product files ...; 889 old files
...; 0 files failed" (22:21:24 and again before the second commit).

-- B5 (Shown emptied) --
As read now: mesh_profile (sketch_mesh, SketchFillCache::mesh: the fill in the view, the editor,
the area), the readout (combine.rs sketch_area_note: read_warning), Finish Sketch's summary
(features.rs finished_sketch: read_warning first), the state note (dimensions.rs build_note:
sketch_buildable_as_read + read_warning). New engine/model functions: Profile::
overlap_reason_as_read, Outline::check_buildable_outlines_as_read, Document::
sketch_buildable_as_read (the tag's checks to the letter).
Promise class: finished_sketch's extrude_warning (an unused sketch: the door's reason in place of
"Extrude makes a body from it" / "Extrude adds to the support body..."), and State::finish_note
("An under-constrained sketch can still be extruded": said as on the tag only where the sketch
as read has no overlap; for an unused sketch the door's reason where the door refuses; a used
sketch keeps the tag's words, since the door refuses it for being used first). Each names the
Extrude door (features.rs sketch_door).
Guard (app/src/tests/zero_callers.rs), 83 entries by class (counted from the table): Gesture 24,
Door 6, Promise 2, Shown 0, AtRest 6, AsRead 12, Inner 30, NotAtZero 3. Asserts no unlisted call, no unused entry, no
entry for two calls, and Shown empty. Names are whole words now (sketch_buildable is not
sketch_buildable_as_read).
Windows (a2b/win.py, tag and head, 56 parts, 112 windows, 22:15:31 to 22:16:47; the Finish note
beside the bar now recorded): at open 0 parts differ; a sketch row selected 0 (bar and panel,
the area readout included); after Edit Sketch entered and left, 5 parts differ and only in
promise lines: holepts (bar and note), rib, rib2, ribpts (bar and note), turn (bar). For each the
head window then pressed Extrude: "Two sides of the outline overlap." with the rows unchanged.
Fill: what could be read is the area in the readout, the same on all 62 rows; the fill's pixels
were not compared. Two earlier runs (stageB-first, stageB-second) found my first note rule
wrong for used sketches (8 parts) and a driver wait that read "Opening ..." (mirror); both fixed.
In-process test (app/src/features/shown_tests.rs) over the 62 rows of the tag's record
(shown-as-tag/words.tsv, written from the tag's windows only): state, readout, Finish
bar, Finish note; a promise row must carry the door's reason and Extrude pressed must say it with
the document unchanged; the promise rows asserted to be the five above. Rule-outs (b5/ruleout/
run.py, 22:20, each restored, cmp RESTORED):
  readout back at the zero (extrude_warning): passes. Not held: with the fill as read no row has
    an area of exactly 0 where the zero refuses and the tag does not.
  summary back at the zero: "25 of 62 rows" fail.
  state note back at the zero: "30 of 62 rows" fail.
  fill back at the zero (mesh_profile's three judges): "29 of 62 rows" fail (area 0 for 50 etc).

-- B6 (a solve with no gesture) --
solver.rs: at rest (no drag, Purpose::Inspect) a pair of ends is judged at the zero only if the
held pose has them apart by more than the zero; otherwise zero 0, the tag's test (8 eps x the
motion). Holds.rest gives the held pose; ReferenceSketch::evaluate and its blame use
inspect_at_rest(&self.geometry.points) (the stored pose, not the carried seed). Sketch::inspect
holds its own points.
Engine test a_short_side_the_document_holds_follows_its_part_when_the_follow_moves_it: a tab
between two part edges, step 5e-10 (zero_at(30) about 3e-9), Equal long sides so the solve (not
the carry) moves the step 5 mm; asserts the tag's points and the motion. Rule-out (clause off,
22:00:40): "BuildError { message: \"The sketch relations cannot follow the changed part edges.\"
..." (debug print: ENDS 8 9 moved 5e0 gap 5.0e-10 zero 3e-9).
Tries on hidden windows (b6/tries.py, tag / ee908578 / head; 22:24:04, try 2 rebuilt 22:24:45):
  1. ref, Box 40 -> 50.1: tag follows (Union "about 50.1 x 20 x 40 mm, about 30560 mm3", no
     failed row). ee908578: Union builds 30560 mm3 but "Sketch 1 failed. Sketch 1: Two sides of
     the outline overlap" at open and after (the draw route). Head = tag.
  2. Tab held to the two opposite edges (built by hand from ref: bottom from the left lower
     corner level to the right edge, top side back to the left edge, step 5e-10, 10 from the
     right edge): the tag does not follow either: "Sketch 1 failed. Sketch 1: The part
     references conflict with Length 1 = 2 mm", Union and Extrude wait. Head: the same words.
     ee908578: "The sketch cannot follow the changed part edges while holding Length 1 = 2 mm,
     Length 2 = 10 mm, Length 3 = 0 mm". Not a row (fails on the tag); my construction, its
     cause not found.
  3. Distance to an edge that changes (first corner fixed, the step's far end 5 from the right
     edge, Box 40 -> 50): tag follows (30650 mm3, "1 closed outline, area 65 mm2"); ee908578
     fails at open ("Two sides of the outline overlap") and after the width ("The sketch cannot
     follow the changed part edges while holding ... Length 4 = 0 mm ..."), Union and Extrude
     wait; head = tag. A row of follows_as_tag. Rule-out (clause off, 22:27:48): "1 of 7 rows":
     this row, "with the Box 50 wide: Sketch 1 failed: ... cannot follow the changed part edges
     while holding ...".
By reading, the gesture solves: their purposes (a drag, Edit, the typed dimension, the tie) are
not at rest, so the zero applies as before. Were the same clause applied there, the tab's
Length edit would pass the endpoint test, but solve_with(false) then validates each outline at
the zero (crates/model/src/document/sketch.rs:516, o.validate()), which refuses the step as two
sides on each other: the sketch stays frozen until the outline check is also judged by what the
gesture made.

-- B4 (the record) --
CHANGELOG.md: the port's paragraph now gives the tracked parts from the test's own line (round
5's tree) and review AQ's 1,283 / 387 of 394 at round 4's head; "with the sketch as read"
replaced by what each table holds (read_as_tag, builds_as_tag, follows_as_tag, shown_tests) and
the promise rule; "Still open: a short side under the zero" with the three limits as briefed;
B2's finding and the one-bit release under the known problems; 1,273 -> 1,335 in the f1c item.
crates/model/tests/sketch_file_roundtrip.rs: the message now says what is checked and counts
the files whose first save is their own bytes (counted, not asserted).
follows_as_tag::the_short_side_limit_is_as_the_changelog_says holds the three limits (Length 1
to 11 refused with nothing changed; Length 4 to 1 taken; ref2's Line 9 and ref's Point 3
releases refused "Outline 1: Two sides of the outline overlap.").
The other side, the true collapse: no test asserts "cannot follow the changed part edges".
Held by part_reference::solve::measurements::a_line_the_solve_at_rest_collapses_is_still_refused
(two cases: ends brought onto the same bits; a 3 mm line told to be 1e-10 long in a sketch 10 wide,
zero about 1e-9) and follows_as_tag's ledge/pr615 rows; opens_as_main's ZeroLine cells are
gestures.
The clause out altogether (the tag's test alone at rest), private copy (git archive of 4f928f4b...
559aeb2a, cp/tree, its own target; 22:29:42 to 23:40, real 4237.67 user 6317.11 sys 103.64):
engine and model crates 1343 passed, 3 failed, none from the clause: opens_as_main::every_saved_
file_main_opens_opens_the_same_here ("the same number of file blocks, left 541 right 589": my 48
parts under tests/fixtures, a recorded corpus) and volumes::every_part_builds_to_the_recorded_
table_of_volumes (40 bodies added, all from those parts), and every_tracked_part_round_trips (no
git in a copy). So N-189's reason showed in no test then. The 1e-10 case, added after the copy
was made, run there with the clause out (23:40:53): FAILED, "the solve brings the line's ends
within the zero: Solved { points: [(1, [0,0]), (2, [1.0000000600065692e-10, 0.0]), ...] }".
Repair of my fault: the 48 parts moved from crates/model/tests/fixtures/shown-as-tag to
crates/model/tests/shown-as-tag (outside opens_as_main's and volumes' folders, like
builds-as-tag).

-- Runs (four threads; logs in runs/) --
Before the merge, at f351e4f4's tree (its last code before the commit):
  engine whole crate: 468 passed, 0 failed (real 374.77 user 639.05 sys 34.28; ended 23:47:23)
  model whole crate: 879 passed, 0 failed, 4 ignored (real 3515.40 user 4917.93 sys 54.30;
    ended 00:46:09); every_tracked_part_round_trips: "446 product files: 439 save their own
    bytes at the first save, all 446 the same bytes at the next; 889 old files ...; 0 files failed"
  model whole crate, SOLID_SKETCH_COMPARE=1: 879 passed, 0 failed, 4 ignored (real 4200.28 user
    5577.48 sys 40.86; ended 01:56:26)
Merge of main (735e5d9c...f1f8c578: refsay1, approx1, savehand1, barfit1) as 940aff92, at
about 01:57: no conflict. main's side in my files: bindings/sketch.rs +8 (a plane sketch's
unheld ends, beside my built_profile lines), part_reference/solve.rs 17 (UnheldWords.splits),
combine.rs (takes_preview, a test), dimensions.rs (a projected edge is no longer called a
centreline when picked), features.rs (field_number in two notes), sketch_ui.rs (status_text),
CHANGELOG.md. On the merged head:
  app: features::door_tests, close_tests, part_sketch, features::shown_tests, tests::
    zero_callers, tests::seam, tests::sources, tests::temp_places, tests::clocks: 120 passed, 0
    failed (real 190.94 user 517.48 sys 52.08; ended 02:00:01)
  engine whole crate: 468 passed, 0 failed (real 359.64 user 658.52 sys 35.16; ended 02:06:08)
  model whole crate: 885 passed, 1 failed, 4 ignored (real 4576.62 user 5485.54 sys 66.04;
    ended 03:22:33). Red: refgone::the_designers_parts_edited_every_everyday_way_build_as_the_
    table_says, "2 of 96 cells differ from the table": link.solid, Sketch 1 dimension 4 to 26
    and Sketch 3 dimension 2 to 22, Fillet 1's failure names "edge at Extrude 1 bottom / Extrude
    3 Circle 1" where main's record (smalls2, made on the old platform) says "top", and the
    reverse; volumes and the rest of each line equal. Rerun alone (03:22:51): the same (real
    327.95). With B1 and B6 both taken out of the merged tree (03:28:31 to 03:34:12): the same 2
    cells: not from this round's repairs. Neither side of the merge had the two together before
    (the record came with main; the port's platform enumerates the narrow edge's two candidates
    otherwise, I suspect, unproven). Not repaired; the record not remade.
  tools/gate/volumes.sh: "39 bodies compared, 0 not compared, all as recorded" (real 255.40 user
    307.81 sys 2.52; ended 03:38:40)
Not run: the app's whole crate and the demos (as briefed); the model crate with
SOLID_SKETCH_COMPARE=1 on the merged head (run before the merge, green); the windows of B5 on the
merged head (run at 22:15 on f351e4f4's code but for the Finish note's refactor into
State::finish_note, which shown_tests holds after the merge).
Head: 940aff92 (merge of main into port1r5). Ended Mon Dec 14 03:38:55 PST 2026.
```
