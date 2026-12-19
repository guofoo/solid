# shellsolid1 · Stage 1 · N-552

Start Sat Dec 19 14:29:07 PST 2026. End Sat Dec 19 15:45:18 PST 2026. Worktree `shellW` at `12fbeb1d`.

## Other findings first

**An exact Shell loses 116,150 mm³ in its written volume.** Cell 6019 has four top rounds of radius 6 on 800 × 600 × 400, t = 2, −Y and +Z open. Final and command write 2,428,736 at step 1 and area 2,551,463.10 at step .01. Hand gives 2,544,886.463 and 2,552,057.130. The cavity agrees within .004 before `vendor/csg_brep/src/offset/offset_executive/p2.rs:403`. After Difference one +Z strip measures 594 mm² against 1,188 opposite. The displayed triangles sum to 2,544,289.778. I isolated the first bad result to that subtraction. The internal trim or integration error remains open. See `special.err`.

`stage1_other3.tsv` has 3,152 rows including the above, other digit and wall discrepancies, opening limits and measurement gaps. A first sweep ended on signal 9. Traced and plain retries each crossed the private 2 GiB limit on recipes 1016, 1592, 2298 and 2299. **Eleven route answers are unmeasured.** A2 built all eleven within both steps.

## Where Shell leaves stock

`stage1_solid.tsv` has 23,403 route rows, including all 828 previous ≥0.5% misses. The 6,720 new recipes cover the three scales, t = .5, 1, 2, 5, fourteen ratios and two opening sets. Prior geometry contributes 1,081 recipes. The rows count route readings, including repeated controls.

| Route | Right | Off <0.5% | Hollow in part | Solid | Refused | Unmeasured |
|---|---:|---:|---:|---:|---:|---:|
| new | 4735 | 887 | 684 | 20 | 1472 | 3 |
| for_command | 4171 | 260 | 1832 | 62 | 1472 | 4 |
| mesh_only | 3325 | 175 | 1831 | 62 | 2404 | 4 |
| All | 12231 | 1322 | 4347 | 144 | 5348 | 11 |

Solid means the stock to a written step, with a distinguishable cavity by hand. Hollow in part is the remaining ≥0.5% written volume band against hand material on that route’s stock. Right requires both written steps within the smaller band. Of 4,347 large misses, nine were exact, 1,867 used planar erosion and 2,471 used a sampled cavity. **1,483 of the sampled readings agree within both coarse steps.** Only 302 of the 2,471 differ by ≥0.5% in the actual triangle sum. A percentage alone cannot prove retained stock.

Even at **8 × 6 × 4**, final cell 1139 writes 190.083 for 55.628 with three bevels, t = c = .5 and two openings. Stock returns occur at every tested wall including 5 mm.

`solid_counts.tsv` gives all denominators. Pairs below count solid / hollow in part.

| Kind | Bevel | Round |
|---|---:|---:|
| One top edge | 8/68 | 0/251 |
| Adjacent | 22/161 | 0/256 |
| Opposite | 24/171 | 0/242 |
| Three | 50/260 | 0/258 |
| Four | 8/340 | 0/255 |
| Vertical | 0/42 | 0/188 |
| Opening lip | 27/642 | 0/338 |
| Prior top | 5/114 | 0/104 |
| Prior edge | 0/3 | 0/68 |
| Wedge | 0/0 | 0/32 |
| Boss | 0/101 | 0/78 |
| Cylinder | 0/63 | 0/102 |

Other pairs are Cut 0/1, six 0/2, eight 0/25, prior octagon 0/6, draft 0/21, L 0/15, T 0/3, cone 0/107 and Revolve 0/30.

| c/t | Solid / partial | c/t | Solid / partial |
|---|---:|---|---:|
| .2 | 3/266 | .7 | 12/348 |
| .4 | 6/285 | .8 | 11/353 |
| .5 | 6/285 | 1 | 12/360 |
| .55 | 3/298 | 1.2 | 10/344 |
| .58 | 0/278 | 1.5 | 14/312 |
| .59 | 24/313 | 2 | 13/275 |
| .6 | 24/296 | 3 | 6/334 |

## Where it goes wrong

`cause_solid.txt`, `solid_steps.tsv` and `solid_first.tsv` give the arithmetic and 44 traces. For 1390, stock minus the inset with b = √2 − 1 gives 191881.333 − 174856.192 = **17025.141**.

* At `crates/engine/src/shell.rs:355–410` the ninth hull of volume 282.781 takes 182375.483 to an open 92064.212. Makepad `csg_graph/src/eval.rs:751–765` subtracts sequentially. `csg_boolean/src/boolean.rs:248–280,415–502` reports 42 lone walls and two label conflicts with closed operands. Erosion ends at a signed 27837.865.
* The Difference at `shell.rs:348` returns 191881.33333333328 against 191881.33333333334. The 5.82 × 10⁻¹¹ difference passes the strict positive, below-stock test at 461–469. On 1416 the result stays open. Its sum at the stock minimum is 136985.797, while the engine writes 106676.004 for 33030.714. Open sums depend on origin.
* Draft 3409 and T 4284 already lose a cut at hulls 3 and 19. Their closed cavities exceed hand by 1020.572 and 78408. The final subtraction balances against those wrong cutters.
* Rounded lip 6630 follows `eval.rs:986–1041`. All 572 deep points remain material. It writes **160080000 for 878842.455**. Replaying the closed grid cutter reproduced an open, nearly intact stock with one more triangle than the engine returned. See `grid6630.err`.

