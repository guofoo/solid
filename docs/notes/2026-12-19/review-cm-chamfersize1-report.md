# Review CM of chamfersize1 on the trial 8b93921e: clean (the reviewer's hand-back, the only copy)

Saved by the architect from the reviewer's last message (an Opus 5.5 subagent, fresh, with
windows), 2026-12-19. The text below is the reviewer's.

---

Clean. Review CM of chamfersize1, on the trial `8b93921e` (main `06bb9c83`, round 4 `9c3f1dfd`). It found no exact Chamfer off Size along either face, no right body refused and shown as another part, no target the clones left unmeasured, and no tracked part changed.

Times (from `date`): 15:13:29 to 18:24:02, 2026-12-19. Everything lives under /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cm/. I wrote no `report.md`; this message is the only copy.

## How I worked
- **Copies.** `trial/` (8b93921e, unmodified, used for every owed run), `main/` (06bb9c83) and `r4/` (9c3f1dfd) are `git archive` copies. `mp` is a link to the platform, as in review CK's layout.
- **Instrumented copy, `tri/`.** It is the trial plus switches and test files only:
  - `CMEVAL` lines: a per-target census printed by `evaluate_chamfer_rail_stats` before its verdict (targets, fully measured, unmeasured, off Size, gap, non-finite figures, the figures themselves).
  - `CM_NOCLONE`: runs exactly round 4's in-place lines (`chamfer_prepare`, the snapshot and the measure on `b` itself). The only source difference between `9c3f1dfd` and the trial is those `ops.rs` lines, plus `loft_grids.rs`; I checked that with `diff -rq`.
  - `CM_NORADIUS`: radius = Size.
  - `CM_REFUSE_UNM`: refuses when any target is not fully measured.
  - Test files I added: `cm_pop` (the engineer's 122-cell probe, unchanged except for markers), `cm_cells`, `cm_tracked`, `cm_cost`, `cm_note2`, and a unit test `cm_note1`.
  - **A limit you should know:** the "before" side of point 1 is this switch inside one binary, not a separate `git archive` build of `9c3f1dfd`.
- **Windows.** 17 hidden windows, every one ended with remote `quit`, exit 0, and absent from `pgrep` (`quits.txt`). Trial PIDs: 33092, 33416, 33445, 33547, 33572, 33610, 39022, 39683, 31639. Main PIDs: 33684, 33876, 33925, 33978, 34024, 34102, 40493, 31858. No Open, Import, Save As or Export; Save only on files that had a path.

## 1. Measured, unmeasured and refused targets, before and after the clones
| Population | Round 4 code (`CM_NOCLONE`) | Trial |
|---|---|---|
| Engineer's 122 cells | 181 targets: 173 fully measured, 8 unmeasured, 12 with a rail off Size, 11 with a gap, 0 non-finite | the same |
| My 26 cells | 38 targets: 37 measured, 1 unmeasured, 0 refused | the same |
| Tracked parts (248 builds) | 456 targets: 456 measured, 0 unmeasured, 0 refused | the same |

- No cell differs in counts, verdicts or the printed rail figures.
- The result TSVs are byte-identical between the two sides, and the trial's 122-cell TSV is byte-identical to the engineer's `pop_change.tsv`.
- Of those 11 refused evaluations, 10 are on the curved-face reason (the nine shaft-flat cells, the good-and-bad multi pick and `rev_multi`) and 1 on size (`rev_high0.01`).
- The 8 unmeasured targets: `thin_box_w4_s4`, `L_concave_s10`, `prism_narrow60_w3_s3`, `cyl_thin_h3_s3` (1 each), and `slot_boss_r5_s5` (4; it then fails main's own triangle check on both builds).
- I re-ran the 122 cells on main myself; the result equals the engineer's `pop_main.tsv`. Trial against main:
  - 75 exact on both with the same volume;
  - 10 exact on both with a new volume, each now equal to the hand figure (the non-right-angle prisms and cone rims);
  - 7 exact on main only, every one wrong on main and caught now;
  - 2 exact on the trial only;
  - 28 exact on neither;
  - 0 lost.
- Why the clones cannot drop an id: the snapshot holds copies of geometry, faces are matched by geometry, and `Brep::clone` copies its arenas, so the ids stay the same.

## 2. The earlier findings, step by step in windows (trial / main)
| Part | Trial | Main |
|---|---|---|
| Fillet 3 then Chamfer 3 (`fil3_3`) | exact 7794.235, "3 edges, 38.712 mm" | the same |
| Edge split by a sketch vertex, Size 2 | exact 7960, "2 edges, 20 mm" | the same |
| Flat cut along a cylinder, h = 10 / 0 / −10, Size 2 | "about 40370 / 25100 / 9800", curved-face reason in Properties | exact 40411.613 / exact 25037.06 / about 9800 |
| Degree-17 face (`high0.01`) | "about 50944", size reason | exact 50944.0 |
| Returning trim (part rebuilt from the engine test's two STEP bodies) | "Chamfer 1 (failed)", curved-face reason | exact 12403.0 |

The returning trim shows as failed rather than "about", which is what review CB recorded.

## 3. My own cells: 26, every one exact on the trial
How I measured: both distances come from the built body's edges (each edge's middle point, f64), taken as the distance from the old edge to the nearest boundary of each old face. Every rail is at Size to within 6.4e-13 mm. Every volume equals the hand figure to within 3e-9 (the hand figures were recomputed independently in Python).

| Cell | Built mm³ | Hand figure |
|---|---|---|
| Wedges 30°, 45°, 75°, 105°, 135°, 150° (side 30, height 20; s = 2, 3, 2.5, 2, 1.5, 2) | 8980, 12664.282451, 17326.294509, 17348.027840, 12712.012159, 8980 | 900·sin a·20 − ½·s²·sin a·20 |
| Concave 45° (s 2), 100° (s 3) | 4497.401154, 5730.797262 | shoelace area·20 + ½·s²·sin g·20 |
| Cone r 12→6, h 15, bottom / top rim, s 1.5 (68.2° / 111.8°) | 3884.150792, 3921.091440 | frustum 3958.406744 less the bevel triangle revolved (Pappus): 74.255951 / 37.315304 |
| Loft of circles r 10→5, h 20, bottom / top rim, s 1 | 3635.975834, 3650.721998 | 3665.191429 − 29.215595 / − 14.469431 |
| Square frustum Loft 30→10, h 20: bottom edge s 2 (63.43°) / top edge s 1.5 (116.57°) | 8614.067702, 8656.154361 | convex frustum 8666.666667 clipped by the plane through both rails; the clipper checked on a cube (7960) |
| Hole D12 rim, s 1.5 | 15692.107497 | 18000 − 720π − π·s²·(6 + s/3) |
| Blind Hole floor rim (concave), s 1.5 | 16907.903854 | 18000 − 360π + π·s²·(6 − s/3) |
| Fillet R4 then Chamfer 2.5 on the tangent chain | 7815.783074 | 8000 − 20R²(1−π/4) − s²(20−R) − (π/4)(R·s² − s³/3) |
| Chamfer 4, then 1 on its 135° rail | 7832.928932 | 8000 − 160 − ½·sin135°·20 |
| Shell (wall 2, top open), outer / inner rim, s 1 | 3382, 3384 | 3392 − 10 / − 8 |
| Mirrored copy of a 60° wedge, s 2 | 31142.273520 | 2·V − ½·4·sin60°·20 |
| Three edges at a corner, s 2 | 7886 | 8000 − (30s² − s³ + s³/4) |
| Closed loop of four top edges, s 3 | 7676 | 8000 − 40s² + 4s³/3 |
| Cylinder r 8 top rim, s 2.5 | 2272.025987 | 768π − π·s²·(8 − s/3) |
| Stadium r 6, straight 8, tangent chain, s 1.5 | 2034.096146 | (36π + 96)·10 − π·s²·(6 − s/3) − 8s² |
| 60° and 120° edges of one wedge in one feature, s 2 | 15519.175236 | 18000·sin60° − 2·(40·sin60°) |

`pyr_top_edge_s1.5` stands with 1 target unmeasured: a rail runs past the end of the Loft's spline edge, so it is counted and not refused. The body is right: I measured 1.5 on both faces and the volume equals the hand figure.

## 4. Take-outs, each alone, then restored by unsetting the switch (same binaries)
- **Refusal on an unmeasured target put back (`CM_REFUSE_UNM`).**
  - Only 4 of the 122 cells go approximate: `thin_box_w4_s4`, `L_concave_s10`, `prism_narrow60_w3_s3`, `cyl_thin_h3_s3`. Among my cells, `pyr_top_edge_s1.5` goes to "about 8656.604" against 8656.154 by hand, which is another part.
  - Engine `chamfer_size`: 12 passed, 1 failed. Panic: `chamfer_size.rs:1346:10 ... "The exact kernel reports that an exact chamfer could not keep the requested size along both faces."`
  - Facade `chamfer_size`: 11 passed, 2 failed. Panics: `chamfer_size.rs:26:76 Kernel("an exact chamfer could not keep the requested size along both faces")` and `chamfer_size.rs:740:13 bent sweep err = ...`.
  - **This does not match the brief's "16".** The other 13 of the engineer's 16 (8 Fillet chains, 5 split edges) are held by (d1) and (d2), which this switch does not touch. I did not re-run the engineer's (d1) and (d2) take-outs.
- **Per-edge radius out (`CM_NORADIUS`).**
  - `loft_grids` panics at `loft_grids.rs:704:13 [-8.0, 0.0, 0.0] false 17086.542934695273`: the rim is refused and built approximate, the "or are refused" case.
  - Engine: 9 passed, 4 failed; one panic is `chamfer_size.rs:145:13 convex=true 60°: Some("...could not keep the requested size along both faces.")`. Facade: 9 passed, 4 failed.
  - 12 of the 122 cells and 17 of my cells go approximate.
- **Clones out (`CM_NOCLONE`).**
  - `chamferend` `finishes_up_to_a_wall` panics at `chamferend.rs:404:5`, with 22 of 116 rows changed (12 conical Loft, 10 torus arc).
  - The default run of the same binary is green.
  - The engine and facade `chamfer_size` tests stay green with the clones out (13 and 13): only `chamferend` holds this repair.

## 5. The two notes from N-530
- **Note 1 (non-finite figures).** The verdict itself does not catch them. A unit probe gives: NaN figures → counted as measured, `Ok(0)`; infinite → `Ok(0)`; `min_d` NaN with `max_d` 3 at Size 2 → `Ok(0)`, a rail off Size that would pass. But no path reaches the verdict that way: every write into the results goes through `merge_finite_stats`, which drops a non-finite figure and marks it unmeasured. The census saw 0 non-finite figures over 675 targets. A latent gap, not a finding; one line would close it.
- **Note 2 (the Shell's whole-round path).** The 0 is a constant written by `shell_round::display`, not a measurement. An ordinary Shell carries its input's count (a Shell of the consumed-face box reports 1). I could not reach the whole-round path with a Chamfer upstream in an exact build: intersecting with a sphere went approximate, or failed with "The triangle model could not verify the 4 mm chamfer" (that last one not checked on main). The count is shown to nobody.

## 6. One step to the side
- **Tracked parts.** 235 files, 249 Chamfer rows, scanned on main and on the trial: no row differs in status or volume. My scanner built 193 rows exact (identical to 6 decimals), and failed 55 rows identically on both builds because it does not resolve upstream references the way the app does. 1 row is suppressed. So no tracked part has a non-right-angle exact Chamfer that the law changes.
- **Cost.** Plate 100×100×20 with 25 bores (the largest grid that stays exact), median instructions over 3 runs each:
  - one edge: main 6.267e9, trial 6.207e9;
  - 25 rims: main 7.870e10, trial 7.876e10.
  - The difference is within run-to-run noise; user CPU is likewise within noise (one edge about 3.4–3.8 s, 25 rims 8.5–9.3 s on both).
- **Wrong both ways.** No right body was refused and none off Size passed as exact, across the 122 cells, my 26, the tracked rows, and the windows.

## 7. The changelog against the build
The claims hold:
- the angle spread of 1e-3°;
- 33 samples per span;
- the 1e-6 tolerances;
- unmeasured targets not refusing;
- `prism_narrow60_w3_s2` gained;
- right angles unchanged;
- "no tracked part has one".

The sentence about saved parts, checked in windows: a hand-written cone-rim part opens on the trial exact at 3884.151 (hand 3884.150792), with no star in the title and no "about". Reopened and saved, it gives the same 641 bytes. Main opens the same file at 3801.091, the old shape.

One wording imprecision, not a finding: "the exact Chamfer stands as it does on `main`". A standing Chamfer on a non-right-angle edge is built with the new radius, not as main built it.

## "`main` has it too" (apart)
- `box_fillet_r2_chain_s2` and `slot_boss_r5_s5` fail main's own triangle check on both builds. The trial's measure found the first at Size on every rail (the second stood unmeasured), yet both are shown "about" (7972.53 against 7906.64 by hand), which is another part.
- `rev_ac0.05` is written exact 19960 against 19960.215 by hand (queued as `chamfermid1`).

## Runs
| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|
| Model crate, whole, `--no-fail-fast` | 101 | 918 | 1 | 4 | 6974 |
| `every_tracked_part_round_trips`, rerun in a copy with its own git index (18,042 files) | 0 | 1 | 0 | 0 | 20 |
| Engine crate, whole | 0 | 492 | 0 | 0 | 607 |
| Facade `--test chamfer_size` | 0 | 13 | 0 | 0 | 17 |
| The seven guards | 0 | 43 | 0 | 0 | 104 |
| `tools/gate/volumes.sh` (39 compared, 0 not compared, all as recorded) | 0 | 39 | 0 | 0 | 135 |
| `tools/gate/demos.sh`, the nine Chamfer demos ("9 passed, 0 did not") | 0 | 9 | 0 | 0 | 375 |
| App builds: trial / main | 0 / 0 | | | | 298 / 328 |

The model crate's one failure is `every_tracked_part_round_trips`, which fails in a `git archive` copy ("not a git repository"); in the copy with a git index it passes.

## Probes I did not run
- A separate `git archive` build of `9c3f1dfd` for point 1 (I used the in-place switch instead).
- The engineer's (d1) and (d2) take-outs.
- The whole facade crate, the kernel's tests, the app's whole crate and all demos (the node's work, per the brief).
- Main's behaviour on my 26 cells.
- A natural NaN reaching the measure.
- A Chamfer upstream of the Shell's whole-round path in an exact build.
- Cost on a body above the exact face limit (grids of 6 and more went approximate).
- My scanner's 55 tracked rows that fail on reference resolution (identical on both builds; the engineer's and review CB's scans cover them).
- The triangle-verify error on the thin box intersected with a sphere, on main.
