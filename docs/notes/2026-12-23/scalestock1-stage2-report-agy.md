# `scalestock1`, stage 2 (`2c5a4705`): the engineer's report (agy), 2026-12-23

Saved by the architect from the engineer's `report2.md`, word for word (the agy engineer of stage 1 in its own conversation; 2026-12-23 04:54 to 06:42). Its tables and its two window pictures are beside this file in `scalestock1-stage2-evidence/`. Decision N-745 is the reading.

---

The rule holds on the table: yes (246/246 cells green); tracked roots moved: 0 on `as_built` (894/894 identical) and 3 on `mesh_only` (891 identical, 3 with finer flat cut face and tighter `errV`, 0 coarser).

---

## 0. Joining `main`

Since `scalestock1` was cut at `e0728caf0cf2a4d549d465b04b47ee9939f0d271`, `main` moved by four commits (`4f4004495`, `9baf82c15`, `58fa7420b`, `329368e92`). All four commits touch `docs/` only (`docs/DECISIONS.md` and `docs/notes/2026-12-23/...`), with zero changes to Rust code or tracked `.solid` files (`git diff --stat e0728caf..main -- ':!docs/'` and `git diff --name-only e0728caf..main -- '*.solid'` are empty). Because `main` did not move in code, no `git merge main` was needed.

---

## 1. The repair

Thin repairs in `crates/engine/src/`, as commits of their own, with no change under `vendor/`:

- **Commit `39b177b2` — Tag known-planar primitives and keep shallow planar creases sharp on the triangle route:**
  - Moved `straight` and `known_planar` from `crates/engine/src/shell.rs` into `crates/engine/src/topology.rs` (`pub(crate) fn known_planar(solid: &Solid) -> bool`) so the triangle route and Shell share one single list.
  - In `crates/engine/src/mesh_engine.rs` (`lower`), wrapped `Solid::Box` and `known_planar` `Solid::Extrude` / `Solid::DraftedExtrude` nodes in `csg::Op::Tag { source, tag: crate::topology::PLANAR }`. `makepad_csg_graph` carries `PLANAR` through `Op::Transform`, `Op::Mirror`, and `Op::Boolean` (joins, cuts, intersections, patterns, ribs, holes, fillets). Updated `mesh_engine::tests::a_drag_rebuilds_only_what_moved_and_old_steps_are_forgotten` initial cold node count from 4 to 5 (`the box, its flat tag, the cylinder, the cut and its placement`; every drag step still builds 1 node).
  - In `crates/engine/src/finish.rs:608-610`, tagged flat straight-edge Chamfer cutters (`!round && matches!(c.shape, cad::EdgeShape::Line { .. })`) with `topology::PLANAR`.
  - In `crates/engine/src/display.rs:72-78`, restored exact scale-invariant flat facet normals (`unit(cross(sub(b, a), sub(c, a)))`) on `PLANAR`-tagged triangles across all scales.
  - In `crates/engine/src/topology.rs` (`sharp_chains` / `sharp_chains_raw`), extracted creases above `PLANAR_CREASE_DEG = 0.05°` between two adjacent `PLANAR`-tagged triangles (while leaving `PLANAR`-to-curved tangent seams and curved-to-curved seams at `CREASE_DEG = 30.0°`), so shallow bends between two flat faces draw as sharp edges and can be picked/finished.
- **Commit `7bbc9af7` — Size-range sentence:**
  - In `crates/engine/src/exact/recipe.rs:799-808`, routed out-of-range finite positive `Solid::Extrude`, `Solid::DraftedExtrude`, `Solid::Fillet`, `Solid::Hole`, and `Solid::Holes` sizes (`!valid(...)` or `diameter / 2. < CHORD`) to `"a dimension is outside the exact size range"` instead of falling through to `Approximation::General` (`"the exact kernel could not verify this shape"`). The `0.05..=1e5` mm ceiling itself is untouched.
