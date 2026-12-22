# Review DD of `chamfersize1` round 8 (`f8adcb64`, on the trial `581b9b6e` against `main` `a74094ab`): the reviewer's report (Codex), 2026-12-22

Saved by the architect at 03:13, verbatim (a fresh Codex reviewer, sandbox on, 02:39 to 03:05).
Its tables and the saved parts of its two findings are in `review-dd-chamfersize1-evidence/`
beside this note; the rest is in the session's folder (`codex/review-dd/`).

---

Not clean

Review DD, round 8 of `chamfersize1`. Trial `581b9b6e` against `main` `a74094ab`, 2026-12-22. All evidence is beside `report.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dd/`.

## Findings

1. **A saved circular draft loses its Chamfer on the trial.** Open `main-Circle-1-true-0.9999.solid.unchecked`. The XY sketch is at (237, −145, 119) mm. Extrude a radius 12 circle by 8 with 36.86989764584402° draft, then chamfer the radius 6 top rim at 5.9994. Main builds exact at 1984.505675 mm³ under the old law. The trial says “The triangle model could not verify the 5.9994 mm chamfer.” The identical recipe at the origin builds exact at 1640.752203, matching the equal-distance hand figure.
   
   All three main saves fail on reopening at scales 0.6, 1 and 3.2. Of 36 follow-up rows, main builds all exact. The trial builds all 18 at the origin exact. Away, all three scales fail at fractions 0.9995, 0.9998, 0.9999 and 0.99999. At 0.999 two become approximate and one stays exact. All three stay exact at 0.997. These 12 failures include the three in the main table.
   
   The trace in `refusals-reviewS.log` says “The exact triangles do not form a closed, oriented surface.” The check in `exact/acceptance.rs` runs after conversion to f32. This is `Approximation::Triangles`, outside the three reasons that enter the chain at `mesh_engine.rs:622–624`. The plain preview then fails too. The trace does not distinguish which surface invariant failed. Keep the surface check and cover this path in the repair.

2. **Four short Sweeps leave two edges sharp without saying so.** Both builds do it. In `trial-Short-1-false-0.9999.solid.unchecked`, sweep the 20 to 23.38 wide trapezoid of height 2.6 through 3 mm, fillet the end at R2, then chamfer at 1.9998 from (0.5, 0, 10). The exact stock reports tangent run [3, 9, 11]. Link 4 retains 0/35 side samples, 3784/3784 arc samples and 33/33 end samples within 0.003 Size. At 1.99 link 3 cuts all three. At 1.9998 the trial mentions only the varying angle. The figure 154.629343 ± 23.308268 contains the full cut at about 143.966 mm³. This repeats at scales 0.6 and 1 in both places. The changelog warns about partial cuts, but the part's reason does not.

## Checks 1–8

1. **Replay** — `replay.tsv`. All 60 near-fit rows built on both trees, with every sampled edge cut and every trial figure covering the hand value. Two Lofts, three Sizes, five pick sets, origin and CU's turned placement at scale 2.3. Five took link 2 and 55 link 3. Both CU's save and my fresh main save at 1.95 gave 10812.599710 ± 94.573716 against 10806.085526 by section integration. Five Size 1 controls also passed.

2. **Two laws** — `laws.tsv` gives both routes, retained samples, values, doubts, rounded figures, steps and text for 240 rows. Eight stocks × three scales × two places × fractions 0.5, 0.85, 0.98, 0.995 and 0.9999. The trial gave 57 exact, 32 link 2, 100 link 3, 34 plain triangles and 17 failures. **Three failed where main built, four cut fewer edges than the reported run, zero trial figures missed the reference.** Four built where main failed. No link 2 or 3 left an edge sharp. The rectangular draft's 30 plain builds also leave the bottom sharp on both trees, but the approximate stock reports only the picked edge in its run. The tables count retained geometric edges separately. Zero rounded volumes mean “volume unavailable” in the display column.

