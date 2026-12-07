# Review AF: `sketch9` at `616527a2` (reviewer: fresh Claude engineer, read and run only)

Started 10:33 (`date`). Worktree /Users/edwardtan/git/solid-new/.worktrees/v017 (detached at
616527a2, `git status --short` empty, nothing committed). Scratch:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF . Every app started in the briefed
form (MAKEPAD_HIDE_WINDOWS=1, private SOLID_DATA_DIR / SOLID_LOCK_DIR, `--remote` on a copy or a
new path in scratch) and stopped with `solid-remote N quit`, confirmed gone with pgrep.

## Verdict

**Clean**, with findings on the record (neither a wrong part or number, nor a loss of work;
both are about what the designer can see before Return, and one about a test that no longer
guards an old fault). Details below.

## 1. The designer's steps on the hidden window

Sketch Front, Line, click the origin; for each of 10, 30, 5, 40, 3, 25, 12 the pointer moved
18 mm square from the last corner (on the screen), the length typed in Size, Return; Return
to close (script `py/shaft.py`).

- **Head 616527a2** (pid 52412, `h1/`): "Outline added: 3 horizontal, 4 vertical, 7 length
  dimension, 1 coincident with the origin"; Properties "Fully constrained"; "1 closed
  outline, area 1200 mm2". Matches the hand-back word for word.
- **Frozen main 5309ecaf** (pid 32387, `m1/`): "Outline added: 1 horizontal, 7 length
  dimension, 1 coincident with the origin"; "Under-constrained: 6 degrees of freedom"; area
  1200 mm2; the only direction is "Horizontal: Line 8". The fault is seen.
- Revolve about the horizontal axis, head (pid 82343, `h5/run.txt`): "Revolve needs an axis:
  Sketch 1 has no centreline. ...", Horizontal axis: "Created Revolve 1 about Horizontal
  axis", "95 x 30 x 30 mm, volume 49008.845 mm3" = pi*15600 (49008.845).
- One undo takes the whole typed chain away with all its relations ("Undo edit to Sketch 1",
  then "Empty sketch").

## 2. Each repair put back out (private copy `copy/`, its own target; logs with their commit line)

| Taken out | Log | Result |
| --- | --- | --- |
| Rule 1 (`relations.rs:332`, `None if square => ...direction(...)`) | `tests-rule1-out.log` | **72 of 216** chain cells, **9 of 15** square-chain cells; the designer's profile and the Alt test fail too; 4 failed, 14 passed |
| Rule 2 (`relations.rs:515`, the `leave_out_held` call) | `tests-rule2-out.log` | **9 of 15** square-chain cells; the designer's profile (receipt "4 horizontal, 4 vertical, ..."); the changed `path_tests` level test; 3 failed, 15 passed. The 216 table passes with rule 2 out |
| Dimension miss sentence (`dimensions/tool.rs:211` back to `TOOL_HINT`) | `tests-dimsentence-out.log` | **5 of 200** click cells; 1 failed, 17 passed |

All three counts are the engineer's. Head itself: `tests-head.log`, 18 passed, 0 failed
(`square_tests`, `click_table`, `path_tests`).

Observation: with rule 2 out, the failing cells still read "redundant []" with freedom 0: the
sketch's redundant list does not flag the extra Vertical in a typed rectangle. Rule 2's table
is held by the receipt count and the H/V count, not by the redundant list, so "a profile drawn
this way never opens with a redundant list" was never the observable that failed.

## 3. Rule 1's edge (head, `h1/`, script `py/angle.py`, saved file read back)

Pointer placed on the 1 mm grid at a chosen angle from the origin, 20 typed, Esc, Save:

| Pointer | Drawn end (saved) | Relations | State |
| --- | --- | --- | --- |
| (57, 1): 1.0 deg | [20.0, 0.0] exactly | horizontal, fix, coincident, length | Fully constrained, open at 2 points |
| (23, 1): 2.5 deg | [19.981, 0.869] | fix, coincident, length | 1 degree of freedom |
| (23, 2): 5.0 deg | [19.925, 1.733] | fix, coincident, length | 1 degree of freedom |
| (57, 1) with Alt on Return | [19.997, 0.351] | fix, coincident, length | 1 degree of freedom |

The 1 deg segment is drawn exactly along the axis (no jump; the typed length is the length);
Alt gives a line 1 deg off, as the changelog says.

