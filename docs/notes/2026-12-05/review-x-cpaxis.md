# Review X: `cpaxis` at e26b9aa9, before its merge

Reviewer Q (Claude), read-only, in `.worktrees/reviewA` detached at e26b9aa9, built with
`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`. Main for
comparison: the other reviewer's build of 1e01e088
(`reviewR/mutant/bin2/main-1e01e088/solid`, driven with this branch's `solid-remote`). It started
and behaved as main. Started 08:57 PST (`date`). The machine's load average stood at 45 to 72
throughout (five workers), so several exact builds ran past my probes' 90-second wait. Those are
counted below as "no exact in 90 s". They are not counted as faults.

Probes are in `probes/`, with logs and pictures beside this file: `branch/`, `main/`,
`*-branch.log`, `*-main.log` and `mutations/`. Every app I started was started hidden, with
private data and lock folders and a copy of the file under this folder. Each was stopped with
`solid-remote N quit`, and pgrep confirmed it had gone (mw.py asserts it).

**Clean.** No loss of work, no wrong part or number, no pattern built about an axis nobody gave,
and no sentence that is not true on the new routes. The designer's bushing waits and says so. The
bore's click builds 42229.916 against my 42229.9156 (worked twice). The default about Y, put back,
fails 112 of 180 cells. Tests, volumes and all 34 demos pass. What is left is seven low findings
of words and tables (F1 to F7), most of them the same on main.

## Findings, worst first

Nothing found holds the merge. I found no wrong part or number, no work lost, and no pattern
built about an axis nobody gave, by any route I could reach. What follows is low.

- **F1. Low, CONFIRMED (a row that makes nothing). The seed's own Hole rim is taken as the axis.**
  On the bushing, with Hole 1 selected and Circular Pattern pressed, I clicked the rim of Hole 1
  itself (583,393). The same happens if that rim alone is selected before the press. The branch
  makes and saves a row "Circular Pattern 1 (failed)" (`circular_pick`, "the wall of Hole 1" or
  "edge at Revolve 1 Line 3 / Hole 1 wall"). The bar says "could not be built: makes nothing: none
  of its 5 copies cuts: ... lands where Hole 1 has already cut". The words are true, nothing else
  changes (43598.393), and Undo takes the row away. Main refused the same pick ("... is not a
  straight edge."). An axis through the seed itself can never make copies, so it could be refused
  at the click like a flat face, and the command would go on waiting. Steps: give.py
  after_own_hole_rim and before_own_hole_rim. File: `reference_job` in app/src/patterns.rs.
- **F2. Low, CONFIRMED (words; the same on main for Mirror's wait). Two exits end the wait
  without saying so.**
  - ⌘S Save: the bar says "Saved <path>"; the bytes are unchanged and Hole 1 stays selected.
  - A click on a tree row, plain or Shift: "Selected Revolve 1" or "Selected 2 objects: ...".
  - The selection is right each time.
  - Main's Mirror wait, and the branch's, behave the same (exits.py with TOOL=Mirror).
  - This is R1's class: these answers do not pass through `publish_answer`.
- **F3. Low, CONFIRMED (the tables). The new stage is in the generated tables by one
  hand-written list entry.**
  - The entry is `stages()`, visit/tests.rs:67, and the menu table derives `From::Question` from
    it.
  - Taken out, the visit table falls from 2,604 to 2,568 cells and the menu table from 2,997 to
    2,847, and all 19 `visit::` tests still pass.
  - A new waiting stage could be left out of the list and no test would say so, which is what R3
    said of a new menu entry.
- **F4. Low, CONFIRMED (words; the same on main for Mirror).** Pressing Circular Pattern again
  while it waits gives "Circular Pattern of Hole 1: click ... or choose X, Y or Z. Circular
  Pattern cancelled", and it is waiting again.
- **F5. Low, CONFIRMED (words; the same on main).** With two round references picked with the
  seed, the bar says "Pick one part to set the plane or direction". For a Circular Pattern it is an
  axis. Nothing is built and it does not wait.
- **F6. Low, CONFIRMED (words; for the second round, with the straight edge).** An older document
  turning about a straight edge builds and saves as on main. Its Axis field now reads "the axis of
  Box 1 edge (back / top)", where main said "Picked axis". An edge's line is not the axis "of" the
  edge, and the second round's wording should name the line.
- **F7. Observation, not explained.** In Select, a click at (650,350) on the bushing selects
  "Revolve 1 edge (Line 4 / Line 5)". While the pattern waits, the same click is taken as empty
  space, and only the question is said again. A click at (690,395) on the same edge builds
  correctly. Nothing wrong is built.

## 1. The designer's bushing, branch beside main (bush2.py, hand.py)

The bushing is `bushing-cp-axisY.solid` with its Circular Pattern 1 taken out. I selected Hole 1
(exact 43598.393), pressed Iso and Fit, and pressed Save first to get the baseline bytes.

- **Main.** Circular Pattern was built at once about Y with no question: "3 of 6 copies cut ...
  left out", 42752.6, and the row reads "Circular Pattern 1 (3 of 6 cut)". This is the fault,
  reproduced.
- **Branch, pressing Circular Pattern.** The status bar says "Circular Pattern of Hole 1: click a
  round face or a round edge to turn about its axis, or choose X, Y or Z". The panel's bar says the
  same, next to Axis ▾, X axis, Y axis, Z axis and Cancel Circular Pattern. No row is added.
- **Branch, Save while it waits.** The bytes are unchanged (76f82e2af36f before and after). Save
  ends the wait without a word: see F2.
- **Branch, clicking the bore.** It answers "Circular Pattern 1: Hole 1 repeated 5 times" and the
  exact volume is **42229.916**. The file saves `circular_pick` naming "the side of Revolve 1 along
  Line 8, ...". I reopened it: 42229.916. Saved again with no edit, the bytes are the same
  (2ac5b5569c30).
- **Hand figure, by washers.** Flange π(35²−12²)·8, plus tube π(18²−12²)·30, minus groove
  π(13.5²−12²)·3, plus the fillet spandrel (4−π) turned at radius 18.4467 (2π·18.4467·0.8584 =
  99.4935), minus six holes 6·π·3.3²·8. That comes to **42229.9156**.
- **Hand figure, by Pappus on a grid.** I integrated 2πv over the profile on a 1200² grid, and the
  holes by their own grid: 42229.886. The grid error is ±0.03, shown by the hole disc at 34.2125
  against 34.2119.
- Both figures agree with 42229.916.

## 2. Every way of giving the axis and of not giving it (give.py, misc.py)

On the bushing, Hole 1 is the seed.

| Route | Branch | Main |
| --- | --- | --- |
| Bore face clicked after the press | built, 42229.916, axis named | (built about Y at the press) |
| Flange's outer round face clicked after | built, 42229.916 ("Line 4") | — |
| Tube's outer face clicked after | built, 42229.916 ("Line 6") | — |
| Front rim edge (round) clicked after | built, 42229.916, "Revolve 1 edge (Line 3 / Line 4)" | — |
| Back rim edge clicked after at (690,395) | built, 42229.916 | — |
| Back rim edge clicked after at (650,350) | taken as empty space: the question is said again, it still waits (in Select the same point selects that edge) | — |
| Flat face clicked after | "Click a round face or a round edge for the pattern axis. Circular Pattern of Hole 1: ..."; still waits; the bore after it builds 42229.916 | — |
| Empty space clicked after | the question again; still waits; the bore after it builds | — |
| Round face of another part (a Cylinder part beside it, Front view) | "Click the part being patterned. Circular Pattern of Hole 1: ..."; still waits (Shift-click the same) | — |
| The seed's own Hole rim clicked after | a row **Circular Pattern 1 (failed)** is made and saved (`circular_pick`, "the wall of Hole 1"): "could not be built: makes nothing: ... lands where Hole 1 has already cut". The words are true; see F1 | — |
| X axis button | a row is made and fails: "Exact geometry timed out ... makes nothing ... lands off the part" (twice, under load) | — |
| Y axis button | 42752.6, "3 of 6 cut", saved `circular` y: the designer's wrong part, now chosen | — |
| Z axis button | 42229.916, saved `circular` z | — |
| Axis ▾ list | offers X, Y, Z; Z gives 42229.916 | — |
| Bore picked with the seed (Shift), then pressed | built at once, 42229.916 | the same, 42229.916, "Picked axis" |
| Front rim edge picked with the seed | built at once, 42229.916 | refused: "Revolve 1 edge (Line 3 / Line 4) is not a straight edge." |
| Flat face picked with the seed | refused in words, then waits | refused: "Pick a straight edge or a cylindrical face for the pattern axis." |
| Bore and outer face both picked with the seed | "Pick one part to set the plane or direction"; nothing built, no wait | the same words |
| The Hole's own rim alone selected | a failed row as above | refused: "... is not a straight edge." |
| The bore face alone selected | built at once about the bore, seed Hole 1, 42229.916 | the same |
| Pressed and clicked before the seed was exact (flat, then bore) | the flat face left it waiting with only the question (no refusal word seen); the bore then built 42229.916 | — |
| Undo, then Redo, of a built pattern | Undo removes the row and keeps Hole 1 selected; Redo brings it back; 42229.916; the same name saved | — |

**A straight edge (known, not proved again).** On main, Hole 1 on a box with the box's back/top
edge picked with it builds `circular_pick` "Box 1 edge (back / top)". That part fails, "makes
nothing", at 23748.673 (24000 − π·2²·20 = 23748.673). Opened on the branch, it builds the same:
23748.673, the same failure words, and the same bytes after Save. The branch's Axis field calls it
"the axis of Box 1 edge (back / top)". That is a line, not an axis, and it is for the second round.

**Not run:** a cone, a ball, a torus, a fillet's face, a partial arc, an ellipse or spline edge,
and a slanted round edge on the window. The bushing's fillet face could not be hit from Iso. For
these, the engine's `round_reference` (`round_edge` / `round_face`) decides, and the model test
`linear_directions_take_straight_edges_and_circular_axes_take_round_edges` covers a slanted rim and
a D-shaped arc (read, not run alone).

## 3. Nothing lands silently in a wrong place (rows.py, the engineer's table)

I selected every row of every gate part (`tools/gate/parts/*.solid`, 17 documents) alone and
pressed Circular Pattern. Results: **69 waited** ("Circular Pattern of <seed>: ..."), **125 were
refused** in words ("For Circular Pattern, select a part of its own", "Mirror 1 repeats this
feature ..."), and **none was built**. knob2 never settled in 90 s and was not walked.

Other routes:

- **A second press while it waits:** it waits again (F4's words).
- **Undo while it waits:** "Nothing to undo. Circular Pattern cancelled".
- **Redo:** see above.
- **The menus:** no menu has a Circular Pattern entry (read).
- **The keyboard:** no key starts it (read). Return while it waits does nothing and it still waits.
- **The command started from the tool first (Apply/Return with no axis):** it waits (from the
  table, and read in `apply_feature_pick_with_axis`).
- **A Hole drilled into a round face:** read. It takes that face's axis (`radial.is_some() &&
  world.is_none()`), and the engineer's table holds it in the RadialHole cells. Not run on the
  window.
- **A row of a Linear Pattern as the seed:** not on the gate parts' trees. Not run.

The code has one place that makes a world-axis Circular: `Creation::from_source` with
`WorldPattern::Circular(axis)`. It is reached only from `circular_chosen` (the X/Y/Z buttons and
the list) and from the tests' `world_for_test`. I found no route that builds about an axis nobody
gave.

## 4. The picks rules on the new stage (exits.py)

Hole 1 was selected (blue), Circular Pattern pressed, and then one exit. For each: what is said,
what is lit, and whether it still waits.

| Exit | Said | Selection after | Waits |
| --- | --- | --- | --- |
| Escape | "Circular Pattern cancelled" | Hole 1 | no |
| Cancel Circular Pattern | "Circular Pattern cancelled" | Hole 1 | no |
| Fillet pressed | "Building Fillet. Circular Pattern cancelled" | Hole 1 | no |
| Linear Pattern pressed | "Building Linear Pattern. Circular Pattern cancelled" | Hole 1 | no |
| Mirror pressed | "Pick a flat face ... for Mirror. Circular Pattern cancelled" | Hole 1 | no (Mirror waits) |
| Circular Pattern again | "Circular Pattern of Hole 1: ... Circular Pattern cancelled" | Hole 1 | **yes** (F4) |
| Row menu "Hide" | "Hidden Part 1. Circular Pattern cancelled" | none (the part is hidden) | no |
| Delete key | "Removed Hole 1. ... Circular Pattern cancelled" (no question: nothing is built on Hole 1; Undo brings it back) | — | no |
| Undo, button and ⌘Z | "Nothing to undo. Circular Pattern cancelled" | Hole 1 | no |
| Tree row clicked | "Selected Revolve 1" | Revolve 1 | no (F2: no word) |
| Tree row Shift-clicked | "Selected 2 objects: Hole 1, Revolve 1" | both | no (F2) |
| Return in a Properties field (Diameter 7) | "Diameter 7 mm. Circular Pattern cancelled" | Hole 1 | no |
| Return key | nothing; the question stays | Hole 1 | yes |
| Sketch Front | "Line: click the corners ... Circular Pattern cancelled" | Sketch 3 (the new sketch) | no |
| ⌘S Save | "Saved <path>" | Hole 1 | no (F2: no word) |
| Empty space clicked | the question again | Hole 1 | yes |
| Top, Fit | "Fit to view" | Hole 1 | yes |
| Roll Back button | "Rolled back to before Hole 1 ... Circular Pattern cancelled" | Cut 1 | no |

At no exit does the tool's end change the selection: where it changed, the person pointed at
something new, Delete removed the selection, or a part was hidden. R2 holds on this stage. R1's
class appears as F2.

**The generated tables.** The new stage enters both tables from one hand-written list,
`stages()` in `app/src/visit/tests.rs:67` (`Tool::Mirror | Tool::Circular => &[Nothing,
FirstPick, Question]`). The menu table then derives `From::Question` from that list
(menus.rs:14). The exit table takes it from the same list, with a hand-written `reach` arm for the
Circular question. Taking Circular out of the Question list: the visit table falls from 2,604 to 2,568 cells, the menu table from 2,997 to 2,847, and all 19 `visit::` tests still pass (mutations/stage-out.log beside mutations/base.log). So the stage is in the tables by one hand-written list entry. Nothing fails when it is missing (F3). The select-first route
(the bushing's) is not in these tables. It is in the engineer's 180-cell table (`Given::None`,
`Given::Escape`).

**R3** stands as it was: `Operation::leaves_visit` is unchanged on the branch (read).

## 5. After it is built (props.py, props2.py, props3.py, rolled.py)

- **The Axis field** names "the axis of the side of Revolve 1 along …". It is cut short in the
  field, and its list shows the whole name. The list offers that name, X, Y, Z and Use Pick.
- **Choosing X.** One undo step; the row failed under load ("Exact geometry timed out", twice).
  Undo returns it to the bore at 42229.916. Redo goes to X again, and Undo back. Nothing is lost.
- **Use Pick.** It says "Click a round face or a round edge for the pattern axis". A flat face is
  refused in the same words and it still waits. The outer face is then taken: "Axis of the side of
  Revolve 1 along Line 4", 42229.916. Undo returns it to the bore (Line 8 saved).
- **Rolled back to before the pattern** (its own menu, Roll Back). The row shows only its Name,
  with no Axis field and no Use Pick. Main shows the same (rolled.py). After Roll Forward the row
  shows the field and 42229.916.
- **Revolve 1 renamed "Bush".** The field and list follow ("the axis of the side of Bush along
  Line 8 ..."). The file keeps the old description string, which is the same as for other picks.
- **The bore resized (24 to 20, by the file).** Circular Pattern 1 is "(failed)" on both builds.
  The branch still offers Use Pick, and main shows "Picked axis". Why it fails was not traced.
- **The named face gone (its curve set to 99, by the file).** "(failed)" on both builds. The
  branch's field names the missing face, and Use Pick is shown.
- **Not run:** filling the bore by an edit in the window. A sketch edit through the remote is
  long. The file stands in for it.

## 6. No file changes its meaning (files.py)

There are 43 tracked `.solid` files holding a Circular Pattern (`git ls-files` grepped for the
kind). Eighteen are `circular` y, seven `circular` z, two `circular_pick` (the sheave files), and
the remainder `circular` y in rows named "Row 3" or "Copies".

- **Branch.** Each opened. The Axis field reads Y, Z or "the axis of ...". After a Save with no
  edit, the bytes equal the tracked file for 43 of 44 entries. The exception is
  `samples/flange.solid`, which is format version 9 and is rewritten in the current format: the same bytes on main (version 9 is upgraded the same way by both).
- **Main.** Each of the 44 entries opened. After the Save, the bytes are equal to the branch's for **44 of 44**. Exact volumes were read on both builds for 22 files and are equal for all 22 (42229.916, 42752.6, 49828.643, 86080.46, 257080.93, 22036 and others). In the other 22, one build or both gave no exact answer within 90 s under load. No exact volume differs between the builds. (There are 44 entries because the `git ls-files` sweep found one more than the list above; all were walked.)

## 7. The repairs put back (mutate.py, in a private copy at e26b9aa9)

- **The default about Y back** (`world.unwrap_or(WorldPattern::Circular(Axis::Y))` for Circular).
  **112 of 180 cells fail**, as the engineer said. Seven tests fail in all (891 passed): the
  180-cell table, the bushing test, `command_first_circular_pattern_uses_the_typed_sweep_and_count`,
  `field_returns`, `question_escape`, the exit table and the menu table. The last two stop at
  `reach` with "Circular must ask or build: Building Circular Pattern".
- **e26b9aa9's rolled-back repair alone** (repair.rs condition and state.rs order put back):
  1 test fails: `designers_bushing_keeps_its_saved_axis_and_a_new_bolt_circle_waits_for_the_bore`, at circular_axis.rs:351 (`repair_input() == Some(7)` after Use Pick while a later Mirror is rolled back); 54 others passed under `patterns::`.
- **e26b9aa9's rename repair alone** (sketch_ui.rs lines out): the same test fails, at circular_axis.rs:360 (the field must contain "Bushing along Line 8" after Revolve 1 is renamed). Each small repair is held, but both are held by one test, and only by its last lines.
- **Escape not ending the axis wait** (main.rs back to `mirror_waiting`): nothing fails, neither in `visit::` (19 tests) nor in `circular_axis` and `question_escape` (4 tests, including the table's Escape cells). Escape still reaches the wait by another route, probably `cancel_question` (visit.rs:56, which tests `pattern_waiting`) before main.rs:292. So this line is not the one that holds Escape, and the mutation was not a fault put back. That was read and inferred; the mutant was not run on the window.

## 8. The engine's change (read)

- **`bindings.rs`.** A picked edge is tried as a round rim (`mesh.round_edge(i)`, its centre and
  axis) before a straight edge. A document that named a straight edge resolves as before, shown by
  the straight-edge file in section 2, opened on the branch with the same volume and bytes. A
  document that named a round edge used to fail with "... is not a straight edge" and now builds
  about the rim. No tracked document names a round edge (the sweep in section 6). It is the one
  line in another engineer's file.
- **`repeat.rs`.** The CircularAxis candidate refuses anything when the mesh is not exact ("Wait
  for the exact part before picking its axis"), and otherwise takes only a round face or edge.
  `resolve` takes `round_reference`.
- **Nothing changes for a pattern that already existed:** `circular` kinds are not touched, and
  `circular_pick` of a face takes the same `round_face` path.

## 9. The demos and the tests that changed (read)

- **v0.7:532, v0.11:457, v0.26:186.** Each adds `press "Y axis"` after Circular Pattern. The same
  status, volume and fields are checked after it. Each checks no less, and each is ruling 5.
- **v0.7:34.** Comment only; it now reads "choose Y for 6 about Y".
- **v0.20:257 and 292.** "Picked axis" becomes "the axis of the wall of Cylinder 1". The same
  checks are made, and this is ruling 3.
- **Tests.** Every `pattern_job(Circular, None)` became an explicit Y; that is the same build, now
  chosen. The picking test now refuses a straight edge and takes a round rim, which is ruling 2 as
  briefed. The case "circular about the boss's corner edge" became "circular about a round rim".
  The test of main's straight-edge axis is gone with the habit, and the second round should put it
  back.
- **`field_returns`** no longer opens Circular from the tool first. It takes it through
  `From::Question`.
- **Nothing that checked something was dropped without a replacement.**

## 10. The runs (once each)

- **The app, model and engine tests** (`cargo test --release --offline -p solid -p solid-engine -p
  solid-model`): exit 0; **2,063 passed, 0 failed, 8 ignored**. The app alone: 898 passed, 2 ignored, in 896 s (tests.log). 09:00 to 10:17.
- **`tools/gate/volumes.sh`:** "39 bodies compared, 0 not compared, all as recorded"; 276.8 s of CPU; exit 0 (volumes.log).
- **`tools/gate/demos.sh` on every demo:** "demos: 34 passed, 0 did not", exit 0 (demos.log), 10:19 to 10:31.

## The code (read)

The waiting stage is Mirror's, shared rather than copied:

- **Shared state.** `MirrorPick` became `PatternPick { tool, start, seed, ... }`.
- **Shared routes.** `pattern_waiting()` is used by Escape, `cancel_question`,
  `waiting_for_picks`, `pick_tool_active` and the notice.
- **Separate.** Each tool has its own click handler (`circular_pick` / `mirror_face`) and its own
  bar in the layout.
- **The growth of `patterns.rs`** is mostly `submit_pattern` lifted out of `build_pattern`
  unchanged, plus `reference_job` and `ask_pattern_reference`.

`view_pick` returns early while Circular waits, so an empty click says the question again; for
Mirror the same click ends the wait. Both are as each ruling asks.

## Probes not run, and why

- A cone, a ball, a torus, a fillet's face, a partial arc, an ellipse or spline edge, and a slanted
  rim, as axes on the window: no fixture in the time, so the model test was read instead.
- A Linear Pattern row as the seed: none on the gate parts.
- A Hole drilled into a round face, on the window: read, and covered by the engineer's table.
- knob2's rows: they did not settle in 90 s under load.
- The bore filled by an edit in the window: done by the file instead.
- The X axis built exact: it timed out twice under load, so that row's volume is not judged.
- Why the pattern fails on both builds when the bore is resized: not traced.
- The "seed not yet exact" route: the timing could not be held, so whether the refusal words were
  shown is unknown.

Ended Sat Dec  5 10:36:13 PST 2026 (`date`).
