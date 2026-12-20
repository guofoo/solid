Not clean

Review CQ, second read of `8f79b3fd` against `54dcd8fe`. Started Sun Dec 20 07:57:16 PST 2026. Finished Sun Dec 20 09:40:36 PST 2026.

**Hold law V.** The four old failures are fixed. Three new classes of synthetic input pass `verify` on the trial and fail on main. I found no app command that generates these inputs, no loss of work and no new wrong exact result among the real builds. The bevel repair corrected or refused all 26 wrong exact results in my comparison.

## New findings

1. **A tilted plane can exceed the distance limit.** In `vendor/csg_brep_model/src/ops/shell_check.rs:1459–1468`, the plane branch of `matches_parent_bounded` tests the candidate at its midpoint. A permitted small angle can use up the remaining distance budget before the edge.

   Start with a centred 40000 × 40000 × 10 mm box, open +Z, wall 2. On the parent and the retained underside use the same biquadratic spline with only the middle control point lowered 0.00000016 mm. All edges stay fixed. Boolean-cut the square cavity of half-width 19998 with a planar floor at z = −3 + 10⁻⁶(0.62 + 0.70 y/19998). At x = 0, y = 18000 both projections classify inside the face. The underside is at −5.0000000076. **The gap is 2.000001257663 mm. The maximum is 2.000001 mm.** The kernel integrates 3202560892.246059 mm³, against 3202560892.246054 for the tilted cut and 3202559872.000 for the requested offset. The latter subtracts the inset cavity, integrating the small bow over both rectangles. Three of six cases in `wedge.tsv` show this new false acceptance. See `review_cq2_wedge.rs` and `plane.tsv`. Bound the plane separation over its trim, including the slope times the distance from the midpoint.

2. **A shifted cone axis breaks the angle bound.** In `rev_bound_against_cone`, the shift enters the distance calculation at `shell_check.rs:1075`, but the angular calculation at 1111 omits the rotation of the radial normal caused by the shift.

   Chamfer the top of a radius 12, height 20 cylinder by 1.5 mm. Subtract a radius 10, height 16 cylinder starting at z = 2 with top chamfer 1.5 − 2(2 − √2). Shift the entire cutter +0.00000025 mm in X. Write its straight bevel generator as three degree-4 spans. At a quarter turn, radius 9.835786438, z = 17.835786438, the expected angular miss is approximately shift/(√2 × radius). **Measured 1.79728 × 10⁻⁸ rad, certified at most 3.921 × 10⁻¹³, allowed 10⁻¹⁰.** Thirty of 33 angular stations fail the point check. Volume remains 3943.301448 mm³ by build and hand. This also passes with a 10⁻⁸ mm shift. See `E.tsv`, `E_normals.tsv` and `review_cq2_closed.rs`.

3. **A generator can double back.** On the same stock open the bottom, wall 2. Use degree 4, breaks at 0.317 and 0.347 and straight spans travelling through fractions 0, 0.42, 0.30, 1 of the bevel. Repeat on the parent alone. Both pass. On the reverse span the oriented normal has dot product −1 with the required normal, an error of π radians instead of zero. Both volumes still read 3314.982918 mm³, as for the regular bevel. This is a folded synthetic surface. The midpoint orientation check near line 1000 cannot establish orientation across a join with a discontinuous tangent. Check it on each span. See `B.tsv`, `E_normals.tsv` and `review_cq2_repeat.rs`.

For these comparisons I ran the `verify` function from `54dcd8fe` alongside the trial’s on the same constructed bodies. The carrier reader and comparison are unchanged. The reproducer files and logs are in `read2/`.

## Replay

- `synthetic.tsv` records four refusals for the 0.08 mm floor bump, bored floor, spline ridge and parent bump. Both on-station controls were refused too.
- `certificates.tsv` covers the same 66 faces as before. The old sample maxima reproduce exactly at 4.97156 × 10⁻¹⁰ mm and 3.75687 × 10⁻¹¹ rad. Including the parent, the largest new bounds were 1.85846 × 10⁻⁸ mm and 3.76380 × 10⁻¹¹ rad. Zero exceeded half either tolerance.
- I integrated the circular heights over the stock and inset widths with 2048-panel Simpson quadrature. `fresh.tsv` and `extra.tsv` reproduce the first trial’s routes and numbers. **No formerly exact case lost its route.** All 252 rows newly exact relative to today’s main were within half a displayed step.

| Rows | Main exact | First trial exact | Trial exact | Trial within half a step, exact | Within half, triangles |
|---|---:|---:|---:|---:|---:|
| 72 | 3 | 63 | 63 | 63/63 | 5/9 |
| 312 | 96 | 288 | 288 | 263/288 | 24/24 |

