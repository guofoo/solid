# Review CB of chamfersize1 after its round 2 (`1540feb7`): the Codex reviewer's report

Handed back on 2026-12-18 at 23:15; saved here at once. The reviewer's report, kept as it came.

---

Not clean — Size 2 gives rails at 2.131 and 2.345 mm on a cut cylinder, and a one-span STEP edge with 0.0573° of variation still builds exact. Both reached Properties. I found no loss of work.

# Review CB of `chamfersize1` at `1540feb7`

I used the branch worktree for the requested runs, private archives of `1540feb7` and `main` at `3c9611ff` for probes and take-outs, and hidden release windows. The evidence is beside this report. No commits.

## F1. A constant angle does not guarantee equal distances

Cut a radius-20, height-40 cylinder on Y with a box, keeping x ≤ h. Pick the vertical edge at positive z and chamfer it at Size 2. These are ordinary app features, saved in `cyl10.solid`, `cyl-10.solid` and `cyl0.solid`. I measured the straight rail from the cut edge on the plane and the circular distance around the cylinder from the same edge. The angle was constant at 8,193 points.

| h, angle | Plane / cylinder mm | Hand volume mm³ | Exact body mm³ | Properties mm³ |
|---|---|---:|---:|---:|
| 10, 120° | 2.131105 / 2.345064 | 40366.027248 | 40347.088028 | 40347.088 |
| −10, 60° | 2.131105 / 2.196527 | 9758.456636 | 9746.845371 | 9746.845 |
| 0, 90° | 2.111456 / 2.226820 | 25051.541829 | 25037.059506 | 25037.06 |

With R = 20, r = √(R²−h²), plane distance f and arc angle t, the stock section is R²(π/2 + asin(h/R)) + hr. Remove the triangle and circular segment, [f(h(1−cos t) + r sin t) + R²(t−sin t)]/2, then multiply by 40. I used f = 2 and t = 2/R. `cylinder.py` also reproduces all three actual volumes using the ball centre. The scaling in `ops.rs` solves the tangent planes. A face curving away across the bevel changes the contact points. Even perfect sampling along this edge would leave the error.

The same fault appears in the facade on a sphere and torus. On a 30/10 torus cut at y = 5, bevel both rims. Revolving the symmetric section above with R = 10 gives 46929.235254 mm³. I got 46414.427648 with distances 2.30738 and 2.86386 mm. The engine routes sphere and torus primitive combinations to triangles before Chamfer.

## F2. One span can hide a change

`high0.01.solid` embeds a 20 × 20 × 128 STEP prism. Keep the picked corner (10,y,10) straight. Move only the opposite end of its top face, (−10,y,10 + 0.01 P(y/128)), where P is the degree-17 product of (t−j/16) for j = 0…16, normalized to peak magnitude 1. The face is ruled across the width. Pick (10,20,10), Size 2. The angle is 90° plus or minus atan(0.01 P/20). Both rails should stay at 2 or the exact build should refuse.

The 17 samples saw 90…90.000000003°. At 8,193 points I got 89.971352…90.028648° with zero trim gap. Both built rails ranged from 1.999000 to 2.001000 mm, near y = 2.06 and 125.94. Distance is measured in the normal section from the straight edge, along a straight ruling on each face. The engine returned exact 50943.999992 mm³ and Properties wrote 50944 without a warning. The near-cancellation in volume hides the rail error. See `high.py`, `alias.log` and `ecb.log`.

The window also accepted amplitudes 0.0005, 0.001 and 0.003 mm as exact. The smallest still varied by 0.002865°. At 0.1 and 0.5 the public importer rejected the surface-area mismatch. Direct topology builds bypassing that check reached errors of about 0.010 and 0.051 mm. Those larger errors are facade evidence only.

## F3. The crossing helper can miss breaks or panic

At `tess.rs:890` a quarter-span with u from 0.5−7.5e−13 to 0.5+7.5e−13 and knots [0,0.5,1] passes the 1e−12 width check. The two endpoint tolerances overlap. I expected a crossing or an empty list. The direct test panicked with `slice index starts at 2 but ends at 1`. The guarded worker catches panics as internal errors. I did not reproduce a window crash or a lost document. The missed crossings are detailed in (a).

## Replay of BY

I reused BY’s topology and normal reader, rebuilt the bodies and sampled 8,193 points per edge. My rail search minimized distance to the original curve at 4,097 points per rail. Entries give peak, station and half-width as in BY. The minimum angle was 90° throughout. Every nonzero spread below was refused with “an exact chamfer needs an edge whose angle stays the same along its length”.

