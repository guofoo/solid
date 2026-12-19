# Review CA of shellexact1 stage 2 (`7f9ee8b8`): the Codex reviewer's report

Handed back on 2026-12-18 at 22:50 (started 22:27); saved here at 22:51. The reviewer's report, kept as it came. Its small files are in `review-ca-shellexact1-evidence/` beside this note.

---

Not clean — both builds drop an accepted tilt before building an exact Loft. Both also give a tiny twist more digits than its approximate volume supports. I found no loss of work or new wrong number from plane promotion. The seven Shells and the Cut now agree with independent calculations.

## Review CA

I compared private `main` at `38ecb928` with `shellexact1` at `7f9ee8b8`. Files below are in `parts/` beside this report. All lengths are mm, areas mm² and volumes mm³.

### Findings

1. **Exact Loft, wrong part and volume on both builds.** Open `tilt.solid` and select Loft 1. The first XZ rectangle is 320 × 160 at the origin. The second is 600 × 300 at (100, 800, 0), rotated +0.00000005° about Z. Both windows showed **87253333.333** with no approximation warning. The saved frames give **87253333.326701**. The engine reports an error allowance of 0.000000873. The zero-tilt control `level.solid` really is 87253333.333333. At 0.00000006° the model refuses the Loft.

   With fraction t up the Loft, D = 160 + 140t and W = 320(1−t) + 600t cos θ. Integrating the mapping between corresponding points across the rectangle leaves D(800W − 100 × 600t sin θ) to integrate from 0 to 1. Passing both saved frames directly to `ops::loft` gave 87253333.326701 with promotion on and off. Reversing the tilt gave 87253333.339966. `sections.rs::check_sections` accepts a cross product up to 1e−9. `exact/recipe/loft.rs::conversion` then uses one height for all four top corners. The discrepancy precedes promotion and the trim check.

2. **Approximate Loft, overstated precision on both builds.** Open `turn2.solid` and select Loft 1. Double’s upper sketch is rotated 0.00001° about Y. Both windows said the sides must be parallel for an exact Loft and showed **about 87253.317**. The raw value was 87253.316508362 with error 0.000001403. The ruled volume is **87253.333333**. I matched the two perimeters from their right-hand seams, kept every corner, and integrated the quadratic section area using the end areas 512 and 1800 and midpoint area 1058. Matching corresponding corners gives the same digits from 80(512 + 960 cos θ + 1800)/3. `sections.rs::matched_rings` merges fractions within 1e−7. Here their separation is 2.91e−8. Even the merged rings give 87253.318742 before triangulation. This path bypasses both repairs.

3. **Known Chamfer size discrepancy on both builds, N-412.** The branch measures its actual bevel correctly. The 2 mm Size in `chamfer.solid` still makes a 1.970171 mm setback. The equal-distance rule gives **87090.318**, against **87095.149** on main and **87095.144** on the branch. See (b). This belongs to `chamfersize1`.

4. **New loss of precision, safe side.** Import `bare-taper.step` or `bare-straight.step` and make the +X Hole from (a). Hand volume is 87190.501480 and area 13498.878183. Main’s display values were 87190.501 and 13498.878. The branch gave 87190 and 13500. At the closed rim, `query::trim_gap` searches one side of the coincident endpoints and can miss the closest point on the other side. It reported a gap of 0.089183 mm. The sampled edge was within 1.41e−14 mm of the drill circle. Dense trim-to-circle distance was at most 4.53e−10 mm. Substituting that distance restored both readings. Checking both end intervals on a closed edge would address this case.

### Shells and Cut

For end widths w and depths d, let a and b be the slopes of the half-width and half-depth. At height y, subtract 2t√(1+a²) and 2t√(1+b²) from the outer width and depth to get the cavity dimensions at wall t. I integrated width × depth and y times that product over the outside, then subtracted the inside from t to H, or H−t if closed. The lateral area per unit height is twice depth × √(1+a²) plus twice width × √(1+b²) on each skin. Add both bottoms and the top rim, or both top faces if closed. Three-point Simpson integration is exact for these polynomials.

Each cell gives volume, area and centre Y. X and Z are zero except for the Cut, whose Z is −0.527807 by hand and −0.528 on both builds. The build columns use the engine's display values formatted as Properties does. I also read Double in both windows.