Of 109 tracked Shell rows, 108 match byte for byte in route, volume, area and words in `main_parts.tsv` and `trial_parts.tsv`. All final replies were exact, including the suppressed row’s displayed body. Only `demos/fixtures/history-plate.solid` item 13 changed. The figures below are volume in mm³ and area in mm².

| Plate | Main | Trial | Hand |
|---|---|---|---|
| Original | 20030.879 / 20749.700 | 20034.231 / 20737.472 | 20034.230796 / 20737.471599 |
| Union X = −8 | 19685.304 / 20366.426 | 19688.656 / 20354.197 | 19688.655604 / 20354.197296 |

## Take-outs

Each was restored before the next. All six failed on content. These are the first relevant panic lines from `out*.log`.

| Removed or bypassed | Panic |
|---|---|
| Plane | `cell whole_u_span side=candidate deg=3 height=2e-6 (vol=5632.000009, dz=2.0000000011677344e-6) must be refused` |
| Cylinder | `cylinder bump mid_40_1e-3 candidate native_deg h=2e-6 (measured=1.999973855086084e-6) must be refused` |
| Cone | `cone bump candidate h=2e-6 (measured=1.9999999973227494e-6) must be refused` |
| Knot range | `revolved face with uv_domain past generator knots must be refused (Item A, v2)` |
| F alone | `boss t=1 r=0.8 n=1: thin shell must not be published as exact (volume=30758.971953088912)` |
| K alone | `original: expected exact, got Some("the shell wall measures 1.878 mm at [16.0 28.0 -3.9], thinner than 2 mm")` |

## A through I

**A.** `A.tsv` has 200 cells with measured heights. The 160 hidden bumps in the interval [0.317, 0.347] on cylindrical splines, extrusions, cones and curved generators, parent and candidate, all failed verification. Heights were 0.000002, 0.00001, 0.001 and 0.08 mm. Of 40 unbumped controls, 24 passed. All ten degree-9 controls and six cylindrical B-spline parents without a usable reference were refused. `A_depth.tsv` has 16 depth checks. The 7.45506 × 10⁻⁸ mm wave needed depth 5 and was refused at the production cap of 4. The over-angle wave failed through depth 6.

**B.** Of 24 fitted-parent cases in `B.tsv`, three straight controls at degrees 2, 4 and 8 passed at 3314.982918 mm³ by build and hand. Degree 9, all 16 hidden bumps, the 0.01 mm middle deviation, ends 0.0000005 mm apart in height and the 24 mm move across the axis were refused. The fourth acceptance was the reversal above.

**C.** All six `C.tsv` point discrepancies exceed the 1.77636 × 10⁻¹⁵ mm allowance. For base radius 1 and far radii 10⁶ and 10⁷ they reached 1.00819 × 10⁻⁹ and 9.90009 × 10⁻⁹ mm. At height 10⁹ and far radius 2 the discrepancy was 3.57628 × 10⁻⁷ mm, almost entirely axial. The allowance alone is insufficient. I found no false distance acceptance here. The cone calculation separately includes the far coordinates in its rounding term. All 12 cone comparisons displaced by 1.001 or 2 millionths and all 26 out-of-distance cylinder comparisons in `C_cylinder.tsv` were refused.

**D.** `D.tsv` has 18 real intersection-trimmed stocks, open or closed. All 18 built on both trials with the same volumes. In `D_long.tsv` I separately cut a radius 12 × 20 cylinder with a radius 10 cone trimmed to z = 2 through 18. Six of 15 synthetic candidates passed the first verifier and failed today’s, as on main. These are heights 100000 and 1000000 mm, each at slopes 2.5 × 10⁻¹¹, 5 × 10⁻¹¹ and 9 × 10⁻¹¹. Each built at 4021.238597 mm³ against 1280π by hand. A diagnostic run restricting the proof to the face recovered the four lower-slope cases. No real Shell command lost its exact route.

**E.** `E.tsv` includes 12 trials against the separate axis limits and 12 against the combined terms. For this 45° generator I used fractions 0.5, 0.9, 1 and 1.1 of 10⁻⁶/(2 + 1/√2) mm for shift and 10⁻¹⁰/2 rad for turn. Shift, turn and both passed at the two lower fractions and failed at the two upper ones. The two turn-only passes were right. All four passes involving shift exceeded the angle limit. Five additional closed cutters and the two reversals are recorded there.

**F.** `F.tsv` and `F_check.tsv` cover 94 cases including boxes, cylinders, round and concave edges, zero through three openings, and the two plates. I subtracted the inset sections, using surviving bevel leg max(0, c − (2 − √2)t) away from an opening. The dropped corner’s gap is (2t − c)/√2.

