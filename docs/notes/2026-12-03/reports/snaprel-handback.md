# A profile is tied to what it was drawn on: hand-back of branch `snaprel` (2026-12-03; merged at 06:24)

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/snaprel-brief.md`.

**Can this be merged: Yes.** Head `0c7b90ec`, with `main` merged in. Nothing under
`vendor/`; the solver not touched. Every target built; all 34 demo scripts exit 0
(`v0.34.sh` among them); 1,896 tests passed, 0 failed; the model's tests with the solver
comparison 579 passed; the table of volumes 38 bodies, all as recorded. **In the parallel
run `demos/v0.11.sh` stalled once**; the engineer typed into its window while looking,
so that pass does not count; run again alone it passed.

1. A placed point is tied to the curve it lands on, in the same step: Line clicks, Point,
   Rectangle and Centre Rectangle, a Circle's centre, a Centreline's and an arc's ends, a
   Slot's centres, and a point dragged and let go. A sketch axis ties a point only where
   the grid puts it at X or Y zero. Tests: `app/src/sketch_tools/on_curve/tests.rs`; the
   drag checked on the window.
2. Before the click the curve lights and the status reads "The point goes on the
   centreline Line 1; hold Alt to place it free". Alt is the key.
3. A relation that adds nothing is left out and not counted; a tie that clashes is left
   out and the status says so.
4. On the window: 12,566.371 at 20, then 28,274.334 at 30, a solid. In tests (mesh
   volume, within 0.3 percent): the centreline off the origin, at a slant, drawn after
   the profile, and the sketch's own Horizontal axis all stay solid.
5. `axis-drift-before.solid` opens unchanged; one Coincident on one corner ties it and
   gives 28,274; a second is refused as redundant.
6. A centreline that is not on an axis still moves on a dimension edit, and the tied
   profile moves with it; one drawn along an axis is now tied to the axis.
7. Fix pressed first: each click fixes a point, or a curve by its ends; the tool stays.
8. Undo and Redo stop at the start of the visit: "Sketch 1 is as it was opened. Finish
   Sketch before undoing earlier steps". After Finish Sketch each edit is still an Undo
   step of its own.
9. A Hole button in the sketch toolbar; with no point it refuses and the sketch stays open.

Demo scripts changed: `v0.17.sh` (Undo now stops in the open sketch, so Finish Sketch
comes before undoing earlier visits); `v0.30.sh` and `v0.31.sh` (a circle centred on the
face sketch's axis reads "Outline added: 1 coincident"). Not done: a Midpoint relation;
the curve lit during a drag; the size of a fixed circle.

Architect's note: the entry is v0.33.6 in the changelog, below v0.34's. `demos/v0.11.sh`
has now been reported as stalling once and passing on a second run by two engineers in
one night; it is to be explained before the next tag.
