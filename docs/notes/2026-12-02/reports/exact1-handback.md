# A part that can be exact stays exact (N-081): hand-back of branch `exact1`, and the architect's review of its facade change (2026-12-02, about 15:54)

By a Claude engineer (Opus). The first part is the architect's record of the engineer's
report, which was delivered as a message; the engineer's own note on the facade change is
copied below it; the last part is the architect's review (decision N-085).

**Can this be merged: Yes.** Branch `exact1`, head `8bff834`, with `main` merged in.

## The causes and the repairs

- **F1, an edited profile.** After the dimension edit, the solver left the ends of the arc
  over the bore about 1e-12 mm below its centre's height, so the start angle came out as
  -180 degrees where it had been +180. The facade then gave the clockwise half circle an end
  angle of -360.0000000001 degrees, and the kernel refused it ("start angle outside
  [-360, 360]"). A freshly drawn arc from 170 to 370 degrees was refused the same way.
  Repair, in the facade's `arc()`: an arc with an end outside [-360, 360] is moved by one
  whole turn. It is the same curve, and an arc already in range is not touched.
- **F2, a Revolve on its axis.** The knob's last point sat 2e-9 mm off the axis: a length
  dimension had been stored as 19.999999998 and disagreed with a vertical relation, so the
  edge along the axis became a hairline cone that the kernel could not close; a hair on the
  other side made the profile count as crossing the axis. Repair, in the engine
  (`crates/engine/src/sketch/revolve.rs`): a projected radius within SMALLEST_LENGTH
  (1e-6 mm) is put exactly on the axis.

## The rulings (tests in `crates/model/tests/exact_profiles.rs`, nine, each against a formula)

1. The pillow block is exact: base 160, 217,580.197, the whole part 215,555.398 (by hand
   191,555.398 + 24,000); boss at 60, 222,167.666; the base at every 10 mm from 100 to 200,
   centred and off centre; the boss from 45 to 80; after Undo, Redo and reopen;
   `samples/plate.solid` (file version 9) resized; a slot, a trimmed keyhole and a filleted
   plate, each resized through a dimension. The tests fail without the repair.
2. The causes were found in a test before any change. No acceptance check was loosened.
3. The knob is 25,564.710, exact. One step, three steps, a taper, a cone's tip, a ball and a
   fillet arc are exact at 360, 180 and 90 degrees, with the point on the axis exact or up
   to 9e-7 off it. A profile that crosses the axis is still refused in words.
4. The knob's Fillet R4 gives 25,152.504 and the Hole takes 90 pi more. The pillow block's
   Fillet, slots, Mirrors and Chamfers build at 160 and at 60. `solid --export-step`, read
   back by the independent reader: 215,555.398, 222,167.666 and 25,564.710.
5. Still approximate, with its reason shown: half a pointed cone (180 degrees), where the
   kernel's triangles leave a sliver of no area at the tip. A centred base of 100 fails
   Sketch 3, because the slots then run past the base's ends. Both are in the changelog.

Checks: the facade's tests 6 and 12 before, 7 and 12 after; all thirty demo scripts; the
whole suite, 1,570 passed, 0 failed; the tester's steps on the hidden window, 215,555.398
with no failed rows.

## The architect's review of the facade change (N-085)

- **What was read:** the whole of commit `9f0be02`, which changes only
  `vendor/csg_brep_model/src/profile.rs` (45 lines added, 1 changed); `vendor/csg_brep` is
  not touched on the branch. The engine's change to `revolve.rs` was read as well.
- **The arithmetic, checked case by case.** The start angle lies in (-180, 180] and the end
  at most one turn from it. Counter-clockwise: `hi > 360` needs a start above 0, so one
  turn down leaves `lo` in (-360, -180] and `hi` in (0, 180]. Clockwise: `lo < -360`
  needs a start below 0, so one turn up leaves `lo` in (-180, 0) and `hi` in (180, 360).
  The two cases cannot both apply. An arc within the range takes neither branch, so no body
  that was exact before can change.
- **If it were wrong,** the kernel would refuse the arc as it did before, and the body
  would be shown as "about": the change cannot make a wrong body exact, and it changes no
  acceptance check.
- **The table of volumes.** `main` against the branch: five lines differ, each from
  approximate or failed to exact (the two revolved knobs, 25,564.710219; the three resized
  pillow blocks, 215,555.397848 twice and 222,167.666257); no line of a body that was exact
  differs. The architect ran `tools/gate/volumes.sh` on the branch itself: it exits 0, so
  the table the engineer wrote is what the build gives. The table on the branch is accepted.
- **Verdict:** accepted and merged.
- **Left for later:** a dimension made from the geometry can be stored with the solver's
  noise (19.999999998 for a length shown as 20). The repair treats the consequence. A
  dimension should store the value it shows.

## The engineer's note on the facade change

# Kernel and facade changes on branch exact1 (decision N-085)

One commit touches the kernel side, and nothing else:

## 9f0be02 Facade: an arc that starts a hair past its half turn is still an arc

- Files: `vendor/csg_brep_model/src/profile.rs` only (the function `arc`, and a unit test
  module at the end of the file). `vendor/csg_brep` is not touched.
- Before: every sketch arc (three-point, radius, tangent, path fillet) became a kernel
  circle segment from angle `lo` to `hi` in degrees. The facade measured the start with
  `atan2`, so within (-180, 180], and the end up to one full turn past it, so within
  (-540, 540). The kernel's `BSplineCurve::create_circle_segment` refuses an angle outside
  [-360, 360] ("start angle outside [-360, 360]"). A clockwise half circle whose start lies
  1e-12 mm below its centre (start -180 + 2e-12, end -360 - 2e-12) was refused, and so was
  a freshly drawn arc of more than half a turn starting near ±180 degrees (170 to 370).
  The extrusion then fell back to the triangle engine ("approximate: the exact kernel
  could not verify this shape").
- Now: when `hi > 360`, both angles are moved one turn down; when `lo < -360`, one turn up.
  The sweep `hi - lo` is below 360 by construction, so both then lie within the range.
  It is the same circle, centre, radius, start point, end point and direction. An arc
  already within the range is not touched at all, so no body that was exact before can
  change its numbers.
- Why not outside the kernel: the engine hands the facade a correct arc (three points
  that agree to 1e-12); the wrong angle range is computed inside the facade from those
  points, for freshly drawn arcs as well as for edited ones, so any repair in the engine
  would have to predict and avoid the facade's own `atan2` branch.
- Acceptance checks it bears on: none is changed. It decides only whether an arc can be
  built at all; the body built from it goes through every check of the exact path
  (closed oriented triangles, volume against triangles, bounds, mass properties) as
  before.
- Tests of the facade (`CARGO_BUILD_JOBS=5 cargo test --release --offline -p
  makepad-csg-brep-model -- --test-threads=1`):
  - before: unit tests 6 passed, `tests/corpus.rs` 12 passed, 0 failed.
  - after: unit tests 7 passed (the new
    `profile::tests::an_arc_that_starts_a_hair_past_its_half_turn_is_still_an_arc`),
    `tests/corpus.rs` 12 passed, 0 failed.
  - The new test fails without the change ("start angle outside [-360, 360]") and passes
    with it; it checks start, middle and end of four arcs (two pillow-bore half circles
    with ends a hair below or above the centre, two freshly drawn 200-degree arcs from
    ±170 degrees).

F2 (the Revolve on its axis) is repaired in the engine (`crates/engine/src/sketch/revolve.rs`,
commit c51efc5), not in the kernel.

## The table of volumes (tools/gate/volumes.sh), after merging main at 57418ee

Against main's table, 5 recorded lines differ, every one from approximate or failed to exact;
no body that was exact changed a number:

- tools/gate/parts/knob-revolve-approx.solid and knob.solid, Revolve 1: approximate, about
  25532.274838, now exact 25564.710219 mm3 (by hand pi (12.5^2 x 6 + 20^2 x 18) = 25564.710).
  This is the engine's F2 repair (c51efc5), not the facade.
- tools/gate/parts/pillow-160-approx.solid and pillow.solid, Chamfer 1: failed ("could not
  verify Extrude 1 edge"), now exact 215555.397848 mm3 (by hand 191555.398 + 40 x 12 x 50).
- tools/gate/parts/pillow-h60-approx.solid, Chamfer 1: failed, now exact 222167.666257 mm3
  (by hand 222167.67 from the tester's steps).

The table is rewritten in its own commit 8bff834 (SOLID_VOLUMES_WRITE=1).