| File | Hand | Main | Branch |
|---|---|---|---|
| one | 5012.094692 / 5191.430692 / 21.864360 | 5012.094 / 5191.431 / 21.864 | 5012.095 / 5191.431 / 21.864 |
| double | 40096.757534 / 20765.722768 / 43.728719 | 40096.756 / 20765.723 / 43.729 | 40096.758 / 20765.723 / 43.729 |
| five | 1065812.448910 / 115446.328880 / 113.121419 | 1065812.445 / 115446.33 / 113.121 | 1065812.449 / 115446.329 / 113.121 |
| thin | 11222.378922 / 22625.619585 / 42.528577 | 11222.377 / 22625.62 / 42.529 | 11222.379 / 22625.62 / 42.529 |
| closed | 44522.878299 / 22392.534200 / 47.137684 | 44522.877 / 22392.535 / 47.138 | 44522.878 / 22392.534 / 47.138 |
| steep | 21864.498756 / 15181.952119 / 35.632632 | 21864.498 / 15181.952 / 35.633 | 21864.499 / 15181.952 / 35.633 |
| square | 56915.049843 / 29421.397193 / 42.649709 | 56915.047 / 29421.398 / 42.65 | 56915.05 / 29421.397 / 42.65 |
| cut | 82053.333333 / 14212.989669 / 48.258044 | 82053.334 / 14212.99 / 48.258 | 82053.333 / 14212.99 / 48.258 |

Double runs from 32 × 16 to 60 × 30 over 80, open at the top with t = 4. The Cut removes x = −10 to 10, y = 20 to 60, z = 5 to 8 + 0.0875y. Integrating those strips removes 5200 and their first moments. Replace the lost sloping patch with the 800 floor and four cut walls. Full arithmetic is in `hand.py` and `turn.py`.

### Probes

**(a) Files and names.** Main saved the documents with named picks. The branch reopened them and built them exactly. All six face names and twelve edge names matched at the same normals and midpoints. The ±X sides use first-section lines 2 and 4, ±Z lines 1 and 3, and the caps retain their respective sections. The top opening and Boolean Cut are above. Bare Double gave 87253.333333 on both. The +X blind Hole at (23,40,0), Ø4 × 5, subtracts 20π and gave 87190.501480 on both. The attached 4 × 4 sketch extruded 3 gave 48 on both, and the centred joined boss in `boss.solid` gave 87301.333333 on both. Mirror about x = 55 with the original retained doubles the volume to 174506.666667 on both.

**(b) Corner.** Pick the edge through (23,40,11.5) and apply radius or Size 2. With a = 0.175 and b = 0.0875, edge length L = 80√(1+a²+b²) = 81.51686942. The angle δ between outward normals is acos(ab/√((1+a²)(1+b²))) = 1.555769894 radians. The parallel caps clip every generator to length L. The Fillet removes 4L(tan(δ/2) − δ/2), leaving 87185.772023. Main gave 87185.784954 and the branch 87185.772017, within its 0.000218 allowance. The bevel removes Ls² sin(δ)/2. The existing kernel uses s = 2 tan(δ/2), leaving 87095.144373. For s = 2 the result is 87090.318000.

**(c) Near-flat sides.** Translating the upper rectangle by 1e−9, 1e−6 or 3 keeps the walls planar and all six surfaces were planes. Turning it by 1e−9/60, 1e−6/60 or 0.15 radians left all four walls as splines in the facade. Only the first set still classified flat. The product's rectangular Loft refused exact evaluation for all three turns. I also imported those bilinear surfaces through STEP. The first turn raised volume doubt from 8.73e−10 to 1.16e−5 and kept 87253.333. The other two already counted as curved and gave 87253.333 and 86965.873, as calculated from the rotated corners. See findings 1 and 2 for the adjacent failures.

**(d) Trim sampling.** I checked straightness at 513 edge parameters, projected the surface points onto the finite edge segment, and sampled 1,025 points per nonempty trim span. With promotion off, each Shell had 32 edge-face pairs. In table order, followed by my 26 × 14 to 70 × 42 Loft over 95 with wall 2.5, the largest dense gaps in micrometres and largest increases on any pair in mm were as follows.

| File | Dense maximum, µm | Largest increase, mm |
|---|---:|---:|
| one | 3.062070 | 1.48e−14 |
| double | 3.092764 | 2.95e−14 |
| five | 3.033732 | 8.31e−14 |
| thin | 2.556648 | 3.92e−14 |
| closed | 3.092764 | 1.56e−14 |
| steep | 3.756811 | 2.31e−14 |
| square | 2.836112 | 2.70e−14 |
| mine | 3.620043 | 2.38e−14 |

Substituting the dense measurements in the display calculation changed no written digit on these eight Shells. My eighth Shell gave 34733.623 on main and 34733.626 on the branch, against 34733.625951 by hand. Five samples are still an estimate. This comparison does not establish an upper bound for arbitrary trim curves.

**(e) Discarded area.** Integrating a face materializes missing UV trims. On fresh Shell copies all 32 pairs were measurable before and after the call. Clearing the trims in memory left zero measurable pairs per Shell, and calling `face_area` restored all 32. The unmeasured fallback, 0.0002 mm, is wider than any of these gaps. Skipping the call alone left all readings unchanged on the eight. With missing trims and the call skipped, Double’s volume doubt widened from 0.0200543 to 4.39443 and its reading went from 40096.8 to 40100.

