# shelldrop1 · stage 1 · N-548

Start Sat Dec 19 12:59:17 PST 2026. End Sat Dec 19 14:17:44 PST 2026. Worktree `shellW` at `12fbeb1d`.

## Other wrong figures first

**Five ordinary triangle builds retained the entire opening face.** On an 80 × 60 × 40 block with all four top edges chamfered, bottom open, t = c = 1, all three routes wrote 191881.333 mm³ for 17025.141. At t = 2, c = 1.18, both triangle routes wrote 191835.103 for 33147.111. The 3200 mm² bottom remained. I found no distinct cavity vertex to measure. At t = 2, c = 1.6 the triangles wrote 106676.004 for 33030.714 even with a measured 2 mm gap. I did not isolate the operation inside the planar construction.

`stage1_other2.tsv` lists 754 triangle rows. Against the exact stock 738 miss a volume or area step. Of these, 282 wedges agree on their own stock. The triangle Chamfer sets back c along each side, while the exact one uses c cot(α/2) at included angle α. Sixteen more cone rows miss only on their own stock. That leaves **472 misses against the triangle route’s own input**. Both comparisons are in the table.

## History plate, item 13

`stage1_drop_replay.tsv` has the three routes and the edited control. Hand volume is 20034.230804 mm³ and area 20737.471601 mm². The offset has four sides, three R3 corners, two R5 bores, deck, R5 boss root, R10 barrel, bevel and cap.

| Route | Result | Written volume / area | Steps | Smallest measured wall |
|---|---|---:|---:|---:|
| new | exact, 32 faces | 20030.879 / 20749.700 | .001 / .001 | 1.767767 mm |
| for_command | triangles, 95 groups | 20000 / 20800 | 10000 / 100 | 1.819796 mm near a bore |
| mesh_only | refused, “Checking the named face or edge.” | — | — | — |

The exact inside extends the cylinder and cap to (r,y) = (10,28). The bevel should run from (10,27.671573) to (9.671573,28) on r + y = 40.5 − 2√2. The gap is (40.5 − 38)/√2. The excess cavity is πb²(10 − b/3) = 3.351562 mm³ for b = 0.328427. The command result is within both coarse steps. Its boss samples reach 1.930137 mm under the bevel and do not show the prescribed offset there.

## Class

`stage1_drop.tsv` has 17 stocks × 4 walls × 14 ratios × 2 opening sets × 3 routes = 5712 rows. **134 of 1075 exact answers dropped a surviving bevel**, 131 on new and three on for_command. Every one was thin and missed a written step. The other 941 exact answers agreed. Triangles gave 2470 within a step and 738 off. There were 1429 refusals. All builds had hand figures. `drop_unscored.tsv` separates 363 refused opening limits with no assigned figure.

Counts below are dropped / exact. Each kind has 336 route rows and each ratio 408. `drop_kinds.tsv` and `drop_ratios.tsv` include the triangle and refusal counts.

| Kind | Dropped / exact | c/t | Dropped / exact |
|---|---:|---:|---:|
| Boss bevel | 6/9 | .2 | 0/91 |
| Cylinder bevel | 10/14 | .4 | 0/47 |
| Block edge | 33/73 | .5 | 0/47 |
| Four top edges | 17/41 | .55 | 0/47 |
| Wedge bevel | 14/54 | .58 | 2/49 |
| Cone rim | 12/16 | .59 | 32/79 |
| Revolve slant | 10/28 | .6 | 32/79 |
| Eight-sided Extrude | 32/72 | .7 | 34/79 |
| Boss round | 0/78 | .8 | 28/73 |
| Cylinder round | 0/86 | 1 | 6/54 |
| Block edge round | 0/168 | 1.2 | 0/100 |
| Four top rounds | 0/84 | 1.5 | 0/104 |
| Wedge round | 0/168 | 2 | 0/107 |
| Concave round | 0/168 | 3 | 0/119 |
| Draft | no exact build | | |
| L arm | 0/8 | | |
| T arm | 0/8 | | |

The first observed drops were cones at .58 and right angles at .59. The worst ratio was 0.707107t on a block edge with both ends open and t = c = 0.5. **Where c > t and the exact bevel survived, its leg was correct.** All 282 face spans in 129 rows matched within 0.000001 mm (`drop_legs.tsv`). At a right angle b = max(0,c − (2 − √2)t). For t = 2, c = 2.4 the leg measured 1.228427 mm. The c − t prediction gives 0.4.

`drop_hand.md`, `droptruth.py` and `hand.py` give the sections, opening adjustments and integrals. Subtract the inset volume from stock, add both skins and remove the apertures. A convex round survives above t, a concave radius grows by t, and an arm admits a cavity above 2t. At the largest one-opening Revolve the bore clips the bevel before the cap.

I measured built profile extrema against stock supports. For triangles I measured non-opening vertices farther than .002 mm from the kept stock mesh to its nearest triangle. `drop_under_samples.tsv` lists 915 gaps below t − .00001 mm, including 791 within both written steps. These are sampled minima. The face columns record narrow-feature support and face bounds or raw references. Samples cannot certify entire trims or global minima.

## Cause and reach

