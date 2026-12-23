# `scalestock1` (a plain stock that reads 0.35% low at a thousand times its size; branch `scalestock1` `19bbbe92`, one test): the engineer's report (agy), 2026-12-23

Saved by the architect from the engineer's `report.md` as written (a fresh agy engineer, 2026-12-23 04:07 to 04:26; the brief is `docs/notes/2026-12-23/scalestock1-brief.md`). Its probes and tables are in `scalestock1-evidence/`. The architect's reading and ruling are decision N-738.

---

A wrong number as written: no — the triangle mesh's raw volume is exact (`994000 × k³`), and the 0.3459% drop Review DV saw was `Mesh::shown_volume().value` subtracting a fake concave facet shortfall (matched by an equally large error bound, so Properties writes a coarse true figure within 0.40 steps) after `supported_length` (`0.05..=1e5` mm) sent the stock to triangles and `CREASE_DEG` (30°) / `FLAT_AREA_RATIO` (8.0) merged its 14.036° sloped and vertical walls into one non-planar face.

---

## 1. Is it there, and is it written wrong?

**Hand arithmetic for `minimum` stock** (base XZ trapezoid `(-80, 0), (80, 0), (70, 40), (-80, 40)` extruded 140 mm along `+Y` from `y = -70`, unioned with boss `150 × 70 × 12 mm` on `z = 40` centred at `(-5, 35)`):
- Base volume: `40 × (160 + 150) / 2 × 140 = 868,000 mm³`.
- Boss volume: `150 × 70 × 12 = 126,000 mm³`.
- Stock volume: `868,000 + 126,000 = 994,000 mm³` (`994,000 × k³`).
- Base area: `2 × 6200` (front/back) `+ 160 × 140` (bottom) `+ 150 × 140` (top) `+ 40 × 140` (left) `+ 140 × √(10² + 40²)` (right slope) `= 61,400 + 1400√17 ≈ 67,172.347875864725 mm²`.
- Boss area: `2 × (150×70 + 150×12 + 70×12) = 26,280 mm²`.
- Contact face on `z = 40`: `150 × 70 = 10,500 mm²` (removed from both bodies).
- Stock area: `61,400 + 26,280 − 2 × 10,500 + 1400√17 = 66,680 + 1400√17 ≈ 72,452.347875864725 mm²` (`× k²`).

Table file: `tables/item1_scale_sweep.tsv` (produced by `probes/scalestock1_tables.rs`, round-tripped through `Document::to_json` / `Document::from_json`, built with `MeshEngine::new().build_within(&recipe, 120s)`). Full size/mass/centre check: `tables/item1_2_all_measures_and_thresholds.txt`.

| `k` | Route | Approximation sentence | Raw `m.volume` / `m.area` | `shown_volume.value` (shift vs raw) | Properties written V (err / step) | Hand V | Miss V (steps) | Properties written A (err / step) | Hand A | Miss A (steps) | Verdict |
|---:|---|---|---|---:|---|---:|---:|---|---:|---:|---|
| 0.001 | triangles | a sketch detail is smaller than the exact surface tolerance | `9.940000e-4` / `7.245235e-2` | `9.905617e-4` (**−0.3459%**) | `about 0.001` (`3.438e-6` / `1e-3`) | `9.94e-4` | `+0.006` | `about 0.072` (`3.497e-5` / `1e-3`) | `7.245235e-2` | `−0.452` | **coarse-true** |
| 0.01 | exact | — | `9.940000e-1` / `7.245235e0` | `9.940000e-1` (0%) | `0.994` (`6.013e-15` / `1e-3`) | `0.994` | `0.000` | `7.245` (`7.245e-9` / `1e-3`) | `7.245235` | `−0.235` | **exact-true** |
| 0.1 | exact | — | `9.940000e2` / `7.245235e2` | `9.940000e2` (0%) | `994` (`5.711e-12` / `1e-3`) | `994` | `0.000` | `724.523` (`7.245e-7` / `1e-3`) | `724.523479` | `−0.479` | **exact-true** |
| 1 | exact | — | `9.940000e5` / `7.245235e4` | `9.940000e5` (0%) | `994000` (`5.711e-9` / `1e-3`) | `994000` | `0.000` | `72452.348` (`7.245e-5` / `1e-3`) | `72452.347876` | `+0.124` | **exact-true** |
| 10 | exact | — | `9.940000e8` / `7.245235e6` | `9.940000e8` (0%) | `994000000` (`5.711e-6` / `1e-3`) | `994e6` | `0.000` | `7245234.8` (`7.245e-3` / `1e-1`) | `7245234.788` | `+0.124` | **coarse-true** |
| 100 | exact | — | `9.940000e11` / `7.245235e8` | `9.940000e11` (0%) | `994000000000` (`5.711e-3` / `1e-1`) | `994e9` | `0.000` | `724523480` (`7.245e-1` / `1e1`) | `724523478.8` | `+0.124` | **coarse-true** |
| 1000 | triangles | the exact kernel could not verify this shape | `9.940000e14` / `7.245235e10` | `9.905617e14` (**−0.3459%**) | `about 990000000000000` (`3.438e12` / `1e13`) | `994e12` | `−0.400` | `about 72400000000` (`3.499e7` / `1e8`) | `7.245235e10` | `−0.523` | **coarse-true** |
| 10000 | triangles | the exact kernel could not verify this shape | `9.940000e17` / `7.245235e12` | `9.917723e17` (**−0.2241%**) | `about 990000000000000000` (`2.228e15` / `1e16`) | `994e15` | `−0.400` | `about 7240000000000` (`3.513e9` / `1e10`) | `7.245235e12` | `−0.523` | **coarse-true** |

