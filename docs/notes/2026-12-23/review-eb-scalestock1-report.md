# Review EB of `scalestock1` (flat faces are tagged as planes at the stock; the trial `33988946` against `main`'s code `c8f870f0`): the report (Codex), 2026-12-23

Saved by the architect from the reviewer's report file, word for word (a fresh Codex reviewer with the sandbox on, 2026-12-23 07:43 to 08:21; engine and model runs only, no application). Its probes, tables, logs and saved documents are beside this file in `review-eb-scalestock1-evidence/`. Decision N-753 is the reading.

---

Not clean

**The trial adds pickable edges inside a flat face.** I found no lost step or newly wrong written body measure. The edge regression blocks a clean review.

The smallest saved example I found is `cut-1-40-0.00001-50000000-37.solid.unchecked`. Cut a centred 100 × 20 × 100 mm Box with a 20 × 40 × 30 Box centred at (39.99999, 0, 0). Rotate the Cut 37° about X then Y, move it 50 km along X and Mirror in YZ without keeping the original. Both final builds say “the exact surface failed its triangle check” and use triangles.

| Measure | Hand | Base | Trial |
|---|---:|---:|---:|
| Flat faces | 10 | 10 | 16 |
| Curved faces | 0 | 2 | 0 |
| Edges | 24 | 24 | 30 |
| Volume, mm³ | 188000 | 188000 | 188000 |
| Area, mm² | 28800 | 28800 | 28800 |

The rectangular through cut adds four walls and twelve edges. Trial edge 7 runs 35 mm through (49.999995, 10, −32.5) in stock coordinates, inside the top cap. `edge_at` returns 7 at its midpoint. A cap sliver tilts 0.073329° from the plane after placement. At `topology.rs:164–205` that exceeds 0.05°. Restoring only 30° takes the edge count back to 24 on this file and on the 0.001-scale control. Both still have 16 flat faces. The separate issue is that `display/faces.rs:197–221` protects each split patch as a plane. See `witness.rs`, both witness logs and `trial-witness-back.log`.

**Listed apart.** The base already misclassifies two regions on this cap. Both trees can lose the 0.0000001 mm step between nearly flush Boxes and fragment distant drilled plates. The base alone misses area at 0.04° below. I did not count any of those shared faults or a synthetic mesh as a branch finding.

## Review EB, 23 December 2026

All paired numbers below are base then trial. Face counts use flat/curved/edges. Times are elapsed seconds unless marked CPU. Each probe invocation ran one test. All runs exited 0 except the explicitly listed 101s. The folder contains `runs`, the logs, Rust probes, hand calculations, tables and saved documents.

1. **Trial tests.** 276 passed. Engine units 181 in 20 s, facet_table 3 in 129 s, model 92 in 368 s. The model counts were command_picks 6, face_sketch 22, finish 10, lasting_faces 11, names 11, planar_triangles 1, scale_stock 1 and shell_documents 30.

2. **Saved work.** At 3°, 14° and 27°, I used extrusion lengths 0.04 and 100100 mm and an earlier 0.04 mm Hole at length 140. The 30 documents cover Hole, fixed face sketch and Extrude, Chamfer, Fillet, open Shell, Rib and Hole Pattern. All 30 base saves reopened on trial with the same items, triangle-coordinate hash, raw volume and centre. All written volumes were within one step of hand. Reverse direction, 30 reopened, 30 matching hashes and volumes within step. Save/open times 9/1 and 2/1 s respectively. Six extra blind Holes directly on the unequal bend faces matched on reopen, 1/1 s. The base offers no bend edge on the equal-area class, so the finish picks used the adjacent edge.