`cause_drop.txt` traces bevel 13 through the merge as face 38. In `vendor/csg_brep/src/offset/offset_executive/p2.rs:560–576`, stitching leads to `make_manifold(None,false)`. In `topology/brep/p5.rs:1890–1931` both finite regions survive, the excess ring 0 and cavity 2. Face 38 separates them. Equal keep flags delete it at line 1931, before `shell_difference` at p2.rs:403.

The facade’s `ops.rs:683–703,740–746,844–845,891` accepts the solid and allows .400001 mm slack, so 1.767767 passes. `ops/shell_check.rs:294–406` matches each output patch to a permitted parent, roll or rim. Both extra strips match. No check requires every surviving trimmed input offset to appear.

`stage1_drop_reach.tsv` lists 109 tracked parts. Only the history plate lost a face. The 103 shared enclosures have a floor, four sides and four R3 corners. Three trays have five inside faces each, the rounded closed block has 26, and one Shell is suppressed.

`demos/v0.16.sh:106,113,127` pins the original, edited and edited STL volumes. Moving item 5 to X = −8 gives 19685.304 / 20366.426 for 19688.656 / 20354.197. Line 126 and `crates/model/tests/history.rs:12–36` compare against the suppressed mirror control. The model test has no literal volume. No matching row in `tools/gate/volumes.txt`.

## Private trials

`stage1_drop_options.tsv` counts all class rows against the exact stock. Right means both figures within one written step. No trial refused a previously right row. CPU seconds are medians of three batches of 50 ordinary exact chamfered Shells. Baselines were 1.373 for i–iii and .990 for iv.

| Trial | Off → right | Off → refused | Right → off | Right digits changed | CPU s |
|---|---:|---:|---:|---:|---:|
| i · kernel region selection | 199 | 0 | 21 | 77 | 1.355 |
| ii · distance check | 95 | 6 | 0 | 0 | 1.403 |
| iii · i plus cone recognition | 214 | 0 | 21 | 134 | 1.380 |
| iv · iii plus ii | 214 | 0 | 0 | 134 | 1.012 |

- **i** excludes a finite region when a boundary sample projects within a kept stock trim closer than t − .00001 mm. Of the 134 drops, 106 became right exact, 23 right triangles and five off triangles. The plate’s kernel volume recovered, but the facade could not read face 30. The person got the command triangles.
- **ii** checks inner vertices and one point per inner face at the same tolerance. All 134 triggered it. Of 95 within-step fallbacks, 30 still sampled thin. Another 33 missed a step and six refused. The plate triggered at 1.988941 mm and fell back to triangles. See `stage1_guard_fallback.tsv`.
- **iii** checks unread faces at 9 × 9 parameters against the offset cone and opposite normal. All 134 recovered exactly. It also promoted 21 triangle results to wrong thin exact bodies.
- **iv** caught those 21 and returned them to within-step triangles, all still sampled thin (`drop_iv_fallback.tsv`). Both iii and iv gave the plate 20034.231 / 20737.472 and 2 mm. No other tracked result changed.

**Recommend iv as the direction for repair.** Select valid cavity regions in the kernel, recognize offset surfaces analytically and verify the wall. Trial iv leaves 658 off readings against the reference stock, 446 against each route’s own stock. A production check still needs trim coverage and a safe fallback.

The four trials each passed 103 selected engine tests and five named facade tests. The standalone kernel build initially lacked the local smallvec mapping. With `localfix.toml` the kernel change passed 37 tests filtered by `shell`. `drop_test_names.tsv`, `stage1_drop_changes.tsv`, `drop_replay_options.tsv` and `drop-i.diff` through `drop-iv.diff` retain the details.

## Walls check

On 1568 flat for_command and mesh_only rows, **5 refused 535 of 1085 right readings** (190 L, 184 T, 70 edge, 66 octagon, 25 top). Counting wedges on their own stock raises that to 681. **5b refused ten** (six draft, four top). See `plane5_right_refused.tsv`, `plane5b_right_refused.tsv`, the corresponding `sameStock` lists and `stage1_plane5_all.tsv` / `stage1_plane5b_all.tsv`. The plate was unchanged.

5b requires kept stock planes and reversed cutter planes with any of four triangle samples inside stock. It caught all 72 lost replay rows and 120 of 123 lost class rows. I used the 27 replay recipes and 80 class recipes covering each loss and its immediate row neighbours on three routes. It missed all three `slab-1000000000-2-32` rows and refused three right `hex-1000000000-4-12` rows. Of 33 right rows, 30 stayed right. See `stage1_old5b.tsv` and `drop_old5b_moves.tsv`.

Median CPU seconds per 2000 ordinary triangle Shells were .695 baseline, .692 for 5 and .709 for 5b. Both checks passed the 103 selected engine tests. **Neither plane check is ready.** Check clipped cutter patches and validate the cutter itself. A missing cutter wall cannot demand a partner.

## Limits and state

I ran no window, demos, process listing, Save/reopen, STL export, full suites, full old-class rerun or platform changes. I reused unaffected routes in the private comparisons. I did not prove continuous minimum distances, isolate every triangle discrepancy or try an exactdoubt1 repair. All experiments stayed private. No commits. `git status --short` was empty.
