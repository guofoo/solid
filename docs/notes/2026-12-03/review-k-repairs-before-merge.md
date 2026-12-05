PART 1 IS CLEAN, with one reservation that holds nothing yet. I confirmed no loss of work and no wrong part or number through any route a person can take on the window. One suspected loss of work stands: the visit is not ended when the document is replaced. It deletes a row of the newly opened file when "Open Anyway" is answered with a tool open, but only when driven through the window's dispatcher (`answer_open_elsewhere`). I could not reach it on the hidden window: with the "already open" bar standing, the tool's pick did not register. It should be closed at `end_visit` before the next tool ships.

# Review K, part 1: fixh3, delete3, digits3 on main (67d9fc63)

Reviewer: Claude subagent (Opus 5.5), read-only. Worktree .worktrees/reviewB, detached at main 67d9fc63.
Clock (`date`): started Thu Dec 3 21:45:37 PST 2026. The end time is on the last line.

How it was run:
- Throw-away tests (kept in `probes-k/`, removed from the worktree, which is clean):
  - `app/src/visit/tests/zz_k.rs`, with `mod zz_k;` appended to `visit/tests.rs` and restored afterwards;
  - `crates/model/tests/zzk_*.rs`;
  - the third pass's model probes, copied in as they are.
- The third pass's `plane_visit.py`, run on the hidden window from a copy of its probe folder.
- A build of the tag v0.34 from `git archive`, for the turned extrusion.
- Hidden windows only, with private data and lock folders, stopped with `quit`; pgrep shows none of mine left. STEP was exported from the command line only.

## The third pass's findings, replayed

| # | Finding | Now |
| --- | --- | --- |
| 1 | Plane cancelled after a Shift-pick leaves the box deletable | **Repaired.** Its `plane_visit.py` on the hidden window: Box 1 kept after Escape, Cancel Plane, Select and Delete. |
| 2 | Revolve / Revolve Cut axis question leaves the sketch deletable | **Repaired** in the dispatcher table, which has Revolve and Revolve Cut at Nothing/Refused/Question/WorkerRefused × 7 exits (407 cells pass). Its `turn_visit.py` was not run: it needs its fixture `turn-shaft.solid`, which another of its probes writes. |
| 3 | Loft/Sweep receipt omits the sections | **Repaired.** Its `i3_table.rs` `own_sketches`: "Deleted Loft 1 with Sketch 1 and Sketch 2", and the same for Sweep. The bar names both sections; one Undo gives the same bytes. |
| 4 | Deleting a nested cutter moves a radial Hole 4 mm | **Repaired.** Its `i3_nested_radial.rs`: the bar now asks "Delete Cut 1 and what is built on it: Hole 1? Box 2 goes with them. Hole 1 is measured from an end of a round face that what goes may make", for either end. The Hole goes with the cutter and does not move; Undo gives the same bytes. |
| 5 | Crossed drills: the last digit untrue | **Repaired by the bound.** Its `i3_digits.rs`: sweep-4-4 is built 1,364,825.882772 for 1,364,825.880697, with a bound of 0.0236, so it is written to 0.1 and reads 1,364,825.9, which is true. Every case of that table is now inside its bound. |
| 9 | Projection retargeted to the wrong Intersect operand | **Repaired.** Its `i3_project_release.rs`: the source after Delete is the true owner (1), with no error and count 1, for both the base and the reference plane, and after reopening. |
| 10 | Use Pick's repair face becomes Plane's / Delete's operand | **Repaired** in the dispatcher table: Use Pick × 7 exits; the hand-back adds that Escape now ends Use Pick's wait. Not rerun on the window. |
| 13 | A large flat plate written to tens | **Repaired.** plate-2 has a bound of 3.4e-6, so it is written to 0.001: 337,789,535.907. |

Its `i3_table.rs` `turn_refs` and `groove_chamfer` were not run, for want of their generated fixtures.

## New findings, worst first

### K1. SUSPECTED, loss of work: a document replaced while a tool is open keeps the old visit, and the next Delete removes a row of the new file. CONFIRMED in the dispatcher; not reached on the hidden window.

`app/src/visit.rs:43-55` (`restore_pick_state` keeps ids that exist in the *current* document), `:84-118` (`end_visit`), and `app/src/file_commands.rs:201-208` (`answer_open_elsewhere` reads a document with no command, so no visit ends).

The scenario, from the probe `zz_k_open_anyway_while_a_tool_is_open`:
1. The person asks for a file that is open in another copy; the bar "already open … Open Anyway" stands.
2. They select Box 1 (id 2) or a face of it, and open Fillet (one edge picked) or Plane (one face picked).
3. They press Open Anyway: the other file opens with nothing shown selected, and the visit is still open.
4. Delete: the command ends the visit and puts back the old selection, [2]. Id 2 exists in the new file, so Delete removes **Sphere 1** of the new file, with no question. The status reads "Deleted Sphere 1".

Edges with a Fillet row selected removed the new file's Box 2 (id 4). With nothing selected before the tool, nothing was removed.

The same holds for any reader of a document that is not a command: `open_from` called directly also kept the visit (`zz_k_a_document_replaced_while_a_tool_is_open`, Fillet and Plane cells). New, Recent and Recover go through `command` and are safe there.

On the hidden window I tried three times (Plane by row, Mirror by row, Plane by a Shift-click on the top face) with the bar up: the tool's pick did not register, Open Anyway opened the file, Delete said "Select something to delete", and b.solid kept its four rows.

What would confirm it is a window route that opens a tool while that bar stands, or a document arriving with no command (none found: the app does not handle `Event::AppOpen`). The repair is one line in kind: end or drop the visit wherever the document is replaced, and never restore ids across documents.

### K2. Cosmetic: an approximate Mirror of a ball is written two to three places coarser than its corrected value bears.

`crates/engine/src/digits.rs` (`FACET_SPREAD`, `shown_volume`). Probe `zzk_mirror_digits`: a Mirror of a ball of r 10 builds from triangles.
- The facets give 8,351.03. The corrected value is 8,377.533 for a true 8,377.580 (2 × 4/3 pi 10³), 0.05 off.
- Its bound is 10.6, so the window writes "about 8,400", to the hundreds.
- The same holds for r 8.571 (5,300) and r 12.5 (16,400).

The digits are true; they are coarser than the shortfall correction bears, which the brief asked about. Exact Mirrors of cylinders, and circles and half discs extruded downward, are all written to 0.001 and true.

## The probes, one line each

**Picks, one step to the side.**
- The engineers' table: 407 cells pass.
- Document replaced (open, or Open Anyway): K1.
- New, Recent, Recover, Roll Back, Suppress, Rebuild and Duplicate are all `Command`s, so `command` ends the visit before they run: no stale operand there. By reading; not run cell by cell.
- A tool from a row's menu or a key goes through `command` too.
- A second window does not exist in this app.
- A tool opened while another's build is on the worker: the engineers' `a_build_on_the_worker_outlives_the_visit_that_asked_for_it` passes. Not extended.
- Sketch tools giving way to a feature command: not run.

**Delete only, one step to the side** (`zzk_delete_only.rs`). The walk takes every "Delete ... only" the bar offers on the bracket (1 row), the clevis (2), the tray (1) and the hub (1). In every case:
- the part keeps a body, and no row waits for a row that did not fail on its own;
- the reasons are named;
- save and reopen give the same bytes, and one Undo gives the same bytes.

Bodies: bracket 94,933.522; clevis 19,386.611 and 28,034.708; tray 20,656.000; hub 127,818.230. These were not checked against hand figures. The engineers' own test walks the plate. Not run: what the view draws, and following each named repair to the end.

**The turned extrusion** (`zzk_turned.rs`, run on v0.34 and on main): XY, XZ and YZ; an L profile and an arc-sided profile; up, down, Mid Plane, drafted down and up; Cut ±8 and Through All both ways, 57 lines.
- The same faces and the same place in every line.
- Volumes differ only where v0.34 was wrong. The arc profile extruded down reads 1,051.327412 (v0.34: .327241), equal to (80 + 8 pi) × 10. Cut −8 and Through All down are now equal to 216,000 − area × depth.

The only other difference is `max z −0.0` for `0.0`, a signed zero.

**The digits.**
- The third pass's `i3_digits.rs` (six bodies, crossings at eleven sizes, four plates): every error inside its bound.
- Ten bodies of my choosing (`zzk_mirror_digits.rs`: Mirrors of cylinders, circles and half discs extruded down, Mirrors of balls): no untrue digit; K2 for the balls.

