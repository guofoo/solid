# Review AJ: `smalls1` at `66a1b622`

Reviewer AJ (wrote none of it). Worktree /Users/edwardtan/git/solid-new/.worktrees/reviewA
(detached at 66a1b622; `git status --short` empty at the end), scratch
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAJ (all paths below are in it).
Started 02:45:54 by `date`. Load average 75 to 122 on 18 cores throughout. Remote client for
every window: `main-bin-9e8ca03a/solid-remote`; app binaries: this head's `target/release/solid`
(built 02:46 by the item-1 run) and the two frozen builds. Every app was started in the
brief's one form and ended with `solid-remote N quit`; pgrep confirmed each gone.

**Verdict: Not clean.** Three of the 14 demos fail on the head (F0); a repair takes away a
repair the base offered (F1); one repair's table does not hold 12 of its sites (F2); the
changelog has untrue sentences (F4). No saved work lost and no wrong volume found.

## 1. The whole test crate of the app (item 1)

`app-all.log`: `CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid`, one run, 02:45:58
to 04:17:32. **1040 passed, 0 failed, 4 ignored**: the binary 1033 passed, 0 failed, 2 ignored
(5414.34 s); `sketch_latency` 0/1 ignored; `sketch_parity` 2 passed, 1 ignored; `step_exchange`
5 passed. Ignored: `combine::time_row_selection_and_one_box_edit`,
`parts::replacements::time_bracket_replacement_...`, `time_sketch_dimension_and_drag`,
`demo_sketches_agree_with_the_reference_solver` (each marked manual / timing). `/usr/bin/time`:
5494.63 real, 23604.20 user, 3188.06 sys. EXIT 0.
The `health_table` tests all finished: the last were `health_three_failing_parts`,
`health_two_parts_failing_alike`, `a_notice_is_said_when_the_edit_changed_it_in_every_order`
(about 04:06) and `health_five_failing_parts` (last test of the binary, about 04:17). They are
the slowest of the crate (running from about 02:50: about 75 to 85 minutes each under load).
At 03:22 another worker's tree (`.worktrees/v018`) was running `health_table` alone at 46 min
elapsed, 143 min CPU: they are slow on that branch too. **Not run: `health_table` alone with
its CPU seconds** (see "Not run").

## 2. The ten "fixed" tests (item 2)

The engineer's `smalls1/app-all.log` has 11 FAILED lines (the hand-back says 10). All 11 pass in
my run. By change:
- Code, expectation untouched (4): `actions::...a_pick_tool_names_what_the_pointer_rests_on...`,
  `picking::tests::pairs::a_command_pressed_in_another_tool...`,
  `picking::tests::the_same_part_clicked_twice...` (the test file only gained the new test),
  `inspect_view::...section_fields_accept...` (the Section Offset receipt went back to
  `show_number`, `inspect_view.rs:124`).
- Expectation changed by the rule, meaning kept (6):
  `patterns::...converted_angles...` ("57.296" -> "57.29578" in the field; the status still
  asserts "Angle 57.296 degrees": rule 4 exactly); `finish::a_feature_reply_and_its_field_retry...`
  and `measurement::feature_replies_preserve...` (Return after Fillet: the command is now sent at
  Return, the race they hold is the same); `body_timing::every_visit_tool...` (Return pressed
  only `if feature_pick.is_some()`: conditional, so it would also pass if Fillet built at once
  again; it holds the timing, not item 1); `worker_failures::a_dead_feature_worker...` (index 0
  now picks edge 0 with the body: the command still goes to the blocked worker, the worker
  panics with it queued, the second command is sent before the signal and builds: the test
  still holds what it was written for).
- Expectation changed, meaning narrowed (2): `visit::tests::repairs::a_repair_tells_its_order...`
  now asserts that a healthy sketch's panel does **not** say "Press Use Pick" (it still holds
  that Use Pick takes a new face and finishes at one click); `the_replacement_finishes...` now
  checks the order only for suppressed finishes and "no repair offered" for sketches and planes.
  Neither test any longer holds "a failed row tells its repair" for a sketch or a plane; the only
  real-failure test of the advice left is `the_failed_hole_reason_and_panel_offer_its_repair...`
  (a Hole, `MissingPick`). That gap is where F1 lives.

