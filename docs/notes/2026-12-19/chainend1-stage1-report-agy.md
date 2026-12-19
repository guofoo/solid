# chainend1, stage 1 report: where a picked edge ends on the triangle route (decision N-550)

- **Started:** `Sat Dec 19 14:06:37 PST 2026`
- **Finished:** `Sat Dec 19 15:08:56 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` on `chamferabout1` at `6df5f7f8` (unchanged; nothing committed)
- **Comparison `main`:** `ced83b46` (built in archive [main_archive/solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/main_archive/solid))
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/`

---

## 0. Other wrong figures found (put first, `stage1_other.tsv`)

Full table: [stage1_other.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage1_other.tsv) (67 rows across four distinct classes outside `chainend1`'s chaining fault):

1. **Phantom `facet_shortfall` over-correction pushing triangle `written` outside half-step on `HEAD` (`6df5f7f8`, 4 cells on `mesh_only`/`for_command`):**
   - `prism_10:side:chamfer:2`: `raw=23487.898682` (equals hand `23487.898682` to 6 decimals), `shown=23658.313909 ± 193.926638`, `written=24000 (step 1000)` — misses hand by `512.1 > 500`. Cause: the 2 mm Chamfer on a 36° edge leaves two flat 18° rails (`< CREASE_DEG = 30°`); `display.rs` smooth-shades across them, so `facet_shortfall` adds a `+170.4 mm³` phantom quadratic bulge to a flat polyhedron.
   - `ctrl_cyl_rim:top_rim:fillet:0.5`: `raw=14115.338545`, `hand=14132.148153`, `shown=15527.800278 ± 1416.353513`, `written=20000 (step 10000)` — misses hand by `5867.9 > 5000`. Cause: `facet_shortfall` adds `+1412.5 mm³` at the fillet-to-flat tangent transition, crossing the 15,000 rounding midpoint.
   - `ctrl_cyl_rim:top_rim:fillet:1`: `raw=14101.690654`, `hand=14117.242380`, `shown=15095.744088 ± 1011.593105`, `written=20000 (step 10000)` — misses hand by `5882.8 > 5000` (same cause: `+994.1 mm³` over-correction).
   - `ctrl_arc_open:arc_mid:fillet:1`: `raw=7050.858125`, `hand=7058.621190`, `shown=7527.554406 ± 485.453319`, `written=8000 (step 1000)` — misses hand by `941.4 > 500` (same cause: `+476.7 mm³` over-correction).
2. **Non-90° exact Chamfers on `main`/`18ea0829` (61 rows in `stage1_other.tsv`: `poly_100..170 vert_corner`, `prism_5..24 side`, `box_corner_cut edge1/edge2/top_diag/edge1_then_edge2`, `wedge acute_vert`):**
   - E.g. `box_corner_cut:edge1:chamfer:0.5` on `new` (`exact=true`): `19978.971297` vs hand `19978.430600`; `edge1_then_edge2` on `new` (`exact=true`): `19978.781375` vs hand `19977.733817`. Cause: the exact kernel on `main` cuts setback `size * tan(bend/2)` instead of `size` (already in work on `chamfersize1`).
3. **`zz_r4_side.rs` Loft-cut corner falsely refused by `finish::fit` on `main`/`HEAD` (before `loftmatch1` merges):**
   - `zz_r4_side_loft_cut:edge1:chamfer:0.5`: `refused` (`"The triangle model could not verify the 0.5 mm chamfer."`) on all 3 routes vs hand `19978.430600`. Cause: `main`'s `sections.rs` (`da8dea40`) subdivides the flat Loft plane cut into 14 collinear segments along the 7.071 mm edge; `finish::fit` shoots a perpendicular ray from the 0.38 mm end segment's midpoint, hitting the top edge at `0.2688 mm < 0.5 mm`.
4. **Non-similar rectangle Loft twisted on `main`'s `sections.rs` (before `loftmatch1` merges):**
   - `loft_40x20_to_20x20:stock` on `mesh_only`: `14861.111111` vs hand `15000.000000` (and its side edges break into partial diagonals). Cause: `main`'s `sections.rs` still pairs unequal aspect-ratio Loft sections by arc length rather than corners.

---

## 1. The replay

Logs: [replay_head.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/replay_head.txt), [replay_head_item1.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/replay_head_item1.txt), [replay_main.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/replay_main.txt), [replay_main_item1.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/replay_main_item1.txt).

Because `loftmatch1` is not yet merged into `main` (`ced83b46`) or `HEAD` (`6df5f7f8`), `zz_r4_side.rs`'s Loft-cut corner subdivides edge 1 into 14 segments and is refused at Feature 1 by `fit()` (`0.2688 < 0.5`). Cutting the exact same half-space `x + y + z = 50` off the `40 × 20 × 25` box with a rotated `Box` produces the identical geometry (stock `19979.166667`, 1–2 segment edges) and replays the fault verbatim on both `HEAD` and `main`.

- **Stock:** `19979.166667 mm³`. Pick 1 (`[17.5, 10, 22.5]`): `(15, 10, 25) -> (20, 10, 20)` (`len = 7.071068`). Pick 2 (`[20, 7.5, 22.5]`): `(20, 5, 25) -> (20, 10, 20)` (`len = 7.071068`).
- **Hand figures:** Feature 1 Chamfer 0.5 = `19978.430600 mm³`; Feature 2 (edge 1 then edge 2) Chamfer 0.5 = `19977.733817 mm³`; Feature 1 Fillet 0.5 = `19979.095537 mm³`.

| Build | Feature (`mesh_only` / `for_command`) | Pick 2 chain points after Feature 1 | Chain len (mm) | Raw vol (mm³) | Shown ± err | Written (step) | Hand (mm³) |
| --- | --- | --- | ---: | ---: | --- | --- | ---: |
| `HEAD 6df5f7f8` | Chamfer 0.5, F1 | `(20,5,25)->(20,9.5918,20.4082)->(20,9.7151,20.0712)->(20,9.7412,20)` (3 segs, stopped by wedge) | 6.928454 | 19978.452168 | `19982.310 ± 4.572` | 19980 (10) | 19978.430600 |
| `HEAD 6df5f7f8` | Chamfer 0.5, F1→F2 | *(uses 6.928 mm chain above)* | 6.928454 | 19977.728065 | `19979.412 ± 3.132` | 19980 (10) | 19977.733817 |
| `main ced83b46` | Chamfer 0.5, F1→F2 | *(same 3-seg 6.928 mm chain)* | 6.928454 | 19977.728065 | `19979.412 ± 1.693` | 19980 (10) | 19977.733817 |
| `HEAD` + `item1_repair.diff` | Chamfer 0.5, F1 | **`(20,10,0)->(20,10,19.2929)->(20,9.9989,19.2959)->(20,9.7151,20.0712)->(20,9.5918,20.4082)->(20,5,25)`** (5 segs: swallows 19.29 mm vertical box edge!) | **26.974333** | 19978.430600 | `19982.069 ± 4.374` | 19980 (10) | 19978.430600 |
| `HEAD` + `item1_repair.diff` | Chamfer 0.5, F1→F2 | *(cuts unpicked 19.29 mm vertical box edge!)* | **26.974333** | **19975.218149** | `19976.701 ± 5.456` | 20000 (100) | 19977.733817 |
| `main` + `item1_repair.diff` | Chamfer 0.5, F1→F2 | *(same 5-seg 26.974 mm chain)* | **26.974333** | **19975.218149** | `19976.701 ± 1.508` | 19980 (10) | 19977.733817 |
| `HEAD` + `item1_repair.diff` | Fillet 0.5, F1→F2 (`new` falls back to triangles!) | `(20,10,0)->(20,10,19.634)->(fillet arc)->(20,5,25)` (25 segs: tangent across Fillet 1 arc) | 27.036176 | 19978.243412 | `19978.864 ± 1.588` | 19980 (10) | *(tangent run)* |

`item1_repair.diff` applied cleanly to `HEAD` and was reverted cleanly (`git status --short` empty).

---

## 2. The class (`stage1_chain.tsv`)

Full table: [stage1_chain.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage1_chain.tsv) — **648 cells × 3 routes (`mesh_only`, `for_command`, `new`) = 1,944 rows** (sizes `0.5, 1, 2`, Chamfer & Fillet). (For `loft_rect` we used the similar-rectangle Loft `40×20` to `20×10` so `main`'s `sections.rs` pairs corners cleanly without the unmerged `loftmatch1` twist.)

### Counts by route

| Route | Total cells | `the_picked_edge` | `more_than_picked` | `less_than_picked` | `refused` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `mesh_only` | 648 | 482 | **76** | 0 | 90 |
| `for_command` | 648 | 542 | **76** | 0 | 30 |
| `new` | 648 | 610 | **8** | 0 | 30 |

### Counts by group and route

| Group | Cells | `mesh_only` (picked / more / refused) | `for_command` (picked / more / refused) | `new` (picked / more / refused) | `preview_more_exact_fixes` | `kept_more_triangles` |
| --- | ---: | --- | --- | --- | ---: | ---: |
| `poly_angle` (8 angles × 6 picks) | 288 | 228 / **24** / 36 | 252 / **24** / 12 | 276 / 0 / 12 | **24** | 0 |
| `regular_prism` (7 Ns × 5 picks) | 210 | 125 / **34** / 51 | 158 / **34** / 18 | 190 / **2** / 18 | **32** | **2** |
| `corner_cut` (7 picks) | 42 | 39 / 0 / 3 | 42 / 0 / 0 | 42 / 0 / 0 | 0 | 0 |
| `wedge` (4 picks) | 24 | 21 / **3** / 0 | 21 / **3** / 0 | 21 / **3** / 0 | 0 | **3** *(tangent)* |
| `loft_rect` (4 picks) | 24 | 21 / **3** / 0 | 21 / **3** / 0 | 21 / **3** / 0 | 0 | **3** *(tangent)* |
| `split_and_T` (4 picks) | 24 | 12 / **12** / 0 | 12 / **12** / 0 | 24 / 0 / 0 | **12** | 0 |
| `control` (6 picks) | 36 | 36 / 0 / 0 | 36 / 0 / 0 | 36 / 0 / 0 | 0 | 0 |
| **Total** | **648** | **482 / 76 / 90** | **542 / 76 / 30** | **610 / 8 / 30** | **68** | **8** (`2` non-tangent + `6` tangent) |

### Counts by angle (`poly_angle` and `regular_prism`)

| Stock | Corner angle (exterior turn) | `mesh_only` (picked / more / refused) | `new` (picked / more / refused) | Behaviour on triangle route |
| --- | --- | --- | --- | --- |
| `poly_100` .. `poly_135` | 100°–135° (80°–45°) | 36 / 0 / 0 each | 36 / 0 / 0 each | Dihedral > 30°, turn > 35°: exact 1-edge match |
| `poly_150` | 150° (30.0°) | 36 / 0 / 0 | 36 / 0 / 0 | Dihedral just > 30° in f64: vertical edge stays sharp, breaks rim chain |
| `poly_160` | 160° (20.0°) | 6 / **12** / 18 | 30 / 0 / 6 | Dihedral 20° < 30°: vertical edge vanishes (18 refused on `mesh_only`); `top_A`/`top_B` merge into 60 mm chain (12 `more_than_picked`) |
| `poly_170` | 170° (10.0°) | 6 / **12** / 18 | 30 / 0 / 6 | Dihedral 10° < 30°: same — 12 `more_than_picked`, 18 refused on `mesh_only` |
| `prism_5`, `6`, `8`, `10` | 72°, 60°, 45°, 36° | 30 / 0 / 0 each | 30 / 0 / 0 each | Dihedral > 30°, turn > 35°: exact 1-edge match |
| `prism_12` | 30.0° | 5 / **12** / 13 | 27 / 0 / 3 | Dihedral just <= 30°: all 12 vertical edges vanish; entire 12-gon rim merges into 1 closed `EdgeShape::Circle` |
| `prism_16` | 22.5° | 0 / **10** / 20 | 23 / 0 / 7 | All 16 vertical edges vanish; entire 16-gon rim merges into 1 closed `Circle` |
| `prism_24` | 15.0° | 0 / **12** / 18 | 20 / **2** / 8 | All 24 vertical edges vanish; entire 24-gon rim merges into 1 closed `Circle` (`125.31 mm` for 1 or 2 `5.22 mm` picks) |

### The count that matters

1. **Cells where what a person keeps (`new`) cuts an edge that was not picked:**
   - **2 non-tangent cells** where the exact route stops at sharp 15° corners (`10.44 mm`) while `new` falls back to triangles and cuts all 24 rim edges (`125.31 mm`, `+114.86 mm` extra): `prism_24 rim0+rim1` Chamfer 2 and Fillet 2.
   - **6 additional cells** (`wedge_30x20x20 leg_top_then_hyp_top` Fillet 0.5/1/2: `55.78 / 55.50 / 54.94 mm` vs single edge `36.06 mm`; `loft_40x20_to_20x10 bot_then_side` Fillet 0.5/1/2: `47.04 / 46.70 / 46.01 mm` vs single edge `27.39 mm`) where `new` falls back to triangles and cuts across the Fillet 1 arc onto the adjacent edge — **verified by `probe_tangent_check.rs` to match `exact`'s own `mesh.tangent_run`** (`55.7775 mm` and `47.0432 mm`), so these 6 are intentional tangent propagation, not non-tangent corner jumping.
   - **Total on `new`: `8` cells cutting > 1 edge (`2` non-tangent wrong parts + `6` exact-matching tangent runs)**, plus the **replay** once `item1_repair.diff` lands (`corner_cut` Chamfer 2 on an approximate stock, `+19.29 mm` unpicked vertical box edge).
2. **Cells where the command preview (`for_command`) cuts an unpicked edge and `new` (exact) then corrects it:**
   - **`68` cells** (`24` `poly_160/170`, `32` `prism_12/16/24`, `12` `cut_split_15deg` across the 15° ramp vertex).
3. **Controls (`36/36` whole on all 3 routes):** `ctrl_cyl_rim` (`94.22 mm`), `ctrl_arc_open` (`47.11 mm`), `ctrl_spline_edge` (`31.96 mm`), `ctrl_twisted_loft` (`15.88 mm`), `ctrl_stadium on_straight` (`71.41 mm`), `ctrl_stadium on_arc` (`71.41 mm`).

---

## 3. The cause in the code (`cause_chain.txt`)

Full trace: [cause_chain.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/cause_chain.txt).

- **Stored pick -> `Solid`:** `Kind::Fillet` / `Kind::Chamfer` (`crates/model/src/document/finish.rs:51-52`) store `edges: Vec<P3>`; `Item::pick_names` (`crates/model/src/document.rs:688-691`, `crates/engine/src/names.rs:13-29`) stores `PickName { faces: Vec<SurfaceName>, ends: Vec<Vec<SurfaceName>>, .. }`; `Document::tagged_solid_of` / `recipe_of` (`crates/model/src/document.rs:678,805`) wraps them in `Solid::Tagged { tag, solid }`.
- **Name resolution discards edge bounds:** On exact-capable inputs, `Bindings::finish` (`crates/engine/src/bindings.rs:957-1102`) resolves `PickName` via `mesh.require_finish_edge` (`crates/engine/src/edge_set.rs:177`) to display edge `id`, then overwrites ONLY `resolved[i].point = mesh.edge_info[id].middle` (`bindings.rs:1056,1087-1091`), discarding endpoints, length, face names, and tangent-run membership. On approximate inputs (Loft, Sweep, Draft, triangle Shell, or after a triangle finish), `build(source)` returns `Ok(None)` and `Bindings::finish` has no exact mesh at all.
- **Triangle lowering & angle chaining:** `mesh_engine::lower` (`crates/engine/src/mesh_engine.rs:677-699,792-830`) drops `Solid::Tagged` for Fillet/Chamfer and hands only `edges: &[P3]` + raw `TriMesh` to `finish::blend` (`crates/engine/src/finish.rs:495-575`). Line 501 calls `topology::sharp_chains` (`crates/engine/src/topology.rs:94-130`) -> `makepad_csg_cad::feature_edges(mesh, CREASE_DEG = 30.0)` (`crates/engine/src/display.rs:15`). Any real edge with dihedral `<= 30°` vanishes (reducing endpoint degree to 2), and any degree-2 vertex turning `< 35°` is chained straight through; regular polygons with `N >= 12` (`<= 30°`) are even classified as `EdgeShape::Circle`.
- **What the triangle route knows about drawing faces:** **Nothing.** Auditing every write to `TriMesh.tags` in `crates/engine/src/`: all ordinary primitive, Extrude, Loft, Sweep, Draft, Revolve, Boolean, Chamfer, Hole, and Rib triangles carry `tag == 0`. Only `ROUND = u32::MAX` (`finish.rs:558` on Fillet cutters), `PLANAR = u32::MAX - 1` (`shell.rs:346`), and Shell cavity wall thicknesses (`topology.rs:73,89`, `shell.rs:346`) are tagged. `display_vertices` (`display.rs:84-90`) leaves all `face_names`/`edge_names`/`part_edges` empty on triangle meshes. Even `display::faces::flat_patches` (`display/faces.rs:212-222`) merges equal-area flat faces meeting at `<= 30°` (`areas[a] < 8 * areas[b]`) into one smooth non-planar face, so it cannot separate `poly_160/170`, `prism_12/16/24`, or `cut_split_15deg` either.

---

## 4. The reach (`stage1_reach.tsv`)

Full table: [stage1_reach.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage1_reach.tsv) — **558 finish rows across all 321 tracked parts + 4 finish rows across the 3 demo fixtures = 562 rows** (with saved `pick_names` resolved via `src_app.named_edge`, and triangle input stock built via `for_command`/`mesh_only`).

- **Rows kept from triangles on `app` (`MeshEngine::new`):** **`0` of 562** (every built finish row in tracked parts and demo fixtures finishes `exact` on `app`).
- **Demo fixtures (4 rows across 3 files):** **`4/4` `same_chain`** (`0` more than picked, `0` less than picked).
- **Tracked parts (558 rows):** `446` `same_chain`, `16` `more_than_picked` on triangle stock, `1` `less_than_picked` on triangle stock, `85` `src_tri_failed` (stock itself fails on triangle route), `9` `pick_lost_failed`, `1` `suppressed`.
- **All 17 tracked rows where the triangle stock chain differs from the exact tangent run:**

| Verdict | Tracked file & item | Finish | `ex_len` | `tri_len` | Diff (mm) | `app` / `fc` |
| --- | --- | --- | ---: | ---: | ---: | --- |
| `more_than_picked` | `crates/model/tests/step_seams/lever-firstround.solid #14` | Fillet 3 (3 picks) | 77.9142 | 79.1018 | +1.1876 | failed / failed |
| `more_than_picked` | `docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid #14` | Fillet 3 (3 picks) | 77.9142 | 79.1018 | +1.1876 | failed / failed |
| `more_than_picked` | `docs/notes/2026-12-04/by-hand-9/parts/rs-lever-built.solid #14` | Fillet 3 (3 picks) | 77.9142 | 79.1018 | +1.1876 | failed / failed |
| `more_than_picked` | `docs/notes/2026-12-05/review-t-work/lever-built-branch.solid #14` | Fillet 3 (3 picks) | 77.9142 | 79.1018 | +1.1876 | failed / failed |
| `more_than_picked` | `docs/notes/2026-12-05/review-t-work/lever-built-main.solid #14` | Fillet 3 (3 picks) | 77.9142 | 79.1018 | +1.1876 | failed / failed |
| `more_than_picked` | `docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid #14` | Fillet 3 (2 picks) | 53.6656 | 55.1285 | +1.4629 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-04/by-hand-9/parts/lever.solid #14` | Fillet 3 (2 picks) | 53.6656 | 55.1285 | +1.4629 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-10/parts/lever-ch.solid #14` | Fillet 3 (2 picks) | 53.6656 | 55.1285 | +1.4629 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-10/parts/link-built.solid #14` | Fillet 2 (4 picks) | 198.7326 | 202.0096 | +3.2770 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-10/parts/link-before-resave.solid #14` | Fillet 3 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-10/parts/link-r2-fails.solid #14` | Fillet 2 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-10/parts/link.solid #14` | Fillet 3 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-11/parts/link-r2.solid #14` | Fillet 2 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-11/parts/link-redraw2.solid #14` | Fillet 3 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-06/by-hand-12/parts/o-link-r2.solid #14` | Fillet 2 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `more_than_picked` | `docs/notes/2026-12-07/review-ag-3-parts/h1-link-curve5-redrawn-says-ends-elsewhere.solid #14` | Fillet 3 (4 picks) | 227.6423 | 231.2649 | +3.6226 | exact / exact |
| `less_than_picked` | `docs/notes/2026-12-06/review-ah-parts/corner-C5R3-chain-r2.solid #4` | Fillet 2 (3 picks) | 140.5587 | 82.0711 | -58.4877 | exact / exact |

