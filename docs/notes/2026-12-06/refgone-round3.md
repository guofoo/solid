# `refgone`, third round: review AG's findings and decision N-151 (sent 18:01)

To the engineer of `refgone` (`a22e52ff0dbc17ed4`, `.worktrees/fixhist`), who is in the
merge of `main` (`refgone-merge-main.md`). Review AG (`review-ag-refgone.md`, parts in
`review-ag-parts/`) came back **Not clean** at `334ce732`.

## What the review confirmed

The app's whole crate 952/0; the designer's three cases as the engineer reported them
(case 1 one row "has split" at 57777.949 and the replacement that works, 58163.491; case 2
three rows at 38002.671; case 3 one row); each repair out fails as counted (N-135 11 of
96; point 1 2 of 96 and three other tests, not two; point 3 two cells); 117 parts build
the same on both sides except the three meant to change; the refused cells against hand
figures.

## The findings

- **F1, a wrong edge without a word.** A hole splits an edge, a notch ends the left
  piece, a Fillet is on the left piece; the notch's rectangle is deleted and drawn again
  wider past the hole in one sketch edit: no row fails, the Fillet rounds the right piece
  (74574.1124; `r2-0-notch.solid`, `r2-1-notch-redrawn-wider.solid`). `main` says "is
  gone". The same by two edits (`r1b-...`): a row failing with a true "has split" builds
  on the wrong piece after an unrelated cut.
- **F2.** Two holes, a Chamfer on the middle piece, the left hole's Cut deleted: the bar
  names nothing and the Chamfer fails "has split" (`t1-two-holes-first-deleted.solid`).
- **F3.** The Edges panel says "is gone" of an edge whose row says "has split"
  (`finish_edges.rs :: status_lost` receives only names).
- **F4.** The changelog's "every reference found before is found on the same edge" wants
  what changed beside it.
- Read, not probed (9a): the stored click's fallback for a split-junction name now also
  runs when the rule answers "has split" or "has changed its ends".

## Decision N-151 (the rule, to be checked before it is built)

N-135's point 2 let a silent end say nothing and point 3 took the one candidate left.
Two pieces of one edge split by a crossing face both end on that face, so a sibling
passes once the picked piece is gone. What is silent is not evidence for.

- (2a) A silent end (no face named, or only faces no longer made) is excused for a
  candidate only when the name's other end is found on that candidate at **a face where
  one of the edge's own two faces stops**: a face of the same feature as that face and
  next to it in the feature's own shape (the neighbouring curve of its profile loop; a
  wall of its cap).
- (2b) Otherwise a silent end speaks against: "has changed its ends".
- A face of another feature at an end never excuses. The whole rim of N-142 stands. The
  group rule and the nearest piece choose only among candidates that pass.
- Delete's bar reads the same rule from the name (an end's maker goes and the other
  stored end does not excuse: the row is named).

## Asked, in this order

1. **Finish the merge of `main`** as asked, with the N-142 arm's reading; of the runs only
   the model's two file tests and the refgone file for now. The whole crates, the volumes
   and the demos run once, at the end of this round.
