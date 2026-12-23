# Review DS: `chamferweld1` (`c607aee4`) on `main` (trial `f23184f6` against `1a12bf52`). The reviewer's report (a fresh agy reviewer, 2026-12-22 19:18 to 20:40)

Saved by the architect from the reviewer's folder as written (`report.md`; its last message is the same text). Its probes, tables and logs are in `review-ds-chamferweld1-evidence/` (files over 300 KB and pictures left out and named in `left-out.txt`). The brief it answers is `review-ds-chamferweld1-brief.md`. The architect's ruling on its verdict is decision N-713.

---

Not clean

# Review DS: `chamferweld1` (trial `f23184f6` vs `main` `1a12bf52`)

Verdict: **Not clean.** Two confirmed classes of unseen welds (four distinct stock families, 14 exact-route rows) build exact on `f23184f6` with zero weld doubt while their raw figures miss the exact hand figures by up to 1.5×10⁸× the reported doubt and write wrong numbers.

---

## Confirmed findings against this branch

### Finding 1 — Rail welded along its length while the adjacent face survives and stock vertices stay fixed or are absent (`mid_vnotch`, `mid_rect_notch`, `cross_cyl`)

**Mechanism:** In `vendor/csg_brep_model/src/ops/weld.rs`, `width_on` runs only on side faces that did **not** survive the blend (`if surviving.contains(&index) { continue; }`), and the vertex loop only checks whether pre-existing stock vertices moved. When an interior feature along the edge approaches within the kernel's `5e-5 mm` weld band while the rest of the adjacent face stays wider (so the face survives) and the interior feature's vertices stay fixed (or there is no vertex at the tangent contact, as on a cross-bore BSpline curve), the kernel welds the chamfer rail onto that feature while `weld::measure` returns `ChamferWeld::default()` (`distance = 0`).

1. **`mid_vnotch` (V-notch in the middle of a face, both ends fixed):**
   - **Recipe:** Extrude XY polygon `(0,0) -> (30,0) -> (30,6) -> (15,2) -> (0,6) -> (0,0)` along `+Z` by `20 mm`; Chamfer bottom edge `(0,0,0)–(30,0,0)` (midpoint `(15,0,0)`). Ends have face width `6 mm`; notch vertex `(15,2,0)` sits `2.0 mm` from the edge.
   - **Control (`Size = 2.000000`):** Exact on both trees: volume `2339.999999999999` vs hand `2340.000000000000 mm³`, area `1661.819801592787` vs hand `1661.819801592787 mm²`, centre `(15.0, 2.205128205, 10.239316239)` exact.
   - **Failures (6 rows, identical on trial `f23184f6` and `main` `1a12bf52` — `weld.rs` adds `0`):**
     - `Size = 1.999955` (`w - 4.5e-5`): exact, raw volume `2339.995950006750 ± 4.4e-11` (writes `2339.996`) vs hand `2340.002699969625 mm³` (miss `0.006750 mm³`, 1.5×10⁸× doubt); area `1661.820097 ± 1.66e-6` vs hand `1661.820772 mm²` (miss `0.000675 mm²`, 406× doubt); centre Z `10.239320692 ± 1e-12` vs hand `10.239305579 mm` (miss `1.51e-5 mm`).
     - `Size = 1.999970` (`w - 3e-5`): exact, raw `2339.997300004500 ± 4.4e-11` (writes `2339.997`) vs hand `2340.001799986500 mm³` (miss `0.004500 mm³`).
     - `Size = 1.999990` (`w - 1e-5`): exact, raw `2339.999100003000 ± 4.4e-11` (writes `2339.999`) vs hand `2340.000599998500 mm³` (miss `0.001500 mm³`).
     - `Size = 2.000010` (`w + 1e-5`): exact, raw `2340.000899994000 ± 4.4e-11` (writes `2340.001`) vs hand limit `2340.000000000000 mm³` (miss `0.000900 mm³`).
     - `Size = 2.000030` (`w + 3e-5`): exact, raw `2340.002699968500 ± 4.4e-11` (writes `2340.003`) vs hand limit `2340.000000000000 mm³` (miss `0.002700 mm³`).
     - `Size = 2.000045` (`w + 4.5e-5`): exact, raw `2340.004049932499 ± 4.4e-11` (writes `2340.004`) vs hand limit `2340.000000000000 mm³` (miss `0.004050 mm³`).