**(f) Other bodies.** I replaced the four outer planes in main's STEP output with bilinear control nets and imported them. Bare Double and the open Shell gave the hand values on both builds. The 10× bare STEP raised volume doubt from 8.73e−7 to 0.011615. The display went from 87253333.333 to 87253333.3 for 87253333⅓, safely coarser. Area stayed 1343604.63 and centre Y 478.729, from 100 times Double's area and 10 times its centre.

The facade Sweep of a 12 × 6 rectangle over 30 had two plane caps and four flat spline walls, with 16 measured gaps at most 2.85e−14 mm. The product lowers a straight Sweep to Extrude. Both builds gave 2160 / 1224 / (0,15,0), the prism's volume, surface and midpoint. `shell_round` accepts complete sphere or torus skins only. A closed sphere of radii 20 and 18 gave 9081.297 / 9098.052 / (0,0,0) on both, from 4π(20³−18³)/3 and 4π(20²+18²). Neither skin has a flat face.

**(g) Switch.** The public setter is compiled into release builds. Hiding it from documentation provides no access control. I found no other caller in the tree. All four tests lock around every affected build. Tables 3 and 4 release between independent blocks. Drop restores the previous value before the mutex unlocks, and the next acquisition recovers a poisoned lock.

The source guard rejected a direct call outside the guard methods, but in the allowed file it accepted a `use … as flip` call, a function pointer and a space before `(`. In another scanned file it rejected all four. I ran the guard and its actual scanning helpers against a private source tree. It skips vendor, docs, hidden directories, target and its own source. This is a gap in test isolation if a future caller bypasses the lock. I found no current race or document change through it.

### Take-outs and runs

I used a private archive of `7f9ee8b8` and a separate copy of its facade under `candidate/lab/facade` for instrumentation. No files under `vendor/` were edited. The default readings matched the branch. All three failures were on content.

- Promotion disabled, hold intact. `shellexact1.rs:290:5` reported `flat-2x-t4-open1: shown (40096.8, 20765.72, (0, 43.729, 0)) != expected (40096.758, 20765.723, (0, 43.729, 0))`. At `444:9` the Cut step was 0.01 vs 0.001. At `519:5` the triangle count was 7264 vs 28.
- Promotion disabled, non-plane flags removed from both engine calculations. All seven failed at `shellexact1.rs:414:5`, including `flat-2x-t4-open1: volume 40096.756137811 vs hand 40096.757533628 exceeds bound 1.344e-9 (off -1.396e-3)`.
- Unmeasured gap set to zero. `crates/engine/src/tests.rs:1352:5` reported `assertion failed: (f2.area - 50. * crate::digits::ASSUMED_FIT).abs() < 1e-15`.
- A caught panic at `shellexact1.rs:537:9` inside the lock confirmed restoration and successful reuse after poisoning.

Release, offline, four build jobs and four test threads. Elapsed seconds from `date`, including compilation.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Main app and remote build | 0 | — | — | — | 225 |
| Full solid-engine, no fail fast | 0 | 472 | 0 | 0 | 333 |
| makepad-csg-brep-model, lib plus corners, corpus and unmade_refused, filtered to loft and shell | 0 | 7 | 0 | 0 | 22 |
| solid-model tracked round trips and recorded volumes | 0 | 2 | 0 | 0 | 188 |
| solid guards including new_features, window and demo_lines | 0 | 39 | 0 | 0 | 73 |
| Instrumented build | 0 | — | — | — | 157 |
| Panic recovery | 0 | 1 | 0 | 0 | 1 |
| Without promotion | 101 | 1 | 3 | 0 | 13 |
| Without hold, promotion off | 101 | 0 | 1 | 0 | 9 |
| Without fallback | 101 | 0 | 1 | 0 | 23 |
| Restored Shell tables | 0 | 4 | 0 | 0 | 12 |

### Windows and scope

All six windows ran hidden with private data, locks and file copies. Main and branch PIDs respectively were 85601 and 85783 for Double, 96470 and 96499 for the twist, 123 and 410 for the tilt. Double’s Properties showed 60 × 80 × 30, volumes 40096.756 and 40096.758, area 20765.723 and centre (0,43.729,0) on both. I captured each frame, checked unchanged bytes before and after remote `quit`, saw each exit 0 and confirmed each PID absent with `pgrep`. No window saved a file.

I used Mirror for the repeat alternative. I did not run Pattern, open the other table rows in windows, press Save in a window, or run the facade's idle deadline test. The product refused an exact twisted rectangular Loft, so I tested that geometry directly and through STEP. I did not run the architect's merged-tree checks, full kernel, model or app suites, standalone volume gate or demos. No commit. Final `git status --short` was empty.
