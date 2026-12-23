# `chamferweld1` (law W): the engineer's report (Codex, the engineer of `chamferfit1` by a resume, sandbox on; 2026-12-22 15:20 to 18:38; branch `chamferweld1`, head `c607aee4` on `f2009a8f`)

Saved by the architect from the engineer's folder as written (`report2.md`). Its tables are in `chamferweld1-evidence/` (files over 300 KB left out).

---

**Law W is implemented on `chamferweld1`.** The exact body stands. A measured corner weld adds the sweep of the stock to the doubt and follows every copy of the body. On the 90° stock, Sizes 1.49999 and 1.50001 each add 0.117448298 mm³. The volumes are 36374.99899999 ± 0.117448300 and 36375.001750703 ± 0.118199523 mm³. Both now read **36375**, exact, at a 1 mm³ step. The previous steps were 0.001 and 0.01 mm³. No measured route changed.

## 1. Repair

`vendor/csg_brep_model/src/ops/weld.rs` compares uncut stock corners with the nearest final vertices, including a move at just one end. It excludes the picked edge’s own ends. For a consumed side it also compares Size with the pre-blend width on that side, since the corner can stay fixed and the rail move. The rail check supplies the surviving faces. The largest separation above roundoff within four edge zones plus the boundary zone is d, with a rounding allowance. No movement gives zero. The kernel and the rail refusal rule are unchanged.

`engine.rs` stores the sweep on each cached body. Each input occurrence contributes, including both Boolean operands. A kept Mirror doubles the contribution. Patterns supply placed operands. Place preserves the charge under rigid motion and scales volume by the absolute determinant, area by the two largest stretch factors and distance by the largest. A second Chamfer adds its own sweep.

`crates/engine/src/exact.rs` adds the following terms to the fitted errors used by `digits.rs`.

- **Volume** adds the larger of the accumulated stock sweeps and the final skin area times the largest local d. A surface moving by d sweeps at most its area times d. Charging the entire stock covers the moving patch and the lost strip. The final skin allows for new surfaces such as the inner Shell. See `volume_error` and `shown_volume`.
- **Area** charges both faces of each old edge of length L with 2d(L + 2d) in total, plus d times the sum of final triangle perimeters with 2d added per side. A side’s endpoints can each move by d, so its length can grow by 2d. The strips include internal diagonals and vanished edges. See `area_error` and `shown_area`.
- **Centre** already carries twice the volume doubt times the box diagonal divided by absolute volume in `centre_error` and `shown_centre`. About a point in the box the diagonal bounds each coordinate’s lever arm, once for the first moment and once for the volume divisor. `app/src/mass_properties.rs` adds world-transform rounding in `world_centre`. Its `body_mass` multiplies volume doubt by absolute density divided by 1000 for grams, then divides both by 1000 for kilograms. No app edit was needed.

At 1.49999 the area doubt is 0.06573449 mm² and the centre doubt is 0.00129957 mm per coordinate. At 7.85 g/cm³ the mass doubt is 0.00092197 g. The bounds allow for more surface than moved. The table checks these stocks and features, without establishing a general bound for arbitrary later changes of topology.

## 2. Built figures

`grid2.tsv` gives the hand figures, readings, doubts, steps, route and sentence for each build. The test in `crates/model/tests/chamfer_weld` uses named picks on the eight stocks, a 120 s CPU allowance through `MeshEngine::build_within`, and native save and open in `TempPlace`. It integrates signed triangles and circular segments for section area and moments, and uses the perimeter for the walls. Above width the comparison is the limit at width.

| Cases before reopening | Exact | About | Refused |
|---|---:|---:|---:|
| Fitting, including 8 equalities | 284 | 1 | 0 |
| Over width | 265 | 0 | 71 |
| DD oversizes and two one-end welds | 4 | 2 | 0 |
| Later features, including Union | 71 | 1 | 0 |