2. **`mid_rect_notch` (rectangular notch in the middle of a face, both ends fixed):**
   - **Recipe:** Extrude XY polygon `(0,0) -> (30,0) -> (30,6) -> (18,6) -> (18,2) -> (12,2) -> (12,6) -> (0,6) -> (0,0)` along `+Z` by `20 mm`; Chamfer edge `(0,0,0)–(30,0,0)`.
   - **Control (`Size = 2.000000`):** Exact `3059.999999999999` vs hand `3060.000000000000 mm³`.
   - **Failures (4 rows, identical on trial and `main` — `weld.rs` adds `0`):**
     - `Size = 1.999955`: exact `3059.995950006749 ± 5.0e-11` (writes `3059.996`) vs hand `3060.002699969625 mm³` (miss `0.006750 mm³`, 1.35×10⁸× doubt); area `1872.853165 ± 1.87e-6` vs hand `1872.853785 mm²`; centre Z `10.183009866 ± 1e-12` vs `10.182998433 mm`.
     - `Size = 1.999990`: exact `3059.999100002999 ± 5.0e-11` (writes `3059.999`) vs hand `3060.000599998500 mm³` (miss `0.001500 mm³`).
     - `Size = 2.000010`: exact `3060.000899994075 ± 5.0e-11` (writes `3060.001`) vs hand limit `3060.000000000000 mm³`.
     - `Size = 2.000045`: exact `3060.004049934018 ± 5.0e-11` (writes `3060.004`) vs hand limit `3060.000000000000 mm³`.

3. **`cross_cyl` (cylinder with radial cross-bore `2.0 mm` below top rim):**
   - **Recipe:** `Solid::Cylinder { radius: 10, top_radius: 10, height: 20 }` (`y ∈ [-10, 10]`) minus `Solid::Cylinder { radius: 4, top_radius: 4, height: 30 }` rotated `90°` about Z and placed at `[0, 4, 0]` (top of cross-bore at `y = 8`, exactly `2.0 mm` below top rim `y = 10`); Chamfer top rim `[0, 10, 10]`.
   - **Controls:** Independent hand volume via 10,000-point Simpson quadrature of `2000π - 8 ∫_0^4 √((100 - z²)(16 - z²)) dz - π s²(10 - s/3)`:
     - `Size = 0.5`: raw `5290.682537276` vs hand `5290.682537209 mm³` (diff `6.7e-8`).
     - `Size = 1.99995`: raw `5181.125148286` vs hand `5181.125148219 mm³` (diff `6.7e-8`).
     - `Size = 2.0`: raw `5181.119493482` vs hand `5181.119493415 mm³` (diff `6.7e-8`).
   - **Failure (1 row, identical on trial and `main` — `weld.rs` adds `0`):**
     - `Size = 1.99999`: exact, raw `5181.117482859811 ± 0.001220160650` (interval `[5181.11626, 5181.11870]`) vs hand `5181.120624385864 mm³` (miss `0.003142 mm³`, 2.57× outside doubt).

### Finding 2 — Oblique corner moved by more than `rail_zone + old.tolerance + rounding` while the adjacent face survives (`slanted15`)

**Mechanism:** In `vendor/csg_brep_model/src/ops/weld.rs` line 84, the vertex displacement filter discards any corner moving more than `rail_zone + old.tolerance + rounding` (`≈ 5e-5 mm`). When the adjacent face widens along the edge (so it survives and skips `width_on`) and meets a slanted adjacent edge at an acute angle `α = 15°`, a rail shortfall `gap` inside the kernel's `5e-5 mm` band slides the welded corner along the slanted edge by `gap / sin(15°) ≈ 3.86 × gap`. For `gap = 3e-5` and `4.5e-5 mm`, the corner moves `1.16e-4 mm` and `1.74e-4 mm` (`> 5e-5 mm`), so `weld.rs` discards it and returns `distance = 0`.