3. **Slivers.** 162 rows per tree, 111/129 matching all three hand counts. All 111 stayed correct. Six rows changed edge count while still wrong. The turned 400-Hole plate at size 1 and 100 km gave 812/910 edges against 812 by hand. The hand counts were square pockets 2006/0/4812, blind Holes 406/400/812, through cuts and octagonal intersections 10/0/24, flush join and Mirror 6/0/12, stepped join 10/0/24. See `slivers.tsv`. Base stopped on signal 24 after 161 rows, exit 101 in 470 s, no panic. The missing row passed in 37 s. Trial batches of 150, 6 and 6 took 155, 166 and 146 s. A further 990 cuts per tree produced 110 changed, incorrect edge counts, 1/2 s. I reopened 18 examples on both routes, 36 rows each in 2/1 s, then checked two final witnesses in 1/1 s.

4. **Thresholds.** 36 rows each in 2/1 s. Alone and joined, trial triangles gave 7/0/12 at 0.01° and 0.04°, then 7/0/15 from 0.05° through 30.1°. Zero curvature shift throughout. Base gave 5/1/12 through 29.9°, then 7/0/15. Both exact builds gave 7/0/14 through 0.06° and 7/0/15 from 0.1°. Every trial volume, area and centre was within step. At 0.04° base triangles wrote 81993.6 mm² for 81993.746104 at step 0.1. At 29.9° they withheld Z. See `both-band.tsv` for each charge and `band.tsv` for hand comparisons.

5. **Mixed faces.** Ten rows each in 1/1 s. Trial Fillet 6/1/9, Hole 6/1/14, 10° Cut 7/0/15, mixed arc Extrude 7/1/18, Loft and Sweep each 6/0/12, open Shell 13/0/30, Rib 12/0/27, Fillet then Chamfer 7/1/12. Nine built within hand steps. Both refused the inner opening and accepted the outer. The tangent seam stayed absent, the bore rims stayed sharp, and the curved controls kept their normal hashes and volume corrections. The base joined the bend on Cut, Shell and Rib and withheld Shell Z. See `both-mix.tsv` and `mix.tsv`.

6. **Tag readers.** Ten extra controls per tree in 3/2 s matched, including a blind-drilled Shell, cylindrical cavity, open Box, straight gusset and gusset over a fillet, each on two routes. Paths below are under `crates/engine/src`.
   - `display.rs:73,153,186` reads flat normals, exact face IDs and cavity walls respectively. Only the first now acts on ordinary flat stock. `display/faces.rs:53–54,196–221` keeps ROUND smoothing rules and exempts PLANAR patches from the 8× area test. This separates the bend and also preserves spurious patches.
   - `topology.rs:64–86,116,131,157,165,176,220` gives PLANAR zero wall and cell, copies the nearest exterior tag within 1e−5 mm, filters sampled edges and selects the new crease path. `mesh_engine.rs:1226,1259` retags and checks sampled openings. `shell.rs:290,310–315,344,373` and `shell/verify.rs:23` use recipe support or displayed planarity. Direct bodies and plane cavities retain PLANAR. The sampled control matched at 14/176/14.
   - **Rib sees both channels in different calls.** `rib.rs:271,379–382` collects mesh tags. On triangles `mesh_engine.rs:996` passes no planar-ID set and uses only the tool solid. Exact `exact/recipe.rs:598–613` supplies B-rep IDs. `rib/blank.rs:39` and the Shell lookup at `exact/recipe.rs:570` use those IDs. `exact.rs:195,265` clears IDs for triangle reuse. Exact gussets measured 57420 and 57817.013 mm³ on both.

7. **Normals.** Six builds and 288 corners each in 2/1 s. At scales 0.001, 1 and 1000 the maximum errors at the origin were 7.00000009°/0.000000326°. At 100 km only the smallest changed, to 7.00000118°/0.000002811°. All 16 tiny triangles collapsed in f32 there. Normals use welded f64 points before conversion. Repeated corners are discarded. A collinear triangle retains the previous normal, normally the weighted neighbours or UP.

