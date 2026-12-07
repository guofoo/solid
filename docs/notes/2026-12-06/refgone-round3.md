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
