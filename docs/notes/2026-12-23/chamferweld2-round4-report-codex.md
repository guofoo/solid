# `chamferweld2`, round 4: the engineer's report (Codex), 2026-12-23

Saved by the architect from the engineer's folder as written (`report4.md`; the Codex engineer of `chamferweld2`, a resume, sandbox on, 2026-12-23 03:08 to 06:29; branch `chamferweld2`, head `6f50c75b`). Its last message is the same text. Its evidence (`r4/`) is beside this file in `chamferweld2-round4-evidence/` (files over 150 kB as `.gz`). Nothing here is checked by the architect yet: decision N-744 is the reading.

---

The kernel’s error follows the orientation of the welded opening and the separation of the shells about their common box midpoint, with a quadratic term in the Z moment. I carried volume, area and first moment through poses and disjoint copies, compared them with the final integral, and added the fitted-trim allowance independently. **Zero readings fell outside their doubts** in the final 3,888-row sweep, 8,716 motion readings and 199 returned DW readings in the correct frame, although four documents still lose a copy on both trees.

## 1. Mechanism

All evidence below is under `r4/`. Before the merge, `mechanism.tsv` had 428 misses on 4e9ff9d7, 360 on the planar stocks and 68 on the stocks with a through hole. For the XZ upright turned about X by 0°, 37° and 90°, the volume differences were 0, −0.001448725 and −0.004000000 mm³ to the digits shown, and translating the single body 20,000 mm changed them by less than 5 × 10⁻⁹ mm³. For two XY V-notches separated along Z by 200, 2,000 and 20,000 mm the volume difference stayed at −0.013499926 mm³ while the centre error grew from 0.001457 to 0.144246 to 14.423117 mm.

`solid_properties_about_mid` uses the box midpoint. In `topology/face/p2.rs` the volume contribution is z n_z dA and the Z moment is z² n_z dA / 2. At ±L/2 the linear terms cancel. For projected opening S per copy and single volume V, the centre term is S L² / (8 V), consistent with S ≈ 0.000675 mm² here. Moving the old integral alone would obscure what the final kernel body measures.

**Separate geometry fault.** On YZ, turn the V-notch 37° about Z and repeat 20,000 mm along X. Pattern and Union, with and without the hole, lose the near shell. On main the plain mesh went from 37 near vertices of 74 at 2,000 mm to zero of 37 at 20,000 mm. See `main-mesh.tsv` and `lost.tsv`. The comparison covers the missing mass but cannot restore the shell. The volume and area round away on those eight readings including reopen.

## 2. Merge

I merged main at 403be523e as 95a49f492 after the first measurement. No conflicts. The kernel was unchanged.

## 3. Repair

The facade keeps the clipped stock’s integral, including its first moment about the model origin. Scale and rotation act on the moment, translation adds volume times displacement, and the volume Jacobian applies to both. Area scales with length squared. A reflection moves the moment across its plane. Only separated shells and clear kept mirrors add their integrals. Touching, overlap or a subsequent cut clears that sum.

For a whole-skin stock I keep the sweep and also compare against the integral before motion. This measures the additional frame error directly. The disjoint sum includes unwelded operands. On a touching join I check the final edge endpoints against their carriers inside the edge and body zones. An arc first snapped there by 0.00001 mm, moving area by 0.000150 mm². Its final doubt is 0.060119 mm². See `join.tsv` and `all-weld.tsv`. The mapped cut retains the full oblique slide.

In `exact.rs` the volume pays the absolute final difference, area covers both the total difference and the sum of absolute face changes, and the centre pays the Euclidean distance to the carried moment divided by its volume, with rounding reserves. The norm covers a further view rotation. In `digits.rs` only the remaining volume errors use the diagonal for the centre. Fitted trims add. No acceptance threshold or route changed.

## 4. DW replay

| Table | Exact | About | Refused | Misses |
|---|---:|---:|---:|---:|
| `final-item4.tsv` | 92 | 2 | 6 | 0 |
| `final-regressions.tsv` with `regressions-world.tsv` | 11 | 0 | 0 | 0 |
| `final-item3.tsv` | 91 | 3 | 3 | 0 |

The original single-upright probe compares a root-local centre with a world-space target. Its raw false flag remains in the original table. Applying `world_matrix`, as Properties does, maps [9.131158, 100, −4.825315] to [9.131158, 4.825315, 100]. The miss is 5.33 × 10⁻¹⁵ mm within 2.85 × 10⁻¹¹. No engine fault there. Both DW replays agree byte for byte. The turned Union holds 72750.006 with 72749.998 ± 0.008000014 mm³. The V-notch pair 2,000 mm apart holds the Z miss of 0.144246132 mm within 0.144246138.

## 5. Generated tests

