# `step3`: hand-back of round 2 (in hand by 12:37): No, one kernel test, a ruling asked

From the engineer of `step3` (worktree `.worktrees/v019`), after decision N-138.

**Can this be merged: No.** One kernel test still fails: with only the fit refined, a
decision moved, and I stopped there for your ruling.

**Commits:**
- `ff4c7893` reverts the side cut's trace tolerance.
- `244eb4b8` holds each measured span to 0.9 × min(approx_tol_3d, the trace's own
  tolerance). The 0.9 is a margin I added: at exactly 5e-6, 84 cells bulged to 5.015e-6
  between the 12 measured points.
- Both are `vendor/csg_brep` only. `ea5c964b` is the facade test.

**What moved: `ball_fit_tests::a_ball_that_does_not_fit_is_no_room_before_the_corners`.**
- The kernel's own tests are 2588 passed and 1 failed, same 2589 names. The failing test
  now gives VertexProblem (3) instead of NoRoom.
- The test's setup fillets (r5, then r3) make a seam edge through two-point intersection
  in `calc_corner_edge_geom`. The step adds 8 points to it, on top of the trace's 11.
- The r3.1 ball-fit gate then fails to solve all 9 sections on that seam, so it passes
  and the corners fail.
- On main, section 0, at (59.98156, 39.42285, 17.33200), solves and finds the ball does
  not fit. On the branch that point is (59.98158, 39.42289, 17.33195) and the solve
  fails.
- The refusal stays; only its kind changes. I have not touched the gate.

**Evidence:**
- **The trace:** the link's 20 traced curves are the same as on main: 498 points at the
  same places (0 difference). The step adds 564, and the side cut goes from 79 points to
  184.
- **kernel_tangent_end:** all 4032 cells as on main, no CurveCusp.
- **The table (664 cells):**
  - 663 build; the largest distance is 4.511e-6 and the largest volume move is +6.96e-9
    relative.
  - The slanted boss-15 cells: main refuses R1, R2 and R3, all "Fillet Merge Failure:
    Result Is Not A Closed Manifold Solid". Now R1 and R2 build to their hand figures,
    and only R3 is refused, as the list expects.
- **Read back:** the link writes 58163.491290413 and reads 58163.491327216; its edges are
  now 4.255e-6 off (2.283e-5 on main). The lever writes 31751.726372945 and reads
  31751.726389431.
- **Cost:** the table traces 108339 points before and after; the step adds 128642, and
  spans go 103855 → 232497. The fillet parts of volumes.sh trace 4088 points before and
  after; the step adds 22, and spans go 4003 → 4025.

**Volumes.sh:** 303.2 s of CPU. 3 of 39 bodies changed by -4.5e-11 relative (the knobs,
where the step added points); faces, edges and area are the same.
- knob-hole-timeout: 21954.234547 → 21954.234546.
- knob2 ×2: 22036.265483 → 22036.265482.
- I did not rewrite the table.

**Second route:** the fillet along the cylinder cut by the 30° plane is not repaired
(2.95e-5 / 3.72e-5).
- Its fitter is `FilletIntersector::flush_curve` (`blend/fillet_intersector.rs:1514`),
  called from the fillet solver's march (:2060).
- It builds the centre line, the rails and the fillet surface at the solver's tolerance
  (4e-5).
- It belongs in the changelog as a known problem; that is not written.

**Step to the side:** chamfer edges are now 0.7–1.8e-6 off. Kept faults 2 and 3 are
unchanged.

**Not run:** the whole facade crate, the engine, model and app suites, and demos. No
changelog piece. The STEP known problem stays.

## The architect's reading of the two new kernel commits (12:37; N-085) and the ruling (N-141)

Read by me: `ff4c7893` (`fillet_geom/p4.rs`, `p5.rs`: the side cut hands the
intersector upstream's tolerance again; `side_cut_tol` is gone) and `244eb4b8`
(`surface_intersector/p2.rs` +11 −2: the step's tolerance is 0.9 × the smaller of the
kernel's approximation tolerance and the trace's own).

- **`244eb4b8` also adds `vendor/csg_brep/Cargo.lock`, 430 lines**, a file cargo wrote
  when the kernel's tests were run from inside that folder. It is not on `main`, it
  names no registry source, and it is no part of a kernel change: it comes out in a
  commit of its own.
- The 0.9 is accepted as what it says it is: the step measures at 12 points, and the
  curve between them may bulge; the table measures apart from the step and is the proof.
- **The test that moved shows a weakness of the gate, not of the fit.** The seam is
  nearer its faces than on `main`; the gate that reads it solves its first section on `main`
  and none of its nine on the refined seam, and a section it cannot solve counts as
  fitting. How many of the nine solve on `main` the hand-back does not say: asked. If
  it is the one, the gate's answer on `main` hangs on one solve. That is not repaired in
  this piece.
- **The ruling (N-141):** the step holds every fitted intersection curve to the kernel's
  tolerance, as round 2 built it, **but for the one seam the gate reads** (the two-point
  intersection of `calc_corner_edge_geom`), which is held to its trace's own tolerance
  by one named switch that one caller sets. The gate's weakness is kept as fault 7,
  ignored, with its numbers. No expectation of any test changes. The three lines of the
  volumes table that move in their last digit are recorded again in a commit of their
  own, each with its reason.