**Key facts:**
- **Every single row is within its written step** (`|missV| ≤ 0.400` steps, `|missA| ≤ 0.523` steps; size, mass, and centre coordinates are likewise within `≤ 0.444` steps on every row, see `tables/item1_2_all_measures_and_thresholds.txt`). No wrong number is written.
- **The raw mesh volume (`m.volume`) and triangle sum (`triV`) are exact (`994000 × k³`, relative error `≤ 1.2e-16`) at every scale**, including `k = 0.001`, `1000`, and `10000`.
- What Review DV reported (`990561701556167` at `k = 1000`, `−3.4383e12`; and `−3.4383e-6` at `k = 0.001`) is **`m.shown_volume(0.).value`**, not `m.volume` (`notes/review-dv-shellflush2-evidence/probes/review_dv.rs:258`). That −0.3459% shift is genuinely produced by the engine's triangle-route shortfall estimator, not by a scaling bug in the probe.

---

## 2. Whose it is

Table file: `tables/item2_parts_and_docs.tsv`. Diagnostics: `tables/item1_4_diagnostics.txt` and `probes/probe4.rs`.

### 2a. Probe vs person-drawn document, and base vs boss vs joined
- **Not a probe scaling mistake.** `literal1000_joined` (drawn with literal mm coordinates and no `k` multiplier), `plainrect_joined` (using `Outline::Rect` instead of `sketch_centre_rectangle`), `joined_live` (unsaved), and `minimum_stock` (JSON round-tripped) all produce the **exact same numbers to the last digit**: `rawV = 9.94e14`, `shownV.value = 9.905617015562e14` (`−0.3459%`), `errV = 3.438298e12`. Likewise at `k = 0.001`, `literal0001_joined` and `plainrect_joined` reproduce `−0.3459%` identically (`sketch_miss` is `≤ 4.3e-18`, negligible).
- **Base alone and boss alone have zero shortfall shift at every scale**, even when they fall back to triangles:
  - `base_alone` at `k = 0.001` (triangles), `k = 1000` (triangles, `140,000 mm > 1e5`), `k = 10000` (triangles): `shownV.value == rawV == 868000 × k³` (`shiftV = 0.0000%`, `stepV = 1e5` at `k = 1000`).
  - `boss_alone` at `k = 0.001` (triangles, `0.012 mm < 0.05`), `k = 1000` (**exact**, since its depth `12,000 mm ≤ 1e5`), `k = 10000` (triangles, `120,000 mm > 1e5`): `shownV.value == rawV == 126000 × k³` (`shiftV = 0.0000%`, `stepV = 1e7` at `k = 10000`).
  - Only when base and boss are **joined** (creating the 14.036° concave seam along `x = 70k, z = 40k, y ∈ [0, 70k]`) does the `−0.3459%` shift appear on the triangle route.

### 2b. Exact engine chain (file and line)

**Stage 1 — Why the exact kernel refuses `minimum` at `k = 0.001`, `1000`, and `10000`:**
1. `crates/engine/src/exact/recipe.rs:8,11-13` defines fixed absolute millimetre bounds:
   - `CHORD = 0.05`
   - `supported_length(x) = (0.05..=1e5).contains(&x)` (0.05 mm to 100 m).
