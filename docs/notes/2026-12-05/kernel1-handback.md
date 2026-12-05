# kernel1: the hand-back (fault 1 repaired; faults 2 to 5 as stage 0), and the architect's review of the kernel commit

By a Claude engineer (Opus), 01:23 to 03:16 on 2026-12-05. The brief is
`kernel1-brief.md`. The architect's record of the engineer's message.

**Can this be merged: Yes.** Fault 1 is repaired in the kernel. Its table holds every cell, and nothing in the app moved: 39 of 39 bodies are as recorded in the volumes table before and after, and no line moved. Faults 2 to 5 are handed back as stage 0. Branch `kernel1` is at `1a534f7c` in `.worktrees/v016`, with main merged and every target built.

**Stage 0**

| Fault | Smallest case | Cause | Live? | STEP | Repaired |
|---|---|---|---|---|---|
| 1 | Circle r10 extruded 10, mirrored or half-turned by scale: 3141.590512 for 3141.592654. Primitive cylinder area -1.07e-4. | `brep/p5.rs` `transform_in` sends any negative scale through `turn_to_nurbs`, which refits every face's trims | Latent: `placed()` turns the scale, Mirror uses mirror | Every face a B-spline surface | Yes |
| 2 | Cylinder r10x40 less drill r2: +2.89e-4 along z, +4.4e-8 along x, +1.45e-4 at 45 degrees | Intersection fitted to half the B-rep tolerance (5e-6), `boolean/merge/p2.rs:196-200` | Live: Hole across a round face, patterns | `cap.solid` B-spline 2.26e-6 mm off; `knob2` 1.6e-6. Wrong part. | No |
| 3 | Frustum less half-space x>3 / x>6: -1.93e-4 / -1.77e-4 | Same fit; a plane through a cone is not made a hyperbola | Live: chamfer cut by a slit | Clamp: single cubic, 7.4e-8 mm off (under 1e-6) | No |
| 4 | Same bore: x 4e-8, z 2.9e-4 | `face/p2.rs:1956` integrates z n_z, which weights fault 2's trim miss by direction | Live | None of its own | No |
| 5 | Block 30x200x30, bores r5 at offset d: d<=1e-4 gives 7 faces at the seed's volume (0.2 mm3 off at 1e-4). Plate r50: 9 faces, still the seed's volume (+10 at 1e-4, +1.0 at 1e-5) | Threshold between 1e-3 and 1e-4. Absolute: the tolerance is 1e-5 on both sizes. Suspected line, not confirmed: `topology_intersector/p3.rs:872` (10x(approx+tol)=1.5e-4) | Live: Linear Pattern | (none) | No. Silent wrong body. |

**Kernel commit:** `54dde74b`. A scale of one size with signs becomes a mirror in a coordinate plane plus a half turn in the placement. A scale that differs by axis is refused in words. A changelog commit follows separately.

**Kernel tests:** `topology::brep` 131 before, 131 after. Facade 22 before, 24 after (+2 new, 3 ignored). The worker-timeout test is skipped in both: it waits the full 900 s and passed alone.

**Fault 1 table** (7 kinds x 10 transforms x volume, area, centre and kernel geometry): 49 cells wrong before, 0 after. A mirror's lines turn into exact B-splines and a torus into a surface of revolution, as the Mirror feature already does. Not STEP-exported: the app cannot make such a body today.

**With the repair taken out:** 30 cells and the -2 scale test fail. Without the refusal, 7 (1,2,1) cells fail.

**Other checks:** engine, model and app tests 2,038 passed, 0 failed. Demos 34 of 34. No demo or test expectation changed.

**Left:** faults 2 to 5. The steers in `recipe.rs` are no longer needed for exactness.

## The architect's review of the kernel commit `54dde74b` (decision N-085; 03:19)

Read whole: 43 lines in `vendor/csg_brep/src/topology/brep/p5.rs`, 7 in
`vendor/csg_brep_model/src/ops.rs`, and the test `vendor/csg_brep_model/tests/kernel_faults.rs`
(277 lines); the commit touches nothing else.

- **What it does, checked by hand.** `transform_in` applies the scale to a point and then
  the placement. For a scale of one size with signs, the new block mirrors the body in
  the coordinate plane of the first negative axis when the count of negative axes is odd
  (`Axis2Placement::new(ZERO, Y, Z)` for x, `(Z, X)` for y, `(X, Y)` for z: the kernel's
  mirror is about the placement's XY plane, whose normal is then the axis meant), and
  folds the two or no axes left into the placement by negating its x and y axes as
  flagged; its z is then x cross y, which is negated exactly when one of the two is,
  as an even count requires. It calls itself once with the positive size, where no axis
  is negative, so it ends. The identity and a positive scale take the path they took.
- **What changes for a caller.** A body with a curve or a surface of a kind the kernel's
  mirror does not have now gets the mirror's error where it was built off as B-splines
  before: refused, not wrong, which is the ruling. The facade's `ops::scale` refuses a
  scale that differs by axis, in words.
- **Who reaches it.** Nobody in the app today: the engine's `placed()` gives the kernel
  no scale but one (it turns a half turn itself and refuses the rest), and the facade
  calls `ops::scale` from one place, only for a scale other than one
  (`engine.rs:1274`). So no body the app builds takes the new path.
- **The kernel's tests** (the engineer's logs, read): `topology::brep`, 131 passed
  before and after, the same names. The facade's: the same names and six new ones, two
  run and three ignored with the faults they wait for.
- **The table of volumes** (the engineer's two runs, read): 39 bodies compared and all
  as recorded, before and after; `tools/gate/volumes.txt` is not changed by the branch.
  The one line that differs between the two outputs is in the list of bodies that
  needed more than 5 s of CPU.
- **To correct in the next kernel commit**: the comment above `ops::scale` still says
  "uniform or not".
- **Accepted.** It merges with the architect's check of the merged tree, when a place
  is free for that check; the engineer goes on with the faults that are live.

## The architect's reading of stage 0

- **Fault 1 was the one plain bug of the four, and it was latent.** The engine's steer
  had covered every route.
- **Faults 2 and 3 are the kernel working at its stated tolerance** (1e-5 mm, fitted to
  half of it): a curve where two round faces meet has no closed form and is fitted in
  every kernel; SolidWorks' own works to the same 1e-5 mm. My brief called anything
  over 1e-6 mm in a file "a wrong part": that line was mine and was too strict; 2.3e-6
  mm is inside the tolerance the file itself states. What these two cost is the VOLUME
  (up to 2.9e-4 mm3), because the kernel's integral runs over the fitted curve; that is
  what the engine's measure corrects, and it is the right place: fault 4 is that
  integral, and the window stops writing it when `measure` merges.
- **Fault 5 is a real one and is live**: a cut within 1.5e-4 mm of an existing face,
  ten times the kernel's own tolerance, is dropped without a word. The app now says so
  in two places (`holes6`: the copy is not built and is said; `measure`: the bound
  takes the sliver), but the kernel should not return the wrong body silently. It goes
  back to the engineer first.