- **Recipe:** Extrude XY trapezoid `(0,0) -> (30,0) -> (30,6) -> (2/tan(15°), 2) -> (0,0)` along `+Z` by `20 mm`; Chamfer bottom edge `(0,0,0)–(30,0,0)`.
- **Controls:**
  - `Size = 2.000000`: exact `1897.129970835159` vs hand `1897.129970835160 mm³`.
  - `Size = 1.999990` (`d = -1e-5`): corner moves `3.86e-5 ≤ 5e-5 mm`; `weld.rs` sees it (`v_err = 0.059 mm³`, `OK/OK/OK`).
  - `Size = 2.000010` (`d = +1e-5`): `weld.rs` sees it (`v_err = 0.059 mm³`, `OK/OK/OK`).
- **Failures (3 rows, identical on trial and `main` — `weld.rs` adds `0`):**
  - `Size = 1.999955` (`d = -4.5e-5`): exact `1897.127264340734 ± 3.9e-11` (writes `1897.127`) vs hand `1897.132334927770 mm³` (miss `0.005071 mm³`, 1.3×10⁸× doubt); area `1479.560755 ± 1.48e-6` vs hand `1479.561262 mm²` (miss `0.000507 mm²`, 343× doubt); centre X `19.508102059` vs `19.508089945`, Z `10.270267343` vs `10.270253257` (`± 2e-12`).
  - `Size = 1.999970` (`d = -3e-5`): exact `1897.128166513941 ± 3.9e-11` (writes `1897.128`) vs hand `1897.131546901970 mm³` (miss `0.003380 mm³`, 8.7×10⁷× doubt); area misses by `0.000338 mm²`; centre X/Z miss by `~1e-5 mm`.
  - `Size = 2.000030` (`d = +3e-5`): exact, `weld.rs` adds `0`; raw area `1479.559097 ± 0.000086` (from fitted trim only) vs hand `1479.559894 mm²` (miss `0.000797 mm²`, 9.3× doubt).

---

## Pre-existing fault on `main` (listed apart, not a finding against this branch)

- **`ang150 d=-0.00005` (`Size = 1.999950`, Item 2):** Both `main` (`1a12bf52`) and trial (`f23184f6`) take the `about` fallback route (`chamfer_as_before`) with identical figures: volume `16427.365 ± 65.70` (holds hand `16385.598`), centre holds, but area reads `4379.115 ± 0.000000244` vs hand `4372.769 mm²` (miss `6.35 mm²`, because the `about` fallback does not charge area for the rolling-ball setback difference). Identical on `main`.

---

## 1. App modules

