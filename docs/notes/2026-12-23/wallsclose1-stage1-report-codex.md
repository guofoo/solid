# `wallsclose1`, stage 1 (a Shell from triangles whose walls fit is refused with "The shell walls do not close": the cause, the class, two trials; branch `wallsclose1` `00bf9864`): the engineer's report (Codex), 2026-12-23

Saved by the architect from the engineer's `report5.md` as written (the Codex engineer of `shellcover1`, a resume, sandbox on, 2026-12-23 00:57 to 03:57; the brief is `docs/notes/2026-12-23/wallsclose1-stage1-message.md`). Its tables, logs and the two smallest failing inputs for the platform's owner are in `wallsclose1-stage1-evidence/`. The architect's reading and ruling are decision N-736.

---

The Loft first breaks at the eighth erosion difference, where two closed meshes give an open cutter. The cylinders first break at the union of the sampled cavity with the opening prism, which already extends 1 mm past the pick. The final differences inherit broken cutters, and the engine correctly refuses the open results.

**Figure warning.** Ten straight Sweeps have a volume estimate outside its stated error. At 0.7 mm the raw volume and hand both give 1333.052 mm³, but the estimate is 1333.051978987 ± 0.000020033. All ten round correctly at 0.001 mm³. See `s5/sweep-misses.tsv` for walls 0.7, 0.9, 1.2, 1.4, 1.7, 1.9, 2.2, 2.4, 2.7 and 2.9. The older stage 3 stock-frame control number 3 also misses its recorded bound, 7677.599714042 ± 0.000000038 against 7677.6, within step. That is an archived Boolean reading.

## 1. Where closure is lost

Measured from `d0ec362f` with the test alone. Tables and logs below are in `s5/`. `mainLoft.tsv` and `mainCyl.tsv` give every attempt in order, including sentence, input and output counts, closure, hand figures, cap area, widest opening and longest unmatched edge. M forces triangles and N allows exact. Width is the largest gap between cap intervals at the midlevels between consecutive projected vertex heights. It diagnoses the mouth. Unpaired counts use exact coordinates before seam repair.

**Loft.** Wall = scale × listed thickness. Each of 0.5, 1 and 2 at X = 0, 10⁶ and 10⁸ mm fails on the same four of 51 thicknesses. Each mode builds 423 and refuses 36. The following dimensions are at scale 1.

| Wall | Erosion cut 8 | Final difference | Mouth gap mm | Hand mm³ |
|---|---|---|---:|---:|
| 0.95 | 308 − 52 → 158 | 26 − 10 → 36 | 0 | 2578.342527 |
| 1.10 | 418 − 46 → 261 | 26 − 14 → 40 | 0 | 2952.234127 |
| 1.60 | 322 − 46 → 169 | 26 − 12 → 38 | 0 | 4134.970960 |
| 2.35 | 306 − 46 → 134 | 26 − 11 → 37 | 0 | 5730.388184 |
| 1.20 | 320 − 46 → 344 | 26 − 792 → 822 | 27.563527 | 3196.569631 |

`shell.rs` excludes Loft from known planar stock. The prism does not fit, and `mitres::redundant` defers fully convex stock to the direct builder. So `wall_layers` erodes with 23 swept hulls. On all four failures the platform reports two open edges on refined A and a label conflict on cut 8. The final remnants end 20.96–22.41 mm short of the pick. The output count is stock plus reversed remnant with all 450 mm² of cap. At 1.2 the closed cutter ends on the pick with 347.047685 mm² there and subtraction succeeds.

All 51 eighth cuts have coplanar triangle pairs and vertices on opposing edges within 10⁻⁸ mm. One shared plane at 1.1 is −0.08716695y + 0.99619372z = 2.88477487. `contacts.tsv` identifies triangles, planes and edge coordinates by wall. These contacts alone do not predict failure. See `loftCuts.log` for 1,224 operations.