- **Commit `2c5a4705` — Follow-up caught by `solid-engine`'s `facet_table`:**
  - In `crates/engine/src/finish.rs:666-670`, peeled `Op::Tag` when checking `parallel_box` (`Op::Box { radius: 0., .. }`) during triangle-route edge fillets so filleted boxes keep their tight `uncertain = false` bound (`facet_table` returned to 3/3 green).

---

## 2. The class as a table that is a test

Test file: `crates/model/tests/planar_triangles.rs` (committed in `b76d3d26`).
Table file: `tables/item2_class_table.tsv` (written directly by the test via `PLANAR_TABLE_OUT`).

- **Table A (angle × area-ratio × operation × scale):** 5 angles (`5°, 14°, 29°, 31°, 60°`) × 2 area ratios (`ratio < 8` with boss height 22 mm, `ratio > 8` with boss height 3 mm) × 6 operations (`alone`, `joined`, `cut`, `hole`, `fillet`, `draft`) × 3 routes (`mesh_only` at `k = 1`, `build_within(120s)` at `k = 0.001` below exact, `build_within(120s)` at `k = 1000` above exact) = **180 cells**, all green. Every pure-planar cell asserts exact flat face count, `0` curved faces, sharp shallow edge present for `< 30°`, zero curvature shift (`shown_volume.value == m.volume`), written V/A/centre within their steps against closed-form hand figures, and `stepV` no coarser than the body's rounding bound. Every `hole` and `fillet` cell keeps all 7 flat faces separate, keeps the `< 30°` edge sharp, and preserves the 1 smooth curved bore/fillet face with its shortfall.
- **Table B (every `known_planar` kind + curved counter-rows × 3 routes = 57 cells):**
  - Known-planar kinds: `Box+Box(14deg)`, `Extrude(Rect)`, `Extrude(Path14deg)`, `DraftedExtrude`, `Placed(bent)`, `Mirror(bent)`, `Pattern(bent)`, `Rib(sloped)`, `Chamfer(bent)`, `Shell(planar)`, `Boolean(Union)`, `Boolean(Cut)`, `Boolean(Intersect)`. All buildable cells pass with exact flat face counts, zero curvature shift, and sharp shallow edges.
  - **Cannot-be-made cells (explicitly recorded in `tables/item2_class_table.tsv`):**
    1. `Shell(planar)` at `k = 0.001`: refused by the Shell wall floor (`A Shell wall must be 0.05 to 100000 mm. This wall is 0.01 mm.`).
    2. `COUNTER:Extrude(Spline)`: sketches in `solid-engine` / `solid-model` support `Segment::Line` and `Segment::Arc` only (no spline segment kind).
    3. `COUNTER:Revolve` at `k = 1000`: exact Revolve has no 100 m ceiling and builds exact at `k = 1000`, so the test asserts exact builds there and checks its `k = 1000` triangle counter-row via `mesh_only`.
  - **Curved counter-rows (`Cylinder`, `Sphere`, `Torus`, `Revolve`, `Extrude(Circle)`, `Extrude(Arc)`):** every cell keeps its smooth curved face (`normal.is_none()`), keeps its curvature shortfall, and lands within its written step against hand volume, area, and centre.
- **Table C (size-range sentence):** 9 cells (`Box`, `Extrude`, `DraftedExtrude`, `Hole`, `Fillet` below 0.05 mm and above 100 m) all assert `!m.exact` and `m.approximation_reason() == Some("a dimension is outside the exact size range")`.
- **Total: 246 cells passed, 0 failed** (1.56 s).

---

## 3. Stage 1 test moved to the truth