| Body | Spread ° | Result |
|---|---:|---|
| Plain | 0 | Exact |
| .01,64,3 | .089398 | Refused |
| .04,64,3 | 1.398164 | Refused |
| .10,64,3 | 7.769820 | Refused |
| .04,64,6 | .458235 | Refused |
| .04,68,3 | 1.398328 | Refused |
| .025,31,2 | .988270 | Refused |
| −.05,90,5 | .961749 | Refused |
| .08,22,7 plus .03,47,3 | 1.380248 | Refused |
| .003,55,1 | .025883 | Refused |
| .02,15,4 | .224958 | Refused |
| .065,101,2 plus .03,47,3 | 6.088695 | Refused |
| One side .04,71,3 | 0 | Exact |
| One side .01,73,6 | 0 | Exact |

Plain lost 256.000000 mm³ as expected, both rails 2.000000 mm. For one moving adjacent face I used cubic Lofts with one wall fixed. The reference cut is 2L, the 2 mm² triangle swept along the edge, since the net turn is zero. I integrated length L with 65,536 chords. For .04 I got 256.097306 against 256.097586, rails 1.999935…2.000016 and 2.000000. For .01 I got 256.003374 against 256.003521, rails 2.000000 and 1.999963…2.000032. These small residuals are recorded in `cb.log`.

## Side probes

**(a)** On a real spline extrusion, u = 0.5 + 0.4(t−1/32)², v = t crosses and returns through the tightly spaced knots 0.50002…0.50008. The helper returned no breaks. The normal angle to a fixed direction was 90° at all 17 points and 80.54873…99.46190° densely. A trim along u = 0.5 gave no u breaks, as expected. Along that line the other coordinate still matters. A monotone crossing at 0.49 was found. One exactly at 0.5 was dropped by the open quarter endpoints. See `sidebase.log` and `sidebounded.log`. These were trim and surface tests.

**(b)** F2 disproves the single-span assumption. Even a cubic with weights 0.001 × (1,46,46²,46³) and poles (0,0), (⅓,0), (⅔,0.000015), (1,0.000015) gave tangent changes of 0.000956° at 17 versus 0.001289° densely. Its peak is at 1/47. I did not establish a minimum width. The first weight sets exceeded kernel limits.

**(c)** A 20-to-0 cone, height 40, cut through its apex with plane normal (sin θ,cos θ,0), θ = 75° or 80°, gave 125.362° and 112.848° edges. Both failed at the apex with a corner error, no rails. At 75° the verdict was Known, radius 3.871758. A radius-20 sphere cut by 0.8660254y + 0.5z = 10 through the north pole also returned Known on both arcs, radius ≈3.464102. It built 28030.434 mm³ with plane/arc distances ≈2.13111/2.34506. Integrating the spherical section to the intended arc endpoint then adding the straight bevel frustum gives 28081.047 mm³. This is F1, independent of Unclassified. The central cut and another oblique cut failed in the kernel.

**(d)** Near-tangent torus cuts at (height, tilt) (9.8,0.3°) and (9,1.8°) showed 10.047° and 30.159° spreads at both densities, both refused. A 0.000505° tilted cylinder cut with a rotated seam was also caught. No missed over-tolerance variation on those simple pairs.

**(e)** Of 127 generator knots all 127 appeared on extrusion U and revolution V and on the extrusion offset. Sampling their spans against a fixed reference normal triggered the varying-angle refusal for all three. STEP over a cylinder returned no interior breaks. STEP over the spline extrusion returned unknown. An offset of that wrapper returned empty lists, so the nested case deserves separate checking. I did not establish a wrong solid from it.

**(f)** A 1,041-station Sweep with 64 bumps gave 3,195 edge knots and 28,747 angle samples for one refused edge. That exceeds 20,000. There is no cap or early exit on the first differing angle.

**(g)** All 39 gate bodies matched, none skipped. In hidden windows I selected Chamfer 1 and checked the final build and Properties.

- For a 30-to-10 square Loft over 20 mm with Size 2 on the lower front edge, main wrote 8530.687 mm³, head 8614.068, both exact. Integrating the triangular cut across width 30−z gives 8614.067702. Head said “Opened loft.solid”, no star, warning or “about”. Save preserved all 2,328 bytes written by main. Main reopened those bytes at 8530.687. The initial hand-authored JSON did change on its first save by main.
- Turn the top by 20°. Both gave mesh 8617.623, “about 9000 mm3” and “approximate: an exact loft needs the sides of the rectangles to be parallel”.
- On the cubic STEP bump main built exact 51276.385 and wrote “volume 51280 mm3”. Head built mesh 51284.365 and wrote “about 51000 mm3” and “approximate: The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.”
- Main already had both classes of error. For F1 at h = 10 it wrote 40411.613, at −10 the facade gave 9555.031380, and at zero it matched head. Scaling improved the non-right cases. Main also wrote 50944 exact for F2.