3. **Allowance** — `hand.py`, `threshold.tsv`, `extra.tsv`, `swing.tsv`. I integrated sections normal to the run with the cylinder trace, curvature and end corrections, and used the triangle centroid's orbit for the circular draft and cylinder-to-cone Revolve. Main's rolling-ball values are comparisons under the old law. The largest shares of total shown doubt were **89.57% on link 2** at Size 1 and **88.05% on link 3** at Size 1.7 scaled by 3.2, both on the 30° Sweep. At 170° a 0.1 Size threshold mistakes the shallow bevel for an intact edge. At 0.0005 Size every built row cleared it. I also tested the short ends, a Fillet beside drafted walls, 35 more Sweeps at 20°–36° and 18 degree-17 spline cases with between-sample variation. The splines reached links 2 and 4 only. The 50% margin remains empirical.

4. **Take-outs** — each alone, restored and green. Panic lines follow.
   - T2 `a_cut_on_fewer_edges_than_its_run_is_not_the_runs_cut`, `mesh_engine.rs:1478` — “the stock is not cut”.
   - T4 `steep_loft_runs_are_cut_whole_and_held_at_size`, `chamfer_runs.rs:491` — “26 bad rows”, including “shows 1864.416834 +- 1.093193, the truth 1863.280524 outside”. The three tests matching `near_the_size` alone stayed green.
   - T8 `returning_trim_extrusion_from_probe_a_is_not_exact`, engine `chamfer_size.rs:1176` — “probe (a) expected post-blend rail refusal, got” the “built as before” sentence.
   - F1 `a_chamfer_as_before_refuses_an_edge_it_cannot_read`, facade `chamfer_size.rs:259` — “rim + seam err = blend::fillet_executive::p2: upstream status 1007”.
   - F2 `zero_normal_sample_keeps_target_and_unmeasured_face_is_refused`, `ops.rs:1267` — “a target read in part must say so”. Also `a_chamfer_as_before_refuses_an_edge_read_in_part`, `ops.rs:1202` — “blend::fillet_executive::p2: upstream status 1007”.

5. **Other refusals** — `curve10`, `curve0`, `curve-10` and `rail`, each saved as `.solid.unchecked` and reopened. Curved faces on the three cut cylinders gave trial link 2 at 40363.934 ± 93.238, 25051.747 ± 88.554 and 9757.712 ± 77.180. Main gave exact 40411.613, exact 25037.060 and approximate 9763.195. The hidden spline bump triggered the rail-size refusal, link 2 at 50944.000 ± 256.000 against main exact 50943.999998. No loss.

6. **Moved bodies** — `moves.tsv`. Singles, mirrors and three-copy patterns, straight and turned, at 0, 1e5 and 1e7 mm per axis, Sizes 1 and 1.99. All 36 trial figures held. Largest difference from the single multiplied by count was 0.010378 mm³ on the far Size 1 pattern, within 73.812069.

7. **Saved parts** — `parts.tsv`. All 1,348 tracked `.solid` files opened. 235 contain 249 Chamfers. Their 237 root bodies gave 181 exact and 56 failures on each tree. Including intermediate Chamfers, all 306 result lines matched byte for byte, 246 exact and 60 failures. The engineer's 237 counts bodies.

8. **Words** — At Size 2 the old wedge setbacks measured 3.464102 at 60° and 0.828427 at 135°. Both new exact setbacks measured 2. The direction in `CHAMFER_AS_BEFORE` is right. The saved-part examples reproduce 10873.374 and 10126.35 on main and “about 10900” and “about 10100” on trial. My trace-based hand values differ from the quoted hand estimates by about 0.002 mm³. The Still open warning about partial cuts holds. Both passages should qualify the rolling-ball fallback by its varying-angle gate. The measured Loft claim held in my replay. It cannot be extended to every stock.

## Runs and limits

`runs.tsv` gives every run's start from `date` in PST, exit, wall seconds, counts and test seconds. `commands` and the named logs accompany it. Release, offline, four build jobs and four test threads, one Cargo command at a time. My probes used one test thread and `build_within` with 120 CPU seconds. Restored engine 12/12, model 12/12, facade 16/16, verdict 6/6 and engine unit 1/1 passed. Both initial spline probes exited 101 on an import refusal. The reruns recorded five rejected imports per tree and continued. The first draft probe missed four arc selections. The denser rerun located the actual arc and completed all rows.

I did not run whole crates, the app, windows, demos, the volume gate, unchecked files as a corpus, or the engineer's full matrix. I did not repeat the architect's facade review, find a link 3 spline case, or prove the sampled-angle bound. Display text was checked through the calculation and source. No commit or branch change.

`git status --short` was empty in both `reviewS` and `reviewSm`.