8. **Node kinds and price.** `finish.rs:666–670` peels the tag for the parallel Box. The rounded Box at 275 is untagged, so `topology.rs:50` still finds it. `mesh_engine.rs:882,895` checks the failing Boolean, Shell or Hole itself. Lines 413 and 1210 read keys. Recipe peeling at `finish.rs:77`, `mesh_engine.rs:711,984` and `exact/recipe.rs:920,1021` precedes graph tags. The matches in `exact.rs:1022`, `exact/names.rs:70`, `exact/recipe.rs:613,850` and `exact/round.rs:106–256` use separate B-rep operations. I found no other hidden case.

   Twenty cold builds each, CPU seconds, in 6/5 s elapsed for six recipes. Grid of 400 Boxes 1.475/1.489, branch 0.098/0.109, plate-r8 0.014/0.015, slot 0.014/0.014, torus-box 0.929/0.951, exchange-coupon 2.395/2.281. Twenty sharp_chains calls per 200000-triangle grid took 1.029/1.847 CPU seconds flat and 1.078/1.902 bent, 3/4 s elapsed combined per tree.

9. **Size wording.** `sentences.tsv` gives all 64 pairs verbatim, 2/3 s. At 0.04 and 100001 mm, 20 rows improved from “the exact kernel could not verify this shape” to “a dimension is outside the exact size range”. These covered signed and both-sided Extrude depths, Draft depth, straight Sweep path, blind and through diameters, blind depth and Fillet. No less precise or false size sentence found. Chamfer retains the generic reason, embedded in a longer sentence below range. Short sketch details get the tolerance sentence. A long straight sketch can build exact. Placed has no scale field, so I placed a Box with scaled dimensions.

10. **Isolated take-outs.** Restored each before the next. The first five each failed both model tests, exit 101. Panic locations in planar_triangles.rs were as follows.
   - Primitive tags, 6 s, 1124:17 “Chamfer must have zero curvature shift”, 1319094.6511233666 versus 1328408.053731284.
   - Join tags cleared, 6 s, 1231:5 “72 of 246 cells failed”, 5° joined got 7 flat and 1 curved instead of 9 flat.
   - Size arms, 7 s, 1231:5 “7 of 246 cells failed”, Extrude_above got the generic reason.
   - Old sharp chains, 7 s, 1231:5 “96 of 246 cells failed”, missing 5° edge.
   - Threshold 30°, 7 s, 1231:5 “96 of 246 cells failed”, same missing edge. Two witness reruns took 6 s.
   - Box look-through, one filtered test, exit 101 in 25 s, facet_table.rs:80:5 “13 of 96 cells”, four fillets at ×0.1 written to 1 where 0.0002 was supported.

   No panic in 181 engine units plus two model tests for each of the following. Unit/model seconds were normal override removed 13/6, original display code restored 14/8, Pattern 12/7, Placed 9/4, Mirror 9/4, Rib 9/4, Chamfer 9/5, Shell 9/4 and Boolean 10/3. Original display code with the new tags matched all six normal readings in 2 s. The two restored model runs passed two tests each in 7 and 2 s. I did not run every integration binary against every mutation.

11. **Tracked parts.** 23 each in 1/2 s and mass/face areas in 2/3 s. All 20 mixed controls matched, including sizes, centres, mass and face areas. The three cuts gained a plane, with no coarser body figure. Both sphere cuts wrote 7240 mm³ and 1810 mm² against 7237.853530 and 1809.525953. The torus wrote 2132 and 1420 against 2131.832444 and 1421.222612 by section integration. Its small cut area was withheld. See `parts`, `hand.py` and `tracked.tsv`.

12. **Maintainability.** One production predicate, but Box and straight Chamfer tagging are explicit and the test duplicates the kind list at lines 422–467. Removing wrapper arms leaves primitive tags intact. Test each wrapper under a Shell that depends on it. The mixed crease path builds a second mesh and compares whole chains across two extractions. I would verify a common supporting plane before accepting a sliver crease, then classify each edge once. No row-specific production rule or tracing found.

No app, window, app tests, demos or vendor changes. Both detached worktrees are clean at trial `33988946` and base `c8f870f0`. No commits.
