# trim2, third round: what the replay found, and the rulings

To the engineer of `trim2`, on the same branch (`.worktrees/fixhist`, head `2551aba9`).
The replay is /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-t-replay.md
(the same Codex reviewer, 86 minutes; read it whole). Its evidence is in
/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT/replay/ (parts, window
trees, `probes/`, `logs/`); a copy of the probes, the logs and the parts it names is in
`review-t-replay-work/` beside the report (the parts there end `.solid-trim2`: many are
file version 43, which `main` refuses).

Its first line: "Hold merge. Trim can remove a surviving Tangent or cut the wrong line,
and a saved Tangent can span a 4 mm gap."

## What stands

Ten of the thirteen original findings are gone or changed as ruled. All 537 recorded
files and 54 files the reviewer made itself open, solve and save on this branch as on
`main`, to the byte. Each of seven faults put back fails a stock test. The lever from a
blank sketch gives 2514.416, 3013.634 and 3474.982 mm2 and 34,749.824 mm3 with its four
Tangents. Ruling A is met; nothing below reopens it, and nothing below may change how a
file that `main` opens is solved.

## Why it is held

Three faults, all in what this round added, and all of one kind: **a rule was written
as a list of the cases you had in mind, and the case next to them falls through.** The
Tangent at a point is not in the list of relations a piece hands on (finding 1). It
rests on two other relations that anybody can delete (finding 2). A line is taken for
a piece of an earlier Trim because of where it lies (finding 4). So each ruling below
asks for the rule in one place, in a form that the next case cannot fall through, and
a table generated from the list that defines the class. This is the third round on
Trim: by decision N-103 the work goes to a fresh engineer if its replay is not clean.

## The rulings