`crates/model/tests/scale_stock.rs` (updated in `b76d3d26`) now pins the truth across `k = 0.001..10000`:
- All 9 faces are planar and separate (`face_info.len() == 9`, every `normal.is_some()`), including on triangles at `k = 0.001`, `1000`, and `10000`.
- Zero curvature shortfall (`shown_volume.value == m.volume`, `shown_area.value == m.area`).
- At `k = 1000`, written volume is exact `994000000000000` mm³ with `stepV <= 1e5` (down from `1e13`), the `14.036°` seam at `(70000, 35000, 40000)` is present in `mesh.edge_at`, and `approximation_reason()` is `"a dimension is outside the exact size range"`.

---

## 4. Take-outs

Each run alone with nothing else running, then restored with `git checkout -- <file>` and `git status --short` verified empty. Restored run passed (`planar_triangles`: 1/0, 1.49 s; `scale_stock`: 1/0, 0.08 s).

| Take-out | Change removed / fault injected | Exit | Panic line |
|---|---|---:|---|
| 1. Tag on the triangle route | Removed `Op::Tag { ..., PLANAR }` on `Box` and `Extrude`/`DraftedExtrude` in `crates/engine/src/mesh_engine.rs` | 101 | `crates/model/tests/planar_triangles.rs:1124:17: assertion left == right failed: Chamfer must have zero curvature shift (left: 1319094.6511233666, right: 1328408.053731284)` |
| 2. Tag carried through a join | `makepad_csg_graph`'s `Op::Boolean` carries tags natively (no extra join code needed); simulated tag drop at `Solid::Boolean` via `Op::Tag { source: joined, tag: 0 }` in `crates/engine/src/mesh_engine.rs:1349` | 101 | `crates/model/tests/planar_triangles.rs:1231:5: 72 of 246 cells failed: angle_matrix \| 5deg_ratio<8_joined \| mesh_only_1: faces got (7 flat, 1 curved) want (9, 0); missing shallow sharp edge ...` |
| 3. Size sentence | Removed the 3 `Extrude`/`Fillet`/`Hole` size-range arms in `crates/engine/src/exact/recipe.rs:799-808` | 101 | `crates/model/tests/planar_triangles.rs:1231:5: 7 of 246 cells failed: size_sentence \| Extrude_above: exact=false reason=Some("the exact kernel could not verify this shape"), want "a dimension is outside the exact size range"` |
| 4. Shallow planar crease edges | Short-circuited `sharp_chains_raw` to `feature_edges(mesh, CREASE_DEG)` in `crates/engine/src/topology.rs:165` | 101 | `crates/model/tests/planar_triangles.rs:1231:5: 96 of 246 cells failed: angle_matrix \| 5deg_ratio<8_alone \| mesh_only_1: missing shallow sharp edge at [76.50045345896304, 0.0, 40.0]` |

---

## 5. Tracked roots, volumes, and CPU cost

- **Every tracked `.solid` file (`tables/tracked_files.txt`: 1,348 files, 894 roots) on `main` (`e0728caf`) vs branch (`2c5a4705`):**
  - **`as_built` (`build_within(..., 120s)`):** `tables/tracked_asbuilt_main.tsv`, `tables/tracked_asbuilt_branch.tsv`, `tables/item5_tracked_asbuilt_diff.tsv`.
    - **894 identical, 0 moved, 0 coarser.**
  - **`mesh_only`:** `tables/tracked_mesh_main.tsv`, `tables/tracked_mesh_branch.tsv`, `tables/item5_tracked_mesh_diff.tsv`.
    - **891 identical, 3 moved, 0 coarser:**

