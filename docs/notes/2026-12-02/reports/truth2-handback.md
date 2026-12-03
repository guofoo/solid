# A wrong "about" volume, and a dimension that stores what it shows (N-086): first hand-back of branch `truth2` (2026-12-02, about 17:20)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/truth2-brief.md`.

**Can this be merged: Yes**, by the engineer (`7c4b9f6`, `7e8a820`; nothing under `vendor/`).
Sent back at about 17:20: the architect changed its own ruling on dimensions (below).

- **The cause of the wrong volume.** Makepad's mesh boolean (`csg_cad::difference`, platform
  code) fails when one tool is two closed shells that touch along a line, as two touching
  holes of one sketch are. It drops the plate's whole top and bottom faces (no triangle is
  left at y = +-3) and leaves an open shell that reads 8,972.479 mm3. The same two prisms cut
  one after another give 13,458.7. It most likely dates from v0.10.6 (`a0c70df`), when
  touching outlines first extruded; that was worked out from the code, not by building the
  old version.
- **Ruling 2.** The part is built from triangles with the right volume (13,458.7). An exact
  build is not possible: the kernel refuses two touching cuts made one after another. The
  repair (`crates/engine/src/mesh_boolean.rs`, `contact.rs::touching_groups`) splits
  touching outlines into groups that do not touch and applies the groups one after another.
  `crates/engine/tests/touching_tools.rs` covers every neighbour, with Up to Face, Hole
  cutters and a pattern; six of the nine failed or were wrong without the split. "Two
  outlines share a side" keeps its words. `crates/model/tests/touching_holes.rs` runs the
  document's path.
- **Ruling 3.** Every mesh cut, join, Hole and pattern is held to the volume its stock and
  its tools allow, within a slack of 1e-4. A result outside that fails with "could not be
  trusted". The check costs about 0.35 ms of CPU on a 145 ms build of a plate with a hundred
  holes, because it only adds up meshes the boolean already built.
- **Ruling 4, as first ruled.** The window writes three decimals (`show_number`). A dimension
  that comes from a click, or a distance to a support edge, stored `fields::as_shown`, and
  the sketch was solved to it. Typed lengths kept every digit; reference dimensions, rows
  and rings were unchanged; older files open unchanged.

Checks on a release build: 31 of 31 demo scripts; the whole suite, 1,617 passed, 0 failed;
the model's tests with the old solver beside the new, 476; `tools/gate/volumes.sh`, "32
bodies, all as recorded". No demo script changed.

**The architect's change of ruling 4.** Storing three decimals moves geometry by up to
0.0005 mm on a click and can disagree with geometry that other dimensions already fix (a
hypotenuse, a distance between sides that are already dimensioned). The fault was the
ruling's wording. N-086 now says: rounded to the model's smallest length, 0.000001 mm, which
removes the solver's noise and stays inside the solver's tolerance; the label shows three
decimals and the edit field the stored value in full. The engineer was asked to test four
over-determined cases on the branch as it stood, change the rounding, and merge `main`.

Not done: exact touching holes would need a change to the kernel.

## The second and third hand-backs (about 18:00 and 18:19), from the engineer's messages

**The four over-determined cases** were the same on `main`, on the three-decimal branch and
after the change: the hypotenuse, the opposite sides and the circle through three fixed
points are refused with "The driving dimension is redundant"; the distance that a relation
already fixes is added and stores the part's own value (60.0000001234); nothing moves. The
solver tests whether a dimension adds information before rounding matters, and where a
rounded value does not solve, the click is tried again with the measured value. The
architect's worry was unfounded; the four cases are tests in `app/src/fields/tests.rs`.

**Now:** a clicked dimension stores its measure rounded to 0.000001 mm or degree
(`fields::without_noise`); labels show three decimals; the Value field shows the stored
value in full (`full_number`), in the sketch panel and in a feature's dimension field.

**The merge round with `fixf`** (`14f2c48`): `combination` carries the cut or join's result,
its stock, and for each tool its list of pieces. The trust check runs on the boolean that
was built; the loose-piece notice lowers each copy as one whole tool, so a tool that was
split counts as one copy (`a_split_boss_is_one_copy_for_the_loose_piece_notice`). No test
of either side was deleted, weakened or ignored. Release build: 1,655 tests passed, 0
failed; 31 of 31 demo scripts; "32 bodies, all as recorded". Merged by the architect.