**The export's read-back.** One document holds a box, a 33-copy rack and a cylinder.
- `--export-step` printed "Exported 2 bodies … Left out Long rack: approximate: more than 32 copies".
- Imported on the hidden window: 105 mm³ and 8,744.781 mm³ (pi 8.571² 37.891 = 8,744.780845), both true.
- Both rows import named "mixed" (the file's name), which the status says. That is the documented STEP naming exception.
- Not reached: a part refused by the read-back itself. I built none that the writer would refuse.

## Is each repair at one place where every case passes?

- **fixh3:** yes for every exit that is a `Command` or a tool's own state: `end_visit` is the one end and the table holds it. One place is missing: a document replaced outside `command` (K1, as the hand-back admits).
- **delete3:** yes for the cases I ran: the receipts, the nested cutter, the Intersect survivor, and Delete-only on five parts. The other routes of Delete (a copy's owner; Sweep, Revolve and Rib as owners) are on `delete4`.
- **digits3:** yes. The turned extrusion is at one place (`exact/recipe.rs`) and every downward case agrees with v0.34 in place and with the closed form in volume. The bound covers every case of the third pass's table and of mine. The read-back writes what imports.

## Tests to keep (at most eight)

1. `zz_k_open_anyway_while_a_tool_is_open`: no row of a newly opened file is deleted by the old visit's selection (fails today).
2. `zz_k_a_document_replaced_while_a_tool_is_open`: no visit survives a document replaced, by any reader.
3. `zzk_turned.rs`: v0.34 and main, the same faces and place, and volumes against the closed form.
4. `zzk_delete_only.rs`: Delete-only walked over the bracket, clevis, tray and hub.
5. `zzk_mirror_digits.rs`: written digits of Mirrors and downward round bodies against closed forms.
6. The third pass's `i3_nested_radial.rs`, now as an assertion: the Hole is asked about and goes with the cutter.
7. The third pass's `i3_digits.rs`, with every error asserted inside `volume_error`.
8. The STEP read-back: a mixed document exported from the command line, re-imported, with the volumes equal.

Ended (date): Thu Dec  3 22:03:18 PST 2026.

---

# Review K, part 2: revcut2 at ead93e2c (started Thu Dec 3 22:15:49 PST 2026)

**Can revcut2 merge: Clean** (no loss of work, no wrong part or number confirmed). One regression of behaviour should be repaired with it (R1): a cut placed by a dimension to one part's edge, over another part, is now refused where `main` cut the part it lies over.

How it was run:
- A throw-away `crates/model/tests/zzk_revcut2.rs` (in `probes-k/`, removed; the worktree is clean).
- `tools/gate/demos.sh demos/v0.34.sh` on hidden windows, which carries the branch's new sheave steps: "PASS v0.34".

## Replayed
- **The designer's finding 1: repaired, by the demo on the window.**
  - The sheave's groove sketch, which refers to the rim by projection only: Revolve Cut in the open sketch takes the sheave.
  - It asks for the axis, listing Vertical and Horizontal only; the projection is not offered.
  - It removes 2 pi (115/3) 20, and the part reads 57,009.435.
- **`sheave-rc2.solid` by the model:**
  - Sketch 5's centrelines are [1], the line the designer drew; the projections, curves 3 and 4, are no longer counted.
  - With curve 1 removed the list is empty, so the question is asked.
  - Its cut's exact build did not finish inside the model's default engine budget on this busy machine ("Exact geometry timed out"); not counted.
- **The third pass's finding 8: repaired.** A Revolve Cut about the sketch's own Horizontal axis removes 804.247719 = pi (100 - 36) 4, the hand figure. Then, at once:
  - a point, a line, a circle and a length dimension can all be added;
  - Delete and Undo give the same bytes, with next_ids [7, 6, 7] before and after;
  - reopening gives the same bytes.
  - The same holds with one drawn centreline and with two.

## New findings
### R1. A cut over part B, placed by a dimension to part A's edge, is refused: "The cut removes no material. Move the sketch onto the body." Wrong behaviour (a regression from main). CONFIRMED by test.

`crates/model/src/document/extrusions.rs` (`draft_cut`, `(None, &[part]) => self.draft_extrusion(CombineMode::Cut, part, sketch)`).

The case: two boxes, A at x = 0 and B at x = 100. A sketch on Front holds a 4 × 4 rectangle over B, dimensioned 88 mm from A's projected edge.
- Extrude Cut and Revolve Cut both choose A, the only part the projections name, and refuse.
- Without the dimension, the same sketch cuts B (1,920.000 and 1,839.933).
- On `main`, Extrude Cut took this sketch to `draft_automatic_cut` (it had projected references), which cuts the part it meets: B.

Dimensioning a feature from a neighbouring part is ordinary; the refusal's words are false (the sketch is on a body). One repair would be: when the referenced part removes nothing, fall back to the part the profile meets, or choose among referenced and met parts.

### R2. Cosmetic: a second staged commit stands beside `adopt_staged`.

`crates/model/src/document/sketch/references.rs:578-623` (`edit_on_part`) prepares on a `build_snapshot` and commits the sketch item with `change`, then copies `sketch_ids` and `next_outline_id` by hand. It does not copy `next_id` or `part_numbers`. No harm found: its edits allocate no rows. It is not the "one function" the ruling asks for.

## Probes
- **Table of parts, one step to the side.**
  - Profile over B with a projection of A: R1.
  - Projections to both parts, profile over both: refused "The cut meets Part 1, Part 2. Shift-select the part to cut", as before.
  - A projection's part deleted: refused, naming the lost edge and the repair.
  - The part duplicated: the cut goes into the referenced Box 1 and not its copy, 1,920.000, the same removal as the control.
  - Not run: a reference plane at an offset or midway, a face of a pattern's or a Mirror's copy, a part rolled back.
- **Axis.**
  - Projections are left out of `revolve_centrelines`. One drawn line is taken; two are listed; none asks.
  - The demo's menu lists exactly Vertical and Horizontal when there is no centreline, with the words "has no centreline".
  - Revolve shares the function. Not run: a construction line that is not a centreline, and a line drawn collinear with a projection; both are drawn lines, so they count by the code.
- **Pieces.**
  - A slot 18 of 20 high: none. The tool made through by an edit: 2, with the volume 21,600 = 24,000 - 4·20·30. After Undo: none.
  - The stock thinned under the tool (the designer's rim, the other way): 2.
  - Two slots in one cut: 3.
  - A later cut that removes a loose piece whole: none, since it adds no piece.
  - A cavity: none.
  - After save and reopen: still 2.
  - The window shows it on Cut 1 after the rim 80 to 100 (demo).
  - A Hole of 22 through a bar 20 wide leaves two pieces and shows nothing, as the author says.
  - A feature Mirror of a severing cut: its own report counts 3, but the panel shows the notice only on Cut rows.
  - Not run: rolled back.
- **adopt_staged.** Revolve Cut, Delete and wrap_body commit through it (above).
  - Extrude Cut uses the same `commit_extrusion`; not run separately.
  - Rib, Sweep, Loft, Revolve, Hole at points and Sketch Mirror do not stage on a snapshot (`build_snapshot` has no caller there). Only `edit_on_part` does (R2). Not run edit by edit.
- **Shared files.**
  - `delete_plan.rs` and `deletion.rs` now commit through `adopt_staged`. That adds copying the work copy's `next_id`, `part_numbers`, outline ids and sketch ids, which Delete does not allocate. Delete/Undo gave the same bytes; what Delete names is unchanged.
  - `history.rs` only moves two copies into `build_snapshot`.
  - `combine.rs` adds the notice. Nothing that waits is changed.

Ended (date): Thu Dec  3 22:21:44 PST 2026.

---

# Review K, part 2: fixh4 at 032b7bef, the repair of K1 (started Thu Dec 3 22:22:47 PST 2026)

**Can fixh4 merge: Clean.** No loss of work and no wrong part or number confirmed. No new finding.

How it was run:
- Throw-away app tests: `probes-k/zz_k.rs` (the K1 probes) and `probes-k/zz_k2.rs` (new). They were added as modules under `app/src/visit/tests/` and removed; `visit/tests.rs` was restored and the worktree is clean.
- Three hidden-window scripts: `probes-k/replace_window.py` (Recent, recovery, Import), `anyway_window.py` and `anyway_edit_window.py`.
- The engineers' table on this branch: "15 tools, 584 cells", passing; their `a_selection_taken_in_one_document_restores_nothing_in_another` also passes.

## K1, replayed
- **`zz_k_open_anyway_while_a_tool_is_open`: repaired.** In the four cells that deleted Sphere 1 or Box 2 of the new file, Delete now says "Select something to delete" and the new file is unchanged.
- **`zz_k_a_document_replaced_while_a_tool_is_open`: repaired.** The cells that removed row 2 of the opened file now leave it unchanged, and the visit no longer survives the replacement. (The probe's own Mirror cell panics on a stage the fixture does not reach, as before.)

## Every way the document is replaced, with a tool open
After each replacement the exits were Delete, Undo, Escape, Plane, a click in the view and Return, then Delete again. The new file's saved bytes or rows were checked each time.
- **Open (`open_from`) and Open Anyway, in the dispatcher.** Nothing of the new document was deleted, selected or built in any case. The cases were:
  - a Fillet, a Hole and an Extrude Cut on the worker;
  - the Delete question standing, which is gone after;
  - a rename typed and not committed, which does not reach the new row (the field shows "Sphere 1") and changes nothing on Return;
  - a sketch open for editing, which is closed after;
  - Roll Back set, which is cleared;
  - Edges just finished.
  - Undo in the new document says "Nothing to undo".
- **Recent, on the hidden window.** Box 1 selected, Plane open with the top face picked ("Picked: 1 face"), then Recent, then b.solid. Every exit leaves b.solid's three rows, and Delete says "Select something to delete".
- **Recovery after the remote `crash`, on the hidden window.** Restarted on the same private data folder, the offer reads "Recover a.solid from less than a minute ago". A Plane was opened with a face picked, then Open Recovered was pressed: "Opened recovered document with unsaved changes", with nothing selected.
  - Delete, Undo, Escape and Plane did nothing to it.
  - A click in the view then selected Box 2's edge, and Delete removed Box 2. That was my own click, the person's selection, and it is right.
- **Import as a new document, on the hidden window.** A `.step` file from Recent was imported while a Plane was open with a face picked. Two bodies were imported; every exit left two rows, and Delete said "Select something to delete".
- **Open Anyway while the bar stands.** With the "already open in another copy" bar shown, the window takes no tool pick and no edit: Box did not add a row and the title kept no "*". So the bar cannot be reached with unsaved work made after the question was answered. That is also why K1 was not reachable on the window.

## A late answer
A Fillet, a Hole (face picked, then Hole) and an Extrude Cut (profile, then Cut) were each on the worker at the replacement ("Building Hole" and so on). Their answers built nothing into the new document and failed nothing in it, by both routes.

A Fillet made in the new document right after is not touched by any late answer. The large sketch-dimension solve on the worker is dropped by its revision check (`app/src/dimension_edit.rs:218`); revisions come from one counter for the whole run, so a new document never shares one.

## What else names rows by id
- Cleared by `replace_document`: the Delete question, the open sketch, tool states, waits, pending builds, picks, selection and the props item.
- Cleared by `clear_builds`, which every route also calls (New, Open, Import, recovery): typed drafts (`panel_text`), Roll Back and its sketches, Section, the measurement, the history, failures and the hole inputs.
- `pending_other_end`, `revolve_chosen` and `waiting_for_field` carry a revision.
- I found nothing left that names a row by id alone.

## Document::identity()
- Two reads of the same file get different identities (192 and 194), and `Document::open` gets another (196).
- The identity is kept through an edit, Undo and Redo, and a new document gets a new one.
- It is not written to the file, so a reopened file is a new document.
- It comes from the same process-wide counter as revisions (`next_revision`), so two documents of one run never share one. `build_snapshot` gets its own, and `adopt_staged` keeps the receiving document's.

## Nothing lost that should stay
- A Fillet just made, then New: "This document has unsaved changes. Click New again to discard them". The document stays until the second press.
- Recovery kept the crashed session's Box 2.

## Is the repair at one place?
Yes. `replace_document` is the one swap: New, Open, Open Anyway, Recent (through `open_from`), recovery and Import all reach it, and `restore_pick_state` refuses a record from another identity.

The table has Open, Open Anyway and New as exits. Recent, recovery and Import were probed here by hand: three window runs and two dispatcher routes, all clean.

Not run: a second window (the app has none).

Ended (date): Thu Dec  3 22:33:37 PST 2026.

## sketch8a (c2931500): the tolerance retry, the Undo/Redo notices, the sheave, "Radius"

Started 22:34:24 PST. Worktree reviewB detached at c2931500; `git diff main...HEAD` is one commit, 12 files. Probes: probes-k/zzk_diff.rs (the differential with each pose's residual), zzk_scan_resid.rs (the wide scan with residuals), zzk_s8a.rs (sheave and labels), zzk_s8a_part.rs (a sketch on the part whose projection and a drawn centreline move in one step); the channel scan and the must-move probe from probes2 as they were.

### Results

| Check | Result |
| --- | --- |
| N1, channel sketch 3, 4 dims x 12 values | Repaired: 48 accepted, 0 refused (v0.34 refused 3). |
| N3, axis-drift D30→33 / 31.234567 / 30.000002 / 30.0000005 | Repaired: the edit says "Line 1, a centreline, moved 1.5 mm to make room for Diameter 1"; Undo says "moved back 1.5 mm when Diameter 1 was restored" (and the bore note "moved back, previous bore size restored"); Redo says the forward move again; an unrelated edit says nothing. The two sub-micron edits are silent at every step. |
| Designer's sheave, Ø80→100 then Sketch 2's dims on the part | Repaired: 48 edits (rim 80/90/100 x 8 dims x ±5, ±10 %): 0 notices, none names Line 4, 0 refused, residual ≤1e-6 everywhere. The branch's own test does the same for sheave-built and sheave-rc2. |
| Wide scan, 63 set-ups, 31,138 edits | held 31,136, said 2, moved and silent 0, refused 0, wrong words 0. Max residual over every accepted pose 7.7e-9 mm (axis-drift Ø32.5); none over 1e-6. |
| Accepted into a pose that misses its dimension? | None found. Differential (2,732 edits, every file in the list at x0.9/x1.1): max residual 9.3e-7 (the same poses as v0.34, ≤1e-9 apart); the scan above 7.7e-9. |
| Refused here, accepted on main? | None. Against the v0.34 baseline (whose refusals match main's fixture, 264): FULL same 2,120, UNDER same 259, both refused 351, refused→accepted 2, accepted→refused 0, moved 0. |
| CPU | 55.7 s against v0.34's 52.3 s on the same 2,732 edits (+6.6 %), measured while the model suite ran beside it, so an upper bound; the retry runs only after a tolerance refusal. |
| fully-fixed-edits.tsv | Two rows changed, both channel sketch 3 dim 12 (Point 6 to Vertical axis) at x1.1 and x0.9: from "exceeds the absolute tolerance" to a pose. Better, not merely different: the poses meet 13.2 and 10.8 to 2.7e-8 mm (residual 2.7e-8); the refusal count goes 264→262. The new rows are written at 9 decimals where their neighbours use the shortest form, which is only the writer's format. |
| Solver share while the part moves | Sheave Sketch 2 with a drawn vertical centreline (Line 6) 5 mm from point 1, rim 80→100 so the projection Line 4 grows ±40→±50 in the same step, then the 5 mm typed as 6: the notice says "Line 6, a centreline, moved 1 mm", and the centreline moved 1.000000000 from the supplied pose. Line 4 is never named. Typed 5.0000004 (a 0.4 µm move): silent. Undo/Redo/Undo each give one notice for that step, back/forward/back. |
| Labels | Radius to a centreline: "Radius Point 1 to Line 5 = 10 mm" (list and panel share `sketch_constraint_name`; the panel adds "Measure as Radius"). Diameter to a centreline: "Diameter 1 = Ø40 mm". To the same line left drawn: "Distance …". To a rectangle side: "Distance …". Point to point: "Distance 1". A projected offset on the sheave stays "Distance". |

### Findings

- S1 (minor, not a regression): a radius to the sketch's own Vertical axis reads "Distance Point 1 to Vertical axis = 10 mm" while the panel offers "Measure as: Radius" for it (`sketch_axis_measure` is Some(false)). The guide is excluded on purpose in the label (`!self.guides.contains(&c)`), so the list and the panel disagree on what it is. Main read "Distance" for all of them.
- Nothing else. No loss of work, no wrong part or number confirmed.

### Model tests with SOLID_SKETCH_COMPARE=1

Every product test file in `solid-model`: 700 passed, 0 failed, no comparison mismatch printed (a mismatch panics); sketch_anchors took 359 s under the comparison. The run was stopped at 23:04 while it was running my own probes after the product's files. A first run beside the scan probes failed two exact_profiles tests with "the exact build timed out" (pillow block, busy machine); the second run passed all 9 there.

Verdict: Clean. Finished 23:05 PST; the worktree is clean.

---

# Review K, part 2: revcut2 again at df34329f, round two (started Thu Dec 3 23:06:50 PST 2026)

**Can revcut2 merge: Clean.** No loss of work, no wrong part or number confirmed. One note for whoever merges: the merge with sketch8a conflicts in `document.rs` (see below).

Probes: `probes-k/zzk_rc3.rs` (the rule to the side, the axis, edits after the commands that do not stage, copies and roll-back, Through All), `zzk_rc3_rib.rs`, `rc3_sheave_window.py` (hidden window). All removed from the worktree, which ends clean.

## R1 and R2
- **R1: repaired.** A profile over B with a dimension to A's edge now cuts B, by Extrude Cut and by Revolve Cut. The author's six cases pass (`revolve_cut` model tests: 8 passed; app `cut_part`: 4 passed).
- **R2: the author's reason holds.** `edit_on_part` commits its one row through `change()`. `change()` raises the Revolve-touching notice and, on sketch8a, records the sketch's motion; `adopt_staged`'s whole-row commit would skip both. Both paths now hand over the allocators through the one function, `adopt_allocators`, so they cannot disagree. `edit_on_part` adopts the allocators whenever the copy's revision moved, even if the row came back equal. That is harmless, since ids only go up. Rows other than its own that the closure might touch are dropped, as before.
- **Merging after sketch8a.** `git merge-tree` of revcut2 against main plus sketch8a conflicts in `document.rs`, in `build_snapshot`. sketch8a removes `sketch_edit_values` and `previous_dimension_values`; revcut2 adds the two allocator lines and `adopt_staged`/`adopt_allocators` there. The correct resolution keeps revcut2's `doc.next_outline_id`/`doc.sketch_ids` lines and both functions, and drops `sketch_edit_values` and `previous_dimension_values`. Taking sketch8a's side of that hunk would drop the two lines, and the I3-8 ids would come back (the author's `a_sketch_turned_about_a_fresh_axis…` test catches it). `references.rs` merges by itself, and correctly: the motions are popped, then `adopt_allocators(candidate)`.

## The rule, one step to the side

Boxes are 20x10x10, centred. Sketches are on Front unless said otherwise. Revolve Cut turns the profile 90° about Vertical (C5: 360°). Every volume is exact and matches the hand figure.

| Case | Extrude Cut | Revolve Cut |
| --- | --- | --- |
| C1: meets A (x 4..10), touches B's face | A, −120 (6·4·5) | A, −149.7345 (numeric 149.7344) |
| C1b: between the faces, meets neither | refused "does not reach any part at its starting depth. Move the sketch closer to the part" (true) | A, −8.6777 (numeric 8.6768): the quarter sweep really enters A's corner |
| C2: a 0.1 sliver of A, B squarely | asks "The cut meets Part 1, Part 2. Shift-select…" (true, by the rule) | the same |
| C3: on A's top face, the profile reaching over B | A only, −400 (10·4·10); B 2000 | A only, −400 (quarter disc covers A's 10x10 corner); see W1 for the other side |
| C4: profile over A, B behind (and C in front) | A, −80; set to Through All: A still 1920, B and C untouched (one direction, so −80 is right for A) | A, −75.398 (numeric 75.398) |
| C4b: a plane at z −15 between A and B, reaching neither | refused, "does not reach any part…" (true) | refused "The cut meets no part" (true) |
| C6: a plane at z −8, meeting A 7 deep one way, B 3 deep the other | asks, naming both (true) | refused "meets no part" (true for the side it turns to) |
| C5: the ring meets B, the flat profile meets nothing | — | B, −325.4753 (numeric 325.4709, quadrature error) |
| C5b: the profile over A, the ring also meets B | A, −80 | asks, naming both (true) |
| Pattern copy's face / Mirror copy's face | the pattern / the Mirror, −160 | the same, −50.265 (π·16/4·4) |
| Rolled back to A, profile over B | refused "removes no material. Move the sketch onto the body" (true) | the same |
| Rolled back to A, profile over A | A, −80 | A, −75.398 |

What SolidWorks does, to the best of my knowledge:
- **C3:** a cut sketched on A's face, with the default Feature Scope (Auto-select), cuts every body it passes through, so B would lose 400 too. Solid cuts A only.
- **C4 Through All:** SolidWorks cuts every body the cut passes through, so the part behind A would be cut too. Solid cuts A only, the part behind is left as it was, and nothing says so.

Both follow from the rule of one part per cut (N-093, which was already the rule on main). They are not a regression and not a wrong number by the rule, but a person who knows SolidWorks may expect the other result. I'd put this in Later or on the rule, not on this branch.

- **W1 (words, minor, not a regression).** On A's face with the profile on the other side of the axis (rect −30..0), Revolve Cut turns it up out of A. The refusal says "The cut removes no material. Move the sketch onto the body", but the sketch is on the body. What would help is reversing the turn or moving the profile across the axis.

## The axis
- A loose line drawn as an ordinary line (not construction) beside the profile counts as a centreline (`revolve_centrelines` = [Line 5]). Being the only one, it is taken without a question. A construction line counts the same.
- A line drawn collinear with a projection of the part's edge counts (Line 6), and the projection does not.
- So yes: a line the person did not draw as a centreline is taken as the axis without asking. This was so on main before this branch, which only added the projection filter. As far as I know, SolidWorks picks up a single centreline by itself but not an ordinary line. **A1 (pre-existing, for Later):** count only construction lines as centrelines, or ask when the only one is an ordinary line.

## Edits straight after the commands that do not stage
After Sketch Mirror, Loft (both sections), Sweep (profile, and the path), Revolve about a drawn line, and Rib: a point, a line and a Length dimension are each accepted in the sketch. Delete of the feature then Undo gives the same bytes. The saved `next_ids` are unchanged after Delete and Undo, and after reopening the saved bytes. The one exception is the Sweep path, which refuses a second line: "The path sketch needs exactly one connected path…", which is true. **Not run:** Hole at points.

## On the hidden window, this commit
- `tools/gate/demos.sh demos/v0.34.sh`: "PASS v0.34", "demos: 1 passed, 0 did not" (23:08:58).
- `sheave-built.solid`:
  - Revolve 1 is 61,826.543 and Cut 1 is 57,009.435. The groove removes 4,817.108 against Pappus' 2π(115/3)·20 = 4,817.109.
  - Rim Ø80→100: no motion notice. Revolve 1 becomes 83,817.692, Cut 1 79,311.470.
  - Cut 1 shows "The cut leaves the part in 2 pieces that do not touch", both in the status line and in the panel.
  - The window was quit with the remote client.
  - My first run waited 900 s for a "Hole 3" row the tree did not show. I stopped the script, and the window had already closed when I sent quit. The rerun passed.

## Also run
- `cargo test --release --offline -p solid-model -p solid-engine --no-fail-fast` on df34329f: 1,134 passed, 0 failed (23:41). This covers the checks the author did not rerun after the last merge of main.
- Not completed: a midway plane between faces of two different parts, and a plane offset from A's face with the profile reaching only B (`probes-k/zzk_rc3_planes.rs`). The probe's face lookup found no face at the point I gave and panicked; that is my setup, not the product. From the code, `sketch_stock` takes the first face's part for a midway plane (`plane_stock`), so the cut goes to the part of the face picked first. I did not see that on a run. A plane offset from Front (C4b, C6) was run.
- Not run: Hole at points.

Ended (date): Thu Dec 3 23:42 PST 2026. The worktree is clean; no app of mine is running.

---

# Review K, part 2: words6 at d1d89ffa (started Thu Dec 3 23:47:52 PST 2026)

**Can words6 merge: Clean.** No loss of work and no wrong part or number confirmed. Measure on the sheave names the two picked things and gives the nearest distance, 5.35 mm, which is right.

Probes:
- `probes-k/zzk_w6_fixtures.rs` and `zzk_w6_headfix.rs` write the window fixtures.
- `w6_count_window.py` and `w6_heads_window.py` run on the hidden window.
- `zzk_w6_names.rs` (model), `zzk_w6_count.rs` and `zzk_w6_roll.rs` (app, `refresh::tests`), `zzk_w6_measure.rs` (app, `measurement::tests`).
- All were removed from the worktree, which ends clean at d1d89ffa. I briefly stashed one of my own probe lines; that stash is dropped.

## The count, on the hidden window
- Fixtures: the by-hand-7 bracket with a separate boss (circle Ø6, 5 tall). The boss is on Extrude 1's top face directly, or on Plane 1. Sketch 1's Line 6 is removed, so Extrude 1 fails. These are the author's set-ups, written to file.
- Five runs of each case, each read after the open and again after Ctrl+B. A read counts only once no row reads "(checking)", and each is read three more times.
- All 20 reads: "Extrude 1 failed. 14 features wait for it" with 14 "(waiting for …)" rows in the tree. The rereads never moved. No mismatch.

## Putting the faults back (each reverted after)
1. **The count reads only the failed part's rows.** Changed only at `build_failure_status` (`waiting = after`), every app test passes. `wait_summary_now`/`refresh_wait_count` say the right number on the next answer, so the fault does not survive. Changed in the shared `waiting_count` (only rows of the cause's part), `refresh::tests::the_status_counts_the_waiting_rows_the_tree_shows_in_every_part` fails.
2. **A waiting row's line replaces the summary** (`if false && waiting …`): the same test fails, at line 365.
3. **The headings are left out of the default-number search.** With both halves out, `row_names::every_place_a_name_is_made…` fails at line 135 (the heading "Part 3"). With only the new-row half out, it fails at line 143 ("Box 3").
4. **No renumbering when an operand comes back** (`rename_returned_rows` returns at once): the same test fails.

All four are caught.

## The count, one step to the side (app harness: the real worker, `round`)
- **The failure repaired by the app's Undo:** "Undo deletion of Line 6 from Sketch 1". No rows wait, and no count or summary is left.
- **Undo while the round runs** (Plane 1 case): the same; it ends "Undo deletion…", with 0 waiting.
- **A later, unrelated Box:** it ends "Extrude 1 failed. 14 features wait for it", with 14 rows.
- **Hole 1 suppressed:** it ends at 12 and 12.
- **Three parts deep** (a third part on the boss's top face): 16 and 16.
- **The satellite's own circle broken as well:** the satellite boss waits for Extrude 1 and is counted (14 and 14). Its own failure is not reached, so this is not two independent failures. **Not run:** two independent parts failing at once.
- **Did the count change while the tree did not?** Never, in any sequence.
- **A harness artifact, not seen through a command:** an edit made straight on the document leaves the old summary over a tree of "(checking)" rows for one frame. Through the app's commands the command's own status replaces it.
- **Roll Back** (before Hole 1, before Mirror 1, with Extrude 1 broken):
  - It ends "Extrude 1 failed. 8 (6) features wait for it", with 8 (6) rows.
  - While the rolled-back round ran, the tree showed "Plane 1 (failed)" and "Chamfer 1 (failed)" for one frame each, and the status said "Chamfer 1 could not be built: Plane 1: could not verify the end of Extrude 1." Then it settled.
  - The rows' labels come from the same branch (failed_input is None while Extrude 1's failure is not yet re-reported), so I believe this predates words6. **Not checked on main.**

## Names
On the hidden window:
- **Case 1:** Part 1 renamed "Part 2", then Cylinder: the heading is "Part 3", and "Part 2" is shown once. Save, Undo, Redo and reopen keep it.
- **Case 2:** a Box and a Peg part, Intersected and headed "Peg"; then Intersect 1 selected and Delete. The status says "Removed Intersect 1. Its inputs stay as separate bodies. Shift+Delete removes the whole part. Peg came back beside another Peg, so it is Peg 2 now". The headings are "Peg 2" (the Cylinder) and "Peg" (the Box). Undo goes back; Redo shows Peg 2 and Peg, without saying it again. The reopened saved file keeps them apart.

Model, one step to the side (`repeated_names` empty after each):
- **Duplicate of a part headed Bracket:** "Bracket copy".
- **Mirror (keep) of a part headed Peg:** one part, "Peg".
- **Delete of a Union only:** "Removed Union 1 with its tool Cylinder 1. Box 1 stays". The tool goes, so nothing comes back to be named; that is the delete3 rule. Undo and Redo are clean, and so is the reopen.
- **Renames that differ only in case or spaces:**
  - Headings "Peg" and "peg" are both accepted, as are "Peg" and " PEG" (trimmed to "PEG"). The names count as different. As far as I know, SolidWorks also treats feature names case by case; I did not check this.
  - "Peg " is refused: "Another row is named Peg…", which is true.
  - A row renamed to a name that differs only in case from a heading is refused.
- **A row the person named returning beside another of its name:** renamed with a note, once (Peg → Peg 2). No row was renamed without a note.
- **Not run:** a pattern's copy made its own part, a STEP import of two same-named solids (known), a recovered document, Delete with what is built on it then Undo. My probe's Undo after a refused Delete undid the earlier rename, which is my mistake, not the product's.

## Delete and waiting
- `delete_plan.rs`/`deletion.rs` only carry the work copy's `name_notes`. What Delete names or removes is unchanged.
- `delete_only_states` (3), `delete_references` (10) and `row_names` (7) pass.
- `combine.rs`: `waits_for` still requires the row's own failure entry and a failed input. A failed row with no failed input still reads "(failed)". A row with a failed input but no failure of its own reads "(checking)", as before when the round runs. Nothing waits for a row that is neither building nor failed.

## Measure: the designer's sheave (app harness, the window's own `measurement_point` and `Measurement::pick`, exact body)
The hub's free end face is face 10. The set-screw rims are edge 33 (Hole 2) and edge 36 (Hole 3). Both orders give the same reading:
- "Edge between Revolve 1 and Hole 2 to the side of Revolve 1 along Line 13: about 5.35 mm. Edge between Revolve 1 and Hole 2, 5.188 mm"
- "… Hole 3 …: about 5.35 mm. Edge between Revolve 1 and Hole 3, 10.375 mm"

5.35 = 30 − (23 + 1.65), the nearest distance between the two things picked. It names both picks and is not a wrong number. "About 15 to an axis" did not appear.

- **M1 (minor, likely predates words6):** Hole 2's rim crosses the revolve's seam, so it is two edges. One pick reads 5.188 mm, half the rim's 10.375. Hole 3's whole rim reads 10.375. The length is true of the picked edge, but a SolidWorks user expects one rim.
- **Not run on the hidden window:** picking a 3.3 mm rim needs clicks in the 3D view that I could not place reliably in the time, and the remote control has no pick-by-world-point. The window does open the sheave.

## Plane
- **P1 (code reading, not confirmed):** `plane_face` says "this face is round" for any face whose body mesh gives no flat normal, including when the body has no mesh at that moment (`bodies.get` None), where the words would not be true.
- The author's `plane_says_why_it_refuses_a_round_face` was not run separately.

Ended (date): Fri Dec 4 00:01 PST 2026.

---

# Review K, part 2: draft2 at bf0f452e (started Fri Dec 4 01:22:33 PST 2026)

**Can draft2 merge: Clean.** No loss of work and no wrong part or number confirmed. One design note (D1) for the architect: an unrelated toggle also drops a draft.

The table: the whole of it passes, but it took 1,430 s of wall time and 7,176 s of user CPU plus 495 s of system for 13 tests. That is about two CPU-hours, while my other runs shared the machine; it is too slow for every merge (see the cut below).

Probes:
- `probes-k/d2_look.py`, `d2_pairs_window.py` and `d2_harm_window.py` ran on the hidden window, on copies of by-hand-7's `bracket.solid`.
- `probes2/zz_review_j2_typed.rs` (N4) was copied in and removed.
- The worktree ends clean.

## N4
- `review_j2_typed_end_and_delete`: Cut 1 is made Blind, depth 7 is typed, End is set to Through All, then the held answer and Return. The field shows "Automatic", and the file holds (ThroughAll, −10) in both the older and same-revision variants. Before the repair it held Blind 7. **Repaired.**
- On the hidden window, the accessibility press of "Choose end" then "Blind", with 7 typed in Extrude 1's Depth: the field keeps 7 and the file holds Blind with height 7. Opening the list commits the draft first, as the author says, so the stale case cannot be reached this way.

## Pairs on the hidden window
Each pair: type without Return, change the control by the accessibility press (toggle, or a list press then a menu item), press the Return key, Save, read the file.

| Typed | Control | Field after | File |
| --- | --- | --- | --- |
| Extrude 1 Depth 7 | Both sides off | 100 | both false, height 100 |
| Cut 1 Depth 7 | Reverse Direction | Automatic | through_all, negative_default true |
| Hole 1 Diameter 9 | Kind → Counterbore | 6.6 | Counterbore M6, diameter 6.6, bore 11 × 6.8 |
| Hole 1 Diameter 9 | Suppressed | 6.6 | suppressed, diameter 6.6 |
| Mirror 1 Offset 5 | Keep Original off | 0 | keep false, offset 0 |
| Extrude 1 Depth 7 | End list → Blind | 7 | Blind, height 7 (the draft is committed when the list opens) |

In every row the file holds what the controls left and never a stale draft.

- **D1 (design, visible, not silent):** Keep Original does not change what Offset means, and Suppressed does not change what Diameter means. Yet the draft is dropped, because `Meaning` hashes every control of the panel, and the typed 5 or 9 is lost. The ruling's class is "changes what a field means, or whether it applies". Suppressed may fit "whether it applies"; Keep Original does not. The field shows the true value after the toggle, so nothing is lost without being seen. This is only reachable with the keyboard, since a mouse click on a check box blurs and commits first.

## The other side: is a draft dropped when the person changed nothing?
On the hidden window, with each field typed while the window still showed "(checking exact geometry)" or "building", then left to settle, Return, Save:
- Extrude 1 Draft 1: 10 of 10 files hold 1.
- Hole 1 Diameter 7: 10 of 10 hold 7.
- Mirror 1 Offset 2: 10 of 10 hold 2.

From the code:
- Captions are `&'static str`.
- List values come from the document, not from answers.
- Check boxes are set from the document before `Meaning` is computed.
- Hidden check boxes keep a stale value from an earlier selection, but it stays constant while one item is selected.

I found no route where an answer changes the meaning.

**Not run:** a rename of another row, a second part answering, Undo in another field, and a sketch solve answer under a typed dimension.

## The table
- **On this commit:** 13 of 13 pass, in 1,428.6 s. Its MEANING lines are captured, so I did not count the runs; the author says 588.
- **The app test run without it:** not timed separately; not run.
- **Why it is slow:** every run calls `opened(BRACKET)`, then the fixture, then a Chamfer of 15 to hold a failed history (a full worker build of the bracket). Then the change, a `round` (another build), a Save and `wait_for_file`. That is about three whole-part builds per run, with exact geometry, times 588 runs. The cylinder-hole panel alone is 144 runs.
- **The cheapest honest cut:**
  1. **Escape adds no catch.** With the repair out, every run fails whatever the exit, because the run fails on "the row still shows the stale value" before Escape matters. One exit per pair is enough: Return, and keep Blur for one pair per panel. That cuts the runs to a third.
  2. **Order the answer before and after only for rows where an answer can arrive.** That is the rows whose panel has a build in flight, which is every panel here; so instead keep "after" for one control per panel.
  3. **Use a smaller fixture than the bracket.** A box with the one feature under test, plus a feature that fails for the held answer.
  - With 1 and 2, a panel runs every (row, control) pair once with Return, plus a few Blur and answer-after runs. That is about 110 runs instead of 588, and still fails 100% with the repair out, since each failing pair fails on Return.
  - Keep the full table behind an ignored test for release checks.

## Faults put back
- **Repair out** (`Meaning::of` returns 0): Mirror 30 of 30, Extrude 36 of 36, Hole on a cylinder 144 of 144 runs fail; 210 of 210 in the three panels I ran. The other 8 panels were not run with the repair out.
- **The opposite fault** (drop on every refresh, `draft1`'s): **not run.** Each build and panel run took over 20 minutes on the shared machine, beyond the time box.

## Left by the author
**Not run:** rows a control adds, Sketch Row fields and section fields.

Ended (date): Fri Dec 4 01:49 PST 2026.

---

# Review K, part 2: draft2 round two, at eb007ad2 (38b00844 plus a merge of main) (started Fri Dec 4 02:07:51 PST 2026)

**Can draft2 merge: Clean.** No loss of work and no wrong part or number confirmed. No dependency the brief names is missing from `depends_on`.

Probe: `probes-k/d3_pairs_window.py` (hidden window, copies of by-hand-7 `bracket.solid`). The worktree ends clean.

## The table on this commit
| Run | Result | Runs | Wall | CPU (user + sys) |
| --- | --- | --- | --- | --- |
| 1 | 14 passed | 131 | 168.7 s | 756 s |
| 2 | 14 passed | 131 | 182.2 s | 858 s |
| The cylinder-Hole panel alone | 1 passed | 27 | 51.5 s | 65 s |

- The MEANING lines of runs 1 and 2 are identical when sorted. The cylinder panel run alone gives the same 27 lines as inside the whole table.
- The Undo reset shares no state that changes an outcome.
- The window probes ran beside run 1, so its wall time is high.

## The repair out (`Meaning::of` returns 0)
- Failures per panel, exactly as the author says: Extrude 8/9, axis dimension 4/4, Extrude Cut 8/8, Mirror 5/8, Revolve 3/4, cylinder Hole 6/27, sketch Hole 26/33. 7 tests fail; Fillet, Chamfer and both Patterns pass.
- The 21 cylinder-Hole and 7 sketch-Hole runs that still pass are all a control the field does not name, where the typed value is meant to be taken:
  - Diameter with the depth rule (Blind, Up to Next), Suppressed, Reverse and Other end.
  - From end and Angle with the depth rule, Kind, screw Size and Suppressed.
  - Escape runs, which hold no typed value.
- None of them is a hole in the table.
- The other passing runs: Mirror Offset with Whole body, Keep Original or Suppressed; Extrude Draft with Reverse; and the two-direction pattern's rows with the axes, the second-direction toggle (which hides Second Spacing and Second Count) and Suppressed. These also follow the list.

## `depends_on`, both ways, on the hidden window
Each pair: type without Return, change the control by the accessibility press, then the Return key, then Save.

**Named control changed: the draft is dropped and the control stands.**
- Extrude 1 Depth 7 with Both sides: Blind 100.
- Cut 1 Depth 7 with Reverse: through_all, reversed.
- Hole 1 Diameter 9 with Kind Counterbore: 6.6, Counterbore M6.
- Mirror Offset 5 with the plane list: the list press commits the draft first (as the End list does), so the file holds Front with offset 5. That is the field as typed, not a stale value.

**A control the field does not name: Return commits the typed value.**
- **D1:** Mirror Offset 5 with Keep Original gives offset 5 and keep false. Repaired.
- Mirror Offset 5 with Whole body: offset 5, whole body.
- Hole Diameter 9 with Suppressed: 9, suppressed.
- Hole Diameter 9 with Reverse: 9, reversed.
- Extrude Draft 1 with Reverse: draft 1, reversed.

**Fallback, as known:** Hole 1 Depth (the depth row is a fallback field) with 5 typed, then Suppressed: the field returns to Through All, and the file holds Through All and suppressed. The typed 5 is dropped, visibly.

**A dependency the list misses?** From the code, against the brief's list:
- Extrusion End and Depth with Both, Reverse and End.
- Hole sizes with Kind and Size; the depth row is a fallback, so it depends on everything.
- From end and Angle with Other end.
- Second Spacing and Second Count with the second-direction toggle.
- Dimension Value with Measure as (param1).
- Revolve Angle with its axis.

Every pair the brief names is covered. One case is outside the brief: Linear Spacing does not depend on the first Axis. The repaired table takes the typed spacing when the axis changes. A spacing is a distance whichever axis it runs along, so I count that as right.

## Not run
- Planar Hole X/Y on the window: the bracket's holes are at sketch points. I ran the Hole depth fallback in its place.
- The opposite fault (drop on every refresh) and `draft1`'s tests with it.
- A rename of another row, another part answering, and the Undo command with a typed value.
- Rows a control adds, Sketch Row fields and section fields.
- Five fields that name their controls, run in the harness: four are covered on the window above, and the table covers the rest.

Ended (date): Fri Dec 4 02:19 PST 2026.

---

# Review K, part 2: digits4 at 59d5a803 (started Fri Dec 4 02:28:52 PST 2026)

**Can digits4 merge: no. A wrong number is confirmed.** A ball r10 shelled 0.3 (exact truth 365.794) gets an engine value of 377.75 ± 1.52, so the truth is 12 outside its bound. The hidden window writes "about 380 mm3" and "Mass about 0.38 g" while the exact body builds, then 365.794. 380 is 14.2 from the truth, more than its step of 10, so the last digit is untrue. Three more shells fall outside their bound with their numerals still true; one of them is a regression from main. The cause is that the shell's inner sphere is not seen as round.

Probes:
- `probes-k/zzk_g4.rs` (engine; also run on a scratch copy of main, with `facet_cases.rs` copied in).
- `zzk_g4_fix.rs` (model, writes the window's fixtures).
- `g4_window.py` (hidden window).
- A temporary `eprintln` in `FacetSide::shortfall` to see which branch each side takes, reverted.
- The worktree ends clean.

## The truths
- I checked every closed form of `facet_cases.rs` by hand: the Minkowski sum for rounded boxes, the napkin ring 4/3 π(R²−r²)^{3/2}, Steinmetz 16/3 r³, Pappus for the chamfer, the frustum, the shells.
- 26 of the 32 at ×1 are also built by the exact kernel. All 26 agree with the closed form to ≤ 4e-12 relative, and the crossed bores to 6e-8.
- The six the kernel builds from triangles were checked by formula only: two balls mirrored, the ball with a hole, the torus cut through its middle, forty holes, the ball and rod.
- No truth in the table is wrong.

## Ten bodies not in the table (value ± bound against the truth; the numeral; places coarser)
| Body | Truth | Value ± bound | Written | |
| --- | --- | --- | --- | --- |
| Cylinder r10 h40 cut at 30° through its centre | 6283.19 | 6281.73 ± 6.51 | 6300 | ok |
| Cone r10 h20, hole r2 down its axis | 1876.58 | 1876.70 ± 0.34 | 1877 | ok |
| Torus cut by a tilted plane | | | | not built (my cutting box removed everything): **not run** |
| Two cylinders r5 crossing (union) | 5616.52 | 5416.10 ± 208.58 | 5000 | inside by a margin of 0.039; the triangles alone were 7 off, the estimate moved it 200 |
| Ball less an octant | 3665.19 | 3665.09 ± 0.69 | 3670 | ok |
| Box with a 20 and a 0.05 fillet | 114849.52 | 114856.22 ± 28.16 | 114900 | ok |
| Rod r0.5 l200 turned 30/40/50 | 157.08 | 157.080 ± 0.012 | 157.1 | ok |
| **Ball r10 shelled 0.3** | **365.79** | **377.75 ± 1.52** | **380** | **outside; untrue digit** |
| Rounded box (r5) shelled 0.3 | 1297.23 | 1493.04 ± 198.91 | 1000 | 3 places coarse (only the ×10 cell is exempt) |
| Lens of two balls | 871.27 | 871.07 ± 0.59 | 870 | ok |
| Rounded box (r2) mirrored | 47403.37 | 47647.78 ± 245.94 | 48000 | inside by 0.006 |

More shells, to place it:
| Body | Truth | Value ± bound | Written | |
| --- | --- | --- | --- | --- |
| Ball shelled 1 | 1135.16 | 1143.24 ± 4.43 | 1140 | **outside** (on main inside, ± 8.93) |
| Ball shelled 2 | 2044.13 | 2042.58 ± 11.97 | 2000 | ok |
| Ball shelled 5 | 3665.19 | 3655.10 ± 22.31 | 3700 | ok |
| **Cylinder r10 h20 shelled 2** | 3066.19 | 3067.72 ± 0.72 | 3070 | **outside** (on main inside, ± 4.82): both sides took the narrow 6 % branch |
| Cylinder shelled 0.3 | 548.69 | 549.03 ± 0.91 | 550 | ok |

- **The same hollows made as a ball less a ball** (r 9.7, 9, 8, 5) are all inside. Both sides take the even branch, and the inner side is seen as round, with an estimate of 12.09 for r 9.7.
- **In a Shell of a ball, the inner side is not seen as round.** For 0.3: estimate 0.05, most 1.43, held 0.21, so it adds 0.03 ± 0.71 where the inner facets give back about 12.5. Only the outer 13.25 is added.
- **On main the same shelled ball 0.3 was also outside** (377.73 ± 6.05), but written "about 400", a true numeral at that step. digits4 narrows the bound and now writes an untrue 380.

## The narrow case (6 %)
- It applies to every round primitive and its sides: ball, torus, cylinder, frustum, cone with a hole, washer, rod, lens, a ball less an octant. The facets' ratios run 0.638 to 0.685.
- On every one of those I built, the truth is inside 6 % of the estimate, except the **cylinder shelled 2**. There it applies to both sides and the truth is 1.53 off a bound of 0.72.
- On the shelled balls the outer side is "even" (correct) and the inner falls to the middle rule with a wrong "most".

## The margin of 0.01 (every edge filleted 2, ×10)
Size ×0.99, ×1.005, ×1.01 and fillet ×0.99, ×1.005, ×1.01, in ten combinations: margin 0.006 in every one, written "about 23000000" to "about 25000000", all true. The margin is the same structure every time: it does not change with size or radius, so it is not one facet from failing. The rounded box mirrored shows the same 0.006.

## Faults put back (failure lines over the 96 cells)
- Flat faces' triangles counted as round: 20 (the author said 21).
- The bound cut to a tenth: 68.
- The estimate doubled: 120 failure lines (a cell can fail twice: bound and digit). Every cell is caught.

## Exact bodies
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded", 320.8 s of CPU.
- `the_volume_the_window_writes_is_true_to_its_last_digit`: passed. It writes, for example, 1364825.9 for 1364825.880697, and 197.185 for 197.185308.

## On the hidden window (each panel while "checking exact geometry", then settled)
- **Filleted box:** "about 24000 mm3", "Mass about 24 g", "about 5000 mm2", then "volume 23701.687 mm3", "Mass 23.702 g", "area 4886.442 mm2". All true.
- **Ball:** "about 4190 mm3", "about 1260 mm2", "Mass about 4.19 g", then 4188.79, 1256.637, 4.189. True.
- **Two balls mirrored (stays approximate):** "about 8380 mm3" (8377.58), "about 2510 mm2" (2513.27), "Mass about 8.38 g". True; K2 is answered.
- **Ball shelled 0.3:** "about 380 mm3" and "Mass about 0.38 g" for 365.794 and 0.366: **untrue**. The area "about 2440 mm2" (2439.007) is true. Then exact: 365.794.
- **Ring:** not run. My fixture's cylinder did not cut, so it showed the whole ball.

## Not run
- The tilted cut of a torus.
- The ring on the window.
- Densities other than the engine's one.
- The torus or cone variants of the shell defect, and a Shell with an open face.

Ended (date): Fri Dec 4 02:37 PST 2026.

---

# Review K, part 2: digits4 round two, at 5be9c549 (started Fri Dec 4 03:08:07 PST 2026)

**Can digits4 merge: Clean, for everything this branch changes.**
- No truth is outside its bound in the volume this branch computes.
- No numeral is more than one step from the truth.

One wrong number is confirmed on the hidden window, but it is not this branch's: it is the same on main.
- A ball r10 shelled 3, then shelled 1, is drawn from triangles as a different body from the exact one.
  - The triangle body is 1,839.8 mm3 with its centre at (0, 0, 0).
  - The exact body is 1,135.162 mm3 with its centre at (0, 20, 0).
- While the exact body builds, the window writes "about 0 mm3", "Mass about 0 g" and "about 3690 mm2".
  - The exact area is 2,274.513, so the area numeral is wrong, and so is the centre.
  - "About 0" is within its step of 10,000, so it passes the rule, but it misleads.
- On main the same preview writes "about 1800" and "about 3700". It needs its own repair, in the Shell's triangle body, not in the digits.

Probes:
- `probes-k/zzk_g5.rs` (engine; also run on the scratch copy of main).
- `zzk_g5_fix.rs` (model, writes the window's fixtures).
- `g5_window.py` (hidden window).
- The worktree ends clean.

## The three bodies of last time
| Body | Truth (by hand) | Value ± bound | Written in the engine | On the window while exact builds | Then |
| --- | --- | --- | --- | --- | --- |
| Ball shelled 0.3 | 4/3 π(1000 − 9.7³) = 365.794 | 364.867 ± 1.356 | about 360 | "about 360 mm3", "Mass about 0.36 g", "about 2440 mm2" | 365.794, 0.366 g, 2439.007 mm2 |
| Ball shelled 1 | 4/3 π(1000 − 729) = 1135.162 | 1132.985 ± 5.709 | about 1100 | "about 1100 mm3", "about 2270 mm2" | 1135.162 |
| Cylinder r10 h20 shelled 2 | π(100·20 − 64·16) = 3066.194 | 3063.628 ± 3.248 | about 3060 | "about 3060 mm3", "about 3090 mm2" | 3066.194 |

All three are inside their bounds now, and every numeral is within one step.

## "True to its last digit"
- The hollow table asserts `|written − truth| ≤ shown_step(error)`. The exact-volume test in `mass_properties.rs` asserts the same: within one step.
- **Is the rounding to tens forced?** Yes. The step is the smallest power of ten at least twice the error: 2 × 1.356 = 2.71, so the step is 10. Writing 365 would claim a units digit that an error of ±1.36 does not vouch for under the same rule.
- **Why it reads 360:** the value 364.87 sits just under the rounding line at 365, so it rounds to 360 while the truth, 365.79, rounds to 370.
- **My judgement:** "about 360" for 365.79 is one step off at most, and it says "about". A designer is not misled by more than the digit the window declines to vouch for. Not a fault.

## One step to the side of the Shell's path
| Body | Truth | Value ± bound | Written | |
| --- | --- | --- | --- | --- |
| Ball less a ball r9.7 (not a Shell) | 365.79 | 365.79 ± 1.52 | 370 | ok, but 3 places coarse; not named in the tests |
| Box less a rounded box 38×18×28 r3 | 5460.80 | 5324.66 ± 137.70 | 5000 | ok (margin 0.011) |
| Box less a rounded box 39.4×19.4×29.4 r4.7 | 3061.24 | 2880.01 ± 185.06 | 3000 | ok (0.021) |
| Ball shelled 3, then 1 (exact truth) | 1135.16 | 1827.05 ± 822.16 | 0 | inside, within a step; the triangle body is another body (see above) |
| Cylinder shelled 1, top open (exact 1448.27) | 1448.27 | 1446.56 ± 2.46 | 1450 | ok |
| … with a hole r2 drilled through both walls (exact 1423.00) | 1423.00 | 1421.18 ± 2.38 | 1420 | ok |
| Rounded box r2 shelled 3 (inner corners sharp) | 12277.69 | 12410.77 ± 343.58 | 12000 | ok |
| Rounded box r5 shelled 1 | 4151.98 | 4187.90 ± 66.48 | 4000 | ok (outside on main) |
| Ball shelled 1, mirrored | 2270.32 | 2265.97 ± 11.42 | 2300 | ok |
| Ball shelled 1, patterned 3 | 3405.49 | 3398.95 ± 17.13 | 3400 | ok |
| Torus 20/5 shelled 1 | 3553.06 | 3530.29 ± 31.99 | 3500 | ok (outside on main) |
| Cone shelled 1 (exact 861.02) | 861.02 | 861.77 ± 9.38 | 900 | ok |

**Not run:** a Shell of an imported body.

## Faults put back (the hollow table's 66 cells)
- **The inner wall not seen** (every wall tag read as 0): 22 failure lines. The worst is the ball shelled 0.3 at −6.86 of its bound.
- **The cavity counted twice** (the outer facet's shortfall not cut by the area the cavity repeats): 27 failure lines. The worst is a cylinder shelled 0.3, top open, ×10, at −5.03.
- Both are caught.

## The first round's table and the exact bodies
- `facet_table`, both tests (96 solid cells and 66 hollow): pass.
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded".
- `the_volume_the_window_writes_is_true_to_its_last_digit`: passes.

## Not run
- A Shell of an imported body.
- Densities other than the engine's one.
- An open cone and an open rounded box (also not in the author's table).

Ended (date): Fri Dec 4 03:16 PST 2026.

---

# Review K, part 2: delete6 at 9517a32d (started Fri Dec 4 04:33:15 PST 2026)

**Can delete6 merge: Clean.** No loss of work and no wrong part or number confirmed. I found no case where the new reading of a name finds a face the designer did not mean.

Probes:
- `probes-k/zzk_d6_rows.rs`: every saved row, built exact on main (a scratch copy with its own target) and on the branch.
- `zzk_d6_hand.rs`: the two faults by hand, and names beside blends.
- `zzk_d6_blend.rs`: a reference to the blend itself, run on both.
- `d6_window.py`: the hidden window.
- The worktree ends clean.

## The fallback in `bindings.rs::index`
**When it can answer.**
- No literal hit, and every border of the stored piece is a face of the piece's own name.
- There is exactly one face of that name now, and it is not in pieces.
- That happens only when the borders that divided the face were blends carrying its name, and the face has become whole and alone.
- A face divided by a slot or a groove has borders of other names, so the fallback never answers it. Those keep the existing rules: the support-boundary match, "has split" and "is gone".

**Probes:**
- **A reference to the blend itself** (a radial Hole on the round face of a box-edge Fillet r6, named "the blend of Fillet 1"), with the Fillet deleted:
  - Delete asks "Delete Fillet 1 and what is built on it: Hole 1?".
  - "Only" leaves the Hole failing: "the blend of Fillet 1 (removed) is gone".
  - It does not land on the flat top. The same happens on main.
- **Two fillets on one face, a Hole on that face, either fillet deleted:** the part equals one built without that fillet, in volume and centre to 1e-3, both ways (23,804.934).
- **A plain Hole on the top beside a fillet, the fillet deleted:** 23,937.168 = 24,000 − π·4·5. Both main and the branch give the same.
- **A second fillet on the first fillet's lower edge:** stored by point, so it fails "no longer at the stored point" before any delete. Names are not involved.

**Every saved part:** 78 files under `docs/notes/2026-12-03/by-hand-*/`, `crates/model/tests/fixtures/` and `tools/gate/parts/`, giving 588 rows, each built exact on its own history recipe.
- All 588 have the same state and volume on main and on the branch.
- The 13 rows that fail, fail the same way on both: a lost projection edge (10), an open Rib (2), a lost fillet edge (1).
- No row went from failing to building. The fallback changes nothing in any saved part.

**Name tests:**
- Model: `names` 10, `island_names` 5, `part_references` 35, `picked_repeats` 10, `reference_planes` 29, `replace_reference_parts` 9, `command_picks` 6, `delete_references` 10.
- Engine: `names` 22, `copy_names` 4, `loft_names` 4.
- All pass.

**Volume gate:** `tools/gate/volumes.sh`: 39 bodies compared, all as recorded (254 s of CPU).

## The two faults by hand
**Fault 1:** a cylinder r10 h20 with its top rim filleted r2, and a Hole Ø4 × 5 on the top at x = 3.
- Before: 6,168.828.
- Delete Fillet: no question, "Removed Fillet 1. Cylinder 1 stays in the part".
- The part is then 6,220.3535 with its centre at (−0.030, −0.076, 0). By hand: π·100·20 − π·4·5 = 6,220.3535, centre x = −20π·3/6220.35 = −0.0303, y = −20π·7.5/6220.35 = −0.0758.
- That equals the same part built without the Fillet. Undo gives the same bytes.

**On the hidden window:**
- Fillet 1 selected, then Delete: no bar. The status reads "Removed Fillet 1. Cylinder 1 stays in the part. Shift+Delete removes the whole part".
- Rows: Cylinder 1, Hole 1. Hole 1's part reads volume 6220.353.
- Undo gives back 6168.828 with Fillet 1.

**Fault 2:** I ran the table's two cells.
- With the fault put back, both fail: "Sketch 1 (dep) went, but stays by the table" (Attachment and Projection by IntersectTop, First).
- Repaired, they pass.
- My own probe of the Intersect had no sketch on the staying operand, so it shows only the receipts ("Removed Fillet 1…", "Removed Intersect 1. Its inputs stay"). **Not counted.**

## Faults put back by my own hand (the table's cells named)
- **The `index` fallback removed:** 4 cells fail, the Stock cells by StockChain, ToolBranch, FinishBetween and IntersectTop (Standing, All), as the author says.
- **The Hole moved 0.001 mm on Delete:** 15 cells fail, the same 15 as at 0.05 mm. The table's note puts the limit at 8e-6 mm for that Hole (centre held to 1e-7, in a part of 17,865 mm3). I did not try lower.
- **Fault 2:** 2 cells, above.

## "The table's failure check changed" (`nested_recipe`)
- **Before:** every sketch and plane was built by its own query against the whole current part.
- **Now:**
  - A sketch or plane in a part's history takes its state from that history's row, which is what the window shows.
  - One on no history is built with `drawing_plane_in_history`, without the rows the histories left out (a failed finish passes its body on: the rule `delete3` settled).
- This is the check the window makes, not a looser one. A sketch whose face only a failed finish made is now judged on the body the finish passed on, as the window judges it.
- The part comparison was tightened: centre of mass to 1e-7 mm, second moments to 1e-7 of the largest. Volume (1e-6) and bounds (1e-3) are as before.

## Not run
- A face divided by a groove then rounded on one piece.
- The v0.33.8 slot narrowed, widened, deleted with a sketch on one piece. The fallback cannot answer a piece bordered by a slot's faces, and the name tests and all 588 saved rows are unchanged; I did not build these cases myself.
- A Mirror's or a pattern's copy of a blended face.
- A face of the same name in another part. Candidates are read per part mesh.
- Plane, Fillet-edge and projection references to a reunited piece. Only Hole references were built.
- The moved Hole below 0.001 mm.
- The O3 receipt and `compose_placements` faults (the author's; not re-run).
- The whole table, and the app's other Delete tests.

Ended (date): Fri Dec 4 04:49 PST 2026.

---

# Review K, part 2: hole3 at 128c7107 (started Fri Dec 4 05:19:47 PST 2026)

**Can hole3 merge: no.** Two things hold it.

**1. The designer's own case still carries the words the designer called false.**
- On the hidden window, the sheave with a Circular Pattern of 4 of Hole 3 builds 53,772.33 mm3 with the row "Circular Pattern 1 (3 of 4 cut)". The count and the volume are right.
- The panel reads: "3 of 4 copies cut. The copy turned 270° lands in the wall of Hole 2, and from there Up to Next finds no void to stop in: it removes nothing".
- That copy is Hole 2's twin. Taken to its place, it begins in Hole 2's own void and would stop where Hole 2 stops. "Finds no void to stop in" is the phrase finding 6 called false, and here it is false again. "It removes nothing" is true.
- The first review recorded "lands in the wall of Hole 2 and removes nothing". The clause came back in a later round (`bindings.rs` ~1134, the NO_VOID branch for a copy in the air).

**2. A pattern whose copies coincide drills fewer holes than its row implies, and says nothing.**
- A plate 100×10×60, a Hole Ø4 Through All, a Linear Grid of 3 along X by 2 along Y (12 up): 6 copies, 3 bores (59,623.009 = 60,000 − 3 bores). Nothing is left out.
- The window's tree reads "Linear Pattern 1" with no count, and the panel says nothing.
- The changed expectation `review_h_edge_grids` ("Y") asserts exactly this: 3 bores, none left out.
- A Linear of 2 along Y is the same case, but there the window does say "The copies remove no additional material", which is true.
- The ruling counts a copy as cut when it alone would remove something from the stock, so a copy that redrills another copy's bore is counted. By your test ("a pattern that drills fewer … holes than it says") I take this as a wrong part. It may instead be a matter for the rule: say which.

Probes:
- `probes-k/zzk_h3.rs` (my parts), `zzk_h3_sheave.rs`, `zzk_h3_coincide.rs`.
- `h3_mutate.py` (faults put back).
- `h3_sheave_window.py`, `h3_coincide_window.py`.
- `zzk_d6_rows.rs` reused on main (scratch copy `main3`, its own target) and on the branch.
- The worktree ends clean.

## The designer's and the reviews' cases
- **The sheave on the window:** above. The two copies that cut (0° and 270° of the pattern, at 90° and 0° on the hub) remove 154.5445 = 2 × 77.272, the same as Hole 3's own 77.27.
- **The three reviews' cases:** their own tables hold them, as cells of `hole_copies` (pocket, smaller hole, step, turned plate). All 6 tests pass. I did not rebuild each review's probe; **not run**.

## The seed's face as a geometric test (my parts; hand figures by box and cylinder volumes)
| Case | Built | Hand | Count and words |
| --- | --- | --- | --- |
| Two pads at one height; copy over the gap (4 lower, Blind 6 from the seed's level) and over the second pad | 46,224.0708 | 46,224.0708 | 3 of 3. The second pad is drilled as the seed's face, which I think the designer wants |
| Copies off the base and over another part's coplanar top | fails | — | "makes nothing: none of its 2 copies cuts: the first, Hole copy 2, lands off the part": true; another part's face is not taken |
| A boss in the way (copy under it) | 43,849.2036 | 43,849.2036 | 1 left out: "begins inside the part, under the top of Box 2 along its axis, where a drill cannot begin": true |
| Seed on a pocket floor; copy under the top; copy on a second pocket's coplanar floor | 77,289.2036 | 77,289.2036 | the copy under the top left out (true); the coplanar floor drilled |
| A counterbored M6 (seat 11 × 6.8) patterned across a slot 8 wide | 76,546.4729 | 76,546.4729 | copy over the slot left out NoSeat: "with no face at the seed's level for its counterbore … to seat on" |
| Blind 6 mirrored to the plate's underside (a feature mirror) | 39,874.3363 | 39,874.3363 | 2 of 2 |
| Up to Next over a cross bore, Linear 3 | 76,901.9797 | 76,901.9723 (numeric integral) | 3 of 3 |
| Steps 0.0005 / 0.001 / 0.002 / 0.5 lower, plate not turned | 39,848.2098 / 39,847.2161 / 39,845.2287 / 38,855.4867 | identical | each drilled from the seed's level, 6 − d deep; no step is taken for the seed's face |

- **On the counterbore:** the seat's ring does land partly on the top face (8 < 11), so "no face at the seed's level" is not quite true. The ruling's first line says every copy with something to remove is built, and this one has something to remove. It is said, though.
- **Not run:**
  - A seed on a face very slightly not planar (drafted or lofted), and on a chamfer.
  - Steps on a turned plate, where `LEAN_CLEARANCE` (0.001 mm) acts.
  - A flanged hub with holes over its fillet.
  - A tapped (rather than plain) Hole mirrored.

## Faults put back by my hand (the `hole_copies` tests)
| Fault | Result |
| --- | --- |
| A copy in a void fails the whole row | caught: 3 tests, 8/39 and 48/324 cells |
| A copy that would cut is left out (every copy off its face) | caught: 14/39 and 102/324 |
| A copy with nothing to cut counted as cut | caught: 8/39 and 48/324 |
| A step taken for the seed's face (plane within 1 mm) | caught: 15/324 |
| The seed's face taken for a step (never the seed's face) | caught: 78/288 (the turned plate) |

All five are caught.

## The changed expectations
- **`demos/v0.11.sh`:** a copy off the plate now builds "4 of 5 cut", where it used to fail. The volume is one bore less than five. The ruling's change, and true.
- **`review_h_grid.rs`:** the 5 copies off the plate are left out and said, and 15 are built. True.
- **`review_h_edge_grids` "Y":** hides finding 2 above. It used to fail; now 6 copies make 3 bores, with nothing said.
- **`holes_from_planes` / `patterns` ("a_hole_copy_over_its_seeds_face_is_on_that_face"):** a copy 20 above its seed "drills the seed's hole again". The part has one hole for a row of 2. On the window that case does say "The copies remove no additional material".
- **`sketch_holes`:** a point past the side whose drill's rim takes the side is now drilled. That is N-083's second rule; the volume is the segment by hand.

## Every saved part
- 122 files (the 78 of `delete6`, plus 44 more under `fixtures/by-hand-5/`, 12-02 `by-hand-*` and the gate's parts), each row built exact.
- **909 rows the same** in state and volume on main and on the branch.
- **3 differ, all the cover's Mirror 3** (`cover-fresh.solid` and `cover-fresh-hole-timeout.solid`): failing on both. Main says "Hole copy 5 does not land on the part"; the branch says "makes nothing: none of its 4 copies cuts: the first, Hole copy 5, lands in the side of Extrude 2 along Arc 6 and removes nothing (under 0.0005 mm3 …)". The repair's words.
- One extra-list row had not been written by the branch run when I stopped reading.
- No saved part builds differently.

## Time
- `hole_copies` (6 tests): 105.8 s wall, 258 s CPU, with two other test runs beside it.
- The whole model suite with the tables in: **not run**.

## Not run
- The three reviews' probes rebuilt individually.
- Steps on a turned plate.
- A drafted or lofted seed face, and a chamfer.
- A flanged hub with holes over its fillet.
- A tapped Hole mirrored.
- A lone Hole placed where the sheave's copy lands, to see what Up to Next says for a single row.
- The whole model suite's time; `volumes.sh`; the demos.

Ended (date): Fri Dec 4 05:46 PST 2026.
