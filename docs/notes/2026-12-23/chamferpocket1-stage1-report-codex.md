# `chamferpocket1`, stage 1 (a measurement and two trials, both reverted): the engineer's report (Codex), 2026-12-23

Saved by the architect from the engineer's `report.md`, word for word (a fresh Codex engineer, sandbox on; 2026-12-23 04:23 to 07:18; branch `chamferpocket1`, head `3601fe26`, whose tree is its base's: two trials, each committed and reverted). Its tables, programs and the two trials as diffs are beside this file in `chamferpocket1-stage1-evidence/`. Decision N-747 is the reading.

---

The exact Chamfer leaves the bevel and pocket faces passing through each other, subtracting their overlap twice. Kernel setup clears the global intersection flag, so this edge gets rail and corner trimming while the pocket inside the bevel goes untouched. On the starting tree, 51 of 80 contact and overreach cases were invalid, including both finishes, 50 exact bodies and one triangle fallback.

## 1. What is built

The tables beside [report.md](/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferpocket1/report.md) use `base` for the supplied main snapshot `9baf82c15`. `base/pocket-full.tsv` gives all 11 sizes on both routes, sentences, raw measures, doubts, steps, written values, hand values, face and edge counts, vertices and intersection witnesses. `probe.rs` uses document commands, a named edge and fresh 120 CPU-second builds. It reproduces the properties writer from `shown_*`, `Bounded::readable` and the app’s number formatting.

Every exact result has 12 faces, 27 sharp edges, 18 corners and 32 triangles. Only 1.9 is sound. At 2 the pocket edge touches the bevel along 6 mm, leaving a pinch. Above 2 the bevel crosses the floor, front wall and both sides. At 6 it also meets the back wall. The whole floor goes at **g = 4**, since 5 + 1 = 6.

With g = max(0, s − 2), my figures in mm units are

- V = 4344 − 15s² + 3g²
- A = 2380 + 30s(√2 − 2) − s² − 6g(2 + √2) − g²
- X = 15. Divide (19200, 48000) − 456(3, 10.5) + (q, q) by V for (Y, Z), where q = −5s³ + 3g²(1 + g/3).

The exact result omits every g correction. At 2.001 it writes 4283.94 and 2340.831 against 4283.939988 and 2340.810753. At 6 it writes 3804 instead of 3852. Exact steps are 0.001. The 0.00001 overlap already exceeds raw volume and area doubts.

`MeshEngine::mesh_only` refuses contact and gets all ten other raw results right. Its digits are coarse. At 2.001 it writes about 4000 and 2000. Forced mesh mode supplies no fallback reason here.

`audit.py` paired directed facet edges at 10⁻⁸ mm, counted distinct points and corners incident to three or more faces, and tested overlapping triangle boxes for unshared vertex contacts and edge crossings in both directions. `checkdata.py` independently summed signed tetrahedra. All exact pocket edges pair, even where face 11 crosses faces 3, 4, 6 and 7. The planar facets show the actual crossing. For curved cases I also checked analytic contact. At (y,z) = (1,1) the Fillet centre (r,r) is exactly r away when r = 2 + √2. A clean facet test alone cannot certify curved surfaces. `seams.tsv` confirms four uses of display edges on the suspect fallbacks.

## 2. Where it is lost

`vendor/csg_brep_model/src/ops.rs:501–535,735–754` prepares the linear blend. Under `vendor/csg_brep/src/blend/fillet_executive`, `session.rs:1456` enables global merge, then `p2.rs:597–603` resets it. `session.rs:3042–3085` calls `fillet_geom/p4.rs:1835` to make the intermediate face from rails and sides. `p3.rs:2716–2736` inserts solver and corner topology. For this edge that covers its adjacent faces and ends. `session/finish.rs:587–608` skips the global `intersect_insert_relate` before trimming. Other corners can enable it.

The facade checks regions and manifold edges (`topology/brep/p2.rs:178–192`), rails and weld movement (`ops.rs:844–856`, `ops/weld.rs:42`). The pocket moves no rail or old corner. A through Hole on the front face does meet a rail. `base/front.tsv` shows exact at 2, refusal at 2.00001 and a named 2 mm width shortage from 2.001. Width diagnosis follows kernel refusal in `crates/engine/src/exact/recipe.rs:508–519`.

That file at 520–530 checks bounds and, for Boolean stock, a nonzero volume change up to s² times selected length plus slack. The erroneous 15s² fits under 30s². `finish.rs:498–533` separates triangle closure and edge-change checks from the exact bounds check. `exact/acceptance.rs:8–54,79–86` pairs oriented edges and compares signed volume with the kernel within area × 0.05 mm. Both integrals count the overlap twice.

## 3. Class

`class-by-feature.tsv` and `class-summary.tsv` give every row and subtotal. Wrong takes precedence over an explanation. Right means exact, sound by these checks and within one written step. Explained includes refusals and announced triangles without a detected fault.

| Tree and finish | Right | Explained | Wrong |
|---|---:|---:|---:|
| Base Chamfer | 0 | 14 | 26 |
| Base Fillet | 0 | 15 | 25 |
| K Chamfer | 9 | 23 | 8 |
| K Fillet | 9 | 24 | 7 |
| V Chamfer | 0 | 37 | 3 |
| V Fillet | 0 | 34 | 6 |

