# Review CC of loftmatch1, second read at `ae492320`: the Codex reviewer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

Not clean — the ten saved finishes build again, but three saved Chamfers now give a final volume outside the written step. Main’s figures held. The same regression occurred on all six additional Chamfers.

Review CC, second read of `ae492320`, 19 December 2026. I built current main at `ad3b4423`. Its subsequent changes through `dda4fb83` were documentation only. Tables, parts, probes, frames and logs are under `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/read2/`. Volumes are mm³.

## A. Chamfer end wedge

I made `chamfer_end.tsv` first. It has 20 measurements, ten documents on each build, all on triangles. Open `parts/broken-chamfer.solid`, `slope-chamfer.solid` or `tilt-chamfer.solid` and select Part 1. Each has a 0.5 Chamfer on the +X,+Y side edge of a 40 × 20 to 20 × 20 Loft rising 25. The variants have a collinear midpoint, a middle 30 × 20 section or a 0.00001° turn. The six new `docs/A-*` cases use the opposite corner, bare and after a centred 2 × 2 through Cut.

| Saved Chamfer | Main by triangle integration | Main written / step | Head written / step | Head by hand |
|---|---:|---:|---:|---:|
| broken | 14857.939205 | 14900 / 100 | 14996.643 / 0.001 | 14996.634272 |
| slope | 14964.049433 | 15000 / 100 | 14996.643 / 0.001 | 14996.634272 |
| tilt | 14857.671337 | 14900 / 100 | 14996.643 / 0.001 | 14996.634272 |

I summed signed XY triangle area times mean Z from main’s own vertices, before and after each finish. Even allowing the entire radius-0.5 tube along the old edge for removal leaves all nine main figures within step. On the head the full cut removes 0.5²√725/2 from 15000. The mesh instead gives 14996.642605 with doubt about 0.00000019. The through Cut subtracts 100 from both figures. **All nine fail on the head.** In `chamfer_class.tsv`, the same written-step failure recurs on 84 of 84 generated Chamfers, 28 each bare, after a Cut and after a Hole.

The cutter ends square to the edge in `finish.rs:413–465`. On this taper the remaining wedge is at the **narrow top end only**. The rail reaches z = 24.814304 instead of 25. The axial shortfall runs from zero to 0.2 mm. Integrating 0.4 times the inward distance over the right triangular cut gives 0.4 × 0.5³/6 = **1/120 mm³**. The bevel is visible at fit scale in `wnew/frame.png`. I could not distinguish the wedge there. Properties plainly shows the wrong number.

The smallest volume difference for a wrong edge is **zero** by symmetry. The allowance alone cannot protect the pick. I substituted another corner. The independent location assertion at `loft_saved_finishes.rs:134` failed at 28.395 mm for the Chamfer and 33.727 mm for the Fillet, against 1 mm allowed.

## Replay of the five findings

1. **Saved work.** All ten build on the intended corner. Seven hold their figures. The three exceptions are in A. `replay.tsv` has the ten and the three number cases on both builds. All 237 first-read documents reopened without a newly failed row or changed bytes.
2. **Thin Loft and Union.** `tiny` now writes 3386.667 and `P100x4_2x2_0-aux` 3388.667, against 3386.666667 and 3388.666667.
3. **Side Hole.** `tilt-hole` writes 14998.429 against 14998.429204. In `measure.tsv` all 188 first-read figures hold in preview and final, versus 180 final on main.
4. **Seam.** At 45° ± 1e−7°, centred and offset (8,5), the mesh gives 20303.30087 against 20303.30087. At +1e−8° it takes the positive turn, at +1e−7° the negative turn. Extra −44.9999995° and 45.0000005° checks kept corner joining.
5. **Chord.** At 44° over 0.1, 1 and 25 mm the 30 square gave 4826 triangles each. The largest sampled departures in either direction were 0.00489, 0.00498 and 0.00499 mm. A 0.05 mm rise also held. See `chord.txt` and `distances`. The size limit below matters.

## B. Refused picks

`boundary.tsv` has **1002 rows**. I rebuilt the 938 supplied generated documents and added 64 finishes on a 60° first turn. I reconstructed the old lines from each sketch’s centroid ray and perimeter fractions independently of the engineer’s table. Of 958 main successes, **198 were refused**, exactly 33 distinct points × two finishes × three histories in the last pair of the four-square Loft. The other 44 rows failed on both.

All 198 were at least 3.242 mm from the old corner lines at their height. Each said “The edge is no longer at the stored point. Pick it again.” Each fallback matched the unfinished stock’s vertices, indices and volume. All 760 old corner picks built, including all 64 new rows. The greatest old-line residual was 0.000000784 mm and the greatest changed-vertex centroid distance from the intended new line was 0.615 mm. No file changed on opening. These refusals comply with J (c).