**Finding A (cue, minor; rule 1 "the same cue"):** nothing on the screen tells 1 deg from 2.5
deg before Return. In both hovers the preview is drawn to the pointer, tilted, with no H mark,
and the status reads only "Segment 57.009 mm, 1 corner" / "Segment 23.022 mm, 1 corner"
(pictures `h1/head-1deg.png`, `h1/head-2.5deg.png`). A clicked segment shows no cue either,
so the rule "the same cue" is kept in the letter (none for both). In use it matters more than
the 2-degree figure suggests: the pointer snaps to the 1 mm grid, so near a corner one grid
step is more than 2 degrees (1 mm in 18 mm is 3.2 deg; under about 28.6 mm from the corner
any one-step miss is out of reach). My first run of the designer's steps had the screen scale
1.4 % wrong (3.333 px/mm against the true ~3.29), which put the pointer one grid step off at
the right end: the receipt was "Outline added: 4 horizontal, 2 vertical, 7 length dimension, 1
coincident with the origin", "Under-constrained: 1 degree of freedom", "area 1200.003 mm2",
Lines 5 and 7 without Vertical (`h1/try1.png`; status before each Return "Segment 18.028 mm" /
"Segment 18.834 mm"). A designer whose hand is 2 to 3 px off gets an oblique typed segment
with no relation and no word. The changelog's known problem names this only "after an oblique
typed segment"; it happens from a corner on the grid too. Steps: Sketch Front, Line, click the
origin, hover (57,1) or (23,1) in sketch mm, type 20, Return in Size.

## 4. Rule 2's "left": made by drawing alone

Head, `h1/`, saved as `left-partly-held.solid` (scratch folder):
Line clicked (10,0) to (40,0) on the horizontal axis, Esc; Line clicked (50,0) to (80,0), Esc;
Line clicked from Point (40,0) to Point (50,0), Esc. Relations listed: Horizontal Line 1, Point
on Point 43 / Horizontal axis, Horizontal Line 3, Point on Point 47 / Horizontal axis,
**Horizontal Line 4**. Properties: "Under-constrained: 4 degrees of freedom" before the third
line and **still 4 after it**: the Horizontal on Line 4 removes no freedom, i.e. it is
redundant (both its ends already have y held). The window says nothing of it; no redundant
list or word appears. The next Dimension (Line 1, on the axis, length 30) was accepted:
"Dimension added. Sketch 1 has 3 degrees of freedom left". So the "left" is real and
reachable by drawing alone, but I found no refusal that follows from it in the one next step
I tried. (Note: the model already leaves out a Point on and a typed length that are implied;
it does not leave out this Horizontal.)

Other attempts to make a redundant or conflicting relation by drawing alone (head):
- A chain drawn from the end of a typed horizontal line (0,20)-(30,20), up 20, left 30
  typed, closed by a click on (0,20): "Closed outline"; relations H Line 1, Length 1, Point on
  V axis, V Line 3, H Line 4, V Line 5, Length 2 = 20; **Line 4's typed 30 is left out**
  (implied); 1 degree of freedom; no redundant. Not a loss: the shape is held at 30.
- Rectangle by angles "20 0", "10 90", "20 180", "10 270" (closed by typing): "Closed
  outline", 2 H, 2 V, Length 1 = 20, Length 2 = 10 (the other two left out), Fully
  constrained.
- Rectangle by pointer and lengths 20, 10, 20, 10 typed back to the start: "Closed outline",
  2 H, 1 V, three lengths, Fully constrained.
- Not tried: a chain between two fixed points (the changed `path_tests` covers it), a chain
  between two reference points of a part, a second chain sharing an edge, lengths that cannot
  close.

## 5. Nothing stored changes

- A copy of `by-hand-11/parts/shaft-a.solid` opened on head, Sketch 1 > Edit Sketch > Finish
  Sketch > Save: every item of the saved file equal to the original (constraints 18/18,
  10/10, 15/15, points equal; `whole items equal True`).
- Callers read: `relations::square`, `leave_out_held` and `typed_with` are reached only from
  the Line/Path chain commit and the Size field's Return (`grep`); drag, trim and mirror do not
  call them. Drag/trim/mirror by hand: **not run**.
- Undo: one step removes a typed chain and all its relations.

## 6. The clicks (frozen main 5309ecaf, the designer's profile before relations, `m1/clicks-main.txt`)

