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
