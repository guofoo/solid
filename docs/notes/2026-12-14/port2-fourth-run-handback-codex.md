# port2, the fourth run: the engineer's hand-back (Codex, gpt-6.3-astra, session 01a2748c), 2026-12-14 13:56 to 14:35, head `7cdb4aa5`

Saved by the architect from the engineer's last message and the fourth-run part of its report file, unchanged.

## Last message

**Fourth run passed at `7cdb4aa5`.** [Report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/port2/report.md>)

Merged `main` (`b96e0ba0`) without conflicts at `bf87c3cf`. Tests committed as `b30c5e5a`, changelog as `7cdb4aa5`. No production or record changes after merging.

**N-347.** `KEPT_FAULTS` now distinguishes `Step` and `Unavailable`. Only the cone shelled 0.3 at ×0.1 must round to zero and display “volume unavailable”. Removing its entry failed both tests on that cell, app in 59 seconds and engine in 2. All other seven readings passed, with no obsolete exceptions.

**Platform mesh.** Makepad’s `csg_graph` retains the same cavity grid. In `csg_sdf`, commit `f748b1293` replaced fixed 0.1 regularization with a Jacobi eigensolve and rank-dependent cutoff. The changed cavity vertices widen the measured wall-thickness spread. The three kept cones’ volume bounds increased 3.52×, 4.42× and 8.82×.

No as-tag rows moved. `finishtie1` changed two `link.solid` Fillet names from bottom to top as intended. The complete `refgone` output matched old-platform `main` byte for byte.

| Run | Passed | Seconds |
|---|---:|---:|
| Mass properties | 20 | 160 |
| Facet tables | 2 | 140 |
| Source guards | 34 | 150 |
| approx1 | 31 | 392 |
| Six model suites | 42 | 384 |
| Engine | 462 | 350 |
| solver_bits | 1 | 0 |
| Volumes | 39 | 300 |

Old-platform `refgone` reference test passed in 358 seconds.

Full model and app suites, facade, demos and comparison remain for review as requested. Both worktrees are clean. No windows started or jobs left running.

## Report (the fourth run)

## Fourth run

**All requested checks passed at `7cdb4aa593e21a0edc9f8535cdc509a9c58dd734`.** Merge `bf87c3cf` took main `b96e0ba0` without conflicts. Git combined recipe.rs and CHANGELOG.md automatically. Tests `b30c5e5a`, changelog `7cdb4aa5`. No production or record edits after merging.

N-347 gives each KEPT_FAULTS entry a Step or Unavailable. Only “a cone shelled 0.3, x0.1” must round to zero and read “volume unavailable”. Removing its entry failed the app (59 s) and engine (2 s) on those answers. All seven other changed readings passed. Only the full-size cone shelled 2 is listed among them, still at step 1,000.

**Mesh.** From Makepad 15cf31c3a to 57c69fb07, csg_graph kept the outer skin and the same cavity grid. In csg_sdf’s surface_mesh.rs, [f748b1293](fourth/surface_mesh.diff) replaced qef_vertex’s fixed 0.1 regularization with solve_cell_qef’s Jacobi eigensolve and a cutoff of 1e-8 times the trace. This moves cavity vertices along weakly constrained directions, increasing the spread of measured wall thicknesses. The three kept cones’ volume bounds widened 3.52×, 4.42× and 8.82× respectively.

No as-tag rows moved. N-324’s finishtie1 changed two link.solid Fillet names from bottom to top (Sketch 2 dimension 4 to 48, Sketch 3 dimension 2 to 22). The complete refgone output matched old-platform main byte for byte (one reference test, 358 s).

[Passes / seconds](fourth/times), serial release offline, four threads. Mass properties 20/160, facet_table 2/140 (162 cells), guards 34/150, approx1 31/392, six model suites 42/384, engine 462/350, solver_bits 1/0, volumes 39/300 as recorded.

Left full model and app, facade, demos and comparison to review. Both worktrees clean. No windows started or jobs left.