**F. A Tangent at a point is true only while its point is held on both curves**
(finding 2: with one Point on deleted, a diameter changed from 20 to 12 leaves a 4 mm
gap; two circles are left 2 mm apart; the sketch says "Tangent: ... at Point 3" and
"Fully constrained", saved and reopened). The relation says three things: the point is
on the first curve, on the second, and the curves have one direction there. Your
equation holds the third and leaves the first two to whatever puts the point on each
curve: being an end of it, or a Point on, Coincident or Midpoint that holds it there.
- **No edit may leave a Tangent at a point whose point is not held on both curves.**
  One function in the model says whether a Tangent at a point is held, and one place
  that every edit of a sketch passes (deleting a relation in Properties, deleting a
  point or a curve, Trim, Undo and Redo of each, a pattern, a mirror, a conversion to
  construction: find the place, or make it, and say which) puts it right in the same
  undo step: **the Tangent becomes the plain Tangent of the same two curves, under
  the same id**, and what the person reads says so ("Tangent: Line 1, Circle 1 no
  longer names Point 3: nothing holds Point 3 on Circle 1 now. The curves stay
  tangent."). The plain Tangent is the equation `main` has always solved; with the
  point on one curve only it has no double root.
- The saved kind still fixes the equation (ruling A): the solver does not look at
  other relations to choose. The model keeps the file true instead.
- A file read with a Tangent at a point that is not held (no released build writes
  one): say in the hand-back what the reader does and why (read as the plain Tangent
  with a note at opening, or refused), and hold it with a test.
- **Held by** a table generated from lists: pair of kinds (line and circle, line and
  arc, arc and arc, circle and arc, circle and circle) by what holds the point on each
  curve (an end of it; Point on; Coincident with a point that is on it; Midpoint) by
  the edit that takes one hold away (the relation deleted; the point deleted; the
  curve trimmed so that the point is no longer its end; Undo of the edit that gave
  it) and then one change of size (a diameter, a drag of the far end). Each cell
  asserts on the saved document: no relation in it claims a touch across a gap (the
  distance at every Tangent of either kind is under 1e-9 mm after the change), the
  freedoms are what a designer adding the plain Tangent by hand would get, the words,
  one undo step, and the same bytes after Save and reopen. The reviewer's two window
  cases (`release-in-window.py`, `round-gap-saved`) are replayed on the hidden window.

**G. Every kind of relation has one stated fate when a curve is cut or goes, and the
compiler holds the list** (finding 1: after two cuts the touch at (0,10) is on the left
piece, the Tangent names the right piece, and trimming the right piece away deletes a
Tangent whose contact is still there; the same drag then leaves tangency by 15.26
degrees).
- A Tangent at a point goes with its point: it names the piece the point is held on
  after the cut. A piece that goes whole takes with it only what names nothing else
  that survives.
- `trim/relations.rs:69` and `trim.rs:621` each decide this, each with a list that
  ends in a catch-all. **One function decides where a relation goes, for every kind,
  with no catch-all arm**: a new kind of relation does not compile until it has been
  given a fate. Both places call it.
- **Held by** a table generated from the list of relation kinds (the model's own list,
  so a new kind adds its cells): kind by where the contact or the named point lies
  (on the piece clicked; on the survivor to one side; on the survivor to the other; at
  the cut) by the later edit (that survivor trimmed whole; the other trimmed whole;
  the first piece cut again). Each cell asserts what the saved document holds and that
  a drag which kept the relation before the cut keeps it after.

**H. Trim never makes a curve that survives less free than it was** (finding 4: two
lines drawn one after the other, the second's start Point on the first and free to
turn; the first is cut whole and its Horizontal is moved to the second, which can no
longer turn; the receipt says "Line 2 holds what was true of both"; `main` refuses the
click and leaves both lines).
- A relation moves from a curve that goes to one that stays **only if it was already
  true of that one by the sketch's relations**, not by where it happens to lie: adding
  it to that curve before the cut would have been redundant. The pieces of an earlier
  Trim meet this by what Trim wrote between them (say in the hand-back what that is);
  a line that merely lies along the other does not.
- Where nothing may be handed on, the curve goes with its relations and the receipt
  names each, as for any other curve that goes whole.
- **Held by**: (1) an invariant over every cell of every Trim table (the 127, the 22
  and the new ones): each relation the cut moved onto another curve is redundant when
  added to the sketch as it was before the cut; (2) cells for the neighbour that is
  not a piece: how it is tied (one end Point on; one shared end; one end Point on and
  Parallel; both ends Point on) by the relation on the curve that goes (Horizontal,
  Vertical, Parallel, Perpendicular, a diameter, Equal, Tangent of either kind), each
  asserting what moved and that the neighbour's far end still drags where it did.

**I. The curve under the pointer is the curve clicked, whatever its kind** (finding 3:
a click on a centreline a quarter of a millimetre from a drawn line shortens the drawn
line from 40 to 25 mm; `main` does the same; ruling D of the last round gave the
refusal and the window cannot reach it). `app/src/sketch_trim.rs:15` drops
construction curves before it ranks what was hit. It ranks every curve; if the nearest
is a construction curve the click is the model's refusal in the model's words, and
nothing is cut. Held by the reviewer's `near-guide-thin` on the hidden window and by a
test in the app: the kind of the nearest curve by the kind of the next by whether the
next is inside the pick distance.

**J. Words that are checked against what was built** (findings 5 and 6).
- "Its curves keep their equal sizes and spacing" is said of a Row or Ring of three
  20 mm lines that are 10, 20 and 20 after the cut. The sentence is made from what the
  saved document still holds (which ties are left among the pattern's curves), and the
  test patterns lines as well as circles, source and copy, cut whole and cut in part.
- The changelog's way round the lever's open outline ("trim the circles before the
  chords") gives four open ends and no area on the designer's own file. Deleting the
  two chords before trimming either circle gives one outline of 2514.416 mm2. Do it
  yourself on the hidden window on the designer's snapshot, then write what works.

**K. The record compares what it says it compares** (finding 8).
`crates/model/tests/opens_as_main.rs:74` records whether the saved bytes equal the
input; for the nine files where they do not, two different saves would both pass. It
records a hash of the saved bytes. The reviewer saved all 537 on both builds and they
match today, so no recorded value should change but those nine lines' form.

**Not yours:** finding 7 (`exact_profiles` takes a first answer that can time out on a
busy machine) is on `main` and goes to another engineer. Findings 6, 11 and 13 of the
first review stay listed as they are, with J's correction.

## Order and time

F, G and H hold the merge; then I, J, K, which are small. About three hours. If one of
F, G, H cannot be had in that time, hand back "No" and say which, what stands in the
way and what you would cut: do not narrow a rule to the reviewer's examples to get to
"Yes".

## What stands from your briefs

All their rules. `git merge main` first: `main` has taken a large change to how every
tool holds its picks (`app/src/visit/`, `app/src/selection/`); read `app/src/visit/`
before you touch the app side of Trim or of the Tangent command. Run the model's WHOLE
test crate with the solver comparison (`SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6
cargo test --release --offline -p solid-model --no-fail-fast`), the engine's tests, the
app's whole test crate, `tools/gate/volumes.sh` and every demo, once at the end; the
machine is shared by five workers. By hand the app is started only the hidden way of
your first brief and stopped with the remote client's `quit`; never kill or pkill.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `2551aba9`; F: the one place, what a person reads, what the reader does
with an unheld file, the table's cells and how many fail with F taken out; G: the one
function, the cells, how many fail with the Tangent at a point's arm taken out; H: what
Trim writes between pieces, the test you chose for "already true", the cells, how many
fail with the old rule (lying along) put back; I, J, K in a line each; ruling A's
corpus again (537 files, 288 cells: all the same, or which differ); the lever's figures;
every test and demo run with counts; every expectation that changed, old and new; what
is left. The same reviewer replays its probes on your new head.
