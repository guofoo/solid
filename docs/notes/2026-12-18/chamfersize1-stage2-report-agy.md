# `chamfersize1`, stage 2 hand-back report

- **Date / times (`date`):** started `Fri Dec 18 17:01:39 PST 2026`; finished `Fri Dec 18 20:00:46 PST 2026`.
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyC` on `chamfersize1` (branched from `main` at `df78d684`; 4 local commits, HEAD `e890483b`).
- **Report folder & tables:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`
  - `report2.md` (this report)
  - `spread_table.tsv` — dihedral-angle spread along every constant-angle and varying-angle test edge and summary of all 234 exact tracked Chamfer rows
  - `spread_tracked_before.tsv` — pre-change scan of all 249 Chamfer rows across 235 tracked `.solid` files (including per-edge angle spreads and volumes)
  - `tracked_after.tsv` — post-change scan of the same 235 tracked `.solid` files (`diff -u spread_tracked_before.tsv tracked_after.tsv` = 0 bytes)
  - `probes/chamfersize1_spread.rs`, `probes/chamfersize1_spread_tracked.rs` — archived Task 1 measurement probes (removed from worktree after running)

---

## 1. Angle-spread measurement and tolerance choice

### Measurement method

For every edge in the Stage 1 Section 3 cases, Q1 wedges, a 90° cylinder rim, a filleted-box 8-edge tangent loop, synthetic small-variation edges (`0.1°` and `1°` plane cuts on a cylinder, `1°` twisted loft), and all **234 exact Chamfer rows** (**1,128 chamfered edges**) across the 235 tracked `.solid` files, we sampled the effective bevel dihedral angle $\alpha(t) = \pi - \arccos(\hat{n}_1(t)\cdot\hat{n}_2(t))$ at 17 points along each edge using exact UV trim curves and unitized oriented outward surface normals (`edge_dihedral_angle_range`), recording $\max_t \alpha(t) - \min_t \alpha(t)$ (`spread_table.tsv`, `spread_tracked_before.tsv`).

### Angle-spread table

