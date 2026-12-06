# `step3`: hand-back of round 3 (in hand by 15:26)

From the engineer of `step3` (worktree `.worktrees/v019`, branch `step3`), round 3 under
decision N-141.

**Can this be merged: No.** I have not run the app crate or tools/gate/demos.sh: the time
ran out at 15:25. Everything else in N-141 is done, and the figures follow.

**Commits:**
- af7d8e57: removes the stray Cargo.lock.
- 17d8a7da: the kernel switch. `SurfaceIntersector::fit_to_trace_tolerance` is set at one
  call only, `CalcFilletIntSideFace` (fillet_geom/p5.rs). That function is reached from
  calc_corner_edge_geom; I first had it at p3.rs:806, but the backtrace showed the seam
  comes through p5.rs.
- d53f19a4: fault 7, ignored, fails today.
- 370a831d: the table.
- 5f3ef583: volumes.
- 71bf1e14: changelog.

The merge of main had no conflicts.

**The gate (item 3):**
- On the seam as fitted, 1 of 9 sections solves (j=0, fits false); on the refined seam, 0
  of 9.
- A section it cannot solve is skipped: `if !ops.point_on_plane_solve(..)? { continue; }`.
- Fault 7's seam lies 1.975e-5 mm off its rounds. The test cannot reach the switch, so it
  records the figure.

**Distances (item 4), over the 664 cells:**
- Corner side-face cuts: largest 2.525e-5, the same on main.
- Edges over 1e-5: 18 (main 1206). All 18 are those cuts, in 9 cells: boss 10 on the
  slanted wall R1–R3, boss 10 on the round wall R1–R3, boss 15 on the round wall R1–R3.
- Every other edge: largest 4.511e-6 (main 4.351e-5).

**Nothing moved (item 5):**
- Kernel: 2589 passed, same names; ball_fit passes.
- Facade: 35 passed, 9 ignored; tangent_end passed against its main-recorded list
  (pass/fail only; cell figures not printed).
- Table: 661 built (as main), largest volume move +6.96e-9. Slanted boss 15 R1 and R2 are
  refused again, as on main; in round 2 they had built through the CalcFilletIntSideFace
  refinement.
- Engine and model: 1262 passed, 0 failed. designer_steps passes.

**Volumes (item 6):** 3 lines moved by -4.5e-11, with the same faces, edges and area, and
were re-recorded. The points went to boolean curves at 5e-6, not to fillet curves: 1 per
knob ridge and 2 in the hole's ring.

**Cost (item 7):**
- Table CPU: 892 s (main kernel 778 s).
- volumes.sh: 252.9 s (round 2: 303.2 s).
- The link: main writes no file ("Left out Part 1 ... face #1346"). The branch writes
  184632 bytes: 28 fitted edges, 468 spans, 4.255e-6 off. I have no spans figure on main,
  because main writes nothing.
- The lever: 77008 bytes, 4.510e-6 off.

**Changelog (item 9):**
- The v0.34.2 STEP known problem is narrowed, not removed: the 9 cells exceed 1e-5.
- Whether the read-back leaves out a part with such a corner, or the slanted-cylinder
  fillet (3.72e-5), was not tried; the changelog says so.

**Not run:** the app crate, demos.sh.

## Answered at 15:26

Go on and run the two that are owed (the app's whole crate on `71bf1e14`, then every
demo), one at a time, and hand back with their counts; nothing else changes on the branch.
Two lines asked beside them: what a designer meets at Export STEP for a part with one of
the 18 corner cuts, as far as the code says; the words with which slanted boss 15 at R1
and R2 is refused. Meanwhile I read the kernel's three commits myself (N-085).
