# sweepdoubt1, round 3 (`cc6b8021`): the engineer's report (Codex, sandbox on, 00:13 to 01:20), 2026-12-20

Saved by the architect from the engineer's `report8.md`. Its tables (the three largest compressed), probes and logs are in `sweepdoubt1-round3-evidence/`.

---

# sweepdoubt1 round 3 · N-588

**Merged `9c9bd668` into `sweepdoubt1` as `cc6b8021`**, parents `35ad3cdb` and `9c9bd668`. All requested runs passed. **No combination covered every finished Sweep.** The committed form missed 29 of 1,288 cases per route, all round-bar or tube Fillets. Ten exceeded a written step. Every Chamfer and every finished chain held both numerical limits.

Start Sun Dec 20 00:13:49 PST 2026. End Sun Dec 20 01:20:11 PST 2026.

## What the Fillets built

In 21 of the 29 misses the result had exactly the stock’s triangles, compared as unordered vertex triples. The other eight removed **0.24% to 3.29%** of the full Fillet’s hand volume, measured by subtracting raw mesh volumes. A 22nd unchanged Fillet, 150° R5 tube 0.1 at the small size, passed the numerical limits. A measure alone cannot establish that the finish ran around the rim.

The worst volume case, 5° R5 round 0.3 at the large size, wrote 0.771 mm³ at step 0.001 for 0.769257. It wrote 5.59 mm² at step 0.01 for 5.503670. The stock triangles were unchanged. I recommend checking the picked chain and the material removed in the finish work. Widening the Sweep doubt cannot make that cut.

## How the seven conflicts were resolved

In `crates/engine/src/digits.rs`, (1) `Facets` keeps tangent, finish and sag, (2) volume takes the larger of the stock facet estimate and tangent allowance, then adds finish spread, and (3) area does the same. Centre keeps the direct tangent displacement floor on the volume-derived bound. Size retains sag and finish span.

In `crates/engine/src/mesh_engine.rs`, (4) `BuildPicks` carries both, (5) the cache key type includes both bit arrays, (6) each lookup uses the five finish words and three tangent words, and (7) both values reach the display facets. No correction or geometry was changed to fit the table.

## Finished Sweeps

Per route, 240 single arcs cover all 48 angles and five sections, cycling the five radii and three ratios. I added all 72 chains and ten round 2 replays. Each took a Chamfer and a Fillet at the start rim or top end edge. Small and large are 0.05 and 0.12 times the lesser of section size s and (R − 0.625s)θ, with θ in radians. All 3,864 builds used triangles. The merged head reproduced the selected measurements on all three routes.

I subtracted the removed volume and first moments from the section integral and replaced the trimmed surface areas. For straight edges I integrated between the circular walls with cut depth f − x or f − √(2fx − x²). For round rims I integrated flux across the removed torus panel and its replacement, using equal setbacks for Chamfers and a rolling sphere for Fillets. Doubling quadrature from 12 to 24 nodes and 24 to 48 around the rim changed the hand figures by at most 1.46 × 10⁻¹⁰.

B is stock facet doubt, T the tangent allowance and F finish spread. Triples count **outside estimate / outside half a step / outside one step**. Misses count distinct cases outside the estimate or a step. Hidden counts cases with any unavailable reading under N-425 and can overlap misses. The three routes agreed.

| Form | Volume | Area | Centre | Misses | Hidden |
|---|---:|---:|---:|---:|---:|
| **max(B,T) + F** | 8/50/1 | 29/24/10 | 0/6/0 | 29 | 105 |
| max(B + F,T) | 9/50/1 | 29/24/10 | 0/7/0 | 30 | 104 |
| B + T + F | 5/35/1 | 29/21/5 | 0/3/0 | 29 | 110 |
| max(B,T) | 115/110/11 | 253/166/47 | 1/16/0 | 293 | 55 |
| B + F | 16/56/5 | 29/24/10 | 0/7/0 | 34 | 104 |

The committed form kept the independent finish allowance and round 2’s stock floor. Adding B and T reduced step misses to six cases but rescued none of the 29 against both limits and hid five more readings. The chosen form gave 1,159 fully readable passes. Five areas and 149 centre coordinates were unavailable.

**All 29 misses** are listed below as angle°/radius/section ratio. S and L mean small and large. All missed the area estimate.

| Profile | Sizes | Cases |
|---|---|---|
| Round | Both | 1°/30/0.3, 4°/5/0.3, 5°/5/0.3, 5°/5/0.5, 6°/5/0.5, 9°/5/0.1, 24°/5/0.1, 39°/5/0.1 |
| Round | S | 5°/15/0.3, 5°/15/0.5, 14°/5/0.5 |
| Tube | Both | 3°/5/0.1, 8°/5/0.5, 18°/5/0.1, 33°/5/0.1 |
| Tube | S | 4°/15/0.3, 13°/5/0.3 |