2. **Small end (`k = 0.001`):** `crates/engine/src/exact/recipe.rs:148-153` checks `profile.resolved_at(CHORD)` (`crates/engine/src/sketch.rs:578-583`). The base trapezoid's left and right edges are `0.04 mm` and `0.04123 mm < 0.05 mm`, returning `Err(explain("a sketch detail is smaller than the exact surface tolerance"))`. (Between `k = 0.00125` and `k = 0.004`, the sketch passes `resolved_at`, but the boss depth `12k < 0.05` fails `valid(height.abs())` at `recipe.rs:258`; from `k = 0.0042` upward, exact builds succeed.)
3. **Large end (`k = 1000`, `10000`):** At `k = 714.28` (`depth = 99,999.2 mm ≤ 1e5`), `minimum` is still exact; at `k = 714.3` (`depth = 100,002 mm > 1e5`) and above, `Solid::Extrude` fails `if valid(height.abs())` at `crates/engine/src/exact/recipe.rs:258` and falls through to `_ => Err(unsupported())` at `crates/engine/src/exact/recipe.rs:799`. Unlike `Box`/`Cylinder`/`Sphere`/`Torus` at `recipe.rs:797-798`, `Extrude` is not matched in the `"a dimension is outside the exact size range"` arm, so `checked_error` maps it to `Approximation::General` (`crates/engine/src/approximation.rs:55`: `"the exact kernel could not verify this shape"`).

**Stage 2 — Why the triangle route subtracts 0.3459% on a flat polyhedron (and why the share is identical at `k = 0.001` and `k = 1000`):**
1. **Uncreased 14.036° seam:** Where the boss's right vertical face (`normal = (1, 0, 0)`, area `840 k²`) meets the base's right sloped face (`normal = (4/√17, 0, 1/√17)`, area `1400√17 k² ≈ 5772.35 k²`), the concave dihedral angle is `atan(10/40) = 14.036° < 30.0° = CREASE_DEG` (`crates/engine/src/display.rs:15`).
2. **Smoothed normals:** `display_vertices` (`crates/engine/src/display.rs:68-71`) has no exact normals and calls `smooth_normals(&points, &triangles)` (`crates/engine/src/display.rs:589-620`). Because `dot(n_1, n_2) = 4/√17 ≈ 0.9701 > cos(30°) ≈ 0.8660`, it averages the two planar normals along the shared seam vertices `(70k, 0, 40k)` and `(70k, 70k, 40k)` to `(0.9867, 0, 0.1628)` and `(0.9925, 0, 0.1222)`. Ordinary `Extrude` / `Boolean` triangles carry tag `0`, not `topology::PLANAR` (only `crates/engine/src/shell.rs:342,400` sets `PLANAR`), so the flat-normal restoration loop at `crates/engine/src/display.rs:72-78` does not run.
3. **Merged non-planar face:** `sharp_chains` (`crates/engine/src/topology.rs:98`) omits the 14.036° edge, so `smooth_neighbors` (`crates/engine/src/display/faces.rs:108-140`) connects the two planar patches. In `flat_patches` (`crates/engine/src/display/faces.rs:10,217-226`), `FLAT_AREA_RATIO = 8.0` demotes every non-`PLANAR` patch whose area is less than `8×` its smooth neighbour's area. Here `5772.35 / 840 = 6.872 < 8.0` and `840 / 5772.35 = 0.146 < 8.0`, so **both patches are marked `flat = false`**. `faces()` (`crates/engine/src/display/faces.rs:58-73`) merges them into one non-planar face (`face#2`, `normal: None`, area `6612.35 k²`, 5 triangles — reducing the body from 9 faces to 8).
4. **Fake concave shortfall:** `display_vertices` (`crates/engine/src/display.rs:185`) sets `planar[t] = false` for all 5 triangles of `face#2`. `facet_shortfall` (`crates/engine/src/display.rs:211-482`) reads the smoothed corner normals, sees an inward bend (`turns < 0`, `convex < 0`, `bulges = 1`), and accumulates a purely scale-invariant (`∝ k³`) standoff into `f.sides[1]` (`standoff = (2421.2637 + 3634.9521 + 410.1906 + 410.1906) × k³ = 6876.5969 × k³`; `estimate = 834.6627 × k³`, so `estimate / standoff = 0.1214`, `even = false`).
5. **Subtraction from `shown_volume.value`:** `FacetSide::shortfall(centre, -1.0)` (`crates/engine/src/digits.rs:73-84`) computes `half = standoff / 2 = 3438.298444 × k³`, sets `volume = -half` and `error = +half`. `Mesh::shown_volume` (`crates/engine/src/digits.rs:351-358`) returns:
   - `value = m.volume - 3438.298444 × k³ = 990,561.701556 × k³` (`−0.345905%`, identical at `k = 0.001` and `k = 1000`);
   - `error = 3438.298444 × k³ + rounding` (`3.438298e12` at `k = 1000` -> `stepV = 1e13`).
   - This also explains Review DV's "Apart" item 2 observation that `large` with a 50 mm shell had negative raw volume `−9.4e11`: the true shell volume (`2.50e12`) minus the same fake `3.44e12` concave shortfall is `−0.94e12`.
