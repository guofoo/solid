# Review CC of loftmatch1 stage 2 (`6ac97f5b`): the Codex reviewer's report

Handed back on 2026-12-18 at 23:55; saved here at once. The reviewer's report, kept as it came.

---

Not clean — ten saved side finishes fail on reopen, and three final volumes that held their written step on main now miss it.

Review CC of `loftmatch1` at `6ac97f5b`, 18 December 2026, 23:10–23:54 PST. I used `4ff31a9e` for main. Its difference from the main head I checked was documentation only. Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/`. Document names below refer to `parts/*.solid`. Volumes are mm³.

## Regressions

**1. Saved Fillets and Chamfers disappear from the built part.** Open each of these main files with suffix `-fillet` or `-chamfer`. Each has a 0.5 finish at the midpoint of a side edge segment near the lower +X,+Y corner. Main builds all ten. The branch reports “The edge is no longer at the stored point. Pick it again.” History shows the unfinished Loft. The row remains in the file. I confirmed the failure in the window on `R30_0_20-fillet`, `turnedRect-chamfer` and `broken-chamfer`.

| File stem | Main mesh with Fillet / Chamfer | Branch mesh for either | Bare Loft by hand |
|---|---:|---:|---:|
| R30_0_20 | 22501.805 / 22500.264 | 22028.657 | 22047.695 |
| turnedRect | 14837.590 / 14835.936 | 14811.225 | 14829.629 |
| broken | 14859.688 / 14857.939 | 15000 | 15000 |
| slope | 14964.774 / 14964.049 | 15000 | 15000 |
| tilt | 14859.495 / 14857.671 | 14999.9992 | 15000 |

All rise 25. The first is a 30 square turned 20°. The others go from 40 × 20 to 20 × 20 with, respectively, a 15° turn, an extra collinear bottom midpoint, a 30 × 20 middle section, or a 0.00001° turn. For `broken` and `slope`, the intended right-angle corner runs √725 mm. Subtracting 0.25(1−π/4) or 0.125 times that length gives **14998.555417 or 14996.634272**. The unnamed point picks follow neither new edge. See `sections.rs:149–183` and the stale-pick check in `bindings.rs:1004`.

**2. The thin Loft’s wrong number can be permanent.** Open `tiny`, a 100 × 4 to 2 × 2 Loft over 20 with the top turned 1e−7°. Select Loft 1. Exact refinement refuses the turn. Hand 3386.666667, branch mesh 3386.666665, shown 3386.924360 ± 0.015462, Properties **about 3386.9**, step 0.1. Main writes **about 3300**, step 100. In `P100x4_2x2_0-aux`, unite the unturned Loft with a separate 1 × 1 Loft at heights 30, 31, 32. Hand 3388.666667, branch **about 3388.9**, main **about 3300**. Both comparisons were visible in the windows. The mesh correction exposes an existing error in the display calculation.

**3. A saved Hole survives with a wrong number.** Open `tilt-hole` and select Part 1. The −Y side has a Ø1 blind Hole 2 deep at (4.833336, −10, 0.833333). Hand 15000−π/2 = 14998.429204 within 0.000005 for the tiny turn. Main writes **about 14900** at step 100. The branch shows 14998.428405 ± 0.000120 and writes **about 14998.428** at step 0.001. The miss exceeds one step. Both windows confirmed it.

## Faults also on main

**Near 45° the old solid returns.** Open `R30_0_44.9999999` or `R30_0_45.0000001`, also with `_8_` for offset (8,5). Hand 20303.300868. Both builds give mesh 22954.951286 and write about 20000 at step 10000. The number passes only because the step is coarse. My private diagnostic counted four corners on each input, then **four and five** after `start_right_of_centroid`. The inserted seam trips `corners` and disables `corner_join`. Main already builds this wrong shape. The discontinuity against the repaired neighbouring angles is new.

**The 0.02 mm chord is exceeded.** Main is farther away still. See (i). The new subdivision projects the twist onto one plane at one end of the side (`sections.rs:217–229`). That projection does not bound the whole surface. Several unrounded doubts also miss on both builds, including the three circles and the 0.1 mm twist. At CA’s 0.001° the branch newly misses the doubt despite passing the written step.

## Arithmetic and probes

I integrated each pair as height × (bottom area + 4 × mid-area + top area) / 6, using shoelace areas and centred corner correlation. `measure.tsv` gives hand, shift, both meshes, written figures, steps and verdicts for 188 cases, preview and final. The final written figure passed 187 on the branch and 180 on main. The later features above are separate. The sweep includes both centres for 30 squares and 40 × 20 rectangles at all requested angles. Three squares at 0/10/20° gave hand 22386.058, main 20000, branch 22000. Four at 0/10/20/65° gave 21691.806, main 23000 outside step 1000, branch 21700 within 100.

- **(a)** At 1e−9, 1e−7, 1e−5 and 1e−3° the hand figure is 87253.333 to three decimals. Main writes 87253.333, 87253.333, 87253.317, 100000. Branch writes 87253.333, 87253.333, 87253.3, 87250 at steps 0.001, 0.001, 0.1, 10. All four hold. At 1e−3° the branch’s 87251.566 ± 1.275 misses.
- **(b)** The plain thin Loft settles at 3386.667 exact. Mesh-only mode keeps 3386.9. Finding 2 shows two ordinary final routes.
- **(c)** Findings 1 and 3 cover failed picks and the wrong Hole figure. The exact parallel control kept its +X side, Fillet 14998.555, Chamfer 14996.634, sketch Extrude 12, Hole 14998.429, Up to Face Cut 14940 and Plane through (17.241379, 0, 6.896552). Its open-top Shell went from about 3000 to 3143.356, hand 3143.356479. The approximate −Y Holes on `broken` and `slope` stayed there at 14998.429 and 14998.448. All tested end Shells and bottom rim finishes rebuilt.
- **(d)** `before/frame.png` and `after/frame.png` show the changed side creases and Properties going from about 20000 to about 22000. No change warning appeared. Both windows gave the ordinary exact-refusal reason. Opening left modification time and bytes alone. Save changed the time and preserved the SHA-256 on both.
- **(e)** On the 30 square’s bottom midpoint the threshold is about 7.5e−9 mm. At 1e−12 the branch writes 22000 against 22047.695, main 20000. At 1e−8 and 1e−4 both write 20000 against perimeter-rule volumes 22662.969 and 22662.986. All hold.
- **(f)** All 98 parallel proportion and offset cases agreed in mesh and exact volume to 1e−6. The author’s grid rerun at stride 1 covered all 8550 exact cells. Zero missing, doubt misses or step misses. All 3420 Rect rows agreed to six decimals. Worst vertex distance overall 0.004660 mm.
- **(g)** Exactly 45° and ±1e−8° kept the positive turn. At ±1e−7° see the seam fault. The regular hexagon at 30° went counter-clockwise. A 40 × 20 rectangle at 90° and 180° gave 21666.667 and 20000. Preview and reopened triangle arrays agreed.
- **(h)** Clockwise and reversed-plane squares both wrote 22000. Regular pentagon and hexagon hand 12776.963 and 13961.536, branch 13000 and 14000. Square, circle, turned square, turned square gave about 60000 against 59902.074 using an 8192-sided circle for integration.
- **(i)** `steep1`, `steep0.1`, `steep25` turn 44°. Counts were 7/5/16 bands and 444/68/2240 triangles. At heights 1 and 25, sampled ruled points stood 0.04938 and 0.02104 mm from the mesh. At 0.1 the mesh edge midpoint (4.788948, −11.853061, 0.05) lies inside every section’s minimum radius 13.907758, 0.05 from the nearest cap. Hand 81.580194 versus 79.017921 ± 1.164545, written 80. See `distances` and `reverse.txt`.
- **(j)** The 20° square’s Union, Cut, two-copy Pattern, Mirror and open-top Shell all built. Hand 22055.695, 21947.695, 44095.389, 22047.695 and approximately 3668.6 by numerical inward offset. Branch writes 22000, 22000, 44000, 22000 and 3700. All five doubts hold.

**Changelog.** The worked square, parallel example, unchanged tracked tables, Save behaviour, fallback rule and three-section examples checked out. “Nearest” is false for individual corners. At 45° on a 40 × 20 rectangle the lower-left corner travels 17.114 despite another corner being 3.170 away. The shift minimizes the total. The equal-count promise needs the seam exception, the saved-work paragraph needs the failed finishes, and the thin example needs the permanent cases.

## Runs and limits

Offline release, four build and test threads. Seconds from `date`. Private take-outs used an archive of `6ac97f5b` and were restored individually.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 474 | 0 | 0 | 326 |
| Five model binaries | 0 | 35 | 0 | 0 | 591 |
| Round trips and recorded volumes | 0 | 2 | 0 | 0 | 285 |
| Seven app guards | 0 | 40 | 0 | 0 | 64 |
| Full comparison grid | 0 | 1 | 0 | 0 | 746 |
| Seam diagnostic | 0 | 1 | 0 | 0 | 6 |
| Old joining | 101 | 0 | 5 | 0 | 8 |
| Reversed tie | 101 | 3 | 2 | 0 | 6 |
| Reversed tie unit | 101 | 0 | 1 | 0 | 21 |
| No twisted cuts | 101 | 2 | 3 | 0 | 5 |

Panic lines in `loft_joining.rs` for old joining were 137 “the counter-clockwise crease is missing”, 98 no crease at 1°, 199 volume 22503.079729 against 22047.694656, 90 three squares 22471.338529 against 22386.058148, 163 triangles 14861.111111111 against exact 15000. Reversed tie failed 137 and 98 at 45°, plus `sections.rs:596` “turned 45”, Some(3) versus Some(0). No cuts failed 199 at 21324.268174 against 22047.694656 and 90 at 22384.606905 against 22498.857714 and 21563.688084 against 22386.058148.

Builds and document probes exited 0. Main/branch seconds were 221/1 for builds, 22/27 for the sweep and 25/16 for extra side parts. All 17 hidden private windows ended by remote `quit`, exit 0, absent by pgrep. Main PIDs 78652, 78866, 79052, 79115, 79179, 14585, 14798. Branch PIDs 78762, 78842, 78895, 78928, 78968, 79085, 79146, 79213, 14699, 23928.

**Not run.** No approximate side sketch/Extrude, Up to Face or Plane could be saved on main because those sides had no named support. The fully twisted sides also lacked a flat or cylindrical Hole seat. I used model-created picks, without drawing them by mouse. I did not force a CPU timeout, derive finished volumes on twisted stale edges, certify global distance maxima, or measure CPU separately from counts. No whole model/app suites, merged-tree demos or standalone volume gate. I checked the author’s matching tracked tables and gate log and ran the requested corpus tests.

`git status --short` was empty. No commits.