2. **A first word before building** (hand back; resumed with the answer), a few lines and
   one table:
   - Can "a face where one of the edge's own two faces stops" be read from what `Makers`
     already reads (the tags' loops and items), with no build: for a side face and its
     loop neighbours; for a cap and its walls; and which kinds of feature have no shape
     that can be read so (Revolve, Loft, Sweep, a Hole, an imported body): those never
     excuse.
   - **Counts**, on the 96 cells and on the reviewer's parts, for three rules side by
     side: the head's; N-151's; and the plain one (no silent end is ever excused): found,
     lost while there, rightly gone; and for each of the designer's three cases the rows
     that fail and the volume. Which of the references found today through a silent end
     stay found under N-151, and which are refused again, by what they are.
   - Where N-151 cannot be kept, and a counter-case if there is one (the engineer's own
     hunt: a cap with a notch in its outline; a face that stops at an end it shares with
     two pieces).
   - The bar by the same reading: the counts both ways.
3. After the answer: build it; F1's two routes and F2 as named cells from the reviewer's
   parts (asserting where the blend is and the volume against the hand figures in the
   report); each fails with the repair out.
4. F3 (the Edges panel's words from the one rule); F4 and the known list in the
   changelog; the click fallback no wider than on `main`, with a probe or the reason.
5. Then every run on the final head, and the hand-back; review AG reads the delta.

## The first word (in hand by 19:13) and the ruling (decision N-154)

**Can this be merged: No.** N-151 is waiting on your ruling.

**The merge of main is 91af1b8d, and the head is c2132faa.**
- **solve.rs:** I kept both sides. My whole-rim arm now records its centre and both ends
  as one N-119 reading. "Moved" means more than SMALLEST_LENGTH, so a change of radius
  alone counts once it is over that; under it, the stored numbers stay.
- **New test** `case_3_then_the_rim_moved...` (the rim, then Distance 1 set to 150): centre
  (150, 0), r12, both end angles held, slot centres at 60 and 90, and Cut 1 equal to the
  hand figure.
- **With the reading taken out,** it fails loudly, not silently: "Sketch 4: could not hold
  its part reference". All three case_3 tests fail, and so do 4 of the 96 cells.
- **`near`** reads the stored sketch, before the solve, so nothing between the solve and
  the settle. The settle leaves the ends on the rim: the case_3 checks pass at 1e-6.
- **Fixtures:** I added no .solid file. `sketch_file_roundtrip` and `opens_as_main` both
  pass.
- **Changed cells:** two cells changed with exact2a and are re-recorded. The cover's
  trimmed line is now drawn back, at 71686.580, which adds 4 found. A last digit also
  moved.
- **refgone file:** 15 of 15 pass. The counts are 807 found, 3 lost while there, 21
  rightly gone.

**N-151, tried behind a switch on a private copy** (the switch is saved as
`repair3/trial-n151.diff`):

| rule | found / lost / gone | case 1 | case 2 | case 3 | AG's wrong piece (F1, both routes) | bar: named but builds / fails unnamed |
|---|---|---|---|---|---|---|
| head | 807 / 3 / 21 | Fillet 1 only, 57777.949 | 3 rows, 38002.671 | Fillet 1 only, 58836.808 | yes, both | 8 / 2 |
| N-151 | 798 / 6 / 23 | 4 rows, 60041.867 | same as head | same as head | refused | 9 / 2 |
| plain | 763 / 17 / 31 | 13 rows, 38230.837 | 6 rows, 40266.589 | same as head | refused | 9 / 2 |

- **What N-151 refuses again:** the link's half-rim. Its seam end names no face, and its
  other end is the redrawn line, so both ends are silent. An arc with both neighbouring
  lines redrawn is refused too, even when it is the only edge between its faces. So case
  1's Sketch 4 fails again ("has changed its ends").
- **Readable without a build:** sides from the profile loops (Extrude, Revolve, Sweep,
  Rib); caps and walls from the face names. A Loft's later sections, Combine and imported
  faces are not readable, and they refused nothing here.
- **No counter-case found.** One relaxation I tried would give the case back, but it
  reopens AG's second route.
- **The bar:** N-151 names Chamfer 1 in "EdgeEnd by UnionTop", where it builds under all
  three rules. I have not explained that cell yet.

**My recommendation:** N-151 now, with `redraw1` next to win case 1 back. Plain plus
`redraw1` loses case 2.

Not yet run on the head: the whole crates, the volumes and the demos.

### Ruled (N-154)

N-151 as written is built. `redraw1` is brought forward: designed now by the architect,
built as the next piece. The cell where the bar names a row that builds is explained or
repaired before the hand-back. Then points 3 to 5 of this round.

Two questions on the first word, to be answered in the hand-back: (1) "two cells changed
with exact2a and are re-recorded; the cover's trimmed line is now drawn back, which adds
4 found": what `exact2a` changed there, in a line, and that the cover's volume 71686.580
is a figure of the part as a designer would expect it; (2) the merged head `c2132faa`
was made before `sketch9` went into `main`: merge `main` once more before the final runs.

## The bracket's dimension edit (by-hand 12, finding 5): the engineer's answer and N-158 (22:00)

Asked at 21:06 as a named cell (`by-hand-12/parts/o-bracket-60-gone.solid`). The
engineer's answer, in hand at 22:00:

refgone: the bracket (Length 1 from 50 to 60) is also refused under N-151, so this is
case (c). I have not widened the rule; a ruling is needed.

(a) What the head answers. I checked on the hidden app: the release binary from 19:24,
which has N-151 in it, opened a copy of o-bracket-60-gone.solid.
- Sketch 4 says: "Extrude 1 edge (Line 4 / Line 5) has changed its ends."
- Fillet 1 says the same, then "The saved pick needs a replacement."
- Extrude 3 and Cut 1 wait.
- Volume 107285.522, which is the part without the slot and without the round.

Why main says "gone": main needs both ends to match name for name, and here both ends are
the ones that speak against the edge. The faces match. There is no split-junction flag on
this name, and no piece beside comes into it.

What the name holds:
- the faces Extrude 1 side(Line 4) and side(Line 5);
- at one end, Extrude 2's top through Mirror 1's instance 0; at the other, the same face
  through instance 1. These are the two gussets' faces, and they bound the 68 mm middle
  piece.

What the body has:
- Sketch 2's first point is fixed, so the gussets do not move. They now stand on the base
  10 mm short of the upright, which is in br-60-iso.
- The inside corner is one edge from cap to cap, 100 mm long.
- Both stored end faces are still made but stand at no end of that edge. Under N-151 an
  end whose face is made and not at an end speaks against the edge, so it is refused.

(c) The rule I would propose (not built): "the whole edge of one feature". Keep the one
candidate when all three of these hold:
- the edge's two faces are neighbours in one feature (`Makers::stops`: neighbouring sides
  of one profile, or a cap and a side), so they meet in a single line or curve;
- exactly one edge stands between those two faces;
- both of that edge's own ends are at faces of the same feature that stop one of its
  faces (here Extrude 1's two caps).
That is N-142's whole rim, for an open edge. The stored ends are then not asked.

How this rule leaves F1, F2 and case 1:
- F1, both routes: the remaining piece ends at the hole's wall, a face of another
  feature, so it stays refused.
- F2: two pieces remain, so it stays refused.
- The link's case 1: two halves remain, so it stays refused.

The price of the rule: Fillet 1 would round all 100 mm of the corner, not the 68 mm piece
that was picked. Sketch 4's reference line would run the full length; its slot is placed
by distances to the line, so the slot does not move.

(b) Hand figures for the cell:
- As made at 50: the part without the slot and the round, less 8·(11·9 + π·4.5²) for the
  slot, plus 9(1−π/4)·68 for the round, gives 96115.920 against 96115.921.
- Built whole at 60: 107285.522 − 1300.938 + 193.142 = 106177.726.

The cell is written and waits for the merge of main; it asserts what the head says now.
Main merges cleanly; I tried it in a scratch worktree. The final runs follow the merge.

**Ruled, N-158:** the rule is taken as proposed (my check of the figures: the slot 8 x
(99 + 63.617) = 1300.938; the round 9 x (1 - pi/4) x 100 = 193.142). What is asked with
it is in the decision and in my message to the engineer.
