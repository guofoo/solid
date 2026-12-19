# Review CB, second read of chamfersize1 on the trial `59d142ac`: the Codex reviewer's report

Handed back on 2026-12-19 at 06:34 (started 05:57); saved here at once. Kept as it came. Its files are under `r3/` in the reviewer's folder; the small ones are in `review-cb-chamfersize1-read2-evidence/` beside this note.

---

Not clean — on a filleted cube the trial replaces main’s correct 7,794.235 mm³ with about 7,937 mm³, and an imported curved wall still passes as exact with a 2.010765 mm rail at Size 2.

# Review CB, second read

I compared private archives of `59d142ac` and its first parent `9510e756` (main). I found no lost edits or changed feature data. The three original reproducers no longer get a wrong exact Chamfer. The wider equal-distance claim still fails. Files below are under `r3/` beside this report. Lengths are mm and volumes mm³.

## Findings

**1. New wrong part and number after a Fillet.** In `fil3_3.solid` make a cube [0,20]³, Fillet (10,0,20) at R=3, then Chamfer (20,10,20) at Size 3. Main follows the tangent chain for 38.712 mm over three edges. Its save opens on the trial with “Opened fil3_3.solid”, no star. Select Chamfer 1. Properties says “about 7937 mm3”, that the extent around tangent edges is unknown, and “The exact kernel reports that an exact chamfer could not keep the requested size along both faces.”

For Size = R the stock is 8000−20R²(1−π/4). Remove R²(20−R) on the two straights plus πR³/6 on the quarter round. The correct result is 7794.234502. The trial actually builds 7794.234502 before verification. Four measured rails are at 3. The inner arc has shrunk to a point, and the third target gets neither rail in the verifier. `ops.rs` rejects the entire result. The replacement mesh retains (20,20,20), which should be cut back to (17,20,20) and (20,20,17). Its volume is 7937.406228, corrected to 7937.495338 with estimated error 0.089110. See `slots.log`, `why.log` and `tr/fil3_3.pts`.

At R=Size=1 main gives the correct 7976.184 and trial about 7993.2. At 2 both give about 7972.6 against 7906.643, with main already failing its triangle check. All nine tested cases with Size below R stayed exact. The refusal alone is conservative. The replacement part is wrong.

**2. A midpoint misses curvature across the bevel.** Both builds write exact 19960 in `ac0.05.solid`. Extrude 0≤x≤10+δ(y), 0≤y≤100 through 20 in Z as STEP. On the cubic wall use Greville y coordinates, clamped ends, interior knots .1,.3,.5,.7,.9 mm and x offsets −2/35 and +.05 on zero-based poles 3 and 4. Pick (10,0,10), Size 2. The offsets integrate to zero. The kernel retained x=10.023809524 at y=.5. At y=0,1,2 it sees x=10. Both 33-point checks give 2 and zero midpoint gap.

The flat rail is at 2. Integrating √(1+δ′²) to y=2 gives 2.010765193 on the wall. The correct endpoint is y=1.989234807, past the entire bump. The remaining volume is 20000−20×1.989234807 = 19960.215304. This is an inherited wrong exact that the new check certifies. See `alias.log`, `fig.py` and `math.log`.

**3. Triangle error can exceed the written precision.** For the cylinder below at h=5, Size 8, the correct volume is 31694.235587. Main was already wrong at exact 31329.515. Trial says about 31890, from 31893.042035 with estimated error 1.956506. The cylinder-side endpoint projects to 6.9193 around the circle. Over h=−15,−10,−5,0,5,10,15 and Size 1,2,4,6,8, all 35 trial builds were approximate, 20 missed the estimate’s error bound and 13 missed by more than half the displayed step. Ten of the 13 already used triangles on main. The other three were wrong exact there. See `inventory.py` and `tr-docs.log`.

## 1. Original findings

- **Cylinder.** Keep x≤h on a Y cylinder R=20, length 40. Pick (h,0,r), r=√(400−h²). With t=Size/20 the hand volume is 40[400(π/2+asin(h/20))+hr−(Size(h(1−cos t)+r sin t)+400(t−sin t))/2]. The original 2.131/2.345 pair was round 2. Main gave 40411.613 exact at h=10, about 9800 at −10 and 25037.060 exact at 0. Trial gives the straight-across-the-bevel refusal for all three. I measured the plane distance and projected the mesh junction radially onto the cylinder for the arc.

| h, Size 2 | Plane / arc | Hand | Raw mesh | Properties |
|---|---|---:|---:|---:|
| 10 | 2 / 1.9691 | 40366.027 | 40325.147 | about 40370 |
| −10 | 2 / 1.9897 | 9758.457 | 9738.337 | about 9800 |
| 0 | 2 / 1.9816 | 25051.542 | 25021.035 | about 25100 |

