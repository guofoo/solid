Not clean

Two Shells silently return the whole Loft. Other Shells give a final volume outside the written step. Five near-identical Lofts also break law J (g).

Review CC, third read, 20 December 2026. I built trial `221d8824` and main `3b56fe51`. Evidence and reproductions are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/read3/`. Tables use `head` for the trial. Volumes are mm³.

## Findings on the trial

**1. The opening is filled.** Open either file below and inspect the last Shell. The four XY sections are 40 × 20, 30 × 20, 20 × 20 and 20 × 30, equally spaced over 25 mm. Open the top. For the leaning case move the centres uniformly from X = 0 to X = 10.

| File | Wall | Hand | Main mesh → written / step | Trial final / step |
|---|---:|---:|---:|---:|
| `proof-E-2-4-0-17.solid.unchecked` | 1.7 | 5037.533 | 5047.502 → 5000 / 1000 | 14166.667 / 0.001 |
| `proof-E-2-4-10-19.solid.unchecked` | 1.9 | 5634.168 | 5660.016 → 10000 / 10000 | 14166.667 / 0.001 |

Both trial meshes have the full 600 mm² top and no vertex between the base and the next section. Both history rows report success. The stock is 14166.666667. Independent upper bounds are 6001.115 and 7057.324. Main’s different stocks have cavities and both figures hold. The strict comparison in `shell.rs:471–482` accepts a difference at rounding precision. See `openings.tsv`, `worker_shells.tsv` and `head-proof.log`.

**2. A leaning wall is too thin at the opening.** In `proof-E-2-2-10-10.solid.unchecked`, loft 40 × 20 to 30 × 20 over 25, move the top 10 along X and open it with a 1 mm wall. The two X slopes are 0.6 and 0.2. Subtract the integral from 1 to 25 of 18 × (40 − 0.4z − √1.36 − √1.04) from 17500. Hand 3410.749530, trial 3410.267 at step 0.001. At the left lip X is −3.980196 instead of −3.833810. Main builds 3380.529 and writes 3000 at step 1000. Its bound is 2943.837–3980.422.

In `proof-E-2-3-10-10.solid.unchecked`, add the 20 × 20 end and space the three sections evenly over the same rise and lean. Hand 3198.029934, trial 3197.144 at step 0.001. Main builds 3160.512 and writes 3000 at step 1000. Its bound is 2755.045–3594.944.

I confirmed all 360 rectangular Shell outcomes on each build with the display worker. Of 346 completed trial Shells, 228 miss the hand figure by more than a step, including finding 1. In 156 the entire independent main interval fits its step. For the other 72 the interval is too wide to settle attribution. I count the 156 as proved regressions. See `changes.tsv`.

**3. The same triangles acquire new points and tags.** In `B-width-4e-10.solid.unchecked`, widen only the upper 30 mm square by 4 × 10⁻¹⁰ mm over a 25 mm rise. Both meshes have ten points and the same sixteen index triples in order. Four points move by up to 1.01 × 10⁻¹⁰ mm and the trial adds sixteen tags. The same failure occurs at 4.9, 6, 8 and 10 × 10⁻¹⁰ mm. The first four pass even the unit test’s rounded-coordinate comparison. Main and trial write 22500, as expected. All 150 Shells build with identical written answers. This violates the explicit mesh rule without a demonstrated loss on those walls. See `threshold.tsv` and `sections.rs:178–188,360–363`.

## Replay and take-outs

- `chamfer_end.tsv`, `chamfer_class.tsv` and `replay.tsv` cover the nine Chamfers, 84 generated Chamfers, skew control, ten saved finishes and three number cases. The nine and 84 hold. The narrow-end wedge remains. Hand 15000 − √725/8 = 14996.634272, mesh 14996.642605, doubt 3.357395, written 15000 at step 10. A through Cut subtracts 100. The control writes 10000 from triangles and 9996.634 exact on both builds. All ten finishes build. Main → trial for `tiny`, `-aux` and `tilt-hole` is 3300 → 3386.667, 3300 → 3388.667 and 14900 → 14998.429.
- `measure.tsv` has 188 cases each in preview and final. All trial figures hold, versus 151 and 180 on main. At 45° the square gives 20303.301 against main’s 22954.951. At +10⁻⁸° it still twists counter-clockwise, at +10⁻⁷° clockwise. At 44° over 0.1, 1 and 25 mm there are 4826 triangles each. Sampled departures are 0.00489, 0.00498 and 0.00499 mm. See `checkties.txt`, `chord.txt` and `distances`.
- Second-read B, `boundary.tsv`. Of 1002 picks, main built 958. All 760 on old corner lines survive. The other 198 are 33 creases × six cases, at least 3.242 mm from a corner line. Each reports “The edge is no longer at the stored point. Pick it again.” Each leaves the unfinished body unchanged. All round-trip. Both refuse 44.
- Second-read C and D, `faces.tsv` and `shell_hole.tsv`. Three squares again have six faces, four called curved, 8746.666667 written 8000. Both point-picked Holes survive. Both side openings and the middle Chamfer are explicitly refused on both builds. Neither offers a whole-side name or sketch support. The trial’s `slope-hole` writes 14998.448 against 14998.447998 by circular segment. `tilt-shell` writes 3143.357 against the parallel limit 3143.356479. Its internal doubt still misses.
- `coarse.tsv` compares five cases, both stages and builds. Concave Chamfer previews 15000 on both and finishes exact 15003.125. Boss previews refused → 27000 and finishes exact 26996.634 on both. Corner Chamfer and two-feature Chamfer are refused → 19980 at both stages. Corner Fillet writes 19979 on both at both stages.

All three take-outs exited 101 with one failed test each, restored individually. Panic excerpts follow.

| Removed | Seconds | Panic |
|---|---:|---|
| Spread, 80-cell test | 7 | `loft_saved_finishes.rs:213:25` narrow at the top, Chamfer preview, written 14996.642605328872 (step 0.001), hand 14996.634272 |
| Identity rule | 5 | `sections.rs:872:17` similar rectangles, 2 sections, lean 0, point 7 is [-11.5, 5.7499999999999964, 25.0], the old rule’s [-11.5, 5.75, 25.0] |
| Tag condition alone | 5 | `sections.rs:877:13` similar rectangles, 2 sections, lean 0, tags |

## A through F

**A.** `class.tsv` has 84,672 combinations. Twelve families plus similar pentagons and asymmetric trapezoids, 2–4 sections, straight or leaning, origin or ±8192.125 on each axis, three scales, three planes and sixteen combinations of order, start corner, winding and reflection. I compared raw f64 points, ordered indices and tags from each build. 60,480 bit-identical, zero ordered near matches, zero reordered sets, 24,192 other triangles. No A wall follow-ups were triggered.

**B.** `limits.tsv`, `threshold.tsv` and `limit_walls.tsv` cover 32 files and 960 walls per build plus 30 control walls. The angle, width and one-corner lean first differ at 10⁻⁹ in the requested sequence, after equality through 10⁻¹¹. Pure translation stays identical through 0.001 mm. The four extra widths are in finding 3. All 64 build pairs reproduce their own bits and all stock figures hold. Including the control, 971 walls build on both, ten only on main, six only on trial, three on neither. The ten new refusals are at 10⁻⁶, six angle, one width and three one-corner lean. The control walls 0.8 and 1.8 give 2195.521 and 4581.107 on both.

**C.** `all_parts.tsv` and `tracked_lofts.tsv`. Eight Lofts in eight of 1345 tracked documents, all bit-identical. All 25 body-row answers match, including subsequent features. No saved file changed. Four of the eight inputs serialize differently from their original formatting or representation on both builds.

**D.** `final.tsv` contains 1335 display-worker outcomes per build, including the tracked rows, 1257 replay documents, threshold files, five comparisons, nine saved Shells, six size checks and one extra tilt. Main has 163 exact, 1122 approximate and 50 refusals. Trial has 163 exact, 924 approximate and 248 refusals. The difference is the 198 ruled picks. I used zero sketch miss for these engine readings.

**E.** `walls.tsv` covers 24 Lofts × 30 walls on each build. I integrated signed horizontal sections of each mesh and cross-checked projected triangle area times mean Z. For the trial I also integrated the ruled polygon areas at each pair’s ends and midpoint by Simpson’s rule. Maximum discrepancy was below 6 × 10⁻¹¹. All stock figures hold. For rectangular cavities I moved each side plane inward by the wall, intersected neighbouring offsets and integrated width × depth above the floor. For the general bounds, the cavity at each height must fit after horizontal erosion by a wall-radius disk. I bounded its area by the disk isoperimetric inequality. For the opposite bound I contracted each section toward its moving centre enough to clear all side planes within one wall’s height. `walls.py` records the construction.

Main built 720, none at or above stock and none decreasing. Trial built 706. Two equal stock, none exceed it, and the next walls 1.8 and 2.0 decrease. All other mesh volumes fit the general bounds. Rounded answers alone tie or fall 510 times on main and 238 on trial. The table flags these separately.

All 14 trial refusals say “The shell walls do not close. Change the thickness or choose another opening.” For different proportions these are three sections leaning at 0.6, 0.7, 1.1, four straight at 1.1 and four leaning at 0.3, 0.4, 1.2, 1.5, 1.7. For the extra collinear point they are three straight at 1.1 and four straight at 0.3, 1.5, 1.8, 3.0. They concern changed solids under N-621.

**F.** `record.tsv` checks 25 changelog claims. The printed square examples hold. The general 1.7 m chord claim fails. In `large-1300.solid.unchecked`, turn a 1300 × 130 rectangle 76° over 700 mm. One mesh edge midpoint is at least 0.0244219 mm from the ruled surface. A 1200 × 120 rectangle at 75° over 600 mm gives 0.02229 mm. Main builds different solids. The trial volumes hold. The 64 limit applies per piece between seams. The 1700 square has 133 intervals along one side. See `large.tsv`, `nearest.txt` and `cut_counts.tsv`. The tie band and identity exceptions above also need qualification. Main’s 10⁻⁵° Shell doubt rose from the recorded 55.224 to 106.459 and now covers the difference. At 10⁻⁴° the trial gives 3134.124 ± 89.124, written 3000 at step 1000. The entry says 3100 with doubt 37.889.

## Main has it too

The square-ended cutter leaves the wedge on the skew control. Main shares the three-square face grouping, missing face support, and the three-circle estimate 16235.266 ± 3636.243 against 19896.753, written 20000. These are separate from the trial regressions.

## Trial runs

Release, offline, four build jobs and four test threads, one Cargo command at a time. Seconds from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine, no fail fast | 0 | 503 | 0 | 0 | 397 |
| Five model Loft binaries | 0 | 35 | 0 | 0 | 385 |
| Two corpus tests | 0 | 2 | 0 | 0 | 229 |
| Volumes gate | 0 | 39 bodies | 0 | 0 | 107 |

**Not run.** No full app or model suite, guards, app take-outs, demos or historical cutter rebuild. I did not submit every twisted-square and hexagon sweep cell separately to the display worker, solve those cavities exactly, prove a global chord maximum, or exercise fresh Pattern and Mirror pick chains. Whole-face attachment was unavailable. Main’s remaining 72 intervals are inconclusive.

**Needs a window.** No app or window was started. Check Properties and the filled openings in the two saved failures, the exact-body transition, visible notices and actual Save bytes in the hidden pass.

Both worktrees ended with empty `git status --short`. No commits.