- **Architect pre-check on `f23184f6` (2026-12-22 18:49–19:08 PST):** The 25 source-guard filters (`notes/app-source-guards.txt`) together with `mass_properties::` passed: `184 passed, 0 failed, 998 s` on 4 threads. Taken as run per brief.
- **Reviewer run of `export::` on trial `f23184f6`:**
  - Pre-check running app test count (`ps -Ao command | /usr/bin/grep -c ...`): `1` (≤ 1).
  - Start: `Tue Dec 22 19:19:46 PST 2026`, End: `Tue Dec 22 19:20:57 PST 2026` (71 s wall, 69.55 s test).
  - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- export::`
  - Exit: `0`; `26 passed; 0 failed; 0 ignored; 0 measured; 1686 filtered out`.

## 2. Figures on reviewer's own stocks

Probe: `probes/review_ds_probe.rs` (`item2_stocks`); tables: `tables/trial-item2.tsv`, `tables/main-item2.tsv`.
Ten stocks distinct from the engineer's eight:
- `ang60`, `ang90`, `ang120`, `ang150`: convex 5-gon prisms (`h=45, l=28, w=2.0, top_y=14`).
- `curved`: 90° narrow side `w=2.0` meeting a non-tangent circular arc (`r=6.0, start=25°`).
- `pointed`: right triangular prism `(0,0)–(24,0)–(0,2)` extruded `h=35`, bottom edge chamfered (triangular face ends in a point at `(0,2,0)`, perpendicular width `2.0`).
- `size_2mm`: `2 × 1 × 2 mm`, `w=0.25`.
- `size_2000mm`: `2000 × 1000 × 2000 mm`, `w=15.0`.
- `far_1km`: `ang90` drawn at `x = 1,000,000 mm`.
- `far_100km`: `ang90` sketch placed at `x = 100,000,000 mm` (falls back to `about` on both trees as expected per `shell_far.rs`).

Each tested at `w + {-1e-4, -5e-5, -3e-5, -1e-5, 0, +1e-5, +3e-5, +5e-5, +1e-4}` (90 rows total). Hand figures computed analytically by exact signed-triangle + circular-segment section integration (and exact closed-form polynomial integration for `pointed`, clamped to `w` for oversize rows).
- **Route / sentence diffs (trial vs `main`):** `0 / 90`.
- **Outside band & equality (`-1e-4, 0, +1e-4`):** `0` bit-for-bit diffs vs `main`.
- **Main misses:** **38 / 90** rows miss hand figures (37 exact-route misses + 1 pre-existing `about` area miss on `ang150 d=-0.00005`).
- **Trial misses:** **0** exact-route misses (only the 1 pre-existing `main` `about`-route area miss on `ang150 d=-0.00005`).

## 3. It follows the body

Probes: `probes/review_ds_probe.rs` (`item3_follow`) and `probes/review_ds_scale_probe.rs` (`item3_place_scale`); tables: `tables/trial-item3.tsv`, `tables/main-item3.tsv`, `tables/trial-item3-scale.tsv`.
- **10 stocks × 11 later features (`Fillet`, `Hole`, `Shell`, `CutCorner`, `MirrorKeep`, `MirrorDrop`, `Linear3`, `Circular6`, `PatOfMirror`, `Union2`, `SecondChamfer`) × (new + save/reopen as `.solid.unchecked` in `TempPlace`) + 5 Undo/Redo steps (`w-0.001` → `w-1e-5` → undo → redo → undo) = 270 rows:**
  - **Main misses:** **190 / 270** rows miss hand figures.
  - **Trial misses:** **0 / 270** rows miss hand figures.
  - **Save/reopen diffs on trial:** `0`.
  - **Undo/Redo outside-band diffs vs `main`:** `0`.
  - **Route/sentence diffs vs `main`:** `0`.
- **`BrepOp::Place` with scale `2.0` and `0.5` (6 welded stocks × 2 scales = 12 rows, `tables/trial-item3-scale.tsv`):**
  - All 12 scale `weld.volume` by `s³` (`8.0` / `0.125`), `weld.area` by `s²` (`4.0` / `0.25`), `weld.distance` by `s` (`2.0` / `0.5`) to `< 1e-12`, and all 12 hold hand volume, area, and centre.

## 4. Nothing is lost

Probes: `probes/review_ds_probe.rs` (`item4_ordinary_and_failures`, `item4_tracked_30`) and `probes/review_ds_spline_probe.rs`; tables: `tables/{trial,main}-item4-{ordinary,failures,tracked,spline}.tsv`.
- **Ordinary Chamfers far from band (46 cases: 10 boxes, 8 steps, 8 cylinders/cones, 8 lofts, 6 after Shell, 6 after Pattern):** **0 diffs** between trial and `main` in route, raw volume, written volume, doubt, area, centre, or sentence.
- **Measurement's own failure probes (56 model cases + 29 engine/facade spline cases = 85 cases: Lofts with rotated/circle-rect/oblique sections, tilted cylinder-box Boolean with 3D BSpline edges, crossing cylinders with 3D BSpline curves, cylinders/cones with single closed cap edges, D-shapes and triangles with no non-touching edges, ring caps, oversize cuts on all of them):** **0 route or sentence diffs** between trial and `main`. No Chamfer built exact on `main` failed or changed refusal words on trial.
- **Tracked parts sample (30 parts from `parts2.tsv`, 26 exact + 4 pre-existing failures):** **0 diffs** between trial and `main` in route, raw volume, written volume, doubt, area, centre, or sentence.

## 5. A weld the measurement does not see

Probes: `probes/review_ds_probe.rs` (`item5_unseen_welds`, 114 rows) and `probes/review_ds_spline_probe.rs` (`cross_cyl`); tables: `tables/{trial,main}-item5.tsv`, `tables/{trial,main}-item4-spline.tsv`.
- Tested oblique neighbour angles (`5°`–`30°`, consumed face: held via `width_on`), tangent circular arcs (`r=6, 20`, consumed face: held via `width_on`), tapered trapezoid (`taper_2to5`: vertex moved `≤ 5e-5`, held), two meeting edges (`two_meeting_plate`, `two_meeting_bar`: held), cylinder-cut Boolean strip (`bool_cyl_strip`: held), huge `10,000 mm` stock (`huge_10000`: held), mid-arc dip (`mid_arc_dip`: held), mid-hole (`mid_hole`: held).
- **14 exact-route misses found on trial** (Findings 1 and 2 above):
  - `mid_vnotch` (6 rows), `mid_rect_notch` (4 rows), `cross_cyl_s1.99999` (1 row): surviving face + fixed/absent vertices → `weld.rs` charges `0`.
  - `slanted15` (`d = -4.5e-5, -3e-5, +3e-5`, 3 rows): surviving face + corner displaced `1.16e-4` / `1.74e-4 mm > 5e-5 mm` → `weld.rs` discards vertex move and charges `0`.

## 6. Take-outs

Each take-out of the engineer's report section 3 was applied alone on trial `f23184f6` with nothing else running, run against `cargo test --release --offline -p solid-model --test chamfer_weld`, restored with `git checkout --`, verified clean (`git status --short` empty), and re-run green:

1. **Take-out 1 — without the weld charge (`crates/engine/src/exact.rs`: skip `if weld.distance > 0.` block):**
   - **Red run:** Start `Tue Dec 22 19:45:34 PST 2026`, End `Tue Dec 22 19:46:10 PST 2026` (36 s wall, 29.94 s test), exit `101`, `0 passed; 1 failed`.
   - **Panic line:** `673 rows outside doubt or short of a sweep, first 90 0 200 20 1.5 1.4999500390625 new hand Figures { v: 36375.01498803164, a: 11566.849494685757, c: [9.13116109951885, 4.825313326521541, 100.0] }, volume Bounded { value: 36374.99500365664, error: 2.054685016576598e-9 } (minimum doubt 0), area Bounded { value: 11566.848343772635, error: 1.1566848343772637e-5 }, centre [9.13115586072448, 4.825313596823857, 100.0] ± 0.000000000022735254435407218`
   - **Restored & green run:** Start `Tue Dec 22 19:47:10 PST 2026`, End `Tue Dec 22 19:47:43 PST 2026` (33 s wall, 26.42 s test), exit `0`, `1 passed; 0 failed`.

2. **Take-out 2 — without carrying (`vendor/csg_brep_model/src/engine.rs`: skip inheriting `prev.chamfer_weld` across steps):**
   - **Red run:** Start `Tue Dec 22 19:48:06 PST 2026`, End `Tue Dec 22 19:48:45 PST 2026` (39 s wall, 35.23 s test), exit `101`, `0 passed; 1 failed`.
   - **Panic line:** `71 rows outside doubt or short of a sweep, first 90 0 200 20 1.5 1.49999 Fillet hand Figures { v: 36332.08263266949, a: 11480.574754776071, c: [9.141680850150525, 4.830751111182187, 100.0] }, volume Bounded { value: 36332.078632762816, error: 1.3654416634811093e-6 } (minimum doubt 0.11744817677976171), area Bounded { value: 11480.572714787295, error: 1.1480572714787296e-5 }, centre [9.141679801491367, 4.830751165927438, 100.0000000000369] ± 0.000000015126568280025646`
   - **Restored & green run:** Start `Tue Dec 22 19:49:15 PST 2026`, End `Tue Dec 22 19:49:51 PST 2026` (37 s wall, 32.08 s test), exit `0`, `1 passed; 0 failed`.

## 7. The price

- **Outside the band:** Written step is identical to `main` on every outside-band row (`-1e-4, 0, +1e-4`, 46 ordinary chamfers, 30 tracked parts, undo/redo outside steps).
- **Engineer's 100 mm³ fitting row (`chamferfit1/grid2.tsv`):** `90 0 200 2000 1.5 1.4999500390625` (a `2000 × 10 × 200 mm` upright with a `1.5 mm` face, shortfall `d ≈ 5.0e-5 mm`): actual volume difference from hand is **`0.019984 mm³`** (`3996374.995` vs `3996375.015`), while `weld.rs` charges `d × brep_area` = **`42.134303 mm³`** (**2,108×** what actually moved), producing a step of **`100 mm³`** (`written = 3996400`, losing 5 digits because the entire `2000 × 200 mm` side area is charged at `d` even though only one `200 mm` edge welded).
- **Coarsest steps met in reviewer's own tables:**
  - Item 2 (`size_2000mm d=-0.00005`, `2000 × 1000 × 2000 mm`, `w=15`): actual move **`20.00 mm³`**, charged **`748.11 mm³`** (`37.4×`), step **`10,000 mm³`** (`3605770000` vs hand `3605775001.5`).
  - Item 3 (`size_2000mm Circular6` and `PatOfMirror`): actual move **`24.00 mm³`**, charged **`897.74 mm³`** (`37.4×`), step **`10,000 mm³`**.
  - Item 5 (`huge_10000 d=+0.000045`, `10,000 mm` stock): actual move **`433.13 mm³`**, charged **`16,854.33 mm³`** (`38.9×`), step **`100,000 mm³`**.

## 8. Runs and windows

### All runs (all `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, serial foreground)

