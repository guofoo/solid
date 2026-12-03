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

## Second round, `snaprel2`, for review I's findings 2, 3, 4, 5, 10 and 13 (hand-back at 12:42, merged at 13:04 as v0.33.16)

**Can this be merged: Yes**, with `main` to be merged once more (the engineer stopped at
its timebox). Head `1b2853bc`. On it: every target built; `tools/gate/demos.sh` 34 PASS
(`v0.25`, `v0.30`, `v0.31`, `v0.33` three times each); 2,033 tests, 0 failed; the model's
tests with the solver comparison 656 passed; the table of volumes all as recorded.
`review_h_ring_counts` failed once under load before its last merge (the test read an
early preview; repaired on `sketch7`).

1. A refused drag changes nothing; a tie is made only when the point moved and reached
   the curve. The document answers with a type (`Dropped`), not a status text.
2. **An arc and a circle now hold a point.** The solver's library had point-on-circle and
   only the adapter refused an arc: one line changed in
   `crates/engine/src/sketch/solver.rs`, and the two tests that asserted the refusal. A
   point on an arc lies on its whole circle, as a point on a line lies on the line
   extended. A relation that cannot be made is said, not dropped.
3. A click at a crossing goes to the crossing, on the grid or off it, and is tied to
   every curve through it (8.3, 10.3 on the window, tied to both lines).
4. "The same place" is a fraction of the reach on the screen: lines at a million mm stay
   where they are, one tie.
5. The status after a drop is written after the tie ("1 degree of freedom left").
6. At the limit of Undo's history the status says so.
7. The document decides the ties (`Document::sketch_place_on`); in a sketch of 64 curves
   or more the drawing goes to the dimension worker. 500 lines: one solve and 84 ms on
   the window's thread before, none and 0.7 ms after.

The window still decides: the grid and Alt, which click places a point, the lighting and
the status text. No demo script changed.

Architect's note: the merge's one conflict was the changelog (resolved; the entry is
v0.33.16 and stands first among the fix releases). On the merged tree the architect ran
the app's suite (817 passed, 0 failed) and the model's and the engine's tests with the
solver comparison (1,092 passed, 0 failed) before committing. With this the list of
decision N-095 is repaired on `main`.
