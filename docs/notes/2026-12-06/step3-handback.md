# `step3`: first hand-back (in hand by 11:32): No, with the cause shown and a ruling asked

From the engineer of `step3` (worktree `.worktrees/v019`, branch `step3`, started 09:19
from `step3-brief.md`).

**Can this be merged: No.** The change fixes the link and the lever, but it breaks one
kernel test and 1400 cells of kernel2's table. A third route needs your ruling.

**Commits (branch `step3`):**
- `9fda9f8d` and `58f07cb6`: `vendor/csg_brep` only.
- `cd744821`: facade tests.
- `19420b43`: model test.
- No changelog commit, because the answer is No.

**Cause.** The survey named the wrong routine. Edge #957 comes from the fillet's side cut
in `calc_rail_int_extended_edgeuse` (`fillet_geom/p4.rs:1574/1581`), not from
`CalcFilletIntSideFace`. It is fitted by `flush_curve` to TOL_FACTOR × 1e-5 = 4e-5. The
worst point, 2.283e-5, is on a tested span (span 4 of 78; 40 kept after trimming), not on
a snapped or merged span.

**Change:**
- The side cut is fitted to `approx_tol_3d` (p4, p5).
- `flush_curve` measures every span after the fit and splits any span off tolerance (p2).

**Table** (664 cells):
- 662 build.
- 2 are refused: "Fillet Merge Failure: Result Is Not A Closed Manifold Solid".
- 70 volumes moved by up to 6.32e-9 relative, each toward its hand figure.
- With the change out: 605 cells fail, on 1209 edges.
- Largest distance from a face: table 4.351e-5 → 4.964e-6; link 2.283e-5 → 4.311e-6;
  lever 1.31e-5 → 2.733e-6.

**Cost:**
- Table: 108339 → 177571 marched points; 103855 → 173725 spans.
- `volumes.sh` fillet parts: unchanged, 4088 points and 4003 spans.
- `volumes.sh` CPU: 307.7 → 297.8 s.

**Read back:**
- Link: 58163.491247978 written, 58163.491229394 read.
- Lever: 31751.726379148 written, 31751.726383773 read.

**Regressions, both from the side-cut tolerance:**
1. **Kernel lib:** 2589 passed before; 2588 passed and 1 failed after. The failing test is
   `ball_fit_tests::a_ball_that_does_not_fit_is_no_room_before_the_corners`: r3.1 now gives
   VertexProblem (3) instead of NoRoom.
2. **Facade:** 34 passed and 1 failed. `kernel_tangent_end` has 1402 of 4032 cells wrong:
   - 1400 now carry a CurveCusp finding: the radius of curvature is 4.56e-5 at the trimmed
     end, where the cut runs through the tangent point (it was 3.7e-4 before).
   - The other 2 listed cells are now valid.
   - The likely fix is to refit the last span so it ends at that tangent point.

**Step to the side:**
- Chamfer edges were 6.5–9.1e-6 off the cone; now 1.1–1.5e-6.
- **Needs your ruling:** a fillet along a cylinder cut by a 30° plane is 2.95e-5 / 3.72e-5
  off the cylinder, before and after. It goes through another TOL_FACTOR route; I did not
  widen the change.
- Kept faults 2 (2.48e-6) and 3 (1.30e-6 / 3.59e-6) are unchanged and stay ignored.
- The clamp files were kernel1's chamfer fault; it is already repaired on main.

**Volumes table:** 39 bodies, all as recorded, before and after.

**Not run:** the engine, model and app suites, and `demos.sh`, skipped because the answer
is No. The STEP known problem stays in the changelog.

Logs are in the scratchpad under `step3/`.

## The architect's reading of the two kernel commits (11:32 to 11:33; N-085) and the ruling (N-138)

Read by me: `9fda9f8d` (`fillet_geom/p4.rs` +15, `p5.rs` +3) and `58f07cb6`
(`surface_intersector/p2.rs` +131).

- `58f07cb6` is the right mechanism and is general: after the trace, each span of the
  curve is measured against both surfaces at 12 interior parameters by the trace's own
  span test, the merged end gets its point back when it is off, and a span off the
  tolerance is split at a middle point refined onto the intersection (never moved, never
  taken from another branch: a middle not between its ends is refused and the span stays).
  It adds points on the curve; it moves no end.
- `9fda9f8d` reaches the tolerance the wrong way: it hands the tighter tolerance to the
  intersector itself, so the **trace** runs at 5e-6 instead of 4e-5. The trace's
  tolerance is not only the accuracy of a fit: it decides where the march steps, how an
  end at a tangent point is met and what the fillet's checks see. That is where both
  regressions come from: a refusal that changes its kind (NoRoom to VertexProblem: the
  designer's words would change), and a curve that turns ten times tighter at a tangent
  end.
- **The ruling (N-138): the trace is not changed; the fit is refined after it.** The
  intersector keeps the tolerance upstream gives it for the march, the ends and every
  decision. The step `58f07cb6` added measures against the kernel's approximation
  tolerance (`Tolerances::approx_tol_3d`, or the trace's own where that is tighter),
  whoever the caller. So every fitted intersection curve is within the kernel's
  tolerance of both its surfaces, and no decision the kernel makes today moves.