**(h)** I evaluated the uniform cubic basis and its derivative independently in `prism.py`. For half-width w(y), p = dw/dy, stock area is 4w². The triangle area times the edge speed gives 2(1+2p²)/(1+p²) per dy. Composite Simpson integration with 256 and 4,096 subdivisions per active span agreed to eight decimals. 51531.45126318 − 256.93342835 = 51274.51783483 mm³, confirming the test figure.

## Take-outs and coverage

- Forcing the 17-point path failed `vendor/csg_brep_model/tests/chamfer_size.rs:568` with `bump peak=0.01 centre=64 half=3 must refuse: ()` and `crates/engine/tests/chamfer_size.rs:587` with `bumped prism chamfer must NOT be exact`.
- Passing Size for Unknown left all 15 shipped checks green. Only my private test held this refusal. I wrapped the bumped Sweep’s non-simple surfaces in StepSurface and verified Unknown. With the refusal removed the kernel instead failed at the corner. `side.rs:223` panicked with `assertion failed: ch.is_err_and(|e| e.to_string().contains("angle stays the same"))`. This is a coverage gap on the safe side in this example.
- Dropping mixed failed `ops.rs:953` with `flipping from convex to concave must be refused even at equal bevel angle: 2.0`. The real Loft alone stayed green.

The changelog’s flat wedges including the 3 mm face, cone rims, old radius convention, cubic STEP fallback and saved-file example held. The universal equal-distance and refusal claims fail on F1–F3. Constant right angles can preserve the old wrong cut. The wording also needs to allow for fit and kernel failures, and for files the writer normalizes.

## Runs

Release, offline, four build jobs and four test threads. Seconds from `date` on December 18 PST. P/F/I means passed, failed and ignored.

| Run | Exit | P/F/I | Seconds |
|---|---:|---:|---:|
| Facade chamfer_size | 0 | 7/0/0 | 2 |
| Lib chamfer_verdict_tests | 0 | 2/0/0 | 0 |
| solid-engine --no-fail-fast | 0 | 473/0/0 | 383 |
| Four solid guard groups | 0 | 26/0/0 | 23 |
| Volumes | 0 | 39/0/0 | 69 |
| Head / main app builds | 0 / 0 | — | 0 / 195 |
| Private facade / engine / imported rails | 0 / 0 / 0 | 3/0/0, 2/0/0, 1/0/0 | 195 / 24 / 19 |
| Side tests including F3 | 101 | 5/1/0 | 13 |
| Return and weight trials | 101 / 0 / 0 | 0/1/0, 1/0/0, 1/0/0 | 2 / 2 / 2 |
| Main cylinder | 0 | 1/0/0 | 1 |
| Remove (b), facade + lib / engine | 101 / 101 | 8/1/0, 5/1/0 | 5 / 12 |
| Remove (c), facade + lib / engine / private | 0 / 0 / 101 | 9/0/0, 6/0/0, 0/1/0 | 4 / 6 / 2 |
| Drop mixed, facade + lib | 101 | 8/1/0 | 4 |
| Tracked scan | 0 | 2/0/0 | 258 |

I independently listed 235 tracked files containing the Chamfer field and reran the stage 1 scanner. All opened. Of 249 rows, 234 were exact right-angle only, 14 failed or errored as before and one was suppressed. The 58,100 bytes matched the stage 2 table after removing its extra spread column. I did not reproduce that column across the corpus.

## Windows and limits

All 22 windows used hidden private paths, data and locks. Each log records remote `quit`, each app exited 0 and pgrep found none remaining.

- Preliminary older worktree binary, excluded from head results — sphere 34689, Loft 37023, prism 37301, cylinder 39057. My first sphere reader expected “volume” in an approximate label. I captured it separately and sent quit, so the reader exited 1. I corrected the reader and rebuilt before the head comparisons.
- Head — cylinders 42119, 42265, 42339, Loft 42399 and 51314, cubic prism 42443, degree-17 cases 43265, 43415, 43621, 43747, 43935, twisted Loft 53475.
- Main — Loft 51220 and 51358, cubic prism 51400, cylinder 53075, degree-17 prism 53122, twisted Loft 53444.

I did not build closed solids for the returning or coincident trim, tiny crossing panic, weighted cubic or individual profile controls. I did not force a missing face, trim or zero normal, test two intersecting cones, or construct curve-bounded or volume-mapped surfaces. I used Loft and embedded STEP in the window, with Sweep at the facade. I measured sample counts only for (f). I did not run the full facade, kernel, app or model suites, demos, a merged tree or a second volume gate on main.

The private take-outs were restored. `git status --short` in the assigned worktree was empty.