None of the 17 shows a wrong triangle preview on `for_command` (all 12 that build fail triangle preview and fall back to exact).

---

## 5. Private options (priced, saved as diffs, reverted)

Baseline 5 engine finish test binaries (`finish`, `chamferabout1`, `slit_chamfers`, `edge_members`, `tangent_at`): **50/50 passed**, `25.60s` real (`40.76s` user, `2.03s` sys) ([fin_tests_base.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/fin_tests_base.log)).

| Option (diff) | Replay + `item1` | Class `mesh_only` (`more->picked` / `picked->changed` / `picked->refused`) | Class `new` (`more->picked` / `picked->changed`) | Controls (`36` cells on `mesh_only`) | Reach (demos + 17 diff rows) | 5 engine finish tests (exit / pass / user s) |
| --- | --- | --- | --- | --- | --- | --- |
| **(i) Clip to exact named ends** ([opt1_names.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt1_names.diff)) | **0 moved** (no exact input / no names after triangle F1 or untagged) | `0 / 0 / 0` untagged (`68/68` preview + `2/2` `prism_24` only when tagged & input exact) | `0 / 0` untagged (`2/2` non-tangent only if tagged & input exact) | `36/36` intact | 0 regressions (needs exact input) | `0` / **50/50** / `43.30s` ([fin_tests_opt1.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/fin_tests_opt1.log)) |
| **(ii) Split by flat face-normal pair** ([opt2_faces.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt2_faces.diff)) | Fixes replay (`19977.734`) | `76 / 36 / 0` (+31 refused→ok) | `8 / 9` (+18 refused→ok) | **0/36 intact** (shatters ALL 6 controls: cyl, arc, spline, twisted loft, stadium×2) | Breaks every curved rim | **`101` / 48/50** (`chamferabout1` fails) / `41.02s` ([fin_tests_opt2.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/fin_tests_opt2.log)) |
| **(iii) Picked straight member keeps only straight run** ([opt3_straight.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt3_straight.diff)) | Fixes replay (`19977.734`) | `54 / 33 / 0` (+17 refused→ok; misses 22 `prism_12/16/24` `Circle`-classified rims) | `6 / 13` (+9 refused→ok) | **24/36 intact** (breaks `ctrl_stadium on_straight` ×6 and `ctrl_twisted_loft` ×6; keeps cyl, arc, spline, stadium `on_arc`) | Breaks straight-picked tangent chains | **`101` / 48/50** (`chamferabout1` fails) / `41.07s` ([fin_tests_opt3.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/fin_tests_opt3.log)) |
| **(iv) Split non-tangent kinks in `sharp_chains`** ([opt4_kink.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt4_kink.diff)) | **Fixes replay (`19977.733817` exact!)** | **`70 / 6 / 0`** (100% of non-tangent `more->picked`, +31 refused→ok; keeps 6 exact-matching tangent runs) | **`2 / 6`** (100% of non-tangent `kept_more` fixed, +18 refused→ok) | **30/36 intact** (cyl, arc, spline, stadium `on_straight` & `on_arc` all 100% intact; splits `twist_3sec_30` at its genuine 17.51° piecewise kink) | Demos 4/4 intact; `enclosure`/`pillow` intact; `lever`/`link` unchanged; `corner-C5R3 #4` fixed with `item1` (`-0.002 mm`) | **`0` / 50/50** / `41.27s` ([fin_tests_opt4.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/fin_tests_opt4.log)) |

