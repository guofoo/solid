# `chamferflare1`, stage 1: the measurement of a Chamfer on an edge whose faces widen (`7827cfd2` on `d25fa73d`, trials only). The engineer's report (a fresh Codex engineer, 2026-12-22 20:24 to 21:17)

Saved by the architect from the engineer's folder as written (`report.md`; its last message is the same text). Its tables, probes and logs are in `chamferflare1-stage1-evidence/` (files over 300 KB and `codex.log` left out and named in `left-out.txt`). The brief it answers is `chamferflare1-stage1-brief.md`. The architect's ruling is decision N-717.

---

**Build T first, with a check at both ends, and add a narrow E for verified planar stock.** On `d25fa73d` the exact volume check rejects a correct bevel on Boolean stock. A separate kernel failure can send even a plain extrusion to triangles. Both triangle paths can leave the ends standing and write a volume whose doubt misses the truth. Of 514 ordinary builds, 151 triangle volumes missed their doubt. T reduced that to 14, E to 140 and D to one. D fixed no geometry. These are local measurement commits only.

## 1. Smallest part and extent

Extrude (−0.25,0), (0.25,0), (10.25,10), (−10.25,10) by 3 mm. Pick (0,0,3). No Hole. Size 1 is exact. At 1.1 the kernel cannot end the cut. Link 2 writes 314.6975 ± 0.3025 as about 315 for 314.253833. At Size 2 it gives 314 ± 1 for 311⅓, and 361.267 ± 5.414 mm² for 353.267. At 2.5 link 4 gives 313.4375 ± 1.5625 for 308.229167. This is the smallest two-sided outline and shortest edge tested.

`base.tsv` has all 522 rows, including eight forced mesh controls and the supplied named document alongside its generated counterpart. `cases.py` calculates volume and skin independently. `probe.rs` builds the recipes. The grid spans 0–80° on one or both sides, closing sides, lengths 0.5–50, heights 2–100 and Sizes 0.1 through equality. `band=width` marks equality. The 10 mm flare continues straight to y=30 except on the short trapezoids. Bore variants include Ø4 at y=20, Ø0.4, Ø2 just clear, half across and wholly inside the bevel strip.

I counted a central figure as right within 0.0005 of the integral. The separate doubt test allows 32 floating-point spacings for the hand calculation. `half` tests the printed rounding interval, `full` a whole printed step, and a dash means unavailable. A step can hide a wrong cut. The named part's 6600 differs from 6531.870 by 68.130, outside half a step of 100 and inside a full step.

## 2. Class and refusals

At L=2, Size 4, 45° both ways, the plain stock, Hole last, rear Fillet, rear Chamfer and Mirror with or without its original give exact answers. Hole first, a rectangular Cut and a two-body linear Pattern take link 2. `exact/recipe.rs::finish_plan` searches already lowered stock steps for any Boolean. A later Hole cannot trigger that test. A closed 3 mm Shell fails its own offset and a 2° polygon Draft lacks exact support, so both use ordinary triangles. Against a taller support the square end must stop, while the other end should extend. A curved end also fails with the Hole first. `class.tsv` gives the figures and sentences.

The same Ø4 plate with radius 4 is exact within doubt, 6556.200451 for 6556.200592. The small trapezoid at radius 2 gives 314.572966 ± 0.434951 for 313.803834. Fillet uses plain triangles after failure. The only Fillet row marked L2 has a preceding Chamfer that took that link. A cylinder cut flat at x=−10, R20, length 40, radius 4 shows both failures on a curved incident face. The guard allows 640 for a correct removal of 956.516. Triangles give 9387.573 ± 464.665 for 8870.441. Here the section itself is wrong.

`refusals.tsv` lists every refusal. On the base, two true face-width shortages hit the bore at 3 and 1 mm. The other 17 are truthful build failures at equality, where the cut is geometrically possible. E recovers one. `baseOutside.tsv` names every miss with both figures. Two exact volumes miss doubt by tiny amounts on plain Chamfers (L10, Size 8 and L12, −15° closing, Size 4). The exact cylinder Fillet at x=5, radius 8 misses area by 0.000156 against 0.000006 doubt. None of those three moves under E, T or D.

## 3. What the links built

`links.tsv`, `ends.tsv` and `links*.out` separate natural and forced outcomes. On the named part link 1 builds 6569.203553 → 6531.870219, then rejects 37⅓ against 32. Link 2 gives 6552.290949 ± 19.714114 and 2364.894388 ± 29.785823 mm² for 2332.388670. Passing over 2 exposes link 3. It builds the same correct kernel volume and fails the same guard. Bypassing only that guard on 3 gives 6530.957616 ± 41.047447 from its triangles. Otherwise 4 gives 6553.239028 ± 16.155849. On the short trapezoid at Size 2, 1 fails at the corner, 3 is ineligible, and 2 and forced 4 both return 314.