- **Degree 17.** In `high0.01.solid` move the far top corner by .01 times the normalized product with roots j/16 along the 128 mm prism. Chamfer (10,20,10) at 2. The 17 angles look square, 8,193 give 89.971352…90.028648°. The rejected rails span 1.99900025…2.00100025. Main says exact 50944. Trial shows about 50944 with the size refusal. Both mesh rails are straight at 2. Integrating the 2 sin(a) section gives 50944.000002 against mesh 50944.000000. Amplitudes .0005, .001 and .003 also fell back.
- **Returning trim.** The overlapping ±7.5e−13 endpoint case has no slice operation left to panic. I rebuilt the extrusion and parabolic cutter u=.5+.4(t−1/32)², v=t, picked (10,58.7890625,10), Size 1. Main gave exact 12402.620145. Trial shows “Chamfer 1 (failed)” with the curved-face reason. No finished rails or volume. Stock measured 12424.479166. Integrating the inward normal offsets of the parabola from 0 to 1 gives about 12402.620 for the smooth reference, excluding the tiny returning bump. I did not obtain an independent exact integral for the bumped cut.

## 2. Take-outs

Each was isolated in a private copy using the trial’s release dependencies. Each exited 101 on content.

- Bypass verification. Facade 11 passed, 1 failed, `chamfer_size.rs:687` “cylinder cut h=10 must be refused by rail measure: ()”. Engine 7 passed including my control, 3 failed at lines 644, 835 and 1174. “cyl h=10 (120 deg): cut cylinder chamfer must NOT be exact”, “high0.0005: chamfer must NOT be exact”, “probe (a) returning-trim chamfer must NOT be exact”.
- Allow missing targets. `chamfer_size.rs:853` “cylinder seam err = blend::fillet_executive::p2: upstream status 1007”. `ops.rs:1141` “missing snapshotted face must be refused”.
- Restore the padded matcher from `b5102771`. Continued bevels failed at `chamfer_size.rs:26` with `Kernel("an exact chamfer could not keep the requested size along both faces")`.

## 3. Can verification be fooled?

- **Between samples, yes at the tolerance boundary.** In `between.solid` use the same prism with far corner displacement 0.0000185598 × 4t(1−t)(1+.15t). The facade accepted 161 and 129 samples on five and four spans. Both sampled minima were 1.999999000008. At y=66.21875 both rails measured 1.999998999989. That exceeds tolerance by only 1.1e−11 mm. Both windows independently fell back to about 50944. See `quad5/result`, small15. The larger exact miss is finding 2.
- **Face matching.** On an L, trimming and growing opposite ends together preserved 6000. Offset the second front by −1 on a notched block to put Size 2 and 3 bevels in the same plane. I got 7664 then 7628 as calculated. Forcing both inside-point calls to use UV midpoints kept these and the continued-bevel suite green.
- **Across a vertex.** Split a 20 cube’s top front at x=10. A single facade pick propagates exact to 7960. Passing both segments gives a refusal. The engine expands either pick to both, so main is exact and trial about 7960. A second feature on the consumed segment gets a stale-pick error on both. Safe precision loss.
- **Spline targets.** On the opposite curved edge of the degree-17 prism trial refused. A spline rim on the slab with only pole 4 raised .003 was exact on both. Both wrote 19800.006. Stock by the knot integral is 20000.012. Subtract twice the rim length 100.000015, since net turn is zero, giving 19800.011970. This smaller inherited number error is in `arcs/across0.0031.solid`. A narrow .02 cubic bump along the prism in `along0.02.solid` gave 54 rail spans and was caught. Its mesh drops the bump, showing about 50944 against approximately 50944.0512. Main wrote 50944.056.
- **All or none.** Two good rim picks and one bad axial pick in `multi.solid` gave one approximate result, about 40000. A separate unit probe found that `merge_rail_stats` combines (2,2,0) and a failed drop’s three NaNs into (2,2,0). That can hide an unmeasured segment. I did not reproduce that drop on a real part.

## 4. Other features

On 20-high prisms at Size 2 the 60°, 120° and 150° convex and concave cases all measured 2 on both rails and removed or added 34.641016, 34.641016 and 20 as 40 sin(a) predicts. Chamfer then neighbouring Fillet at 2 stayed exact 7944.165229 on both. Reverse order is finding 1. Three spaced copies and a retained mirror of a 7960 chamfered cube gave exact 23880 and 15920.

## 5. The two table questions

**b3.** Two 1×6×6 notches leave 7928. The three 6 mm bevels each remove 12. Both builds gave 7916, 7904, 7892. All three in one feature also gave 7892. With the padded matcher, refusal starts on the **second** feature, which returns about 7904. Submitting the third returns about 7892 with a fresh or reused engine. I also injected a refusal on main only at x=17 and got about 7892 both ways. Main’s mesh-only windows showed about 7904 after two, about 7892 after three. The table matches stopping at the first refusal. I found no missing third bevel in that sequence. With an additional, deliberately oversized finish at the opposite corner, unmodified main reported that it did not fit and showed about 7882.9. That is a different part. See `paddedengine.log` and `forcedmain.log`.