6. **Why `k = 10000` (and `k = 0.0012`) gives `−0.2241%` (`2.227667e15`) instead of `−0.3459%`:** Verified by `probes/probe4.rs`. On sloped triangle `tri#6`, two edges share vertex `(70k, 0, 40k)` and have mathematically identical normal-turn angle `|dn| = 0.0814546`; one edge is perpendicular to `dn` (`radius = 0`) while the other has `radius = 505.7645k`. A 1-ULP floating-point difference flips the strict `if angle > widest` tie-breaker at `crates/engine/src/display.rs:367`, dropping `tri#6`'s `standoff` from `2421.26k³` to `0` (`(6876.60 − 2421.26) / 2 = 2227.67k³`, `−0.2241%`).

---

## 3. One step to the side

Table file: `tables/item3_side_shapes.tsv` (72 builds: 9 shapes × 8 scales `k = 0.001..10000`, where base size 100 mm hits `0.1 mm`, `1 mm`, `10 mm`, `100 mm`, `1 m`, `10 m`, `100 m`, and `1000 m`). Exact boundary checks (`0.04 mm` to `101 m`): `tables/item1_2_all_measures_and_thresholds.txt`.

| Shape (size at `k = 1`) | Exact range (our scales) | Triangle scales | `0.1 mm` (`k=0.001`) | `1 m` (`k=10`) | `10 m` (`k=100`) | `100 m` (`k=1000`) | `1000 m` (`k=10000`) | Fake shortfall? | Wrong rows |
|---|---|---|---|---|---|---|---|---|---|
| `box_100` (`100³`) | `k = 0.001..1000` (`0.1 mm..100 m`) | `10000` (`1000 m`) | exact-true | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e8`) | **no** (`0%`) | 0 |
| `box_160` (`160×140×40`) | `k = 0.01..100` | `0.001` (`40k<0.05`), `1000` (`160m>100m`), `10000` | coarse-true (tri) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e5`) | coarse-true (tri, `stepV=1e8`) | **no** (`0%`) | 0 |
| `cylinder_100` (`∅100 × 100`) | `k = 0.001..1000` (`0.1 mm..100 m`) | `10000` (`1000 m`) | exact-true | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, real chord shortfall `+0.127%` restored) | **no** (real curved shortfall) | 0 |
| `box_hole` (`100³`, `∅30` thru) | `k = 0.01..1000` (`1 mm..100 m`) | `0.001` (`∅0.03<0.05`), `10000` | coarse-true (tri) | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e15`) | **no** (real bore shortfall `−0.010%`) | 0 |
| `box_fillet` (`100³`, `R10` edge) | `k = 0.01..1000` (`1 mm..100 m`) | `0.001` (`R0.01<0.05`), `10000` | coarse-true (tri) | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e16`) | **no** (real fillet shortfall `+0.0005%`) | 0 |
| `two_boxes_face` (100×60×100 + 60×40×60) | `k = 0.01..1000` | `0.001` (`40k<0.05`), `10000` | coarse-true (tri) | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e8`) | **no** (`0%`) | 0 |
| `two_boxes_face_flush` (flush side) | `k = 0.01..1000` | `0.001`, `10000` | coarse-true (tri) | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e8`) | **no** (`0%`) | 0 |
| `two_boxes_overlap` (L-overlap, 100³ span) | `k = 0.001..1000` (`0.1 mm..100 m`) | `10000` | exact-true | coarse-true (exact) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, `stepV=1e8`) | **no** (`0%`) | 0 |
| `bent_prism_14deg` (single extrusion, 14.036° bend, no boolean) | `k = 0.01..100` | `0.001`, `1000`, `10000` | coarse-true (tri, **−0.7041%**) | coarse-true (exact) | coarse-true (exact) | coarse-true (tri, **−0.7041%**, `stepV=1e14`) | coarse-true (tri, **−0.7041%**, `stepV=1e17`) | **YES** (`−0.7041%`, same mechanism) | 0 |