`finish.rs::straight_tool` cancels its 0.02 mm overrun at either end if any stock projects past it. On the named part the front rail is right at z=8. The upper rail ends at ±1 instead of ±5. Each side keeps an 8√2 mm² triangle, the top keeps 8 mm² per end, two spurious 8 mm² caps appear and the bevel loses 16√2 mm². On the small part the corresponding rail is ±0.25 instead of ±2.25, caps 2 each. T reaches both pairs of ends and restores the small bevel from 1.414 to 7.071 mm². `cuts_whole_run` samples the old edge's interior. It never checks the new rail ends.

`FinishSpread::blend` counts the actual 16 removed, plus the larger of lost and gained plane areas, 27.313708. The bore's facet correction subtracts 3.714114 from raw 6556.005063 and adds that much doubt, with about 9.25e−8 more for rounding. The two missing wedges hold 21⅓ mm³. Their unchanged faces contribute no warning.

## 4. Envelope

For perpendicular faces let k = tan α + tan β with closing angles negative. Width at y is L + ky until a side ends. Removal is LA + kM, where A is section area and M its first moment in y. Integrating height s−y gives A=s²/2, M=s³/6. Integrating r−√(r²−(r−y)²) gives A=(1−π/4)r², M=(5/6−π/4)r³. The old Chamfer limit fails for ks > 3L. The Fillet limit fails for kr/L above (π/4)/(5/6−π/4), about 16.38.

A safe upper bound for any removal is the stock volume. For a verified straight constant section, intersect each line parallel to the edge with the stock and integrate the occupied lengths over the section. An upper bound uses the span between supporting planes instead. If an end can advance at most au+bv in inward face coordinates, add (max(a,0)+max(b,0))M for that end. A finite face must support the stock throughout the strip or the next face must be considered. Sum over runs, cap at stock volume. For an unverified section fall back to stock volume or decline verification. This does not bound additions.

E only widens the old check for a single straight square cut with supporting planes inferred from stock triangles. Those planes do not certify the underlying curves. `wideChanged.tsv` shows a separate stock-volume-only control. It admitted 20 more exact answers, including Pattern, the curved end and the cylinder Fillet. All agreed within doubt. The additional 108 acute cylinder rounds in `stress.tsv` admitted 87 more, all within doubt. I found no wrong exact admission in those comparisons. The cost is real even so. A hypothetical 35 mm³ cut on the named stock passes E and fails the old guard. A 60° rolling-ball bevel at Size 2 along 20 removes 103.923 for a requested 34.641. The old 80 rejects it and the stock-only limit can admit it. That is an analytical control, not an observed regression.

## 5. Independent trials

Set `FLARE_TRIAL` to E, T or D. The default is unchanged. Counts below include the eight controls. Two exact tall Fillets in every run are inside doubt but miss the central tolerance by about 0.00097. They are in the exact total.

| Run | Exact | Triangle right | Triangle off but inside | Triangle outside | Refused | Newly right | Outside half / full step |
|---|---:|---:|---:|---:|---:|---:|---:|
| Base | 255 | 0 | 91 | 157 | 19 | – | 89 / 29 |
| E | 272 | 0 | 86 | 146 | 18 | 17 | 84 / 29 |
| T | 255 | 40 | 194 | 14 | 19 | 40 | 15 / 2 |
| D | 255 | 0 | 247 | 1 | 19 | 0 | 37 / 0 |

E gives the named part 6531.870 exact. T extends the cutter to the furthest supported rail plus 0.02, letting the stock trim it. The named part now gives 6530.958 ± 41.047. The remaining −0.913 is the bore estimate. T improved 175 volumes, worsened one (L0.5, Ø4, Size 1, error 0.579 → 0.913), moved 28 ordinary triangle answers to link 2 and coarsened 78 volume steps. D adds the missing positive slope moments or a prism reaching the stock extremes. It leaves 6552.291 ± 41.047, coarsens 101 volume steps and raises unreadable areas from 2 to 75. Triangle areas outside doubt fell from 128 to 117, 8 and 0 respectively.

`summary.tsv` separates feature, figure and ordinary builds. `E.tsv`, `T.tsv`, `D.tsv`, their `Changed.tsv` and `Outside.tsv` companions and `pairs.tsv` give individual answers. `linksbase.out` confirms link 2 for all twelve flat-cylinder Chamfers, including eleven whose sentence alone omits the route.

