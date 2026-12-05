# trim2, second round: what review T found, and the rulings

To the engineer of `trim2`, on the same branch (`.worktrees/fixhist`, head `84127167`).
The review is /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-t-trim2.md
(a Codex reviewer, 57 minutes; read it whole); its probes are in `review-t-probes/` and
its parts and logs in `review-t-work/` beside it. Its first line: "Hold trim2. It
rejects valid saved extrusions, changes a body's volume on open, and trims curves that
never meet." What you built for the lever stands: from a blank sketch the reviewer got
one outline, 2514.416 then 3474.982 mm2, and 34,749.824 mm3, all four Tangents kept.
Thirteen findings are confirmed. Five are of this branch's making and hold it; the rest
were there before and fall under the ruling you were given ("a trim keeps what is
still true, and the receipt names what went").

## Why the first four matter most

You changed which equation a saved Tangent is solved by, according to which other
relations name the same point. Every sketch in every saved part goes through that
choice each time its file is opened. So a part that a designer saved yesterday now
opens as "This Solid document is damaged" (finding 1: a line tangent to a circle, its
end on the circle, three points fixed; finding 2: two quarter arcs of one circle with
one Tangent, and the half-round boss of 392.699 mm3 built on them), or opens with
another volume and no edit (finding 3: 3141.593 becomes 3141.599), or counts 11
freedoms for 10 coordinates (finding 4). The solver comparison could not see it: it
compares two paths of the same build. Your equation is the better one where it
applies: the old pair (the distance from the centre to the line, and the end on the
circle) has a double root at the tangent point, which is why old files hold poses that
are loose by up to 5e-4 mm. That does not give this build the right to read those
files differently.

## The rulings

**A. A file that `main` opens, this branch opens the same** (findings 1 to 4): the same
solved points to 1e-9 mm, the same radii, the same count of freedoms, the same list of
redundant relations, no note, and the same bytes on a save with no edit.
- **A saved relation means one thing.** The equation a relation is solved by is fixed
  by the relation as it is saved (its kind and what it names), never by other relations
  that happen to name the same point. The one inference `main` already makes (a line
  that shares an arc's end is tangent AT that end) stays exactly as it is.
- So what a cut at a touch needs is a property of what Trim WRITES, in this order of
  preference: (a) the tie is written in the form the unchanged solver already solves
  well: the piece's end and the cutter's end are one point, as a Sketch Fillet's corner
  is, and the reviewer's control (a rectangle rounded by Sketch Fillet) did not move;
  (b) where no such form exists (say which of your 27 cells, and why), one new kind of
  relation, "tangent at this point", written by Trim and from now on by the Tangent
  command when the person names a point both curves pass through, saved as its own
  kind under the next file version (43 is free on `main`), with every older kind read
  as before, a test that an older file opens the same and that this build reads and
  writes both. Not (c): any rule by which an old Tangent changes its equation.
- **An equation never divides by a length the sketch can make zero.** Two centres at
  one place, equal radii, two arcs of one circle, a zero-length line: each is a cell.
- Two invariants as tests over every sketch your tables build: the freedoms never
  exceed the coordinates; taking a relation away never lowers the count of freedoms and
  adding one never raises it.
- **Held by**: (1) the reviewer's corpus as a test: every `.solid` under
  `crates/model/tests/fixtures/`, `tools/gate/parts/`, `samples/`,
  `docs/notes/2026-12-03/by-hand-8/parts/` and `docs/notes/2026-12-04/by-hand-9/parts/`
  that the test can reach from the repository (fixtures, gate parts and samples at
  least; say which folders it reads) opened and compared with values recorded from
  `main`; (2) a table generated from lists, of sketches authored through the model's
  own commands: pair of kinds (line and circle, line and arc, arc and arc, circle and
  arc, circle and circle) by how they are tied (one shared point; Point on; Coincident
  of two points; none) by Tangent or not by points free or fixed by ordinary or
  degenerate (the reviewer's integer triples (3,4,5), (5,12,13), (7,24,25); two arcs of
  one circle; near-concentric), each opened against values recorded from `main` (make
  the record once with a build of `main`: `git archive main` into your scratch folder,
  its own target; commit the record as a fixture and say how it was made). With your
  solver change put back, findings 1 to 4 fail in it, by name.

**B. A meeting is a place both curves pass through, between their ends** (finding 5: a
line whose end is tied Point on the extension of another, 10 mm of air between them,
and Trim deletes a whole line). A relation tells Trim that two curves which come
within the sketch's tolerance of each other at a place do meet there, and which point
is which; it never makes a meeting where the drawn curves do not pass. Lines and arcs
have ends; a whole circle has none. Cells: every kind of relation by a tie that lies
on the span, at its end, and beyond it.

**C. Trim changes only the curve that was clicked** (findings 7 and 8, and the first
of the two things you listed as left). The cutter stays one curve, with its length, its
Parallel and every other relation and dimension it had: the cut end is tied to it by
the relation a designer would add by hand (the cutter's own end where the meeting is
at its end, as now; Point on the cutter where the meeting is inside it). The cutter's
overhang goes when the designer clicks it, and its end then becomes the corner. If the
outline finder needs a cutter split to see a closed outline through a corner that
still has an overhang, say exactly what it needs and what a designer sees in each
order of clicks (the keyhole in either order; the demos that trim), before you choose:
if this ruling costs the keyhole, hand that back as the question it is rather than
splitting quietly. A later cut of one piece takes nothing from another piece that
survives (the diameter of finding 7's second half).

**D. What the receipt says is true, and it names everything that went** (findings 9,
10, 12):
- A Point on that is still true after the cut stays: a point on an arc's supporting
  circle is on it whichever piece went (10).
- A Sketch Row's or Ring's editable definition that the cut ends is named in the
  receipt ("Sketch Row 1 is no longer a row that can be edited: its circles stay equal
  and spaced"), not covered by "Every relation and dimension stays" (9).
- A reason given is the reason: two cutter ends made one point are said to be that, not
  "named the piece the trim removed" (12).
- A centreline and any construction curve cuts as a drawn curve does, and is never
  itself cut; clicked, it is refused in the words there are (12).

**E. Say what you find, repair if it is under half an hour, else list it in the
changelog's known problems** (findings 6, 11, 13): two ends held by an accepted
Coincident are one end to the outline finder, so that the designer's own repair of
the four-click path closes the outline; a dimension made redundant by a cut is
reported; a receipt longer than the status line (13 goes to the engineer who has the
status's words: list it only).

## Order and time

A, then B: the branch cannot merge without both, and with both and D's words it can.
Then D, then C, then E. About two and a half hours. If C is not done, the receipt names
every curve it split and every length it dropped, the changelog's known problems says
so, and the hand-back says what stood in the way.

## What stands from your brief, with one change of wording

All its rules. By hand the app is started only the hidden way of the brief; the demo
scripts and the tests start it their own way, and that is allowed (run
`tools/gate/demos.sh` against `./target/release/solid` itself, wrapped in nothing).
This time run the model's WHOLE test crate with the solver comparison
(`SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release --offline -p
solid-model --no-fail-fast`), the engine's tests, the app's whole test crate,
`tools/gate/volumes.sh` and every demo; `git merge main` first (the viewport's file
split is on it). The changelog piece goes under `## v0.34.1: repairs only`, before its
one list of known problems; if yours is under a `## v0.34.2` heading, move it and
remove that heading.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `84127167`; A: which of (a) and (b) you took and for which cells, the
file version if it changed, the corpus (files compared, all the same or which differ)
and the table's cells, and findings 1 to 4 by name failing with the old change put
back; B to E, each with what holds it and the cells that fail with it taken out; the
lever, the slot and the belt again with their figures; the keyhole in both orders;
every test and demo run with counts; every expectation that changed, old and new; what
is left. The same reviewer replays its probes on your new head.