**Takeaways from Item 3:**
- **Zero wrong numbers across all 72 builds.**
- **1 m, 10 m, and 100 m parts** whose dimensions are `≤ 100,000 mm` (`100 m`) all build **exact** (`box_100`, `cylinder_100`, `box_hole`, `box_fillet`, `two_boxes_face`, `two_boxes_face_flush`, `two_boxes_overlap`). Crossing `100 m` (`101,000 mm` or `box_160` at `160 m`) or dropping any checked length below `0.05 mm` (e.g., `box_hole` `∅0.03 mm` or `box_fillet` `R 0.01 mm` on a `0.1 mm` cube, or a `0.04 mm` box) switches to triangles.
- **No 90°-only polyhedron shows the 0.35% shortfall**, even on triangles (`box_100`, `box_160`, `two_boxes_face`, `two_boxes_face_flush`, `two_boxes_overlap` all have `shiftV = 0.0000%`).
- **Any straight-sided polyhedron on triangles with two adjacent faces meeting at `< 30°` and area ratio `< 8.0` shows the exact same bug**, even with **no boolean at all**: `bent_prism_14deg` (one single `Extrude` with the same 14.036° bend across the full 140 mm width) shifts `shown_volume().value` by **−0.7041%** at `k = 0.001`, `1000`, and `10000`, blowing `stepV` up to `1e14` at `k = 1000`.

---

## 4. What a person sees

Derived word for word from `app/src/mass_properties.rs:47-155` (`BodyMeasures::size_and_volume`, `State::body_mass`, `State::mass_note`), `app/src/fields.rs:7-11,97-99` (`show_number`, `measure_text`), `app/src/combine.rs:113-126,565-572` (`MeasureReadout::state_text`), and `app/src/refresh.rs:1317-1342` (verified in `tables/item4_properties_wording.txt`, default density `1 g/cm³`, unplaced root item).

**Worst row — `minimum` stock at `k = 1000` (largest relative shortfall −0.3459%, 8 orders of magnitude coarsening of `stepV`, and opaque refusal sentence):**
- `measure`:
  ```
  about 160000 x 140000 x 52000 mm, about 990000000000000 mm3
  ```
- `body_mass`:
  ```
  Mass about 990000000 kg
  ```
- `mass_note`:
  ```
  about 72400000000 mm2, centre (0, 0, 20000) (approximate)
  ```
- `build_state`:
  ```
  approximate: the exact kernel could not verify this shape
  ```

*(For completeness, at `k = 10000`, the four lines are identically coarse with one more zero per length / three per volume: `about 1600000 x 1400000 x 520000 mm, about 990000000000000000 mm3`, `Mass about 990000000000 kg`, `about 7240000000000 mm2, centre (0, 0, 200000) (approximate)`, `approximate: the exact kernel could not verify this shape`. At `k = 0.001`, `measure` is `about 0.16 x 0.14 x 0.052 mm, about 0.001 mm3`, `body_mass` is hidden/empty because `9.906e-7 g < 0.0005`, `mass_note` is `about 0.072 mm2, centre (0, 0, 0.02) (approximate)`, and `build_state` is `approximate: a sketch detail is smaller than the exact surface tolerance`.)*

---

## 5. Recommendation

No emergency wrong-number repair is owed on `minimum`'s stock — every written figure is already true within its step. However, the fake concave shortfall on flat triangle meshes causes severe unnecessary coarsening (`stepV = 1e13` instead of `1e5` at `k = 1000`, `centre (0, 0, 20000)` instead of `(-2793.427, 4436.62, 23107.981)`), merges two real flat faces into one unpickable non-planar face, and is the direct cause of Review DV's withheld negative raw volume (`−9.4e11`) on the 50 mm shell at `k = 1000`.

I recommend **two small, surgical, zero-risk repairs in `crates/engine`** (not made here, nothing under `vendor/`):