**Cylinders.** At each of 10³ through 10⁷ mm by decades I used each positive axis and all eight signed triples with that distance per nonzero component. All 55 mesh rows per wall build at 1 and 3 mm. All 55 fail at 2. Normal builds give 101 exact, 43 triangle and 21 refusals, all at 2 mm on X, Z and eight diagonals at 10⁶, then all eleven at 10⁷. All closure refusals say “The shell walls do not close. Change the thickness or choose another opening.”

| Both DQ diagonals, wall 2 | Field ∪ prism | Stock − union | Gap mm | Unpaired uses |
|---|---|---|---:|---:|
| Preview | 53680 ∪ 1540 → 47866 | 1044 − 47866 → 45166 | 0 | 424 |
| Retry | 53712 ∪ 1472 → 50080 | 1610 − 50080 → 52265 | 11.583877 | 767 |

The prism crosses the mouth. Its sides coincide with vertical cavity facets, with vertices on edges at all three walls. At 2 the preview prism vertex (−8.698295, 8.666667, −8.25) lies on a cavity edge spanning Y 8.416667–8.875 in the aligned frame. The two unions report 38 and 55 missing cut segments, respectively. Both lose material. The final stock cuts have no such coplanar contact in these witnesses. `allCuts.log` and `align.log` reproduce all native counts and closure from 82 representative stock/wall pairs, including retries. No postprocessing is needed to reproduce failure.

For the owner, `loft47-8.tri` (difference) and `C1-union.tri` (union) are the smallest failing input pairs observed in those sweeps. Each contains A then B, each headed by vertex, triangle and tag counts followed by XYZ rows, zero-based triples and tags. `indexed.rs` uses the platform report with CAD tolerance. Preserve indices. The first expanded-coordinate replays changed topology and were discarded.

Hand calculations in `read.py` and `hand.py` subtract the inset, add both skins less twice the mouths, and subtract first moments before dividing by net volume. For the Loft, inset each half-span by t√(1+slope²) and raise the floor by t. Integrate quadratic sections and cubic moments by Simpson, with trapezoidal sides. For the cylinders use radius 14−t, height 24−t and bevel max(0, 2+(√2−2)t), integrating the straight and conical zones separately. At 2 this gives 4683.211911 mm³, 4855.670993 mm² and Z 13.772458 mm above the base.

## 2. Class

`main-class.tsv`, `R-class.tsv`, `F-class.tsv` and their `-counts.tsv` files give the three columns by family. The primary list includes 840 earlier rows including brackets, 459 Lofts, 165 cylinders, 130 further stocks and 125 additional covered controls. The latter include DQ and document controls in their original modes. The 624 normal repeats are separate.

| Baseline | Right at step | Right refusal | Fits but refused or needlessly coarse |
|---|---:|---:|---:|
| Earlier grid | 676 | 128 | 36 |
| Three-section Loft | 423 | 0 | 36 |
| Cylinders | 110 | 0 | 55 |
| Other straight Lofts | 65 | 0 | 13 |
| Sweep and Draft | 51 | 1 | 0 |
| Additional controls | 0 | 125 | 0 |
| Primary | 1325 | 254 | 140 |
| Normal repeats | 567 | 0 | 57 |

Of 30 unsupported curved double openings, 28 fit. I counted two 8 mm post refusals as right because the inset bevel consumes the top radius. The two top-only samples there cut a straight lip through the taper and pass the existing approximate contract. Draft 3 loses its top. Eight open lip builds carry 14.976 mm³ and 51.84 mm² of bevel allowance even though both raw measures match the planar calculation. I counted those as needlessly coarse. I retained placement and sampled-surface allowances. The other Lofts end at 24 × 12 or 30 × 15. Seven failures are open boundaries and six are closed with the cap intact.

`coverage.tsv` accounts for all 253 old cases. The 251 genuine losses are 63 short arms, 63 short lips, 72 scaled lips, 40 drafted second mouths, nine 4 mm restrictions, two 6 mm bosses and two pocket rims. Each loses the available span to both walls or the bevel and offset. Only the two diagonal cylinders have room.