## 3. Repairs out (item 3), my counts beside the engineer's

By hand, no patch tool (`tools/out.py`; diffs kept as `repairs-out-*.diff`, logs
`repairs-out-*.log`), each restored with `git checkout --`.
| Item | Test | With the repair out | Engineer |
| --- | --- | --- | --- |
| 7 | `sketch_motion_advice` | 12 of 18 cells | 8 of 12 (at 4 kinds) |
| 8 | same | 6 of 18 | 6 of 18 |
| 2+9 | `a_new_pick_is_offered_only_for_a_lost_reference` | 551 of 600 | 215 of 264 (earlier table) |
| 1 | `fillet_and_chamfer_act_at_once_only_on_picked_edges` | 8 of 16 | 12 of 16 |
| 4 | `every_length_and_angle_field_shows_the_stored_number` | 565 of 988 | 565 of 988 |
| 3a | `a_radial_holes_angle_field_and_its_sentence_say_one_number` | fails (field "270", sentence "Angle 0°") | fails |
| 3b | `a_pick_whose_maker_is_not_known_is_named_by_its_part` | fails ("Picked: the displayed body. The feature could not be identified") | fails |
| 5 | `the_parts_panel_never_says_one_rows_count_of_holes` | fails ("1 of 2 holes cut. The copy turned 180° ...") | fails |
| 10a | `a_picked_paths_corners_are_written_as_lengths_are` | fails ("60,0.000000000000000024000478382742") | fails |
| 10c | `finishing_a_sketch_says_a_centreline_as_a_centreline` | fails ("1 path") | fails |
App items were taken out together in one build (8 tests, 8 failed, `repairs-out-app.log`).
Item 1's 8 cells are exactly the Part and FeatureRow rows (Part: "Building Fillet" at once;
FeatureRow: refused "Choose a part of its own").
**Step to the side, F2:** with only the field sites the table does not reach taken back to
`show_number` (12 sites: refresh.rs 475, 476, 483, 653, 656, 680, 702, 708; replies.rs 405;
dimensions.rs 629 x2; inspect_view.rs 108; `item4-sites-out.diff`), the table **stays green**
(1 passed, `item4-sites-out.log`).

## 4. On the hidden window, before and after (item 4)