1. **Tag straight-sided planar primitives with `topology::PLANAR` on the triangle route** (`crates/engine/src/mesh_engine.rs`, reusing the existing `known_planar` helper in `crates/engine/src/shell.rs:27-44`):
   - **Where:** Move `known_planar` (or `straight`) to `crates/engine/src/topology.rs`, and in `crates/engine/src/mesh_engine.rs` tag `Solid::Box` and straight-sided `Solid::Extrude` / `Solid::DraftedExtrude` (via `csg::Op::Tag { source, tag: crate::topology::PLANAR }`, or tag the preview mesh when `known_planar(solid)` holds).
   - **Why it works immediately:** `crates/engine/src/display.rs:73` already restores flat facet normals for `PLANAR`-tagged triangles, and `crates/engine/src/display/faces.rs:197,223` already exempts `PLANAR`-tagged patches from `FLAT_AREA_RATIO = 8.0` demotion — that mechanism was built for exactly *"Even very shallow dihedrals on a straight-sided sketch are real planes"* (`shell.rs:27`) and simply wasn't wired into ordinary extrusions/boxes.
   - **Cost:** ~15 lines in `crates/engine/src/mesh_engine.rs` and `topology.rs`; zero runtime cost; no `vendor/` change; keeps exact builds untouched. On `minimum` at `k = 1000`, this drops `shiftV` from `−0.3459%` to `0%`, tightens `stepV` from `1e13` to `1e5` (8 orders of magnitude), restores all 9 planar faces, and fixes `bent_prism_14deg` (`−0.7041%` -> `0%`) and the `large 50` negative shell volume.
2. **Give `Extrude` (and `Hole` / `Fillet`) the size-range sentence when `supported_length` rejects them** (`crates/engine/src/exact/recipe.rs:797-799`):
   - **Where:** Add `Solid::Extrude { height, .. } if !valid(height.abs())` (and out-of-range `Hole`/`Fillet` sizes) to the `Err(explain("a dimension is outside the exact size range"))` arm at `crates/engine/src/exact/recipe.rs:797-798`.
   - **Cost:** ~3 lines; tells the user *why* a 140 m extrusion went to triangles instead of `"the exact kernel could not verify this shape"`.
   - *(Do **not** raise `supported_length`'s `1e5` mm ceiling without separately auditing `exact.rs:413-414`'s `f32` display bounds check and kernel tolerances in `vendor/csg_brep`.)*

---

## Runs

All cargo runs: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, single-threaded probes, one at a time in the foreground, 2026-12-23 PST.

| Run | Start (`date`) | Exit | Wall (s) | Counts / Result |
|---|---|---:|---:|---|
| `probe1` (`scalestock1_p1`) | 04:10:57 | 0 | 14 | 46 builds (`item1_scale_sweep.tsv`, `item2_parts_and_docs.tsv`) |
| `probe2` (`scalestock1_p2`, compile err) | 04:15:00 | 101 | 1 | 1 compile error (`source_positions` private), fixed |
| `probe2` (`scalestock1_p2`) | 04:15:46 | 0 | 4 | 80 builds (`item1_4_diagnostics.txt`, `item3_side_shapes.tsv`) |
| `probe3` (`scalestock1_p3`) | 04:17:37 | 0 | 3 | 30 builds (`item1_2_all_measures_and_thresholds.txt`) |
| `probe4` (`scalestock1_p4`, compile err) | 04:19:04 | 101 | 1 | 1 compile error (array type annotation), fixed |
| `probe4` (`scalestock1_p4`) | 04:19:44 | 0 | 2 | 4 builds (per-triangle shortfall breakdown) |
| `scalestock1_tables` | 04:22:21 | 0 | 4 | 118 builds (final `item1`/`item2`/`item3` TSVs + `item4` wording, 0 WRONG) |
| `cargo test -p solid-model --test scale_stock` | 04:23:48 | 0 | 2 | 1 passed, 0 failed, 0 ignored (0.10 s test CPU) |

## What was not run, and why

- **The application, a window, and the demo scripts:** excluded by the brief ("Do not start the application: this work needs no window"; "The application, a window and the demos are not yours to run").
- **Whole `solid-model` / `solid-engine` / `vendor/csg_brep` test suites:** not run because nothing in product code or `vendor/` was changed; only one standalone pinning test file `crates/model/tests/scale_stock.rs` was added and run (nothing merges in this measurement stage).
- **Files outside the worktree, report folder, and `opus/review-dv`:** none opened or needed.

## Final state

- Branch: `scalestock1`
- Head: `19bbbe9276bf082e0446e17598ecf3b77a986310` (`Pin scalestock1 measurement of minimum stock across scales (N-729)` — 1 file: `crates/model/tests/scale_stock.rs` alone; all temporary files under `crates/model/examples/` removed; no change under `vendor/`).
- `git status --short`: *(empty — clean)*
- **Nothing of mine is still running:** no background tasks, no cargo, no application process.