## 6. Controls

Of 1,348 tracked .solid files, 321 have a solid Chamfer or Fillet item, including suppressed items. Another 34 mention only sketch fillet corners. `trackedPairs.tsv` contains 329 roots × three comparisons. Every field matched across 252 exact, one approximate and 76 refused roots. The shared pass evaluated all three trial conditions together, logging every nonzero change for separate replay. None fired. Four equal tagged recipes with equal sketch miss reused an answer. Each trial independently matched all 39 bodies of `tools/gate/volumes.txt`.

No changed pinned figure found. Each trial passed 65 engine tests in `by_hand`, `chamfer_size`, `chamferabout1`, `finish` and `slit_chamfers`, and both model `chamferend` tests including the 114 recorded cells. No record changed.

## 7. Recommendation and limits

Use T only where the local faces and their trims justify reaching both rails. Verify those rails and reject unsupported extensions into other material. Add E for proven straight runs to keep the accurate integral and finer step. D is a temporary warning measure. Its unsupported-case charges can suppress useful readings while leaving a wrong part. Still open are changes of neighbor, disconnected copies, Draft, curved sections, acute Fillets, the tiny exact misses and the price on other recipes. No combined repair was tested.

## Runs

All starts from `date`, 2026-12-22 PST. Seconds are wall and child CPU. `runs.tsv` gives full commands and dates. All Cargo calls were release, offline, four build and test threads, one at a time. Single-threaded probe tests used `MeshEngine::build_within` with 120 CPU seconds for exact attempts. Probe commands including compilation used 2447.35 CPU seconds. No rows cut. I skipped the app, windows, demos, whole suites, kernel tests and process listing. The pin check was focused and cannot exclude a pin elsewhere.

| Start | Run | Exit | Count | Wall s | CPU s |
|---|---|---:|---|---:|---:|
| 20:25:21 | warm | 0 | compiled | 12.03 | 35.84 |
| 20:26:36 | baseTracked | 0 | 329 rows | 1066.34 | 1062.06 |
| 20:44:26 | base | 0 | 522 rows | 21.21 | 23.24 |
| 20:44:50 | E | 0 | 522 rows | 31.70 | 52.34 |
| 20:45:28 | T | 0 | 522 rows | 28.36 | 30.77 |
| 20:46:00 | D | 0 | 522 rows | 33.42 | 40.93 |
| 20:46:42 | linksbase | 0 | 62 rows | 9.72 | 20.77 |
| 20:46:52 | linksskip | 0 | 62 rows | 2.74 | 2.76 |
| 20:46:55 | linkslegacy | 0 | 62 rows | 2.69 | 2.76 |
| 20:46:57 | wide | 0 | 522 rows | 24.47 | 25.51 |
| 20:47:25 | sharedTracked | 0 | 325 rows + 4 equal | 1181.64 | 1165.88 |
| 21:07:09 | stressbase | 0 | 109 rows | 8.01 | 8.27 |
| 21:07:17 | stresswide | 0 | 109 rows | 8.51 | 8.68 |
| 21:07:26 | EGate | 0 | 13 passed, 39 matched | 73.97 | 249.07 |
| 21:08:40 | TGate | 0 | 13 passed, 39 matched | 73.34 | 246.43 |
| 21:09:53 | DGate | 0 | 13 passed, 39 matched | 83.26 | 239.24 |
| 21:11:17 | EEngine | 0 | 65 passed, 0 failed | 23.46 | 51.32 |
| 21:11:40 | TEngine | 0 | 65 passed, 0 failed | 19.40 | 41.69 |
| 21:12:00 | DEngine | 0 | 65 passed, 0 failed | 20.55 | 44.85 |
| 21:12:23 | fullT | 0 | 62 rows | 3.13 | 3.38 |
| 21:12:26 | EEnd | 0 | 2 passed, 0 failed | 70.76 | 35.66 |
| 21:13:37 | TEnd | 0 | 2 passed, 0 failed | 70.07 | 34.18 |
| 21:14:47 | DEnd | 0 | 2 passed, 0 failed | 71.00 | 35.72 |

Both `git log --oneline d25fa73d..HEAD` and `git log --oneline main..HEAD` gave

```text
7827cfd2 Trial D: charge the uncut ends to the uncertainty of a straight finish
b1d799cf Trial T: extend straight triangle cutters to their supported rail ends
fee6e108 Trial E: measure a straight finish against supporting end planes
```

`git status --short` was empty. All my foreground runs exited. Nothing of mine is still running.