| Item | Before (frozen) | After (this head) |
| --- | --- | --- |
| 1 | v0.34.1: Box, Chamfer: "Created Chamfer 1", 23826 mm3 at once | Box, Chamfer: "Chamfer: click the edges. Return takes every edge of Box 1"; Escape "Chamfer cancelled", saved bytes `cmp` identical, one Undo = "Undo creation of Box 1"; Box+Hole, row Box 1, Chamfer, Return: "Created Chamfer 1", 23415.499 mm3 = hand 24000 - 392.699 - 180 + 6 - 2 x 8.901 |
| 2 | v0.34.1 holes-built: Plane 1 panel "Press Use Pick, then click the new flat face" + button | Plane 1: no words, no button. Hole 1 diameter 100: "The cut removes the entire base body. Type a smaller diameter", no button. Bracket Chamfer 1 = 15: "... A 15 mm chamfer needs 15 mm. Type a smaller size"; 1 repairs it ("Size 1 mm", stage 98704) |
| 3a | (designer's report) field 180, sentence "Angle 0°" | cyl.solid Hole 2: field 180, "Angle 180° from 0°, which is along local −Z of the face's maker"; typed 90/0/180/45.1234567: field and sentence agree each time (45.123457) |
| 3b | v0.34.1: "Picked: the displayed body. The feature could not be identified" | the Picked line is empty after the click |
| 5 | v0.34.1 holes-built: Part 1 "12 of 12 holes cut" | Part 1: no count; Mirror 2 row "2 of 2 holes cut" |
| 7 | 9e8ca03a: plate Length 2 80->90 "... moved 5 mm ... Fix it to hold it."; channel Angle 1 100->95 the same | plate "... Line 5, a centreline, moved 5 mm to make room for Length 2."; channel "... Line 7 moved 2.452016 mm to make room for Angle 1."; link Distance 1 90->95 "Point 5 moved 5 mm ..." no Fix |
| 8 | 9e8ca03a link-r8-jump Radius 2 8->10: no word of a move | "Point 5 moved 72.303294 mm to make room for Radius 2. Fix it to hold it." (free sketch, moved point free) |
| 9 | 9e8ca03a: Sketch 1 of the bracket shows Use Pick | plate's Sketch 1: no Use Pick, no words |
| 10a | (designer) "60,0.000000000000000024..." | lclick Line 1 picked: Corners "0,0; 60,0; 60,8.5; 8.5,8.5; 8.5,40; 0,41" |
| 10c | (designer) "5 closed outlines and 1 path" | plate: "Sketch 1: 5 closed outlines and 1 centreline. Its feature uses this sketch" |

## 5. One step to the side (item 5)

- Item 1: face selected then Chamfer: the face pick is dropped, "Pick edges on one body to bevel,
  or select the body ..."; Return builds nothing (24000). The rule said faces act at once; the
  changelog says "as before": not built, said. Two parts selected: refused "... Choose a part of
  its own", nothing built. No part in the document: the prompt, Return makes nothing. One edge
  clicked after the tool opened on the part: Fillet of that edge only, 23982.832 = hand. With a
  feature's row selected (F3): "Picked: Hole 1" and "Return takes every edge of Hole 1" though
  Box 1's row was clicked and Return takes every edge of Part 1 (23415.499 above includes the
  12 box edges). Demos: none of the 34 presses Chamfer or Fillet with a part selected (v0.6 and
  v0.9 name Fillet/Chamfer only in documents).
- Items 2/9: the table's rows come from three documents (clamp, C-on, knob); the kinds of
  failure from `one_of_each_kind` (8 kinds and 16 refusals; `Refused` only as TimedOut). Left
  out: Mirror on a picked face, linear patterns along an edge/cylinder/grid, an Extrude's Up to
  Face pick, a Hole between two edges (no row kind; `pick_reference` gives none: as on the base),
  and above all **real** failures: see F1. The real bracket 50->60: Fillet 1 keeps advice and
  button; Sketch 4 (lost curve) "Press Edit Sketch, ..."; Hole 100 and Chamfer 15: size words.
  Not run: a face that has split.
- Item 4: Width 20.00002 / 19.9996 / 0.1+0.2 / 123456.789012 / 20.0000004 -> field "20.00002",
  "19.9996", "0.3", "123456.789012", "20"; saved 20.00002, 19.9996, 0.30000000000000004,
  123456.789012, 20.0000004. Position X -3.1234567 -> "-3.123457", 1e-7 -> "0", Y 10.0000015 ->
  "10.000001"; Rotation X -12.3456789 -> "-12.345679", Y "1rad" -> "57.29578", Z 0.1+0.2 ->
  "0.3"; statuses keep three decimals. **Focus into a field and leave without typing** (Tab;
  Return in another field; a click on the view) on a Box whose Width is 20.0000004 shown "20":
  no status, saved bytes `cmp` identical, one Undo still takes back the last real edit (Width to
  123456.789012). The commit compares text with the shown text (`fields.rs:287,299,302,338,415`,
  `deferred_input.rs:594`). Each value up to six decimals reads back exactly (Rust's shortest
  form); 0.30000000000000004 and 20.0000004 show "0.3" and "20", which do not read back (the rule
  caps at six). Off the rule's path: a field showing "0" for a stored 1e-7 cannot be set to 0 by
  typing 0 (text equals shown: no edit), as with three decimals before. The sketch dimension's
  Value field uses `full_number` (all digits, `dimensions.rs:635`, `feature_dimensions.rs:108`,
  `refresh.rs:583`): not the one function (F4).
