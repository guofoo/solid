# `mitretopo1`, stage 1 (`a7c7d99f`, six trial commits on `mitrefall2` `a54c2db2`): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report-t1.md`; the Codex engineer of `ribdraft1` and `mitrefall2`, a resume, sandbox on, 2026-12-22 22:32 to 2026-12-23 00:29). Its tables and its analysis programs are in `mitretopo1-stage1-evidence/` (the `t1-` tables, `topotables.py` and the small logs; files over 300 KB left out and named in `left-out.txt`, but `t1-all.tsv`, `t1-protected.tsv` and `t1-declines.tsv` are kept compressed as `.tsv.gz`). The message it answers is `docs/notes/2026-12-22/mitretopo1-stage1-message.md`. Nothing of it merges: a measurement.

---

**All four trials still write the same six exact-route misses. None adds a miss against the written step.** The cutter loses neighbours when a step fills, pockets meet, a bevel disappears or a notch splits the cavity. Four planes can also separate at a seam or remain together at an apex. Trial D recovered 726 of 786 refused entries, including all 33 entries of the eleven named parts. Two recoveries, both F7, lose a real edge in the Boolean. I recommend D’s constructions with the original contact tolerance. That would recover 724 and leave 60 closed openings and two short bevels refused.

## 1. Where the cutter stopped

I counted the 1,128 matrix entries and the reviewer’s 30, 90 and 36 entries separately, including repeated documents. Law M refused 728, 16, 36 and 6 respectively. In the matrix, 475 had erosion readings, 250 were already refused and three had no old result.

| Exit in a54c2db2 shell/mitres.rs | All refusals | Of the 475 |
|---|---:|---:|
| 227, more than three planes at one corner | 61 | 31 |
| 280, a moving corner touches another face | 358 | 234 |
| 283, the moved rings cannot be filled | 367 | 210 |

The exit depends on which face is visited first. For example, a 4 mm boss at a 2 mm wall can leave two coincident sides or a zero-width cap. `t1-summary.tsv` gives the 17 classes, exit counts and smallest example by unshelled volume with both plane figures. `t1-events.tsv` and `t1-declines.tsv` identify each refusal. `t1-examples.tsv` gives the full readings of the examples.

## 2. Erosion against planes

Of 786 entries, old erosion wrote 60 inside their steps and 463 outside, refused 260 and left three unmeasured. Of the 523 returns, 46 matched the available plane integrals within 0.00001 and 477 missed. Six matches had covered openings. I used the matrix plane integrals, the reviewer’s volume arithmetic and independent section areas in `topotables.py`. For the side-open notch the back stays fixed, so the inset depth is 60 − t. The reviewer’s old item 4 and notch files give volume only.

**Correction to stage 2.** Six of the 16 apparent raw misses inside the step are good mesh integrals. On `wedge_flush_4` and `wedge_flush_4.05`, all three entries, I previously compared the display estimate including its facet correction. At 4 mm the mesh gives 163553.995865904 mm³ against 163553.995865870 by planes. The estimate is 163507.116945478. See `t1-rawflips.tsv` and `t1-erosion.tsv`.

Two useful restricted cases explain 17 matches each. For these chamfered orthogonal prisms the sweep projects to the full XY square because every bevel constraint admits that square at zero Z. The straight sides therefore erase exactly the square strips around the footprint. The surviving rectangle lies inside the shifted bevel planes. For the single-axis slopes with isolated filled bosses, the offset solid is an XZ section times the full Y interval. Its highest point can reach both Y extremes, so an 8 mm boss leaves no positive-width cavity at 4 mm or more. The distant slope cannot shorten the shoulder sweep across Y. Neither argument licenses erosion on arbitrary stepped stock.

## 3. Cumulative trials

| Tree | Within | Outside | Refused | Recovered from M |
|---|---:|---:|---:|---:|
| M | 492 | 6 | 786 | 0 |
| A | 1118 | 6 | 160 | 626 |
| B | 1179 | 6 | 99 | 687 |
| C | 1212 | 6 | 66 | 720 |
| D | 1218 | 6 | 60 | 726 |

- A pairs rectangular caps with shoulder holes, discards filled sections and joins overlapping equal-depth pocket exclusions with a common span.
- B splits the two ends of a flush step into pairs of three-plane intersections. A common apex survives only if all four shifted planes agree.
- C reconstructs surviving prism sections, clips the two notch flanks independently and checks disappearing local roofs. It also retries a vertical bevel at 1e-10 mm contact tolerance.
- D lets two supporting neighbours prove a bevel redundant even when the bevel itself does not support the other arm of a U. It rechecks the inset vertices.

`t1-all.tsv`, `t1-classes.tsv` and `t1-outside.tsv` give each result, group and exception. The six are new and cmd on `loft_flush_0.05`, `loft_flush_3.95` and `wedge_flush_0.05`. No previously successful reading changed. The trial raw columns record unrounded display estimates. `t1-integrals.tsv` separately checks D’s 1,224 body integrals. All 724 recoveries other than F7 agree within 0.000001 mm³ and mm². Eight existing sampled Loft entries also miss the body integrals inside coarse steps.