| Tracked file (root) | `main` (`faces/flat/curved`, `shownV ± errV`, written V/A, steps) | Branch (`faces/flat/curved`, `shownV ± errV`, written V/A, steps) | Hand figure |
|---|---|---|---|
| `docs/notes/2026-12-05/review-w-work/parts/sphere-plane-x11.9.solid` (`Feature 4 #4`) | `1/0/1`, `7238.047 ± 1.704`, `7240` (`1e1`) / `1810` (`1e1`) | `2/1/1`, `7237.829 ± 1.487`, `7240` (`1e1`) / `1810` (`1e1`) | `V = 7237.854 mm³`, `A = 1809.526 mm²` (1 flat cut disc + 1 sphere) |
| `docs/notes/2026-12-05/review-w-work/parts/sphere-plane-z11.9.solid` (`Feature 4 #4`) | `1/0/1`, `7238.047 ± 1.704`, `7240` (`1e1`) / `1810` (`1e1`) | `2/1/1`, `7237.829 ± 1.487`, `7240` (`1e1`) / `1810` (`1e1`) | `V = 7237.854 mm³`, `A = 1809.526 mm²` (1 flat cut disc + 1 sphere) |
| `docs/notes/2026-12-05/review-w-work/parts/torus-plane-x14.99.solid` (`Feature 4 #4`) | `1/0/1`, `2131.8294 ± 0.4740`, `2132` (`1e0`) / `1420` (`1e1`) | `2/1/1`, `2131.8292 ± 0.4739`, `2132` (`1e0`) / `1420` (`1e1`) | `V ≈ 2131.835 mm³`, `A ≈ 1421.223 mm²` (1 flat cut plane + 1 torus) |

  All three are curved bodies grazed by a planar Box cut: `main` merged the tiny flat cut disc into the curved body (`FLAT_AREA_RATIO = 8.0`), whereas the branch preserves it as its own flat face (`2/1/1`) and tightens `errV` (`1.704 -> 1.487` on the spheres, bringing `shownV` 8× closer to hand).
- **`tools/gate/volumes.sh`:** `volumes: 39 bodies compared, 0 not compared, all as recorded` (exit 0, 76 s wall, 234.7 s CPU).
- **Triangle CPU cost on 20 tracked parts (`tables/cpu_20_files.txt`, 5 fresh `mesh_only` builds each = 100 builds, single-threaded, back-to-back):** `tables/item5_cpu_main.tsv` vs `tables/item5_cpu_branch.tsv`.
  - `main`: 100 builds, `0.5894 s` CPU, mean `5.894 ms`.
  - `branch` (`2c5a4705`): 100 builds, `0.5821 s` CPU, mean `5.821 ms` (`−1.2%`, within noise — zero measurable overhead).

---

## 6. What a person sees (hidden window)

Part: `win/bent-prism-k1000.solid.unchecked` — single XZ bent prism `(-80000, 0), (80000, 0), (70000, 40000), (70000, 52000), (-80000, 52000)` extruded `140000 mm` along `+Y` (past the 100 m exact ceiling; hand volume `1,120,000,000,000,000 mm³`, hand area `74,132,347,875.865 mm²`, hand centre `(-3041.667, 0, 25683.333)` mm).