**b5.** I get a small discrepancy in the built trims on both builds. For a 1-wide slot let A(r)=πr²−2r² asin(.5/r)−√(r²−.25). Use F=A for one slot and F=2A−πr²+1 for crossed slots. From 14πR²+6F(R) subtract the integral of F(R)−F(R−z) from 0 to Size, halved for two quadrants.

| Case | Hand | Body at 1e−11 | Properties |
|---|---:|---:|---:|
| b5b | 6049.951131 | 6049.950298 | 6050 |
| b5c | 514.249042 | 514.249411 | 514.2 |
| b5d | 1433.778789 | 1433.779322 | 1433.8 |

The last hand figure differs from the table by .000008. Tightening integration leaves the larger residual. Sampling 4,097 points per end showed trim-to-edge gaps up to .0000130, .0000266 and .0000314 mm respectively. The window’s digits hold in all three. See `slots.log` and `tr-docs.log`.

## 6. Reopening

I regenerated the tracked list and ran the engineer’s scanner on both archives. The two TSVs and the engineer’s final table are byte-identical. Of 235 files, 129 have unique contents. All opened. Of 249 rows, 234 were exact at 90°, one suppressed and 14 already in error. No tracked exact Chamfer became approximate or failed. In the trial window I suppressed the Size 2 cylinder Chamfer, undid it, saved and reopened at about 40370. The 1,128 bytes matched main’s save. Saving the R3 regression on trial preserved all 919 bytes and main reopened it at 7794.235. A 30-to-10 square Loft over 20 with a lower Size 2 Chamfer changed silently from 8530.687 to the correct 8614.068. Save kept all 2,328 bytes and main reopened the old shape.

## 7. Cost

A 100×100×20 plate with 576 through holes gave 583×582 = 339,306 face pairs. On the kernel thread I measured 208.674 ms for verification alongside 1348.622 ms for the blend, about 15.5%. One instrumented run, no user wait inferred.

## 8. Changelog

The radius rule, silent reopening and same-byte Save after normalization held. The claims about every exact rail, straightness across the cut and approximate accuracy within the written doubt are too strong. Even a right-angle tangent chain can change from a correct exact body to a wrong approximate one.

## Runs and limits

Release, offline, four build jobs and four test threads. Seconds from `date`. The gate row counts bodies. The last five rows are isolated take-outs, timed at the test binary.

| Run | Exit | Passed | Failed | Ignored | s |
|---|---:|---:|---:|---:|---:|
| Facade chamfer_size | 0 | 12 | 0 | 0 | 211 |
| Facade chamfer_verdict_tests | 0 | 3 | 0 | 0 | 6 |
| solid-engine --no-fail-fast | 0 | 486 | 0 | 0 | 478 |
| solid-model volumes and named_files | 0 | 17 | 0 | 0 | 351 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 324 |
| Trial tracked scan | 0 | 1 | 0 | 0 | 358 |
| Main tracked scan | 0 | 1 | 0 | 0 | 248 |
| No measure, facade | 101 | 11 | 1 | 0 | 11 |
| No measure, engine | 101 | 7 | 3 | 0 | 8 |
| No target refusal, facade | 101 | 0 | 1 | 0 | 1 |
| No target refusal, unit | 101 | 2 | 1 | 0 | 0 |
| Padded box | 101 | 0 | 1 | 0 | 0 |

Both app builds exited 0, trial 115 s and main 278 s. All 39 volumes matched, none skipped. `volumes.txt` is unchanged.

All 48 windows were hidden, private and opened on copies. Each ended with remote `quit`, exit 0 and its PID absent by `pgrep`. `windows.tsv` maps each PID to the document and action. Two early reads caught startup and were repeated.

- Trial — 22197, 75767, 76862, 77611, 78405, 78765, 78875, 79205, 79229, 79397, 79414, 79449, 79601, 80302, 80350, 80473, 80546, 86387, 86544, 86693, 87192, 87363, 87585, 91791, 94997, 99594.
- Main — 22300, 84710, 84951, 85135, 85194, 85354, 85501, 85620, 85685, 87076, 87278, 87420, 87711, 88499, 88515, 88534, 88658, 88790, 88953, 91853, 99492, 99666.

I did not run the deleted crossing helper, the full historical `afb7e81a` app, or the full facade, kernel, model, app and demo suites. I forced the UV fallback in a private copy. I did not find a natural failure of the inside-point query or a real NaN merge. I did not isolate an end overrun on a noncircular spline. The between-sample excess reached the facade only. No worktree source edits or commits. `git status --short` was empty in agyC and the main checkout.
