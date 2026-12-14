# Review BD of `finishtie1` (Codex, gpt-6.3-astra, session 01a274c9), 2026-12-14 05:41 to 06:32, at `377ff282`

Saved by the architect from the reviewer's last message and its report file, unchanged. Its regression test, the part that shows it, its side-step tests and its summary of runs are kept in `review-bd-evidence/` (the part named `.solid.unchecked`).

## Last message

Not clean — `377ff282` names Line 1 instead of Line 7 across a notch.

[Report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/report.md) · [Failing test](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/bd_regression.rs) · [Reproduction part](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/head-reopen.solid)

**Branch regression.** A 7 mm Chamfer picks Lines 5, 7, 1, with widths 6, 5, 5 mm. Line 7 is the first tied pick. Reopening identical JSON names Line 7 on `d02ce85f` and Line 1 on the branch.

In `finish_width.rs:273–278`, `same_curve` gives disconnected collinear Lines 5 and 1 the same pick rank. The regression test passed on base and failed on head.

**Replay.** Saved order is Arc/top, top/Circle, bottom/Arc, bottom/Circle. Each pair shares a width. Edges and needs are bottom then top, in mm.

| Sketch edit | Edges | Width | Needs | Base → head |
|---|---|---|---|---|
| 1 d4→26 | 18/19 | 0.99999999999994327 | 2.99999999999999911 / 3.00000000000000089 | 19→19 |
| 3 d2→22 | 18/19 | 0.99999999999994316 | 3.00000000000000089 / 2.99999999999999911 | 18→19 |
| 2 d4→48 | 1/3 | 0.99999999999998523 | 3.00000000000000000 / 3.00000000000000000 | 1→3 |

Bottom-first picks named 18, 18, 1. Volumes and every other word matched.

**Put-back.** Engine failed both negative nudges in one test (17 s). `refgone` passed 31, failed one (469 s), exactly two of 96 cells different. Restored engine test passed.

**Side probes.** The 5 mm run-on beat 5.01 mm picked. At 2e-9 mm the narrower boss won, at 5e-10 mm the first pick won. Run-on steps 1 and 2 beat 3 and 4 respectively. Rim, middle and branching walks terminated with every member visited.

Ordinary Chamfer and every-edge plate messages matched. An every-edge annulus changed “face … wide” to “wall … high” on the same rim.

**Also on main.** Two disconnected collinear picks name Line 1 in either order. The changelog overpromises and the panel shows a count for multiple picks.

**Release passes** (count/seconds)

- Engine 460/328
- `refgone` 32 each/362, 390, 441, byte-identical tables
- `refsay` 1/23, `fillet_runs_on` 2/5, `lever_fillet` 17/146, `chamferend` 2/99
- `edge_edit` 53/222, volumes 39/83
- v0.12 and v0.34 demos 2/112

All requested probes ran. Skipped full model/app suites, other demos and manual UI.

Empty git status. No commits. Nothing of mine running.

## Report

Not clean — `377ff282` names Line 1 instead of Line 7 across a notch.

**BD, N-324.** A 7 mm Chamfer picks Lines 5, 7, 1 on an extruded plate. Their strips measure 6, 5, 5 mm. Line 7 comes first among the ties. Reopening identical JSON gives Line 7 on `d02ce85f` and Line 1 on this branch. [Regression](bd_regression.rs) passed on base (1 s), failed on head (2 s). [Part](head-reopen.solid) · [Trace](trace.log) · [Comparison](results.diff).

In `finish_width.rs:273–278`, `same_curve` gives disconnected collinear Lines 5 and 1 the same rank (0,0). Line 1 beats Line 7 (1,0) even with Line 1 wider by 5e-10 mm. Match actual picks first and restrict curve equivalence to that pick’s run.

**Also on main.** With only Lines 5 and 1 picked on a 2 mm plate, both builds say Line 1 in either order. The changelog overpromises here. The Edges panel shows a count for multiple picks (`refresh.rs:800–810`).

**[Replay](replay.log).** Saved order is Arc/top, top/Circle, bottom/Arc, bottom/Circle. Each pair shares a width. Picked edges and needs are bottom then top (mm).

| Sketch edit | Edges | Width | Needs | Base → head |
|---|---|---|---|---|
| 1 d4→26 | 18/19 Circle | 0.99999999999994327 | 2.99999999999999911 / 3.00000000000000089 | 19→19 |
| 3 d2→22 | 18/19 Circle | 0.99999999999994316 | 3.00000000000000089 / 2.99999999999999911 | 18→19 |
| 2 d4→48 | 1/3 Arc | 0.99999999999998523 | 3.00000000000000000 / 3.00000000000000000 | 1→3 |

[Bottom first](comparison.txt) changed only those names to 18,18,1. Volumes matched at 17 decimals. Old selector failed both negative nudges (1 test, 17 s) and refgone (31 passed, 1 failed, 469 s). Only Sketches 2 and 3 differed among 96 cells. Restored test passed (5 s).

**Side probes.** A 5 mm run-on beat 5.01 mm picked. The narrower boss won both orders at 2e-9 mm. The first pick won at 5e-10 mm. On an eight-edge loop, step 1 beat 3 (Line 4 from Arc 1, Line 2 from Arc 2). Step 2 beat 4. Breadth-first walks visited each member once and ended on rim, middle and branching cases.

Rectangular Chamfer messages matched for one and every edge. Every-edge annulus (radii 10/8, height 2) changed “face … wide” to “wall … high” on the same rim. Within tolerance, head prioritizes walls before ratio, reversing base precedence.

**[Release passes](summary.txt)** (count/seconds, serial, offline, four threads)  
Engine 460/328, refgone 32 each/362,390,441 ([identical tables](records.txt)), refsay 1/23, fillet_runs_on 2/5, lever_fillet 17/146, chamferend 2/99, edge_edit 53/222, [volumes](volumes.log) 39/83, [demos](demos.log) v0.12+v0.34 2/112.

All requested probes ran. Skipped full model/app suites, other demos and manual UI. Empty git status, no commits, no review processes left.