Both windows opened hidden (`MAKEPAD_HIDE_WINDOWS=1`, `MAKEPAD_WINDOW=1320x820@1`, `--remote`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR` under `win/`), selected `Extrude 1`, switched to `Shaded Edges`, `Iso`, `Fit`, read full UI JSON (`win/main.ui.json`, `win/branch.ui.json`), grabbed a PNG frame, and exited cleanly via `solid-remote <pid> quit` (`{"ok":1}`, exit 0; confirmed absent via `pgrep`).

- **`main` build (`bin/main/solid`, pid `58299`, picture `win/main.png`):**
  - `measure`: `about 160000 x 140000 x 52000 mm, about 1100000000000000 mm3`
  - `body_mass`: `Mass about 1100000000 kg`
  - `mass_note`: `about 74000000000 mm2, centre (0, 0, 30000) (approximate)`
  - `build_state`: `approximate: the exact kernel could not verify this shape`
  - Visual check (`win/main.png`): no edge is drawn along the `14.036°` bend on the right side, and the two flat faces are smoothly shaded across the seam as one curved face.
- **Branch build (`bin/branch/solid`, pid `59235`, picture `win/branch.png`):**
  - `measure`: `about 160000 x 140000 x 52000 mm, about 1120000000000000 mm3`
  - `body_mass`: `Mass about 1120000000 kg`
  - `mass_note`: `about 74132300000 mm2, centre (-3041.667, 0, 25683.333) (approximate)`
  - `build_state`: `approximate: a dimension is outside the exact size range`
  - Visual check (`win/branch.png`): a crisp edge is drawn down the `14.036°` bend between the sloped wall and the vertical top strip, with distinct flat shading on each face.

---

## 7. Words for the changelog

Flat faces of straight-sided parts now stay flat and keep their crease edge on the triangle route, even when two planes meet at less than 30°: a 160 × 140 × 52 m stepped prism past the 100 m exact limit now keeps all nine planar faces separate, draws the 14.04° crease between its sloped and vertical walls, and reads about 994,000,000,000,000 mm³ (matching the hand volume 994 × 10¹² mm³, instead of about 990 × 10¹² mm³ with an eight-place coarser step). Extrude, Hole, and Fillet features turned away by the exact route for being below 0.05 mm or above 100 m now report that a dimension is outside the exact size range, matching Box and Cylinder.

---

## Runs

All cargo commands: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground, 2026-12-23 PST.

| Run | Start (`date`) | App count before | Exit | Wall (s) | Counts / Result |
|---|---|---:|---:|---:|---|
| `solid-model --test scale_stock` (pre-update check on 1a) | 05:00:08 | — | 101 | 7 | 0/1 (confirmed old fault assertion flipped: `nonplanar == 0`) |
| `solid-engine --lib` (initial 1a check) | 05:00:53 | — | 101 | 16 | 179/1 (`a_drag_rebuilds_only_what_moved_and_old_steps_are_forgotten`: cold count 5 vs 4) |
| `solid-engine --lib -- a_drag_rebuilds...` (after count update) | 05:02:07 | — | 0 | 3 | 1/0 |
| `solid-engine --lib -- approximation` (after 1b) | 05:03:01 | — | 0 | 6 | 3/0 |
| `scale_stock` + `planar_triangles` (1st draft, setup fixes) | 05:07:11 | — | 101 | 2 | 11/246 setup assertions fixed |
| `scale_stock` + `planar_triangles` (`item2_class_table.tsv`) | 05:08:28 | — | 0 | 3 | 2/0 (246 cells green) |
| Take-out 1 (tag removed) | 05:09:22 | — | 101 | 10 | 0/1 (restored) |
| Take-out 2 (tag dropped at join) | 05:09:48 | — | 101 | 10 | 0/1 (72/246 cells failed; restored) |
| Take-out 3 (size sentence removed) | 05:10:28 | — | 101 | 9 | 0/1 (7/246 cells failed; restored) |
| Take-out 4 (shallow edges removed) + restored green | 05:11:02 | — | 101 / 0 | 20 | 0/1 (96/246 failed) -> restored 2/0 green |
| Build branch binaries (`tracked_roots`, `solid`, `solid-remote`) | 05:13:03 / 05:13:31 | — | 0 | 13 | built |
| Build `main` binaries (`tracked_roots`, `solid`) & restore | 05:16:07 | — | 0 | 20 | built & restored clean |
| `tracked_roots mesh_only` (`main` + branch + diff) | 05:16:46 | — | 0 | 17 | 894 roots each: 891 identical, 3 moved, 0 coarser |
| `tracked_roots as_built` (`main`) | 05:18:02 | — | 0 | 593 | 894 roots from 1,348 files |
| `tracked_roots as_built` (branch + diff) | 05:28:06 | — | 0 | 565 | 894 roots: 894 identical, 0 moved, 0 coarser |
| `tools/gate/volumes.sh` | 05:38:01 | — | 0 | 76 | 39 bodies compared, 0 not compared, all as recorded (234.7 s CPU) |
| `solid-engine` whole crate (caught `parallel_box` in `facet_table`) | 05:39:46 | — | 101 | 284 | `facet_table` 13/96 filleted-box cells coarser (`finish.rs:666`) |
| `solid-engine --test facet_table` (after `finish.rs:666` fix) | 05:45:35 | — | 0 | 135 | 3/0/0 |
| `solid-engine` whole crate (final head `2c5a4705`) | 05:48:17 | — | 0 | 1443 | **57 binaries, 557 passed, 0 failed, 0 ignored** |
| `solid-model` required 6 test binaries (final head `2c5a4705`) | 06:12:46 | — | 0 | 427 | **61 passed, 0 failed, 0 ignored** (`chamfer_runs` 19, `planar_triangles` 1, `scale_stock` 1, `shell_documents` 30, `shell_walls` 3, `sketch_file_roundtrip` 7) |
| App test count check (`ps -Ao command \| grep -c`) | 06:20:17 | `0` | 0 | 0 | 0 running |
| App `mass_properties::`, `export::`, and 25 source-guard filters | 06:20:49 | `0` | 0 | 923 | **211 passed, 0 failed, 0 ignored** (1,502 filtered out) |
| Rebuild branch `tracked_roots` & `solid` on `2c5a4705` | 06:36:43 | — | 0 | 4 | built |
| Re-verify `mesh_only` diff on `2c5a4705` + paired 20-part CPU | 06:37:00 / 06:37:22 | — | 0 | 7 | 894 roots: 891 identical, 3 moved, 0 coarser; CPU 0.5894 s (`main`) vs 0.5821 s (branch) |
| Hidden window on `main` (`bin/main/solid`, pid `58299`) | 06:39:51 | — | 0 | 1 | exit 0 via `quit`, `win/main.png` + `win/main.ui.json` |
| Hidden window on branch (`bin/branch/solid`, pid `59235`) | 06:40:15 | — | 0 | 2 | exit 0 via `quit`, `win/branch.png` + `win/branch.ui.json` |

## What was not run, and why

- **The model's whole crate:** left to the node's run, per the brief ("The model's whole crate is left to the node's run").
- **Demo scripts (`tools/gate/demos.sh`) and `vendor/` test suites:** not owed (no change under `app/`, `demos/`, or `vendor/`).
- **Re-running `as_built` on `2c5a4705` after the 4-line `finish.rs:666` fix:** not re-run because `finish.rs:666` (`parallel_box`) only runs inside `finish::blend` on the triangle route for filleted boxes, and `mesh_only` across all 1,348 tracked files was re-run on `2c5a4705` (exact same 891 identical / 3 moved / 0 coarser), and `solid-engine` whole crate (`facet_table` included) + `solid-model` + app tests all ran on `2c5a4705`.

## Files changed over `main` (and guards per N-551)

Changed over `e0728caf` (code-identical to `main` `329368e92`):
- `crates/engine/src/display.rs` (M)
- `crates/engine/src/exact/recipe.rs` (M)
- `crates/engine/src/finish.rs` (M)
- `crates/engine/src/mesh_engine.rs` (M)
- `crates/engine/src/shell.rs` (M)
- `crates/engine/src/topology.rs` (M)
- `crates/model/tests/planar_triangles.rs` (A) — covered by all 25 filters of `notes/app-source-guards.txt` (211/211 green, N-551)
- `crates/model/tests/scale_stock.rs` (A) — covered by all 25 filters of `notes/app-source-guards.txt` (211/211 green, N-551)

No files changed under `app/`, `crates/engine/tests/`, `crates/viewport/`, `crates/worker/`, `demos/`, or `vendor/`.

## Final state

- Branch: `scalestock1`
- Head: `2c5a470582a794c079eda7f9d42e541f91e4373f` (`Look through Op::Tag when checking parallel_box in triangle fillet blend (N-738)`)
- `git status --short`: *(empty — clean)*
- **Nothing of mine is still running:** no background tasks, no cargo, no hidden `solid` window (`pgrep -fl 'scalestock1/bin/'` returned none).