`mainExtra.tsv` also records 52 exploratory 20 × 18 ends. I excluded these from the hand totals. `sections::matched_rings` joins equal perimeter fractions, so the changing proportions give twisted bands. A straight frustum comparison produced a spurious area miss at 0.5. I did not derive a separate hand for those bands. `archive.tsv` audits 29,782 older readings by test. I did not reclassify every unrelated refusal there. Both `shell_far` tables and the six leaning L Loft controls passed under all three builds.

## 3. Independent trials

| Primary list | Right | Right refusal | Fits |
|---|---:|---:|---:|
| R `9358e7f61` | 1374 | 254 | 91 |
| F `4747b0cc5` | 1380 | 254 | 85 |

R retries a flat difference that fails closure or aperture through the direct builders, within their plane tolerance. All 49 primary and 36 normal failures recover, including the six covered results. CPU for the 85 goes from 1.899 to 2.952 s. All 85 have volume, area and centre inside error and written step. The model expectation at `cover.rs:488` fails with “expected the Loft difference to leave open walls”. It still requires refusal.

F resamples an open sampled boundary once at t/4 instead of t/3 within the existing cell limits. At 2 mm the cell changes from 0.666667 to 0.5, both depth 6. The original pick, frame and wall stay fixed. All 55 mesh and 21 normal failures recover. CPU for those 76 goes from 140.348 to 364.535 s, and for all 110 including exact finishes from 203.992 to 510.275 s. All 76 hand volumes, areas and centres fit the unrounded errors. Only volume survives the display rules, about 5000 mm³ against 4683.211911. Area and centre are unavailable. I counted these as geometrically right with sampling uncertainty. The 34 exact finishes retain their figures.

`R-recovered.tsv` and `F-recovered.tsv` give each comparison. All 251 covered controls still say covered. All 55 distinct tracked parts stay exact with identical raw and written volume, error and sentence in the three `*Tracked.tsv` tables. No newly built row missed a hand bound.

I replayed the whole 2 mm cylinder slice, both Loft grids, 130 further controls, the earlier 251 and 584 of the 840 mesh grid rows under each trial. `R-carried.tsv` and `F-carried.tsv` name the 256 slower grid rows and 220 cylinder controls carried from baseline for time. Their sampled meshes already closed and neither retry applies. Each trial also ran the normal model tables. The tests on the hand-back ran before the trials. The final tree matches that tested tree exactly.

## 4. Stopped build

`6644041b4` adds DQ’s cancellation sweep in `crates/model/tests/shell_documents/cover.rs`. Removing the stop check in `crates/engine/src/shell/direct/mod.rs` failed at `cover.rs:545:13`, convex poll 106 of 126, “The shell walls do not close…” instead of “Build cancelled.” Restored, it passed. No natural exact closure failure emerged. No three-section Loft reached that check and all 107 cylinder checks closed.

## 5. Recommendation

Keep the test. Advance R for proven planar stock with the normal final checks and replace the old refusal expectations only after ruling. Refer the Boolean inputs to the platform owner. F is expensive and leaves two properties unavailable. I would keep it experimental. I did not trial C or A. The failed Loft tool already breaks upstream, the cylinder prism already passes through, and unmatched edges reach 24.03 mm on the Loft and 23.68 mm on the cylinder retry. Relaxing closure cannot restore lost surfaces.

## Runs and branch

2026-12-23 PST, start from `date`, exit, elapsed seconds and counts. Cargo ran release offline in the foreground, one at a time with both caps 4. Probes had a 3600 CPU-second ceiling and exact requests used 120 CPU seconds. `times`, `commands` and named logs hold the detail. The initial unindexed replays and preliminary class count are superseded. The final count separates the bevel allowance and vanished post mouths.