### Why Option (iv) works (and how it tells corners from curves)

In `topology::sharp_chains` ([opt4_kink.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt4_kink.diff)), after `feature_edges(mesh, 30.0)`:
1. Ignore `< 1e-3 mm` boolean micro-chords when measuring consecutive segment turns.
2. On a closed `EdgeShape::Circle`: split at vertices turning **`>= 12.0°`** — splits regular polygons `prism_12` (`30°`), `prism_16` (`22.5°`), `prism_24` (`15°`) into individual `EdgeShape::Line` edges, while keeping BOTH `ROUND_SEGMENTS = 72` (`5.0°`) cylinders/arcs AND `CROSS_SEGMENTS = 36` (`10.0°`) torus/sphere circles intact.
3. On an `EdgeShape::Curve`: split at vertices turning **`>= 9.0°`** outside `ROUND`-tagged fillet arcs — splits `poly_170` (`10°`), `cut_split_15deg` (`15°`), `poly_160` (`20°`), and the replay's Chamfer-1 corner (`20°` and `25°`), while keeping `ctrl_arc_open` (`5°`), `ctrl_spline_edge` (`<= 2.94°`), `ctrl_stadium` (`2.5°` tangent junction / `5°` arc), and tangent Fillet runs (`wedge`, `loft`, `cube_fillet_R2`) 100% intact!
4. Reclassify any collinear split sub-chain as `EdgeShape::Line { a, b }` (so `straight_tool` runs on it, unlocking 31 previously-refused `mesh_only` cells).
5. Because it lives in `topology::sharp_chains`, display highlighting (`display.rs`) and finishing (`finish.rs`) stay in exact sync.
- **Honest note on `ctrl_twisted_loft`:** On our 3-section piecewise-linear `twist_3sec_30` (`0° -> 15° -> 30°`), section 2 at `z = 12.5` has a genuine `17.51°` corner, so Option (iv) splits it there; on a 9-section twisted Loft (`0°..32°`, `4°`/step), `main`'s unmerged `sections.rs` already fragments side edges to `1.78 mm` pieces. Once `loftmatch1` merges, a smooth twisted Loft has turns `< 5°` and stays whole under Option (iv).