| Check / tree | Start (PST) | End (PST) | Wall s | Test s | Exit | Counts |
|---|---|---|---:|---:|---:|---|
| `solid` `export::` (trial) | 19:19:46 | 19:20:57 | 71 | 69.55 | 0 | 26 passed, 0 failed, 0 ignored |
| `review_ds_probe` item4 ordinary+failures+tracked (trial) | 19:28:20 | 19:29:40 | 80 | 79.34 | 101* | 2 passed (item4_ordinary_and_failures, item4_tracked_30); 3 failed on `far_1km` `edge_at` bug in probe |
| `review_ds_probe` items 2, 3, 5 (trial, fixed) | 19:36:36 | 19:37:03 | 27 | 25.19 | 0 | 3 passed, 0 failed |
| `review_ds_probe` all 5 items (`main` `1a12bf52`) | 19:37:41 | 19:39:09 | 88 | 85.52 | 0 | 5 passed, 0 failed |
| `review_ds_scale_probe` + `review_ds_spline_probe` (trial) | 19:42:56 | 19:43:08 | 12 | 10.48 | 0 | 2 passed, 0 failed |
| `review_ds_spline_probe` (`main` `1a12bf52`) | 19:43:52 | 19:44:04 | 12 | 10.91 | 0 | 1 passed, 0 failed |
| Take-out 1 red (`chamfer_weld`, trial) | 19:45:34 | 19:46:10 | 36 | 29.94 | 101 | 0 passed, 1 failed (673 rows) |
| Take-out 1 restored green (`chamfer_weld`, trial) | 19:47:10 | 19:47:43 | 33 | 26.42 | 0 | 1 passed, 0 failed |
| Take-out 2 red (`chamfer_weld`, trial) | 19:48:06 | 19:48:45 | 39 | 35.23 | 101 | 0 passed, 1 failed (71 rows) |
| Take-out 2 restored green (`chamfer_weld`, trial) | 19:49:15 | 19:49:51 | 37 | 32.08 | 0 | 1 passed, 0 failed |
| `solid-model` `chamfer_runs` + `chamferend` + `shell_documents` (trial) | 19:50:42 | 19:57:44 | 422 | 419.47 | 0 | 19 + 2 + 25 = 46 passed, 0 failed, 0 ignored |
| `solid-model` `every_tracked_part_round_trips` (trial) | 19:57:44 | 19:58:05 | 21 | 19.66 | 0 | 1 passed, 0 failed, 0 ignored |
| `tools/gate/volumes.sh` (trial) | 19:58:45 | 20:00:50 | 125 | 296.9 CPU | 0 | 39 bodies compared, 0 not compared, all as recorded |
| `cargo build` `solid` + `solid-remote-client` (trial) | 20:01:27 | 20:01:30 | 3 | — | 0 | built |
| `cargo build` `solid` + `solid-remote-client` (`main`) | 20:01:30 | 20:01:31 | 1 | — | 0 | built |
| Hidden window final pair (trial + `main`) | 20:10:06 | 20:10:12 | 6 | — | 0 | both exited 0 via `solid-remote quit` |
| `solid-engine` whole crate (trial) | 20:11:00 | 20:37:31 | 1591 | — | 0 | 57 test binaries: 553 passed, 0 failed, 0 ignored |