| Population | Case | Edges | Convex | Min angle (°) | Max angle (°) | Spread (°) |
| --- | --- | ---: | :---: | ---: | ---: | ---: |
| Constant | Q1 wedges (60°, 90°, 120°, 135°) | 4 | true | 60–135 | 60–135 | `0.000000000e0` |
| Constant | 3.1 Frustum bottom rim (`r=20, top=10, h=20`) | 1 | true | 63.434948823 | 63.434948823 | `0.000000000e0` |
| Constant | 3.2 Frustum top rim (`r=20, top=10, h=20`) | 1 | true | 116.565051177 | 116.565051177 | `2.842170943e-14` |
| Constant | Cylinder 90° rim | 1 | true | 90.000000000 | 90.000000000 | `0.000000000e0` |
| Constant | Filleted box top loop (4 lines + 4 arcs) | 8 | true | 90.000000000 | 90.000000000 | `0.000000000e0` |
| Constant | 3.7 Tapered loft bottom edges (#0..#3) | 4 | true | 59.036243468–95.710593137 | same | `0.000000000e0` |
| Constant | All 234 exact Chamfer rows in 235 tracked `.solid` files (113 rows at `0.0°`, 121 rows in `(0, 1.56e-13°]`, max at `tools/gate/parts/enclosure.solid` / `app/src/export/seedfail.solid` `Chamfer 1 #17`) | 1,128 | mixed | 90.000000000 | 90.000000000 | `1.563194019e-13` |
| Varying | Synthetic: Cylinder cut by `0.1°` plane (2 pieces) | 2 | true | 89.900000000 | 90.100000000 | `2.000000000e-1` |
| Varying | Synthetic: Twisted loft (`1°` twist) | 1 | true | 89.394817113 | 90.594712325 | `1.199895212e0` |
| Varying | Synthetic: Cylinder cut by `1°` plane (2 pieces) | 2 | true | 89.000000000 | 91.000000000 | `2.000000000e0` |
| Varying | 3.5 Twisted square-to-square loft (`20°` twist) | 1 | true | 76.428634216 | 99.593890392 | `2.316525618e1` |
| Varying | 3.4 Cone cut by `15°` plane (2 pieces) | 2 | true | 101.565051177 | 131.565051177 | `3.000000000e1` |
| Varying | 3.6 Unequal perp cylinders union (`r=15 & r=10`, 2 pieces) | 3 | false | 90.000000000 | 131.810314898 | `4.181031490e1` |
| Varying | 3.3 Cylinder cut by `30°` plane (2 pieces) | 2 | true | 60.000000000 | 120.000000000 | `6.000000000e1` |
| Varying | 3.8 Equal perp cylinders union (`r=15 & r=15`, 2 pieces) | 7 | false | 90.000000000 | 180.000000000 | `9.000000000e1` |
| Varying | 3.10 Cylinder cut by `50°` plane (2 pieces) | 2 | true | 40.000000000 | 140.000000000 | `1.000000000e2` |

### Choice of tolerance

- **Gap:** The largest spread on any constant-angle edge is **`1.563e-13°`** (IEEE-754 rounding in normal dot products), while Section 3 varying edges start at **`23.165°`** (14+ orders of magnitude larger) and even a tiny `0.1°` plane tilt has a **`0.200°`** spread (12 orders of magnitude larger).
- **Chosen tolerance:** `CHAMFER_ANGLE_SPREAD_TOL = 0.001°` (`1e-3 * PI / 180 ≈ 1.7453e-5 rad`), plus refusal if convexity flips along the edge (`mixed_convexity`).
- **Why:** It sits ~10 orders of magnitude above floating-point noise on constant-angle edges (leaving huge headroom for curved analytic rims or STEP-imported constant-angle edges) and 200× below a `0.1°` tilt (4+ orders of magnitude below every Section 3 case), while bounding any rail setback error on an accepted edge to well under `0.01%` of `Size`.

---

## 2. Changes by commit and file

Nothing under `vendor/csg_brep/` was modified. `ops::fillet` is untouched. Nothing under `crates/engine/src/`, `crates/model/src/`, `app/`, or `crates/viewport/` was modified.

1. **`6b11972e` — `Exact chamfer: scale radius by tan(a/2) on constant-angle edges (N-445)`** (facade change alone, under `vendor/csg_brep_model/`):
   - `vendor/csg_brep_model/src/tess.rs` (+81 lines): added `pub(crate) fn edge_dihedral_angle_range(k, b, e) -> Result<Option<(f64, f64, bool)>, BrepError>`, sampling the two adjacent faces' unitized outward normals via UV trim curves at 17 points along `e` and returning `(min_angle, max_angle, mixed_convexity)`. `edge_is_convex` is untouched.
   - `vendor/csg_brep_model/src/ops.rs` (+39 / -5 lines):
     - Added `CHAMFER_ANGLE_SPREAD_TOL` (`0.001°`) and `chamfer_radii(k, b, edges, size)`: refuses any edge with `mixed || hi - lo > CHAMFER_ANGLE_SPREAD_TOL` with `BrepError::Kernel("an exact chamfer needs an edge whose angle stays the same along its length".into())`; keeps `size` bit-identical when `|angle - FRAC_PI_2| < 1e-12` (or smooth/degenerate), and otherwise scales to `size * (0.5 * angle).tan()`.
     - Updated internal `blend` to take `radii: &[f64]` alongside `size: f64` (used only in error messages / `narrowest_face_beside`). `ops::fillet` passes `&vec![radius; edges.len()]` (unchanged); `ops::chamfer` passes `&chamfer_radii(...)`.
2. **`f097d509` — `Add exact chamfer size tables to brep-model tests (N-445)`**:
   - `vendor/csg_brep_model/tests/chamfer_size.rs` (+470 lines): 5 kernel-facade integration tests covering all flat-face angles (convex & concave), frustum rims 3.1 & 3.2, narrow 60° wedge 3.9, varying-angle refusals (3.3, 3.4, 3.5, 3.6, 3.10), and 3-edge box + 2-edge mixed-angle corners.
3. **`82b5e884` — `Add chamfer size and varying-angle fallback tables to engine tests (N-445)`**:
   - `crates/engine/tests/chamfer_size.rs` (+396 lines): 5 `solid-engine` integration tests covering the same tables end-to-end through `MeshEngine::new()` (and cross-checking flat faces with `MeshEngine::mesh_only()`), plus `acceptance::finish_volume` on a composite boolean 60° edge and `finish_width::shortage` on 1.5 mm faces at 60° and 135°.
4. **`e890483b` — `Document exact chamfer size rule in changelog (N-445)`**:
   - `CHANGELOG.md` (+22 lines): added user-facing entry under `## v0.34.6 (in work, untagged)` describing what changes for a person (non-right-angle exact chamfers now cut `Size` along each face; saved parts with one change shape on open; no tracked part has one) and what remains open (varying-angle edges build approximately).

---

## 3. Verification tables (hand-written figures, kernel & engine, and what was red before)

### A. Flat faces at 60°, 90°, 120°, 135°, convex and concave (`Size = 2 mm`, `H = 20 mm`)

Hand formula: rails at $d_1 = d_2 = s = 2.000000\text{ mm}$; removed (convex) or added (concave) volume $\Delta V = \frac{1}{2} s^2 \sin(\alpha)\,H = 40\sin(\alpha)$.

| Angle $\alpha$ | Convexity | Hand $d_1, d_2$ (mm) | Hand $\Delta V$ (mm³) | Kernel exact (now) | Engine exact (now) | Mesh (now) | Red on `main` before? |
| ---: | --- | ---: | ---: | --- | --- | --- | --- |
| 60° | convex | 2.000000 | 34.641016151 | rails 2.000000, $\Delta V = 34.641016151$ | exact, rails 2.0000, $\Delta V = 34.641016151$ | $\Delta V = 34.641016$ | **YES** (was rail 3.464102, $\Delta V = 103.923048$) |
| 60° | concave | 2.000000 | 34.641016151 | rails 2.000000, $\Delta V = 34.641016151$ | exact, rails 2.0000, $\Delta V = 34.641016151$ | $\Delta V = 34.641016$ | **YES** (was rail 3.464102, $\Delta V = 103.923048$) |
| 90° | convex | 2.000000 | 40.000000000 | rails 2.000000, $\Delta V = 40.000000000$ | exact, rails 2.0000, $\Delta V = 40.000000000$ | $\Delta V = 40.000000$ | no (unchanged) |
| 90° | concave | 2.000000 | 40.000000000 | rails 2.000000, $\Delta V = 40.000000000$ | exact, rails 2.0000, $\Delta V = 40.000000000$ | $\Delta V = 40.000000$ | no (unchanged) |
| 120° | convex | 2.000000 | 34.641016151 | rails 2.000000, $\Delta V = 34.641016151$ | exact, rails 2.0000, $\Delta V = 34.641016151$ | $\Delta V = 34.641016$ | **YES** (was rail 1.154701, $\Delta V = 11.547005$) |
| 120° | concave | 2.000000 | 34.641016151 | rails 2.000000, $\Delta V = 34.641016151$ | exact, rails 2.0000, $\Delta V = 34.641016151$ | $\Delta V = 34.641016$ | **YES** (was rail 1.154701, $\Delta V = 11.547005$) |
| 135° | convex | 2.000000 | 28.284271247 | rails 2.000000, $\Delta V = 28.284271247$ | exact, rails 2.0000, $\Delta V = 28.284271247$ | $\Delta V = 28.284271$ | **YES** (was rail 0.828427, $\Delta V = 4.852814$) |
| 135° | concave | 2.000000 | 28.284271247 | rails 2.000000, $\Delta V = 28.284271247$ | exact, rails 2.0000, $\Delta V = 28.284271247$ | $\Delta V = 28.284271$ | **YES** (was rail 0.828427, $\Delta V = 4.852814$) |

### B. Cone's two rims (`3.1` and `3.2`: frustum `r_bot = 20`, `r_top = 10`, `h = 20`, `Size = 2 mm`)

Original volume $V_0 = \frac{14000\pi}{3} = 14660.765716752\text{ mm}^3$; generator $\cos\alpha = 1/\sqrt{5}$, $\sin\alpha = 2/\sqrt{5}$.
Hand Pappus removed volumes:
- 3.1 bottom ($\alpha = \arctan 2 = 63.434949^\circ$): $\Delta V = \frac{8\pi}{3\sqrt{5}}(58 - \frac{2}{\sqrt{5}}) = 213.949903516\text{ mm}^3$ ($V_1 = 14446.815813236$).
- 3.2 top ($\alpha = 180^\circ - \arctan 2 = 116.565051^\circ$): $\Delta V = \frac{8\pi}{3\sqrt{5}}(28 + \frac{2}{\sqrt{5}}) = 108.254932147\text{ mm}^3$ ($V_1 = 14552.510784605$).

| Case | Plane rail `(r, y)` & dist from rim | Cone rail `(r, y)` & dist from rim | Hand $\Delta V$ (mm³) | Kernel & Engine exact $\Delta V$ (now) | Red on `main` before? |
| --- | --- | --- | ---: | ---: | --- |
| 3.1 bottom rim (`63.435°`) | `(18.000000, -10.000000)`, dist `2.000000` | `(19.105573, -8.211146)`, dist `2.000000` | `213.949903516` | `213.949903516` (diff `6.67e-10`) | **YES** (was rail `3.236068`, $\Delta V = 542.581887$) |
| 3.2 top rim (`116.565°`) | `(8.000000, +10.000000)`, dist `2.000000` | `(10.894427, +8.211146)`, dist `2.000000` | `108.254932147` | `108.254932147` (diff `2.24e-10`) | **YES** (was rail `1.236068`, $\Delta V = 41.954029$) |

Both rims keep exact analytic `SurfOfRevolution` cone faces and land both rails at `2.000000000 mm` along the plane and cone generator.

### C. Narrow 60° wedge (`3.9`: rhombus side `3 mm`, `H = 20 mm`, `Size = 2 mm`)

Hand volume: $V_0 = 90\sqrt{3} = 155.884572681$, $\Delta V = 20\sqrt{3} = 34.641016151$, $V_1 = 70\sqrt{3} = 121.243556530\text{ mm}^3$.

| Case | Kernel exact (now) | Engine exact (now) | Red on `main` before? |
| --- | --- | --- | --- |
| 3.9 narrow 60° wedge | builds exact, rails `2.000000`, $V_1 = 121.243556530$ | `exact = true`, $V_1 = 121.243556530$ | **YES** (kernel refused with `Fillet Surface Computation Failure` because rolling-ball needed `3.464 > 3.0 mm`; engine fell back to approximate) |

### D. Varying-angle edges (`3.3`, `3.4`, `3.5`, `3.6`, `3.10`)

Independent hand Law-C volumes (`V_hand`) were integrated numerically along each curve (`N = 2000` swept-tube tetrahedra for 3.3, 3.4, 3.6, 3.10; ruled integral for 3.5).

| Case | Kernel `ops::chamfer` (now) | Engine `exact` | Engine `approximation_reason()` | Hand Law-C $V_1$ (mm³) | Engine `shown_volume(0)` $\pm$ doubt (step) | `\|shown - hand\| <= doubt` & `\|written - hand\| <= step` | Red on `main` before? |
| --- | --- | :---: | --- | ---: | --- | :---: | --- |
| 3.3 cyl cut 30° (`Size=2`) | Refused (`VARYING_REFUSAL`) | `false` | `"The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."` | `24886.652` | `24881.935 ± 26.912` (`24900`, step `100`) | yes (`4.717 <= 26.912`; `13.3 <= 100`) | **YES** (built exact rolling-ball `24817.138`) |
| 3.4 cone cut 15° (`Size=2`) | Refused (`VARYING_REFUSAL`) | `false` | `"The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."` | `24539.093` | `25176.200 ± 670.580` (`30000`, step `10000`) | yes (`637.107 <= 670.580`; `5461 <= 10000`) | **YES** (built exact rolling-ball `24638.844`) |
| 3.5 twisted loft 20° (`Size=2`) | Refused (`VARYING_REFUSAL`) | `false` | `"an exact loft needs the sides of the rectangles to be parallel"` (loft itself is approximate in `solid-engine`; kernel `ops::chamfer` refuses directly) | `21988.145` | `23530.177 ± 1255.646` (`20000`, step `10000`) | written yes (`1988 <= 10000`) | **YES** (kernel built exact rolling-ball `dV=64.778`) |
| 3.6 perp cyls `r=15,10` (`Size=1.5`) | Refused (`VARYING_REFUSAL`) | `false` | `"The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."` | `32043.532` | `31982.711 ± 87.581` (`32000`, step `1000`) | yes (`60.822 <= 87.581`; `43.5 <= 1000`) | **YES** (built exact rolling-ball `32011.734`) |
| 3.10 cyl cut 50° (`Size=2`) | Refused (`VARYING_REFUSAL`) | `false` | `"The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."` | `49996.008` | `50343.821 ± 408.874` (`50000`, step `1000`) | yes (`347.813 <= 408.874`; `4.0 <= 1000`) | **YES** (built exact rolling-ball `49776.619`) |

Note on `3.5`: in `solid-engine`, `Solid::Loft` refuses twisted rectangles before reaching `Op::Chamfer`, so `solid-engine` stays approximate for the loft's reason; in `vendor/csg_brep_model/tests/chamfer_size.rs`, `ops::loft` builds the exact twisted B-rep and `ops::chamfer` refuses it directly with `VARYING_REFUSAL`.

### E. Corners (`Size = 2 mm`)

Hand formulas:
- **3-edge box corner** (`20 × 20 × 20` box, 3 orthogonal edges meeting at `(10, 10, 10)`): outside `[8,10]^3` removes $3 \cdot \frac{1}{2} s^2 (L - s) = 108$; inside `[8,10]^3` the three mitered bevel planes leave $s^3/4 = 2$ (removing $3s^3/4 = 6$). Total removed `114.0`; remaining volume **`7886.000000000`** (identical to `main` to `1e-9`).
- **2-edge mixed-angle corner** (vertical edge of angle $\alpha$, $H = 20$, meeting top 90° edge of length $L = 30$ at `(0, 20, 0)`, both selected): $\Delta V = \frac{1}{2} s^2 \sin(\alpha)\,H + \frac{1}{2} s^2 L - s^3 \sin(\alpha)(\frac{1}{2} - \frac{\sin\alpha}{6})$.

| Corner case | Built exact? | All 4 rails (mm) | Hand $V$ or $\Delta V$ (mm³) | Kernel & Engine exact (now) | Red on `main` before? |
| --- | :---: | --- | ---: | ---: | --- |
| Box 3-edge corner (`90°+90°+90°`) | **exact** | all `2.000000` | $V = 7886.000000000$ | $V = 7886.000000000$ (diff `< 1e-12`) | no (identical to `main`) |
| 2-edge mixed corner `60° + 90°` | **exact** | all 4 at `2.000000` | $\Delta V = 92.176914536$ | $\Delta V = 92.176914536$ | **YES** (was $\Delta V = 158.534446$) |
| 2-edge mixed corner `120° + 90°` | **exact** | all 4 at `2.000000` | $\Delta V = 92.176914536$ | $\Delta V = 92.176914536$ | **YES** (was $\Delta V = 70.664180$) |
| 2-edge mixed corner `135° + 90°` | **exact** | all 4 at `2.000000` | $\Delta V = 86.122510789$ | $\Delta V = 86.122510789$ | **YES** (was $\Delta V = 64.420294$) |

(Also verified in Task 1 probe: 3-edge mixed corners `60°+90°+90°`, `120°+90°+90°`, `135°+90°+90°` all build exact without any change under `vendor/csg_brep`, removing `148.597713101`, `148.597713101`, and `142.017941286 mm³`.)

---

## 4. The engine's two existing assumptions (neither changed)

1. **`crates/engine/src/exact/finish_width.rs:69-74` (`setback`):** already sets `need = size` when `!round` (Chamfer) and `size * sqrt((1 - cos)/(1 + cos))` when `round` (Fillet). Under Law C, the kernel's actual setback now matches `finish_width` at every constant angle:
   - Case 3.9 (`60°`, face width `3 mm`, `Size = 2 mm`): no longer fails in the kernel and builds exact (`121.243556530 mm³`).
   - Verified in `narrow_60_degree_wedge_3_9_and_engine_envelope_assumptions`: when a face truly is narrower than `Size` (`1.5 mm < 2 mm`) at **both** `60°` and `135°`, the kernel refuses and `finish_width::shortage` reports the exact `1.5 mm` vs `2 mm` shortage. (Previously on `main`, `135°` with `1.5 mm` built silently because rolling-ball needed only `0.828 mm`.)
2. **`crates/engine/src/exact/acceptance.rs:77-83` (`finish_volume`):** bounds exact finish volume change on composite (boolean) bodies by `delta <= size * size * length + slack`.
   - Under Law C, a flat-face chamfer changes $\frac{1}{2} s^2 \sin(\alpha)\,L \le 0.5\,s^2 L$ for all $\alpha \in (0, \pi)$ (and curved rims like 3.1/3.2 are `0.426` / `0.431` of $s^2 L$).
   - Verified in `narrow_60_degree_wedge_3_9_and_engine_envelope_assumptions`: a `60°` wedge unioned with a boss (`composite == true`) with a `2 mm` chamfer on the `60°` edge (`H = 20`, envelope $s^2 H = 80$) now **passes** `acceptance::finish_volume` exact ($\Delta V = 34.641016 \le 80$; previously on `main` rolling-ball removed `103.923 > 80` and failed the envelope).
3. Neither file needed any change.

---

## 5. Take-outs (run with nothing else running, then restored cleanly to `git status --short` empty)

### Take-out A: `tan(a/2)` scaling removed (`radii.push(size)` in `vendor/csg_brep_model/src/ops.rs:610`)

- **`makepad-csg-brep-model --test chamfer_size` (1 passed, 4 failed):**
  - `flat_faces_convex_and_concave_put_rails_at_size_and_match_hand_volume`: `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:175:13: convex 60° rail1 = 3.464101615, want 2`
  - `cone_rims_put_both_rails_at_size_and_match_hand_volume`: `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:230:13: 3.1 bottom rim: dV = 542.581887091, want 213.949903516`
  - `narrow_60_degree_wedge_3_9_now_builds_exact`: `called Result::unwrap() on an Err value: Kernel("the 2 mm chamfer cannot be built along a selected edge (Fillet Surface Computation Failure)")`
  - `box_three_edge_corner_and_mixed_angle_two_edge_corners`: `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:434:13: 60°+90° dV = 158.534445942, want 92.176914536`
- **`solid-engine --test chamfer_size` (1 passed, 4 failed):**
  - `flat_faces_convex_and_concave_match_hand_figures_on_exact_and_mesh`: `panicked at crates/engine/tests/chamfer_size.rs:144:13: exact convex=true 60° rail1=3.464102`
  - `cone_rims_3_1_and_3_2_match_hand_figures_through_engine`: `panicked at crates/engine/tests/chamfer_size.rs:175:9: 3.1 bottom rim: dV = 542.581887091, want 213.949903516`
  - `narrow_60_degree_wedge_3_9_and_engine_envelope_assumptions`: `panicked at crates/engine/tests/chamfer_size.rs:188:5: 3.9 should be exact: Some("The exact kernel reports that the 2 mm chamfer cannot be built along a selected edge (Fillet Surface Computation Failure).")`
  - `box_three_edge_corner_and_mixed_angle_corners_through_engine`: `panicked at crates/engine/tests/chamfer_size.rs:394:9: 60°+90° dV = 158.534445942, want 92.176914536`

### Take-out B: varying-angle refusal removed (dropped `if mixed || hi - lo > CHAMFER_ANGLE_SPREAD_TOL` in `vendor/csg_brep_model/src/ops.rs:601`)

- **`makepad-csg-brep-model --test chamfer_size` (4 passed, 1 failed):**
  - `varying_angle_edges_are_refused_in_plain_words`: `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:298:63: 3.3 must refuse: ()`
- **`solid-engine --test chamfer_size` (4 passed, 1 failed):**
  - `varying_angle_edges_build_approximately_with_reason`: `panicked at crates/engine/tests/chamfer_size.rs:341:9: 3.3 cyl-30deg must NOT be exact`

---

## 6. Tracked parts before and after

- Re-ran the full 235-file tracked `.solid` Chamfer scan (`249` Chamfer rows: `234` exact on 90° edges, `1` suppressed, `14` failed/upstream-failed) on the new build, writing `tracked_after.tsv`.
- `diff -u spread_tracked_before.tsv tracked_after.tsv` produced **0 lines / 0 bytes of difference** across all 249 rows (all 234 exact Chamfer volumes `v_before`, `v_after_now`, `v_root_now` match to the last digit).
- `tools/gate/volumes.sh`: **`39 bodies compared, 0 not compared, all as recorded`**.
- Every existing Fillet test in `makepad-csg-brep-model` (`face_width`, `fillet_words`, `kernel_faults`, `kernel_tangent_end`, `unmade_refused`, `corpus`) and `solid-engine` (`finish`, `exact`, etc.) passed untouched.

---

## 7. Verification runs on final HEAD (`e890483b`)

All commands ran offline in release mode with `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one heavy run at a time.

| Command | Exit | Passed | Failed | Ignored | Wall (s) | Notes |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-model --no-fail-fast -- chamfer digits fitted_edges` | 0 | 12 | 0 | 0 | 561 | Includes `up_to_next` (`271.27s`), `step_round`, `delete_*`, `command_picks`, etc. |
| `cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips` | 0 | 1 | 0 | 0 | 25 | `tests/sketch_file_roundtrip.rs` |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 411 | `volumes: 39 bodies compared, 0 not compared, all as recorded` (`307.0 s` CPU) |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 472 | 0 | 0 | 443 | Includes new `tests/chamfer_size.rs` (5 passed) and all existing Fillet/Chamfer tests |
| `cargo test --release --offline -p makepad-csg-brep-model` | 0 | 51 | 0 | 10 | 2244 | Includes new `tests/chamfer_size.rs` (5 passed), 900s watchdog test, 917s `kernel_tangent_end`; 10 pre-existing ignored tests |
| `tools/gate/demos.sh` (first attempt, before building `solid`) | 1 | 0 | 34 | 0 | 908 | Failed because `target/release/solid` was not yet built in this fresh worktree |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 82 | Built release binaries required by `demos.sh` |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1446 | `demos: 34 passed, 0 did not` |

---

## 8. What was not run

- The app's whole test crate (`cargo test --release --offline -p solid`) on the head merged with `main` (explicitly excluded by the brief: "Not yours: the app's whole crate on the head merged with `main`").
- The `app/` / `crates/viewport/` source guards (`tests::seam:: ...`): no file under `app/` or `crates/viewport/` was modified.
- The rest of `solid-model` beyond the requested `-- chamfer digits fitted_edges`, `every_tracked_part_round_trips`, `tools/gate/volumes.sh`, and the 235-file Chamfer scan.
- Direct invocation of the `solid` binary (per brief, only `tools/gate/demos.sh` ran hidden windows).

---

## 9. Worktree state

### `git status --short`

```
(empty)
```

### `git log --oneline main..chamfersize1`

```
e890483b Document exact chamfer size rule in changelog (N-445)
82b5e884 Add chamfer size and varying-angle fallback tables to engine tests (N-445)
f097d509 Add exact chamfer size tables to brep-model tests (N-445)
6b11972e Exact chamfer: scale radius by tan(a/2) on constant-angle edges (N-445)
```