### Combined measurement: Option (iv) + `item1_repair.diff` together

Diff: [opt4_plus_item1.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt4_plus_item1.diff); output: [opt4_plus_item1_out.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/opt4_plus_item1_out.txt); 5 engine finish tests: **`0` / 50/50 passed**, `23.49s` real (`37.78s` user, `1.88s` sys) ([fin_tests_opt4_item1.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/fin_tests_opt4_item1.log)).

| Cell (`mesh_only`) | Pick 2 chain / geometry | Raw vol (mm³) | Hand vol (mm³) | `raw - hand` | Written (step) | Holds |
| --- | --- | ---: | ---: | ---: | --- | --- |
| **Replay: `corner_cut` edge 1 C0.5** | single straight edge (`7.071 mm`) | 19978.430600 | 19978.430600 | **`+0.000000`** | 19980 (10) | yes |
| **Replay: `corner_cut` edge 1 → edge 2 C0.5** | **`id=6`, 1 seg, `len=6.493718`, `(20,9.592,20.408)->(20,5,25)`** (vertical box edge NOT cut!) | **19977.733817** | **19977.733817** | **`+0.000000`** | 19980 (10) | yes |
| `corner_cut` `top_diag` C0.5 | single straight edge | 19978.430600 | 19978.430600 | **`+0.000000`** | 20000 (100) | yes |
| `corner_cut` edge 1 F0.5 | single straight edge | 19979.094464 | 19979.095537 | `-0.001072` | 19979 (1) | yes |
| `loft_40x20_20x10` side C0.5 | leaning side (`27.386 mm`) | 11663.252493 | 11663.252493 | **`-0.000000`** | 11660 (10) | yes |
| `loft_40x20_20x10` side C1 | leaning side (`27.386 mm`) | 11653.009972 | 11653.009972 | **`+0.000000`** | 11700 (100) | yes |
| `loft_40x20_20x10` side C2 | leaning side (`27.386 mm`) | 11612.039889 | 11612.039889 | **`-0.000000`** | 12000 (1000) | yes |
| `loft_40x20_20x10` side F0.5 / F1 / F2 | leaning side | 11665.424 / 11661.695 / 11646.779 | 11665.430 / 11661.718 / 11646.874 | `-0.006 / -0.024 / -0.095` | 11670 / 11700 / 11600 | yes / yes / yes |
| `wedge` `hyp_top` C0.5 / C1 / C2 | leaning hypotenuse (`36.056 mm`) | 5995.538200 / 5982.333355 / 5930.777863 | 5995.538200 / 5982.333355 / 5930.777863 | **`+0.000000` all 3** | 6000 (10/100/1000) | yes / yes / yes |