- Items 7/8: plate, link, channel as in section 4; the table's FreeMovedHeld cell is a free
  lone point beside a held moved point; diameter and angle are in the table. Side (F5): the L
  bracket (`lbracket-orig.solid`) Length 1 60->70 says only "Length 1 = 70 mm. Sketch 1 is fully
  constrained" while its closing side's top point moves 10 mm (designer's finding 1): rule 8's
  "every sketch edit that types a size says what it moved, whatever the kind of size" holds for
  centrelines, distance points and round centres only.
- Items 3/5: Angle at 0, 90, 180, 45.1234567 above. Picked line after a click on a face: empty
  once the Hole is made; on an edge / on nothing: not run. Part with 14 holes: no count.
- Item 10: Corners above; centreline 1 and 2 by the test (passes); plate on the window.

## 6. What was not built (item 6)

- Item 6: agreed. N-050 (DECISIONS.md:58): "Nothing can be inserted between a pattern or mirror
  of a feature and its seed: the two share one input". In the model a feature repeat wraps its
  input, and `Document::feature_seed` (`crates/model/src/document/patterns.rs:318`) walks down
  from the input through feature repeats to the first row that is not one. Mirror 2 placed at
  the end would wrap Circular Pattern 1, its feature repeat would repeat that chain's tool (its
  12 holes) and not Hole 1: the place is what the Mirror mirrors. The engineer's sentence holds.
- Item 11: not reproduced. Morning bracket (`by-hand-11/parts/bracket.solid`), open, Save
  (`cmp` identical), Sketch 1, Edit Sketch, row "Length 1 = 50 mm", Value 60, Return, Finish
  Sketch, Undo: frozen 9e8ca03a: Undo 1 "Undo edit to Sketch 1. Selected Sketch 1. Hole 1: 4 of
  4 holes cut", rows all clean; Undo 2 "Nothing to undo" (`u11-frozen.log`). This head: the same,
  one Undo (`u11-head.log`). Done by the panel's field only, not by a label double-click.

## 7. The seam and status1's files (item 7)