### Hidden windows on both trees (200 mm upright with 1.5 mm face, density 1 g/cm³)

Driven via `probes/item8_windows.py` (`MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, `.solid.unchecked` path): clicked edge `(20, 0, 100)` (`Extrude 1 edge (Line 1 / Line 2)`) in Bottom view at `(683, 490)`, pressed `Chamfer`, typed `1.49999` with `json=1` full readback before Return, pressed `Mirror` → `Right plane`, transitioned through `1.0` (`36500` / `73000 mm3`) to `1.50001` with `json=1` readback.

| Step | Trial `f23184f6` Properties | `main` `1a12bf52` Properties |
|---|---|---|
| Base (`Extrude 1`) | `20 x 10 x 200 mm, volume 36600 mm3`; `Mass 36.6 g`; `area 11744.829 mm2, centre (9.195, 4.799, 100)` | `20 x 10 x 200 mm, volume 36600 mm3`; `Mass 36.6 g`; `area 11744.829 mm2, centre (9.195, 4.799, 100)` |
| `Chamfer 1` (`1.49999`) | `volume 36375 mm3`; `Mass 36.375 g`; `area 11567 mm2, centre (9.13, 4.83, 100)` | `volume 36374.999 mm3`; `Mass 36.375 g`; `area 11566.843 mm2, centre (9.131, 4.825, 100)` |
| `Mirror 1` (`1.49999`) | `40 x 10 x 200 mm, volume 72750 mm3`; `Mass 72.75 g`; `area 19134 mm2, centre (0, 4.83, 100)` | `40 x 10 x 200 mm, volume 72749.998 mm3`; `Mass 72.75 g`; `area 19133.685 mm2, centre (0, 4.825, 100)` |
| `Chamfer 1` (`1.50001`) | `volume 36375 mm3`; `Mass 36.375 g`; `area 11567 mm2, centre (9.13, 4.83, 100)` | `volume 36375 mm3`; `Mass 36.375 g`; `area 11566.844 mm2, centre (9.131, 4.825, 100)` |
| `Mirror 1` (`1.50001`) | `40 x 10 x 200 mm, volume 72750 mm3`; `Mass 72.75 g`; `area 19134 mm2, centre (0, 4.83, 100)` | `40 x 10 x 200 mm, volume 72750 mm3`; `Mass 72.75 g`; `area 19133.687 mm2, centre (0, 4.825, 100)` |

- **Window shutdown:** Every hidden window started during this review (early script-bringup PIDs `19190`, `21847`, `24455`, first pair PIDs `29470`, `29577`, and final pair PIDs `29970` on trial and `30106` on `main`) was stopped cleanly with `./target/release/solid-remote <pid> quit` (`quit_rc=0`, `{"ok":1}`, `process_exit=0`), verified absent by `ps`.

---

## Not run / scope notes

- **`mass_properties::` and the 25 source-guard filters (`notes/app-source-guards.txt`):** Taken as run from the architect's pre-check on `f23184f6` (2026-12-22 18:49–19:08 PST, 184 passed, 0 failed, 998 s on 4 threads) per brief.
- **Kernel crate, facade crate, model's whole crate, demo scripts:** Not owed per brief (run on another machine).
- **`Place` with scale `2` and `0.5` through `Document`/`Solid`:** `crates/engine/src/exact/recipe.rs` rejects non-unit scales at the `Solid` layer; probed directly via `makepad_csg_brep_model::engine::Engine` (`BrepOp::Place`), which directly exercises `ChamferWeld::scale`.
- **`far_100km` on the exact route:** At `1e8 mm` from the origin, `f32` display bounds exceed `2 * CHORD`, so the stock falls back to triangles (`about`) on both trees (matching `crates/engine/tests/shell_far.rs`).

## Clean worktrees and processes

- Trial worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`): detached at `f23184f6`, `git status --short` empty (all untracked probes removed).
- Main worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/agyD`): detached at `1a12bf52`, `git status --short` empty (all untracked probes removed).
- Processes: verified via `ps` that nothing started by this review is still running.