Horizontal and Vertical clicked on Line 1 (on the vertical axis, under label 10), Line 3 under
label 5, Line 5 under label 3, Line 7 under label 12, Line 8 on the horizontal axis, Lines 2,
4, 6 in the middle, 3 px and 6 px to the side, on the label plate's centre, on the dimension
line; with `mouse k=click` after a move, `k=click` with the pointer elsewhere (no move), and
down/up; then the designer's sequence without leaving the tool (V on 1, 3, 5, 7; H on 2, 4,
6). **Not reproduced in 50 tries**: every click on a line added its relation ("Vertical
added. ..."), every click on a label or empty space said "No sketch curve or point here.
<prompt>", a point picked first then a line said "Vertical needs a line or two points. ...",
a second V on the same line said "The relation is redundant. The sketch already holds it.".
`k=click` was never dropped (0 of 31). H on Line 6 after V 1,3,5,7 and H 2,4 says "The relation
is redundant. The sketch already holds it. Sketch 1 is fully constrained": true, as the
engineer found. One possible reading of the designer: every successful click's status ends
with the tool's prompt ("... Click a line to make it vertical, ..."), so a glance at its end
looks like nothing happened.

The 200-cell table's oracle: the Select tool's pick through the same function the window
calls (`App::sketch_pick`, moved out of `actions.rs` so the test can call it), not a copy. It
cannot find a fault shared by Select and the tools (it guards divergence only). Two parts of
it are the test's own: the projection (`Projection`, 4 px/mm, reach 8 px) and `label_for`, a
copy of the window's rule that only Select and Dimension receive a label under the pointer;
the viewport's real label hit is not in the table.

## 7. The changed expectation (`path_tests`)

Before: a Line from fixed Point 2 (0,0) to fixed Point 3 (10,0.2) asserted the message
contained "without automatic" (the Horizontal conflicted, the path was added by the fallback
"with snapped joints"), the path stayed [1,3,2] and undo restored. Now: "Path added: 2
coincident", no Horizontal, empty redundant list, path [1,3,2], undo restores. With rule 2
out the old message comes back (`tests-rule2-out.log`).

**Finding B (test coverage):** the conflict fallback that keeps the snapped joints
(`relations.rs:566-581`, "added with snapped joints, without automatic directions or
tangencies") is no longer reached by this test. Mutant: the fallback's filter made to drop
`DrawRelation::Shared` (the joints). Whole app unit suite on that mutant:
`tests-fallback-joints-mutant.log`: **941 passed; 0 failed; 2 ignored**
(735.80 s): the mutant survives the whole app unit suite. With rule 2 also taken out (main's
behaviour for this case) the same mutant reads "Path added without automatic relations:
Refused: ... Conflicts with Fix: Point 2, Fix: Point 3, Horizontal: Line 3."
(`tests-mutant-with-rule2-out.log`), i.e. the joints are lost; on main the old test asserted
the path [1,3,2] after that message and would have caught it. On head the fallback is still
reachable (a conflict that rule 2 does not see: a direction or tangency between points held
only partly, as in section 4), and nothing now guards it. Ask: keep a cell that reaches the
fallback (for example two partly held ends 0.2 mm off level) and assert the path and joints.

Also weak: the tables assert "the redundant list is empty", but with rule 2 out the failing
cells still had "redundant []" (section 2): that assertion cannot fail for this class; the
receipt and the H/V count carry the table.

## 8. One step to the side (head unless said)

- Lengths with units and an expression: "0.5in" gives Length 1 = 12.7 mm, "10+5" gives
  Length 2 = 15 mm, both with their H/V; "-10" says "Enter a positive length, or a length and
  angle from the horizontal axis, such as 20 45" and the chain stays.
- Esc in the middle of a chain: "Kept as an open path. An outline must be closed to
  extrude", relations kept ("Fully constrained. The outline is open at 2 points").
- Arc in the chain (A, end click, point click) then a typed line: the typed line gets its H;
  **no Tangent at either end of the arc**, on head and on main alike ("Outline added: 2
  horizontal, 1 vertical, ..." head; "1 vertical, ..." main; 557.08 mm2 both).
- Centre Rectangle "60 40": "Added Centre Rectangle", Fully constrained, 2400 mm2. Rectangle
  "60 40": "Outline added: 2 horizontal, 2 vertical, 1 coincident with the origin", Fully
  constrained.
- Slot by two clicks on the axis, width 6: "Slot added: 2 horizontal, 1 coincident, 4
  tangent, 1 parallel" on head and on main (Horizontal on both sides and Parallel between them;
  "1 coincident" is listed as "Point on ... Horizontal axis"). Pre-existing, not this branch.
- Sketch on a face of a turned part: **not run** (a Box rotated 90 deg about Z; Sketch on Face
  answered "To sketch on a face, pick a flat face of a part of its own" and a click on the face
  selected the Box, twice). The view turned so the sketch's horizontal is the screen's
  vertical, and a plane made from a face: **not run**.

## 9. Runs

Each log has the commit at its top; one heavy run at a time, in the foreground (two were moved
to the background by the shell after 180 s and were waited for before anything else heavy).

| Log | What | Counts |
| --- | --- | --- |
| `build-head.log` | release build of `solid` and `solid-remote-client` at 616527a2 | exit 0 |
| `tests-head.log` | `square_tests`, `click_table`, `path_tests` at 616527a2 | 18 passed, 0 failed |
| `tests-rule1-out.log` | rule 1 out | 14 passed, 4 failed (72 of 216; 9 of 15) |
| `tests-rule2-out.log` | rule 2 out | 15 passed, 3 failed (9 of 15) |
| `tests-dimsentence-out.log` | Dimension sentence out | 17 passed, 1 failed (5 of 200) |
| `tests-fallback-joints-mutant.log` | whole app unit suite, fallback drops joints | 941 passed, 0 failed, 2 ignored |
| `tests-mutant-with-rule2-out.log` | `path_tests`, rule 2 out + that mutant | 11 passed, 1 failed |
| `tests-model.log` | model `opens_as_main`, `sketch_file_roundtrip` at 616527a2 | 3 passed; 6 passed; 0 failed |

## Not run

- Drag, trim and mirror of a typed chain by hand (read only).
- Sketch on a face of a turned part; on a plane from a face; a view rolled 90 deg.
- Rule 2 by drawing: a chain between reference points of a part; a second chain sharing an
  edge; lengths that cannot close.
- What a partly-held redundant direction does at a drag (only one next Dimension tried).
- The app's whole crate and the 25 sketch demos on head (the engineer's; not repeated). The
  whole app unit suite was run once, on a mutant only.
