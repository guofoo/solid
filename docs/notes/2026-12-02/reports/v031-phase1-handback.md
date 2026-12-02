# v0.31 "Hole positions", first phase (the model and the engine): hand-back of branch `v031` (2026-12-02, about 14:55)

By a Claude engineer (Opus). This is the architect's record of the engineer's two reports,
which were delivered as messages. The brief is `rulings/v031-brief.md` (decision N-080).

**Phase 1 can be built on: Yes** (the first report said No, because its checks had not
finished; the second gave them). On a release build of `42f5a34` all thirty demo scripts
passed, and the whole suite: 1,568 passed, 0 failed, 5 ignored.

The rulings, all in `crates/model/tests/sketch_holes.rs` (seven tests, on the exact kernel):

1. Holes go only at free-standing points. The ends and centres of curves, construction
   curves, datums, fillet corners and the centres of centre rectangles are skipped. One row,
   and the sketch sits under the Hole. Four M5 counterbores through 100 x 60 x 10:
   60000 - 4(pi 25 5.4 + pi 2.75^2 4.6). A fifth point adds a hole; a 10 changed to 15 moves
   one hole by 5; widening the box to 140 keeps every hole at its distances.
2. The Hole stores the sketch's id, and its row in the file has no `at`. A point snapped to
   the centre of a boss's rim stays on the boss's axis when the boss moves.
3. A point off the face, or a plane 5 above the part, fails as "Hole 1: Point 2 of Sketch 1
   is not on the part.", and the feature passes its body on. A plane that touches the part
   works.
4. A hole's faces are named by its point. The name stays on that hole when another point is
   added or deleted, and says "is gone" when its own point is deleted.
5. The Point tool's side in the model is `sketch_add_point`, which takes snaps and relations.
   Points with no curve already stayed in the model and in files; there was no tool to make
   one.
6. A Mirror of the Hole as a feature repeats all its holes. File version 30.

The neighbours (none, one, forty, two points in one place, on the edge, a seat that breaks
the edge, rolled back, the sketch deleted, Undo and Redo) pass.

**The interface for the window.** `Document::sketch_add_point`, `sketch_remove_points`,
`sketch_hole_points`, `sketch_point_label`, `check_hole_sketch`, `hole_at_sketch_points`,
`hole_sketch`, `hole_positions_text` ("At the 4 points of Sketch 2"). In the engine:
`Solid::SketchHoles`.

**Cut.** More than 32 holes are built on the mesh engine only: the project's constant
`EXACT_GROUP_LIMIT = 32` (commit `1d42ca3`) caps the entries of one exact boolean. A person
then sees the triangle preview, marked "approximate: more than 32 hole entries", and mass
properties that read "about".

Changed under `app/src`: `finish/tests.rs` (the new field). Phase 2 must guard the places
that read `Kind::Hole { at }`.

For the architect's documents: N-080's mechanism (the Hole owns its sketch, as a Rib does;
file version 30).