## C. Recorded faces

`faces.tsv` has six cases on both builds. The three squares’ half-width falls 3 over 20, then 2 over 20. Those are different slopes. Eight planar side patches plus two ends is correct. Both meshes give 8746.666667. Main writes 8000 and the head 8746.667.

Main offered no whole-face name, sketch support or middle crease. I saved explicit +X point picks on both halves through the model. Both Ø1 by 2 Holes retained the same triangles to five decimal places. Hand 8745.095870, main 8000, head 8745.096. Both Shell attempts failed on both builds with “Only the outermost face can be opened.” The middle Chamfer failed on both with the stale-edge message. I found no silent change of a successful operation here.

## D. Shell and Hole

`shell_hole.tsv` has two parts on both builds. For `tilt-shell`, main gives 3067.496431 ± 55.223758, written 3000. The head gives 3143.356751 ± 0.000000326, written 3143.357. The parallel limit is 15000 − 18 × 24 × (29.6 − 2√1.16) = 3143.356479. Both written figures hold. Both doubts miss that reference.

For `slope-hole` the centre is 25/54 above the base. Subtract twice the area of a radius-0.5 disk less its circular segment below the base. Hand 14998.447998, main 15000, head 14998.448024 ± 0.000104, written 14998.448. Both written figures and the head’s doubt hold.

## Main has it too

- The fresh triangle control, a 20 square shifted −10 in X over 25, gives 9996.643 on both builds against 9996.634272. The cutter fault predates this branch. The nine newly overprecise answers in A are the branch’s under J (d).
- **Large twist.** `docs/X-large.solid.unchecked`, a 3000 square turned 44° over 5000, exceeds the claimed chord. The mesh edge midpoint (216.857803, −1395.442505, 1503.90625) is 0.03389 mm from the ruled section at that height. Moving 0.02 vertically can move the section by at most 0.00636 horizontally. The nearest surface is about 0.03388 away. Main misses the corresponding ruled point by 197.815 mm. Both subdivision counts clamp at 64 in `sections.rs:238–241`.
- Three circles still show 16235.266 ± 3636.243 against 19896.753, written 20000 on both.

**Changelog.** The total-distance rule, worked examples, repaired seam, saved point behaviour and refused creases checked out. Qualify the chord claim for the subdivision cap. “Joined the same way” near 45° means corner to corner, not always counter-clockwise. Correct “a wedge at each end” for this taper. The thin and Hole readings still carry “about”. The stage 2 stale-edge and Shell descriptions should distinguish that intermediate build from main.

## Runs and limits

Release, offline, four build and test threads. Seconds from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 479 | 0 | 0 | 396 |
| Five model binaries | 0 | 35 | 0 | 0 | 1315 |
| Both corpus tests | 0 | 2 | 0 | 0 | 381 |
| Volume gate | 0 | 39 | 0 | 0 | 251 |
| Seven app guards | 0 | 40 | 0 | 0 | 142 |
| Carry removed | 101 | 1 | 1 | 0 | 7 |
| Planar tags removed | 101 | 7 | 1 | 0 | 9 |
| Diagonal and centre splits removed | 101 | 5 | 3 | 0 | 8 |
| Seam repair removed | 101 | 7 | 1 | 0 | 9 |
| Old twist bound | 101 | 7 | 1 | 0 | 9 |
| Wrong Fillet / Chamfer separately | 101 each | 1 each | 1 each | 0 | 10 / 1 |

All take-outs were in a private archive of `ae492320`. Panic lines were `loft_saved_finishes.rs:130` R30_0_20-fillet refused at the stored point, then `loft_joining.rs:330` tiny 3386.924361 ± 0.015462 against 3386.666667. The third removal failed at 255 with 20285.205298 against 20303.300951, 330 with 3386.666666 against 3386.666667 and 304 with 81.508577 against 81.580194. The fourth failed at 90 with 22954.951209 against 20303.300951. The fifth failed at 302 with 0.025583 mm against 0.02.

Main/head builds exited 0 in 246/1 seconds. Document probes exited 0 in 43/296 seconds. Seven hidden private windows ended by remote `quit`, exit 0, confirmed gone by pgrep. Main 57098. Head 57187, 57276, 57327, 57370, 57405, 57422. Save preserved both tested finish files byte for byte.

**Not run.** A named whole-side file, Mirror and attached sketch were unavailable on main. The forced face and crease rows were model probes. I did not draw all picks by mouse, open every generated part in a window, zoom the wedge, certify a global chord maximum, integrate the tiny-turn Shell independently of its parallel limit, or retest propagation through Pattern and Mirror. I did not rerun the separate first-read 8550-cell comparison, the full app or model suites, merged-tree checks or demos.

`git status --short` was empty. No commits.
