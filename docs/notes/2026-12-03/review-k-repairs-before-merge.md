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
