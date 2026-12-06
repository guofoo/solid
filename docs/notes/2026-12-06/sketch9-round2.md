# `sketch9`, second round: what review AF found (sent 11:05)

Review AF read and ran `sketch9` at `616527a2` and found it **clean**: no lost work, no
wrong part or number, no false sentence; your counts with each repair out are the
reviewer's own (72 of 216, 9 and 9 of 15, 5 of 200); the designer's steps give the
receipt, "Fully constrained" and 49008.845. The silent relation click was not made to
happen in 50 more tries, so that half of the designer's finding stays unconfirmed and is
closed. The report is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/review-af-sketch9.md : read its
sections 3, 4 and 7 whole. Three things come back before the merge, on the same branch.

## 1. Rule 1's edge: the reach is too narrow for a typed segment, and nothing shows it (finding A)

The reviewer's first run of the designer's own steps, with the pointer one grid step
off at one end, gave "4 horizontal, 2 vertical", 1 degree of freedom and an area of
1200.003: an oblique line with no relation and no word. The pointer snaps to a 1 mm
grid, so within about 28 mm of a corner one grid step is already past 2 degrees. A
designer whose hand is 3 px off gets a profile that is not square and is not told. That
is the fault this piece is for, one step to the side.

The rule, mine:
- **A typed segment is square when the pointer is within the Line tool's snap reach, in
  pixels, of the horizontal or the vertical through the segment's start, or within 2
  degrees of it, whichever is wider.** The reach is the one the tool's other snaps use
  (say which, in px). The length is typed, so the pointer only shows a direction: it
  gets a snap's reach, not a click's exactness. A clicked segment keeps its rule as it
  is (its end is where the designer clicked).
- **The cue, for both ways of drawing:** while a segment is in reach, its preview is
  drawn along the axis and the status says so ("Segment 30 mm, horizontal"); out of
  reach the preview follows the pointer and the status gives the angle ("Segment 23 mm
  at 2.5 degrees"). So the designer sees before Return which of the two they will get.
  Alt still draws free, and the status then gives the angle.
- The table gets the cells that define the reach (the pointer one, two and four grid
  steps off at 10, 18, 30 and 60 mm from the corner, at two zooms): relation or none,
  and the status word before Return. The reviewer's run (screen scale 1.4 % off) is a
  row by name and ends fully constrained with area 1200.

## 2. Rule 2: a direction that removes no freedom is not added (the "left", made by drawing alone)

Two lines on the horizontal axis and a third joining them: the third gets a Horizontal
and the freedoms stay at 4. `leave_out_held` decides by looking at what holds each end.
Decide it by asking: **a direction is added only if the sketch has one freedom fewer
with it** (a trial on a copy, as the tools' other trials are made: you call the solver,
you do not change it); if the freedoms do not drop it is left out; if the trial is
refused the existing fallback stands. Say what the trial costs in solves for a chain of
n segments. The reviewer's three lines are a cell by name, and so is a chain between two
partly held ends.

## 3. Two tests that cannot fail (finding B)

- The conflict fallback that keeps the snapped joints (`relations.rs:566-581`) is reached
  by no test since `path_tests` changed: the reviewer made it drop the joints and the
  whole app suite passed. Add the cell the reviewer names (two partly held ends 0.2 mm
  off level), asserting the path and the joints, and show it fails with the joints
  dropped.
- The tables' "the redundant list is empty" cannot fail for a redundant direction (the
  list does not hold them). Assert the degrees of freedom of each cell instead, against
  the count the cell's shape must have.

## Small, with these

- A chain closed by typing still reads only "Closed outline": the receipt says what was
  added, as for the other ways of closing.
- The changelog's piece: the reach and the cue as they are now, Alt, and under known
  problems only what is still true.

## Evidence and hand-back

The new and changed tables, with each rule taken out (counts); the app's whole test
crate; the 25 sketch demos (a clicked segment's rule did not change: none should move;
any that does is listed old and new); the designer's steps on the hidden window, and
the reviewer's off-by-one-step run. One heavy run at a time, in the foreground of your
own turn. Rules unchanged. About ninety minutes. Hand back in at most 250 words, leading
with "Can this be merged: Yes" or "No": the commits, the reach in px, the status words,
the cost of the trial, the counts, the runs, what is left.