`all-weld.tsv` has 4,358 cases built and reopened, 8,342 exact and 374 about. All paired readings agree. The lists cover upright, V, square, trapezoid, slanted, arc, bore and rim contacts, both charge kinds, turns and moves, mirrors on three planes, patterns, touching, overlap and mixed Unions. The single-root test places the saved pose explicitly. A second test checks the view transform. The trimmed boss uses independent cylinder slices.

The document cannot save a scale operation. I tested it through the facade graph. In `scales-old-doubt.tsv` simply multiplying the old volume doubt by eight missed four doubled stocks. In `scales.tsv` the final comparison held all 13 and all 13 unequal scales were refused. Two controls without welds use the scaled model allowance. `head-item4-scale2.tsv` extends DW’s scale probe to both charge kinds.

## 6. Take-outs

Each was applied alone, failed with exit 101 and was restored. The restored facade and weld suites passed. Panic excerpts follow. `takeouts.tsv` has the full lines and `out-*.diff` the changes.

| Removed or reverted | Panic excerpt |
|---|---|
| Old measure restored | `430 of 1942 outside, first rim -0.000045 built` |
| Gap for slide | `(15.0, 3e-5, 0.00011591109915468821, 3.0000000219156508e-5)` |
| Whole skin restored | `10 of 1942 outside, first pattern_mirror -0.00001 built volume step 10000 exceeds 100` |
| Triangle area term | `2 of 1942 outside, first ang150 -0.00005 built` |
| All weld charges | `978 of 1942 outside, first ang60 -0.00003 built` |
| Old local carried | `4 of 4 outside, first Some("turn Upright built hand Figures` |
| Maximum for sum | `0.00001 built dV 0.0015148944512475282 +/- 0.0015075327349729408` |
| Mirror box | `incorrect integral sum (mirror, apart) [(true, false)]` |
| Union boxes | `incorrect integral sum (mirror, apart) [(false, false)]` |

## 7. Stability and price

`main-item6-tracked.tsv` and `head-item6-tracked.tsv` are byte-identical across 235 files and 237 roots, 181 exact and 56 refused. `width.tsv` covers 285 fitting cases twice. Volume and area steps held and 20 centre steps improved. Across `prices.tsv` including 1,942 rail rows, all 3,268 routes and all returned raw figures held. Ten rail cases each lost one volume digit twice, listed in `coarser.tsv`. In total 22 centre steps improved.

`final-mechanism.tsv` reproduces all 3,888 raw readings and routes, 3,852 exact and 36 about. `mechanism-cost.tsv` lists 262 coarser volume, four area and 132 centre steps. Volume gained digits on 152 and centre on 250. The three `cost-*.tsv` tables list DW’s five coarser volume readings and two coarser areas.

## 8. Runs and hand-back

`ledger.tsv` gives all 47 runs with the start from date in PST on 2026-12-23, exact command, exit, seconds and counts. Release, offline, four build jobs and four test threads, one cargo command at a time. Probes had bounded loops and CPU limits. Exact builds used 120 CPU seconds.

| Restored run | Start PST | Exit | Passed | Seconds |
|---|---|---:|---:|---:|
| Facade units excluding deadline | 06:25:44 | 0 | 47 | 15 |
| Whole engine including both shell_far | 04:56:41 | 0 | 557 | 1605 |
| chamfer_weld | 05:37:13 | 0 | 10 | 2427 |
| chamfer_runs, chamferend, shell_documents, sketch_file_roundtrip | 05:23:26 | 0 | 19 + 2 + 30 + 7 | 662 |
| volumes.sh | 05:34:28 | 0 | 39 bodies | 123 |

The first mesh diagnostic used private bounds and failed to compile. I measured the public vertices. The initial curved-motion and turn tests failed on two and 44 readings. The join diagnostic unwrapped an oversize refusal. Its in-band measurements were repeated. A script missed the moved skin-code marker and stopped before mutation. I fixed the marker. The shell refused raising a nested CPU cap to 3,600 seconds, so that invocation stopped before cargo. The reviews ran under 2,400 seconds. The scale control failure and deliberate take-outs are above.

No raw figure moved. The repository search including app and demos found no example pins in either, recorded in `search.out`. I skipped the deadline test, app, app tests, windows and demos as instructed. I did not run kernel tests because the kernel did not change.

The complete `git log --oneline 4e9ff9d7..HEAD` is in `log.txt`, including main’s merged history. Vendor commits are f586ab190 for transport and contact and 6a85f937a for facade tests. The others on this branch are 95a49f492 for the merge, a48ffdc67 for engine doubts, 165da1e08 for the tables and 6f50c75be for slanted overlap. `git status --short` is empty on chamferweld2. Nothing of mine is still running.

## 9. Changelog

Properties now accounts for a Chamfer after turns and copies, so the two turned uprights read 72750.0 mm³ to a tenth, covering 72750.006 by hand. A separate Union and Pattern fault remains open where a turned V-notch copied 20 m away can lose the original.