The ten area step misses were round 4°/5/0.3 and 5°/5/0.3 both sizes, 6°/5/0.5 L, 9°/5/0.1 S, 14°/5/0.5 S, and tube 3°/5/0.1 L, 4°/15/0.3 S, 13°/5/0.3 S. Only round 5°/5/0.3 L also missed a volume step.

## Round 2 replay

| Cases per route | Volume | Area | Centre | Hidden |
|---|---:|---:|---:|---:|
| 3,600 single arcs | 0/135/0 | 0/166/0 | 0/51/0 | 176 |
| 72 chains | 0/11/0 | 0/12/0 | 0/4/0 | 0 |
| 270 original bends | 0/3/0 | 0/6/0 | 0/0/0 | 23 |
| 30 straight controls | 0/0/0 | 0/0/0 | 0/0/0 | 0 |
| 288 thin bars | 0/6/0 | 0/13/0 | 0/6/0 | 62 |

All 3,972 plus 288 per route retained their raw volumes, raw areas and rounded numbers. The table includes numerical checks before hiding unavailable fields. Fourteen thin volumes rounded away, which also suppresses their centres. Counting only visible thin centres gives 0/5/0.

- All 474 hand counts held. Of 577 later rows, 569 built and eight Shells still failed. No state, sentence, stored pick, description, target, face count or edge count changed. All 572 saves matched byte for byte.
- The incoming spread coarsened 27 volume steps and changed 26 texts, covering 12 end Chamfers, four end Fillets, two wall Chamfers and eight Shells.
- I scanned 1,345 tracked parts. Nine readings across four arc documents and eight fixture readings held. v0.10 gave **700 and 826**. All 19 non-window checks passed. v0.14’s number was present.
- Against a private archive of `9c9bd668`, all 36 non-Sweep mass-properties document readings matched digit for digit, including size and unavailable fields. These covered 19 loft finishes, 12 carried operations and five saved review rows. Another 30 triangle controls matched. The same 24 additional mesh-only attempts were refused on both builds and excluded from the digit comparison.

## Take-out and runs

With the four round 2 engine files returned to their pre-repair equivalents, both tests panicked at `crates/model/tests/sweep_measures/main.rs:124:5`. I restored the merge before running the suites.

```text
1x6deg R100 round 0.1 new y wrote 0.11 at step 0.01 for 0.12028443183437787
15x6deg R5 round 0.5 new volume wrote 38.57 at step 0.01 for 38.553142191755306
```

| Release, offline, four threads, serial runs | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Take-out | 101 | 0 | 2 | 0 | 19 |
| Whole engine | 0 | 491 | 0 | 0 | 402 |
| Selected model binaries | 0 | 292 | 0 | 0 | 1,785 |
| App mass_properties::about | 0 | 19 | 0 | 0 | 730 |
| Seven guards | 0 | 49 | 0 | 0 | 39 |
| Volume gate, bodies | 0 | 39 | 0 | 0 | 114 |

The 29 model binaries were `sweep_measures`, `exact_profiles`, `sweep_loft_draft`, `loftnames`, `face_sketch`, `reference_planes`, `sketch_tools`, `named_files`, `refsay`, `delete_table`, `approx1`, `bracket_digits`, `clamp_digits`, `digits`, `finish`, `finish_edges`, `fillet_runs_on`, `loft_grids`, `loftsides`, `loftcopies`, `refgone`, `chamferend`, `release_reference`, `patterns`, `repeat_history`, `repeatin1`, `repeattoggle1`, `delete_references` and `cylinder_holes`. All nine exact-profile and eight Sweep-measure tests passed.

## Diff and evidence

`git diff --stat 35ad3cdb HEAD -- crates CHANGELOG.md` gave 55 files, +7,163/−266. Main from the shared base `68e7360d` brought the same 55 files, +7,158/−265. Only two file totals differed. `digits.rs` was +66/−8 against +62/−8 and `mesh_engine.rs` +30/−5 against +29/−4. All 8,616 changelog lines from main remain in order, plus the unchanged 31-line Sweep entry, 8,647 total.

The report folder contains `round3_stat.txt`, the `round3_*.tsv` tables including `round3_finish_summary.tsv`, `round3_loss.tsv` and `round3_readable.tsv`, and probes and logs in `merge8/`.

Not run by instruction were the whole model crate, app window, demo scripts and v0.14 panel rectangles. Sweepfaces stage 2 remains paused. No push. `git status --short` was empty.
