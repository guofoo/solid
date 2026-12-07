# `refgone`: hand-back of round 2 (in hand by 16:34; head `334ce732`)

From the engineer of `refgone` (worktree `.worktrees/fixhist`, branch `refgone`), round 2
under decisions N-142 (points 1 and 3) and N-146 (`refgone-round2.md`).

**Can this be merged: Yes, after the review N-101 requires.** Branch `refgone` at 334ce732.
Logs are in `refgone/repair2/` in the scratchpad.

**Runs, in your order**
- **Delete table:** passes, 106 cells.
- **refgone file:** 14 of 14 pass.
- **Model crate** at 959e680c: 825 passed, 1 failed, 4 ignored. The failure was
  delete_references, finding 14 of review J's second pass. Its file now passes 10 of 10.
- **Engine:** 454 passed, 0 failed.
- **Volumes:** 39 bodies, all as recorded.
- **Demos:** 34 passed, 0 did not.

**Changed expectations**
- **Review J's finding 14:** it said the Chamfer is named because the cutter's face is at
  its edge's end. Now the bar names nothing, and after the delete the Chamfer builds on
  the whole edge at 23980 mm3 (40·20·30 − 20 by hand). That is asserted.
- **The table's T14 row** is withdrawn by N-142, and two refgone cells changed.

**The window**
- **Case 1:** only Fillet 1 fails, with "has split", at 57777.949. Re-picked in Edges (Take
  Away Lost twice, a click on each half of the rim, Finish), no row fails. The saved file
  measures 58163.491.
- **Case 3** (Diameter 2 from 24 to 26): only Fillet 1 fails ("1 mm wide"), at 58836.808.
  Sketch 4 builds.
- **Case 2:** Hole 1, Fillet 1 (the kernel's "cannot close the corner") and Chamfer 1 fail,
  at 38002.671.
- **link-redraw-broken.solid** (by test, not on the window): only Fillet 1 fails, at
  58001.535.

**Counts:** 803 found, 3 lost while there, 21 rightly gone, 76 waiting. The 3 are all the
link's Fillet 1 "has split", left by point (5).

**The bar** (now, then with the old bar):
- **Names a row that builds:** 8, against 9 before. The 8 are on main too: Hole 1 in the
  CylinderEnd cells. The 9th, which this branch removes, is the Chamfer under the UnionTop
  Union.
- **A row fails that it did not name:** 2, against 2 before. Both are on main: Cut 2 by
  FinishBetween, and the Chamfer's edge by IntersectTop.
- **Why it names Hole 1:** the end of a radial Hole counts as a reference (delete4), yet
  "only" measures from the end that is there then, and it builds. It would stop being
  named if that end were re-measured, the way an edge's ends now are.
- These are in the changelog's known list. Not repaired.

**With each addition taken out:** point 1, 2 of the 96 cells and 2 other tests fail.
Point 3, 2 cells of the delete table fail.

**Answers**
- **Sketch 4:** nothing uses the arc's end points. Only its centre is used, through the
  construction line.
- **redraw1:** a curve's id comes from `sketch_next_ids`, which never reuses one, and a
  face name carries that id. Keeping the name means `sketch_add_path` gives the deleted id
  back when the new curve shares both points and is the same kind, with Undo kept in step.

**Unrepaired note:** the Edges status says "is gone" where the row says "has split".

**Not run:** the app crate's tests (`-p solid`). The app was not touched and it builds.

## The architect's reading (16:34)

- N-142's two points and N-146 are built; the three counts moved from 801, 5, 21 to 803,
  3, 21; the designer's first case ends with one row asking for its pick and the link's
  own volume after it.
- **Two things are owed, and go to the engineer with whatever review AG finds, in one
  round:** the app's whole crate was not run (the engine's edge matching and the model's
  bar are read by the app's own tests: the case N-130 names, and `step3` met it today):
  the reviewer runs it first; and the Edges panel's status says "is gone" of an edge
  whose row says "has split", which is the false word this branch exists to take out.
- To a fresh reviewer, AG, from `review-ag-brief.md` (worktree `.worktrees/audit` at
  `334ce732`).