- `BuildErrorKind` is private to the engine; the app reads kinds only through methods. The new
  `is_lost_reference`, `is_size` and `one_of_each_kind` match with no catch-all; `exact.rs:172`
  lists every kind. Other engine sites test one kind with `matches!` (Cancelled) or are
  accessors with `_ => None` (`feature_refusal`, `given_up`): unchanged, and safe. No app code
  searches a sentence to choose advice (grep for `contains(`/`starts_with(`/`ends_with(` on
  messages: only tests, an "ends_with(&order)" duplicate guard in `failure_with_repair`, and
  sketch relations' own words).
- But the kind is not given where most lost references are made (F1): the seam is exhaustive in
  its readers and incomplete in its makers.
- `refresh.rs` lines changed: 475, 476, 483 (fields); **510-511 (Use Pick visibility, not a
  field)**; 653, 656, 680, 702 (fields); **707-709 (the cylinder Angle sentence label, not a
  field)**. `replies.rs`: 405 (field). Two of the changes in status1's file are not field lines;
  both are named by the architect's reading; neither is in a status function.

## 8. The cost (item 8)

`settle_cost` (`settle-*.log`), four-trim "size 3 x1.01 taken" (calls, iterations, rows):
model source at the base 63259ed6: 6, 130, 3683, passes; at d1371f18 (item 7's first commit):
7, 130, **3705**, FAILS ("above its held 130 and 3683"); at 66a1b622: 6, 130, 3683, passes.
The whole table (103 lines, `diff`): head and base differ on two lines only, the channel's typed
sizes, where the move is said and the sketch is now inspected: "size 8 x1.01 taken" 13 calls,
22104 rows (base 12, 21717) and "x0.99" 13, 13422 (base 12, 13035): one call and 387 row
evaluations more, within what the test holds (it passes). d1371f18 differed also on the bracket
(14 calls against 9) and the bushing (10 against 9).

## 9. The changelog section (item 9)

Untrue or overclaimed on this head (F4):
- "The advice to pick again ... and the Use Pick button are offered only for a failure whose
  kind is a lost reference: a face or an edge that is gone, has split, or cannot be found": the
  button also stays on every healthy plane made on faces (seen: "Created Plane 1 from the top of
  Box 1", Use Pick shown), on a sketch fixed on a named face and on a suppressed finish; and a
  sketch whose face is gone gets neither (F1).
- "One function (`field_number`) makes every such field of every panel (47 places)": the sketch
  dimension Value fields use `full_number`; and "Held by a table ... by every number field of
  every row kind" is not so: 12 sites are outside it (F2).
- "With a part or a feature's row selected the tool ... says 'Chamfer: click the edges. Return
  takes every edge of Box 1'": with a feature's row it names the part's last row (F3).
- Known problems: items 6, 11 and 10b are said as they are. **3c is not in the section** (the
  six decimals of a click in "From end"; the engineer's report of it is only in the hand-back).
  The v0.34.1 known list still names the repaired small ones, as history.
True as checked: items 7, 8 (the "Point 3 moved 10 mm to make room for Diameter 1." words are
the table's), 3a, 3b, 5, 10a, 10c, the size words of item 2, item 1's Escape and Return.

## Findings, worst first

**F0 (a demo red on the branch; a command taken away).** Three of the 14 demos the engineer did
not run fail at 66a1b622 (section 10). Two are item 4 doing what it says with the demo not
updated (v0.1.1-checks:324 radius 12.346; v0.12:496 the section's Offset 8.202): both are lines
of `demos/`, which the branch edited elsewhere (v0.8, v034-cylinder-hole) but not here. The third
is item 9 taking away a command: **Use Pick on a healthy sketch is how a sketch on a base plane
is moved onto a face** (CHANGELOG ~3764 "The same command attaches a fixed sketch from an older
file"; ~2099 "An old sketch saved on a fixed plane keeps that placement. Use Pick to attach it";
v0.15's demo uses it), and the head hides the button on every row that has not failed. No other
command does it (Replace Reference is offered only for named-face/cylinder repairs and the
"(fixed)" note). Steps: `tools/gate/demos.sh demos/v0.15.sh`, or by hand: a plate (Sketch 1 on
a base plane, Extrude 1), select Sketch 1: no Use Pick. The changelog does not say the command
went. Under AGENTS.md "a merge that fails one comes off main".

**F1 (truth / a repair lost).** A lost reference whose failure the engine still makes as
`General` loses the advice and the Use Pick button that the base offered. Makers left `General`:
`face_plane.rs:268` "is gone. Pick a flat face." (sketch on a face), `part_reference.rs:565,572`
"is missing from the part / has split. Pick two edges again.", `finish.rs:56,328`,
`bindings.rs:934,1492,1791`, `mesh_engine.rs:665`, `exact/recipe.rs:554` "no longer at the stored
point. Pick it again.", and "no longer flat / cylindrical" sites. Steps: copy of
`crates/model/tests/seed_off/review_ab/C-on.solid`, row Shell 1, Delete, "Delete Shell 1 only",
row "Sketch 2 (failed)". Frozen 9e8ca03a: "...is gone. Pick a flat face. Press Use Pick, then
click the new flat face", button shown, pressing it "Click the new flat face"
(`f1/frozen-sketch2-failed.txt/.png`). Head: "...is gone. Pick a flat face.", no advice, no button
(`h1/head-sketch2-failed.txt/.png`). The table cannot see it: its failures are synthetic.
Should: every lost-reference maker uses `missing_pick`/`split_pick`; a table of real documents
that lose each kind of pick asserts the advice and the button.

**F2 (a repair's test that stays green with part of it out).** Item 4's table reaches
`sketch_ui::params`, `hole_spec::fields` and `extrusion_ends::fields` only; position and rotation,
attached placement, radial From end and Angle, flat Hole X/Y/Edge, sketch point U/V and section
Offset (12 sites) can go back to three decimals with the table green (`item4-sites-out.diff`,
`.log`). The fields are right on the window today (section 5); nothing holds them.

**F3 (words).** Chamfer or Fillet with a feature's row selected: "Picked: Hole 1" and "Return
takes every edge of Hole 1" after a click on Box 1's row in Part 1; Return bevels every edge of
Part 1 (12 box edges and both hole rims). Steps: new document, Box, Hole on its top, row Box 1,
Chamfer. Should name the part ("Part 1") and not rename the pick.

**F4 (record).** The three changelog sentences of section 9, and 3c missing from the section.

**F5 (rule 8 partly kept).** A typed length or angle that moves drawn (not construction) geometry
says nothing of the move: `by-hand-12/parts/lbracket-orig.solid`, Sketch 1, Edit Sketch, Length 1
60 -> 70: "Length 1 = 70 mm. Sketch 1 is fully constrained" and the closing side slants (its top
point moves 10 mm). Changelog: "by the same notice as a length" implies a length says it.

Minor, no finding: the part's own panel now also drops a repeat's warning ("The copy turned 180°
begins inside the part ... it is left out") that the base showed under the part (the row keeps
it); "Angle 0° from 0°, which is along ..." reads oddly at 0 but is true.

## 10. Runs (item 10)

- App crate (`app-all.log`, 02:45:58-04:17:32): 1040 passed, 0 failed, 4 ignored (above).
- Model and engine whole crates (`model-engine.log`, 04:20:09-06:07:55): 126 test binaries,
  1273 passed, 0 failed, 4 ignored, EXIT 0.
- `--test opens_as_main --test sketch_file_roundtrip` (`opens-roundtrip.log`): 3 passed and
  7 passed, EXIT 0.
- `tools/gate/volumes.sh` (`volumes.log`, 06:08:30-06:13:28): "39 bodies compared, 0 not
  compared, all as recorded"; 297.9 s CPU; EXIT 0.
- 14 demos (`demos14.log`, `TMPDIR` in the scratch folder, 06:13:53-06:47:09): **11 passed,
  3 did not**. FAIL v0.1.1-checks: `[4 field]: field 1 (radius) is "12.34567", expected "12.346"`
  (`demos/v0.1.1-checks.sh:324`, after 900 s). FAIL v0.12: `[section on an oblique face]: the 25°
  face plane fields are Face | 8.201903` (`demos/v0.12.sh:496` expects 8.202). FAIL v0.15:
  `AssertionError: button "Use Pick"` (heredoc line 135: Sketch 1, a healthy sketch on a base
  plane, Use Pick, click the finished part). Passed: v0.1, v0.10, v0.18, v0.2, v0.23, v0.25,
  v0.29, v0.3, v0.5, v0.6, v0.9. Kept: `tmpd/solid-gate-demos.RI9LmQ/` (failed.png in each).
  Side runs, from a scratch root of links (`fakeroot/`, the worktree untouched): v0.1.1-checks
  and v0.12 with only those two lines set to the new numbers (12.34567, 8.201903): **both PASS**
  (`demos-2-updated.log`), so nothing else in them fails. v0.15 with the frozen 9e8ca03a binaries
  (`fakeroot-frozen/`): **PASS** (`demo-v015-frozen.log`): the head's failure is the branch's.
- `settle_cost`, the repairs-out runs and the item-4 side run: sections 3 and 8.
- Release binaries for the demos rebuilt at 66a1b622 after the repairs-out builds (restored
  sources), `build-demos.log`.

## Not run

- `health_table` alone with its CPU seconds (the whole run took 91 min; the three finished in it;
  a second 80-min run did not fit the time). The whole process: 23604.20 s user, 3188.06 s sys.
- Base 63259ed6 not built (as the brief says); "before" is the frozen 9e8ca03a or v0.34.1.
- A face that has split (item 2's "has split" words) on the window; real failures of every
  kind on real documents (only the sketch-face, edge-gone and hole cases).
- Escape and Undo on a FeatureRow-selected Fillet on the window (the table holds it); rollback.
- Item 3 "before" on the window (angle field at 0 shown 180's sentence): taken from the
  designer's report; 3b's Picked line on an edge and on empty space.
- 10a "before" on the window (taken from the designer's report and the failing test).
- Typed field numbers read back in a second document (shown equal for values of up to six
  decimals by the saved bytes only).
- Fillet with a face selected, for SolidWorks parity (Chamfer's face case was run).
- Item 11 by a double-click on a dimension label (only through the panel's field).
- The demos other than the 14 (the engineer's 20) were not rerun.