`listcheck.py` checks the product against model Kind, CombineMode and HoleKind. The ten cases cover pocket, open slot, closed Shell, joined floor, Rib, axial bore and all four Hole kinds. The model offers a countersink cone at entry and a flat blind end. There is no conical drill point. I used an axial countersink for the cone. A full-width Rib was refused, so the 4 mm Rib leaves two lower strips already reached at nominal Rib contact. Reach is 2 for Chamfer and 2 + √2 for Fillet, then +0.001, +0.1 and +1 mm. All 20 separate below-reach controls stayed right on both trials.

Each tree’s `class.tsv`, `class-audit.tsv` and `below-audit.tsv` hold the figures and words. `hand.py` integrates the cut sections, first moments and exposed lengths. Quadrupling subdivisions moved no figure by more than 7.2 × 10⁻¹⁰ (`quadrature.tsv`). On base, 34 rows miss a written step. The axial Chamfer at contact is the invalid fallback.

## 4. Trials and runs

**K, e4b840516.** Re-enable global merge after preparation in the facade. All 18 newly exact rows passed the hand checks. The pocket goes to triangles from +0.001, but contact and +0.00001 still pass as exact. The wider scan lost `corner-C5R3-chain-r2.solid` to refusal. Two clamps changed in the last digits and `slantcyl-R1.solid` changed raw volume and doubt. See `K/diff.tsv`. K also lost steep Loft and weld cases. Its wall table changed one rounded difference by 0.000001.

**V, dd960244b.** Join display-coincident corners and ask Makepad’s BVH for a self-intersection before accepting the finish. It refuses pocket contact and opens every positive gap in triangles. Simple and Tapped Fillet tangencies escape, and seven triangle contacts have four-use edges. All 329 tracked body results from 321 documents match in route, raw and written volume, doubt and sentence (`V/diff.tsv`). V loses other exact builds, including distant Shells. The torus wall test reports 22.461960 removed for 32.212904. Four placement rows exceed raw doubt while staying within the written step. For example, 10885.651704 ± 21.205353 for 10819.180300 writes 10900 at step 100.

From `K/cost.tsv` and `V/cost.tsv` I summed per-part median CPU over five builds of ten active Chamfer and ten Fillet parts selected among faster exact builds. Chamfer/Fillet totals in seconds were 4.493/1.111 base, 3.614/0.981 K and 4.664/1.150 V. These sequential timings include machine variation. Replaying V’s check alone on final facets cost a median 3.40 ms for Chamfer and 0.45 ms for Fillet (`check.tsv`).

| Release offline checks | K | V |
|---|---:|---:|
| Engine passed / failed | 556 / 1 | 553 / 4 |
| Three Chamfer targets passed / failed | 18 / 4 | 8 / 14 |
| Tracked round-trip | passed | passed |
| Volume gate | 39 / 39 | 39 / 39 |

K’s kernel suite passed 2,590 tests. Cargo rejected the nested workspace and package invocations. An archived identical kernel with the workspace’s local dependency paths passed after the first copy lacked those patches. The facade had 94 passes, 3 failures and 10 ignored. Half of 4,032 tangent-end cases changed refusal wording. Restored runs passed 22 model, 19 engine and 18 short facade tests. The 1,281-second tangent-end target was not replayed within the remaining time. The pocket assertion failed 10 sizes on base, 2 on K, 0 on V and 10 after both reverts. The restored audit matches base byte for byte.

`runs.tsv` records starts from date, exits, counts and seconds, including failed attempts. Logs use the run names. The first standalone probe compile missed Cargo’s dependency directory. The first replay wrapper tried to raise its own CPU limit and was refused. I kept the lower cap. The prism audit initially stopped on a zero-area Counterbore facet. The repeated audit counts it as invalid. No files under either crate’s tests changed, so no file guards applied. The app, window and demos were excluded. Time did not allow another code trial. The baseline stayed at the supplied commit as main advanced.

## 5. Recommendation

**Merge neither trial.** For a straight convex edge with clear ends, test a kernel prism subtraction limited to that edge, with a separate check for tangency and unresolved intersections before accepting either route. On restored base an independent model Cut gave correct exact results for all 30 positive class gaps, but failed all ten contacts and still crossed at +0.00001 (`control-tables/`, `nearcontrol.tsv`). This supports a narrow next trial. It does not establish its production cost or solve Fillet.

Suggested changelog wording — “A Chamfer or Fillet that reaches a pocket, blind hole or thin wall can leave intersecting faces and report incorrect volume, area or centre even when marked exact. At first contact, a triangle preview can also contain a pinched edge.”

Only `vendor/csg_brep_model/src/ops.rs` changed in K. V changed `crates/engine/src/finish.rs` and `crates/engine/src/exact/recipe.rs`. Both were reverted. `git log --oneline main..HEAD` gives

```
3601fe263 Revert "Trial V: reject self-intersections in the exact finish tessellation before using it as stock"
dd960244b Trial V: reject self-intersections in the exact finish tessellation before using it as stock
539dde73d Revert "Trial K: intersect the blend with the whole stock after edge setup resets global merge"
e4b840516 Trial K: intersect the blend with the whole stock after edge setup resets global merge
```

`git status --short` is empty. The tree matches `9baf82c15`. All foreground runs ended and nothing of mine is still running.