### Recommendation

**Recommend Option (iv) (`opt4_kink.diff`: splitting non-tangent kinks in `topology::sharp_chains` at `>= 12°` for closed `Circle`s and `>= 9°` outside `ROUND` fillet arcs for `Curve`s), paired with `item1_repair.diff`.**
- Option (i) cannot help any approximate input (Loft, Sweep, Draft, triangle Shell, or feature 2 after a triangle finish — including the replay), where a person actually keeps the triangle build.
- Option (ii) destroys all 36 curved controls and breaks `chamferabout1` because `TriMesh` has no face tags and curved faces are faceted.
- Option (iii) misses `Circle`-classified regular prisms (`prism_12/16/24`) and breaks straight-picked tangent chains (`ctrl_stadium on_straight` and `chamferabout1`).
- **Option (iv)** is the only option that fixes 100% of non-tangent over-chaining (`70/70` on `mesh_only`/`for_command`, `2/2` non-tangent `kept_more` on `new`, and the replay to `+0.000000 mm³`), preserves every circle/arc/spline/tangent-stadium control and every `chamferabout1` test (`50/50` pass, no CPU penalty), keeps viewport display and finishing in sync, and directly unblocks `item1_repair.diff`.

---

## 6. Probes not run

- Full 321-file reach re-scan under each private option (ran the full 562-row reach scan on HEAD, and under Option (iv) + `item1_repair.diff` verified all 4 demo fixture rows plus representative tracked parts `enclosure`, `pillow`, `lever`, `link`, and `corner-C5R3-chain-r2`).
- `solid-model` whole test crate, `tools/gate/demos.sh`, `tools/gate/volumes.sh`, and GUI window (not requested for this measurement stage; no source was kept).
- Untagged `stage1_chain.tsv` full re-run for Option (i) (verified structurally and via `opt1_tagged.txt` that untagged `Solid`s carry empty `resolved_edge_ends`, so Option (i) is a no-op on untagged `Solid`s).

---

## 7. Repository state

### `git log --oneline -2`

```text
6df5f7f8 (HEAD -> chamferabout1) changelog: record triangle finish body check (N-526) and open filletcurve1/sweepdoubt1 items
c269db1f tests: add chamferabout1 Fault 1 and 252-cell chain body checks (N-526)
```

### `git status --short`

```text
(empty)
```