## 4. The eleven parts

`t1-named.tsv` lists all three entries per part with written figures, steps, routes and refusals. Each row below first builds on all three entries at the indicated trial and stays built thereafter.

| Part | First | Plane mm³ | Written mm³ |
|---|---|---:|---:|
| wedge_one_4.05 | A | 165054.872251 | 165054.872 |
| wedge_touch_4 | A | 163937.995866 | 163937.996 |
| wedge_touch_4.05 | A | 165822.872251 | 165822.872 |
| stepped_one_draft_w4.5 | A | 60034.188146 | 60034.188 |
| mirror_draft_boss_w4.5 | A | 58413.876291 | 58413.876 |
| L_1chamfer_w8.5 | C | 53960.5 | 54000 |
| L_2chamfers_w8.5 | C | 53928.5 | 54000 |
| T_1chamfer_w8.5 | C | 67270.5 | 67300 |
| T_2chamfers_w8.5 | C | 67222.5 | 67000 |
| U_1chamfer_w8.5 | D | 82646.5 | 82600 |
| U_2chamfers_w8.5 | C | 82614.5 | 83000 |

## 5. The 463 wrong readings

`t1-protected.tsv` covers 444 matrix entries, ten from item 2, three Loft boss entries and six notch entries. A through D respectively recovered 408, 430, 436 and 436 within step. Every remainder refused. No old wrong pair recurred. On 18 flush entries the same rounded volume survives with a corrected area. The 10° side-open notch at 4 mm now writes 50403.592 mm³ against 47145.278 before. The reviewer’s item 2 main file contains six refusals and ten inside, differing by one each from its prose.

## 6. Keep the late refusal

Twelve of 54 placements reached the arm. A single outward-drafted 80 × 60 × 40 mm block with one 20 × 12 × 12 mm Rib, bottom open, wall 6.5 mm, translated 60,000,000 mm in X inside Shell, suffices. Rounding exceeds 1e-8 mm and closure and volume pass. Removing only `mesh_engine.rs:1204` on the base gave `topo_far.rs:39:19`, `far erosion published at 92324.81936721808 mm³`. Restored, the test passed. See `t1-late.tsv` and `far_decline_after_closure`.

## 7. Controls and runs

Every trial matched 23,291 engine calls, 10,028 model calls and 218 builds of 109 tracked Shells against the stage 2 head, including steps, errors, routes and sentences. See `t1-{A,B,C,D}-pairs.tsv` and the corresponding empty diffs. Each passed 16 engine tests, 48 model and tracked tests and 39/39 volumes. The baseline class run passed. Each trial class run exited 101 because four of five `shell_mitres` tests pin the old refusals. The reviewer and far probes passed. I left those assertions intact.

`t1-ledger.tsv` records starts from date, commands, exits, counts, elapsed and CPU seconds. Three C analysis commands failed after a panic interleaved with one trace. I rejoined the fragments against the independent reading and reran the comparisons successfully. The extra erosion replay reached its 540 CPU-second limit after 840 entries, signal 24. A restricted run collected all 127 outstanding returned bodies and failed the old outcome assertions. I skipped the three previously killed `draft-2_four_3` erosion entries. M and all trials measured them. No app, window, demos, merges or vendor changes. All builds were release and offline with both thread limits set to four and 120 CPU seconds for exact requests.

## 8. Cost

Mean thread CPU per fresh triangle build on the reviewer’s twenty parts, five repetitions each, was 2.544 ms on M, 2.710 on A, 1.655 on B, 2.017 on C and 2.152 on D. These include tracing and exercise unchanged successful paths. They establish no speedup. See `t1-cost.tsv`.

## 9. Recommendation

Carry the section and neighbour constructions into a repair with explicit shape checks. Keep Law M elsewhere and omit C’s tolerance retry. In both F7 documents the cutter has all four expected endpoints within 3.6e-15 mm. After Boolean difference two are missing by 8.28427e-9 mm, the full edge length. The Rib volume is high by 0.000007073 mm³. `t1-short-edge.tsv` records 22 probes before and after the Boolean. The evidence locates the loss before display. I did not isolate a kernel function.

Excluding those two returns projects **1216 within, six outside and 62 refused**. This is a row-wise projection from D, with 60 closed openings and two F7 bevels left refused. The axis-aligned trials are measurement code only. No fifth build or general rotated-stock sweep was run.

`git log --oneline a54c2db2..HEAD`

```
a7c7d99f Trial D: test bevel redundancy using only the two bounding supports and inspect the short edge
2ba551b9 Trial C: resection prisms after arms or bevels vanish, split notch flanks and test near contact
c51c30d5 Trial B: split a four-plane seam at the inset or keep a common apex
2c83139e Trial A: reconstruct rectangular levels after steps fill or pocket exclusions join
89a3e266 Trial: exercise the late refusal on a translated filled rib
37675d3e Trial baseline: trace cutter exits and replay reviewer, model and tracked documents
```

`git status --short` was empty. Every foreground command finished. Nothing of mine is still running.