| Outcome from main to trial | Count |
|---|---:|
| Right to wrong or refused | 0 |
| Wrong exact to right exact | 19 |
| Wrong exact to truthful measured refusal and triangles | 7 |
| Right on both at the displayed precision | 50 |
| Refused on both | 18 |

All seven measured refusals were closed shells, four boxes and three cylinders. K does not run there. F caught each thin exact result. At c = 1.5, t = 2 the closed box changed from 38739 and a 1.767767 mm corner to a measured refusal and triangles at 38740.941559, matching hand. The reported sample need not be the thinnest point. The closed radius 30 cylinder at those settings shows “about 31000” for 31518.447367 by hand, 0.518 displayed steps off. All 63 trial exact rows were within half a step. The seven refusals establish that the exact result was withheld. They give no guarantee of exact thickness on the triangle replacement. In `F_lip.tsv` all three legitimate opening controls passed. In `F_feet.tsv` a foot on or outside an edge passed and a foot 0.1 mm inside at a 1 mm gap was refused. F produced no false refusal in these six tests.

**G.** I integrated the plate deck, holes, circular root, boss and bevel before and after the inset. The 0.328427 mm surviving leg accounts for the volume change. `main_G.tsv` and `trial_G.tsv` record the repository search including rounded forms. Only `demos/v0.16.sh` lines 106, 113 and 127 pin these volumes in executable checks. The new volumes replace the old ones at all three sites. The changelog retains the original value for context. Other references are historical decisions and notes. I found no stale pin in the app, model tests, README or gate.

**H.** `H.tsv` times 50 unsuppressed tracked Shell calls using process CPU. Main used 5.619212 user + 0.052783 system = 5.671995 s. Trial used 4.033367 + 0.084766 = 4.118133 s. For a displaced and rotated 132-face result against a 64-sided prism, `H_refusal.tsv` averages ten verifier refusals at 0.010317 s on main and 0.006862 s on trial. These are single paired runs on a shared machine.

**I.** `I.tsv` checks seven claims across both entries. The bevel figures and 1.768 mm old corner agree. “Whenever” and “every” overstate what the sampled thickness check establishes. The script checks only the volumes. The arc example gives 3392.056427 and 2240.003868, shown as 3392.06 and 2240, with the inner crown at 18.001 mm. Three openings give “about 1920” and 18 mm. The flattening caveats reproduce. Both examples are readable without kernel terminology. The whole-surface assurance needs qualification given the findings above.

## Main has it too

`half_step.tsv` names all 29 unchanged exceptions. Four are triangle results and 25 are exact at chord 200, of which 19 miss by more than one step. At bow +0.00002 with one opening both show 230500 against 230500.013776. Both also accept the strictly planar control in `wedge.tsv` at 2.000001250063 mm. The unreadable curved parent used in finding 1 is what changes the verdict between builds.

## Runs

Release, offline, four threads, one build at a time. Seconds are from `date`. `runs.tsv` and `times` give each invocation and `*.log` its output.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Restored shell check and Bernstein | 0 | 13 | 0 | 0 | 24 |
| Engine, no fail fast | 0 | 495 | 0 | 0 | 569 |
| Volumes, 39 compared, 0 skipped | 0 | 13 | 0 | 0 | 67 |
| Whole facade | 101 | 59 | 0 assertions, 1 aborted | 10 | 1855 |
| Tangent test, four groups, each | 0 | 1 | 0 | 0 | 214 / 251 / 255 / 232 |
| Plane, cylinder, cone, knots out, each | 101 | 0 | 1 | 0 | 4 / 2 / 3 / 2 |
| F out | 101 | 1 | 2 | 0 | 126 |
| K out | 101 | 0 | 3 | 0 | 769 |

**The whole facade run failed.** The 1800 CPU-second limit stopped `kernel_tangent_end` with signal 24 during `a_fillet_ending_where_the_face_beside_it_narrows_to_nothing_builds`. A private copy split only the input list into four sequential groups under the same limit. All 4032 distinct cases started and finished once in that replay, with the original checks passing. The single full run remains red.

I discarded the first instrumented `trial_matrix` and `trial_extra` results because a cloned-face diagnostic propagated errors. The corrected sample replay and independent bound print agree on routes with the untouched runs. No individual probe remained unfinished.

**Not run.** Kernel and whole model suites are assigned elsewhere. No app test binary or guards. I completed the requested non-window probes. I did not test the synthetic deformations through an app command.

**Needs a window.** All demos including v0.16, live labels, frames and the interactive save and export sequence were omitted. No requested numerical cell required a window. I used final display-worker replies and the display formatter.

`git status --short` was empty in both worktrees at hand-back. Nothing committed, pushed or published.