All 627 saved cases reproduced their readings or refusal on reopening. Including the 72 later builds, **all 1,184 returned figures held volume, area and every centre coordinate**. There were 142 refusals counting reopens. `outside2.tsv` checks both sides and equality. The 112 outside fitting builds, 72 outside refusals and 16 equality builds matched the base bit for bit, counting reopens. The fitting “about” is the curved stock at 1.49995. The curved Shell also stayed “about”.

`width2.tsv` covers all 253 DD rows. All 120 fitting cuts and reopens held volume. Of 111 oversizes, 107 were refused. The four builds at Size 1.50001 read as follows.

| Neighbour | 60° exact | 100° cut at Size in triangles |
|---|---:|---:|
| Straight | 38403 | about 40000 |
| Quarter circle | 33629 | about 36000 |

`carry2.tsv` gives each feature on each stock at width minus 0.00001. On the 90° example the extra volume doubts in mm³ were Fillet 0.117448, Hole 0.128172, Shell 0.222770, kept Mirror 0.234897, Linear Pattern of three 0.352345, Circular Pattern of six 0.704690, Place 1 km out 0.117448, second welding Chamfer 0.233117 and Union 0.234897. The hand checks use a unit corner radius, a through bore of radius 1, a closed 0.5 mm inset, transformed copies and a second 9.99999 mm cut.

## 3. Take-outs

`takeouts2.tsv` names every red row. Without the charge **673** failed, including 256 fitting, 338 over, eight DD and 71 later builds. The panic line begins `673 rows outside doubt or short of a sweep, first 90 0 200 20 1.5 1.4999500390625 new`. It measured 36374.99500365664 ± 2.055e−9 against 36375.01498803164 mm³.

Without carrying, **71** failed. All eight stocks failed on every later feature except the curved Shell. In 63 the hand figure escaped the doubt. On the eight second Chamfers the new weld alone covered the numerical miss but failed the minimum accumulated sweep. Both take-outs were restored.

## 4. Regression checks and runs

`parts2.tsv` matches all 235 stage-one paths and 237 roots against `f2009a8f`. The 181 exact results and 56 existing failures had **zero changes** in route, raw or written volume, doubt or sentence.

`runs2.tsv` records all 19 runs with start from `date`, command, exit, counts and seconds. Release, offline, four build and test threads, serial foreground runs. The initial baseline probe left Place in local coordinates. The corrected baseline used an explicit `Solid::Placed`. The two baseline tests and both take-outs exited 101. The first standalone kernel attempt exited 101 before testing because its copy lacked the workspace’s local path for `smallvec`. I restored the local dependency paths in that copy and verified its source matched the kernel.

| Final check | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Kernel copy | 2590 | 0 | 0 | 195 |
| Facade | 90 | 0 | 10 | 2459 |
| Engine | 553 | 0 | 0 | 1542 |
| Model | 1017 | 0 | 4 | 6370 |
| Volume gate | 39 | 0 | 0 | 65 |

The whole crates included `shell_far`, `chamfer_runs`, `chamferend`, `chamfer_weld`, `shell_documents` and `every_tracked_part_round_trips`. No requested suite was skipped. I left ignored tests ignored and ran no app, window or demo as instructed. Mass was checked by formula.

## 5. Changelog

A Chamfer that welds a corner near the face width can now show fewer digits while staying exact, for example Size 1.49999 on the 1.5 mm face of the 200 mm stock changes the volume from 36374.999 to 36375 mm³ and the rounding step from 0.001 to 1 mm³.

`cost2.tsv` counts the changes. Of 285 fitting cases, 102 had a coarser volume step, 78 changed the written volume, 88 had a coarser area step and 72 a coarser centre step. The largest fitting volume step was 100 mm³.

### Local commits since f2009a8f

Under `vendor/`

```
77cccd31 Measure chamfer corner welds and carry their sweeps with cached bodies
```

Engine and tests

```
c607aee4 Check near-width chamfers through reopen, later features and repeated bodies
48689e20 Include welded stock and final skin in exact volume and area doubt
```

`git status --short` was empty. Nothing of mine is still running.