The exact attempt merges and stitches at `p2.rs:560–576` and keeps finite regions. In `vendor/csg_brep_model/src/ops.rs:662–705,740–746,777–787` three cases diverge.

* 7525 leaves .256 mm³ of cutter. The result exceeds t × area, hence “the kernel’s shell stayed solid inside”.
* 7533 has only the infinite region, zero mass and code 1001 before subtraction at `p2.rs:293–308`. `exact.rs:124` reports “the exact kernel could not offset the shell walls inward”.
* 1390 retains the sharp 174876 cavity. The crossing test finds [−38.6, 29, 19], hence “its inside faces would cross”. Earlier trials i, iii and iv fix this row. Trial ii does not. None fixes 7525 or 7533. `solid_trace_trials.tsv` gives the comparison and `solid16.tsv` identifies the earlier 16 recoveries.

## Check before fallback

`stage1_solid_checks.tsv` counts triangle vetoes. CPU seconds are medians per 2,000 ordinary triangle Shells against .586 baseline.

| Check | Solid /144 | Partial /4338 | Lost /195 | Thin /1527 | Right refused /8594 | CPU s |
|---|---:|---:|---:|---:|---:|---:|
| V1 samples | 144 | 3120 | 195 | 1527 | 92 | .693 |
| V2 balance | 144 | 2059 | 51 | 305 | 85 | .977 |
| V3 reconstructed | 144 | 2212 | 195 | 183 | 0 | .602 |
| V4 scoped | 144 | 1867 | 195 | 75 | 0 | .822 |
| V5 plus deep check | 144 | 1870 | 195 | 78 | 0 | .868 |

V1 samples .5t, 1.9t and 3t under each kept triangle centroid and a 3³ grid. It demands air only inside stock beyond 1.74t from every kept triangle, allowing orthogonal mitres and vanished partners. Vertex shortfall tolerance is .00001 mm after excluding near-exterior samples. V2 requires a closed positive tool and balance to 10⁻¹¹ of stock. V3 independently intersects shifted supports or classifies orthogonal cells. V4 limits that to supported planar constructions and handles separate cap islands. V5 also refuses a sampled cavity when every deep point remains filled.

V5 caught **all 1,867 planar partial, 75 planar thin, 123 old class losses, 72 replay losses and 144 tilted slabs**. It refused zero of 33 right neighbours, the 1,085 prior right controls including five exact fallbacks, and 111 tracked triangle readings. V1 refused six right neighbours. V2 refused four prior right controls.

**No general verifier met both criteria.** V5 leaves 2,468 partial readings and 1,449 thin samples on curved stock. Even 85 numerically right class rows sample thin. At 5008 the sampled gap is 1.801 for 2 mm. See `solid_overlap.tsv` and `solid_unseen.tsv`.

## Private trials and order

`stage1_solid_options.tsv` and `solid_moves.tsv` price 23,392 comparable rows after fallback. Right changed counts state or digits. The last column counts selected engine tests passed out of 103.

| Trial | Wrong → right | Wrong → refused | Right changed | Right → refused / off | Passed |
|---|---:|---:|---:|---:|---:|
| A direct | 1740 | 0 | 80 | 0/0 | 102 |
| A2 scoped direct | 2336 | 0 | 170 | 0/0 | 103 |
| B extend planar offsets | 1161 | 0 | 392 | 34/13 | 101 |
| C check V3 | 358 | 2008 | 0 | 0/0 | 101 |
| C2 check V4 | 172 | 1867 | 0 | 0/0 | 103 |
| C3 check V5 | 172 | 1870 | 0 | 0/0 | 103 |

A opened both coplanar islands. C refused the island and a loft. B changed both loft tables. A2 cost .204 CPU seconds and changed 127 right readings’ digits. On 2,000 exact one-edge Shells B took 34.317 CPU seconds against 55.968 baseline in a single paired run.

**I recommend A2 first, then V5 on the remaining constructions, with a separate curved-body measurement.** A2 corrected all 144 solid and 1,831 planar partial returns, recovered 1,019 refusals and corrected the 195 old losses and 144 tilted rows to both steps. All 195 rebuilt rows also had each kept plane and its reversed inner partner in `solid_recount.tsv`. The remaining 36 planar partial returns are lip cases where the inset cannot reach the opening. Keep the exact bevel repair separate. I would not take B.

The check says “The shell did not leave the requested walls and cavity. Try another thickness.” Of 841 planar command vetoes, 513 ended refused, 172 came back right and **156 came back exact but off**. A guard alone still exposes wrong answers.

## Reach and limits

Of 1,345 tracked parts, 109 contain Shell, one suppressed. No active final answer is solid or in the partial band. The three flat trays write 7152, 21312 and 35062.5 against stock 24000, 108000 and 165000, all matching hand. Both triangle routes on `shelled-fillet.solid` write 2400 at step 100 for 2337.569, triggering the percentage band. The actual triangle sum is 2337.787. Of three demo fixtures only the history plate has Shell. Its final 20030.879 against 68393.817 stock and 20034.231 hand remains the known dropped bevel. None of the six trials changed tracked or fixture figures. See `stage1_solid_reach.tsv`.

I reused identical previews and unaffected routes, reconstructed implicit cutters and sampled walls without proving continuous minima. I did not run the eleven missing baseline answers to completion, combine A2 and V5, isolate every Boolean conflict or exact trim, repeat the full old sweep, launch a window, run demos, list processes, test Save/reopen, or run the full suites or volume gate. Private changes are in `solid5-*.diff`. No worktree or platform edits and no commits. `git status --short` was empty.