```text
00:58:15 stopOut       101   19 1 failed
00:58:35 stopIn          0    5 1 passed
00:59:40 paths           0    5 1 build
01:00:17 cGrid           0    1 1 build
01:00:18 witness         0    4 6
01:00:28 mainLoft        0   41 918
01:01:09 mainCyl         0  869 330
01:04:17 cClass          0    1 1 build
01:05:43 cCuts           0    1 1 build
01:15:38 erosion         0    1 51 preliminary
01:15:39 samples         0    1 2 preliminary
01:15:41 mainCovered     0   10 251
01:15:51 mainTracked     0   29 55
01:16:20 mainExtra       0  102 182
01:18:02 mainGrid        0  541 840
01:27:03 captureBuild    0    6 1 build
01:27:09 captureLink     0    1 1 build
01:27:10 indexLink       0    0 1 build
01:27:10 dumpL           0    5 51
01:27:15 loftCuts        0    2 1224 cuts
01:27:17 dumpC           0    8 40
01:27:37 indexC          0    4 6 pairs
01:27:41 mainengine      0 1653 556 passed
01:55:15 mainmodel       0  632 53 passed
02:05:47 mainround       0  147 1 passed
02:08:14 mainvolumes     0  248 39 matched
02:12:22 remaining       0    1 1
02:12:23 cGeo            0    1 1 build
02:12:24 contactsL       0    1 51
02:12:25 contactsC       0    7 5
02:12:32 loftMin         0    0 1
02:12:32 cylMin          0    0 1
02:12:32 allCuts         0   95 164 cuts
02:14:07 align           0    0 330
02:14:08 Rpaths          0    9 1 build
02:14:17 Rcompile        0    2 1 build
02:14:19 RCovered        0   11 251
02:14:30 RTracked        0   30 55
02:15:00 RLoft           0   67 918
02:15:26 classBase       0    0 2343 preliminary
02:16:07 RExtra          0    3 130
02:16:10 Rengine         0 1915 556 passed
02:16:17 resultsR        0    0 2 tables
02:48:05 Rmodel        101  607 52 passed, 1 failed
02:58:12 Rround          0  120 1 passed
03:00:12 Rvolumes        0  204 39 matched
03:03:42 Fpaths          0    8 1 build
03:03:50 Fcompile        0    1 1 build
03:03:52 FCovered        0   10 251
03:04:02 FTracked        0   29 55
03:04:31 FCyl            0  307 110
03:09:38 FExtra          0    3 130
03:09:41 Fvolumes        0  163 39 matched
03:09:51 resultsF        0    0 1 table
03:10:21 audit           0    0 253 pairs + 161 gains
03:12:24 Fengine         0 1631 556 passed
03:39:35 Fmodel          0  566 53 passed
03:41:06 history         0    0 29782
03:49:02 Fround          0  101 1 passed
03:50:43 FGrid           0   55 584
03:51:38 FLoft           0   57 918
03:52:36 RelinkR         0    9 1 build
03:52:45 ReclassR        0    2 1 build
03:52:47 RGrid           0   54 584
03:53:41 RCyl            0  145 110
03:56:06 finishTables    0    0 3 tables
```

Only the model test file remains changed. R touched `crates/engine/src/shell.rs`. F touched `crates/engine/src/finish.rs` and `mesh_engine.rs`. Temporary diagnostics also touched `exact/recipe.rs` and `shell/aperture.rs`. No engine test, app or vendor edit. I did not run the app, window, demos or app guards. The reviewer’s guard filters are `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::` and `tests::demo_lines::`. No sandbox refusals.

`git log --oneline main..HEAD`

```text
00bf98645 Revert "Trial F: resample an unclosed open Shell with four cells across the wall"
4747b0cc5 Trial F: resample an unclosed open Shell with four cells across the wall
8e642fb2d Revert "Trial R: retry a flat difference with failed closure or aperture through the direct builders"
9358e7f61 Trial R: retry a flat difference with failed closure or aperture through the direct builders
6644041b4 Stop a covered Shell during direct construction without losing cancellation
```

`git status --short` was empty. Nothing of mine is still running.
