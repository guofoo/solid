# chamferabout1, stage 1 (measurement, N-517): the agy engineer's report

Handed back on 2026-12-19 at 08:41; saved here at once. Kept as it came (`report.md` in its folder).

---

# chamferabout1, stage 1: measurement report (2026-12-19, decision N-517)

- **Start / end (`date`):** Sat Dec 19 08:05:29 PST 2026 — Sat Dec 19 08:39:31 PST 2026
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` (branch `chamferabout1`, no source changed, no commits)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/`
  - Tables: [stage1_chain.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_chain.tsv), [stage1_chain_opt1.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_chain_opt1.tsv), [stage1_curved.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_curved.tsv), [stage1_reach.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_reach.tsv), [tracked_chamfer_scan.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/tracked_chamfer_scan.tsv), [stage1_options.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_options.tsv)
  - Probes & log: `probes/` (`compile_probe.py`, `probe_smoke.rs`, `probe_chain.rs`, `probe_inspect_tool.rs`, `probe_inspect_bug.rs`, `probe_chain_junction.rs`, `probe_nm_and_split.rs`, `probe_curved.rs`, `probe_reach.rs`, `probe_scan_tracked.rs`, `probe_scan_history.rs`, `probe_cause.rs`, `probe_options.rs`) and [progress.md](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/progress.md)
- **How the triangle route is driven where exact succeeds:** through the engine's own public door `MeshEngine::mesh_only()` ([mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L114)), alongside `MeshEngine::new()` for the exact route. Standalone probes in `probes/` link directly against the worktree's unmodified release `libsolid_engine` and `libsolid_model` rlibs with zero edits to the worktree.

---

## Stop-and-report item (said first): parts written exact on `main` that are not

Across all 209 measured cells of Tables 1 and 2 on `main` (`7c22c3a4`):
- **Table 1 (`stage1_chain.tsv`, 126 cells): 0 wrong exacts.** Every cell where `MeshEngine::new()` returned `exact=true` (79 of 126) matched the closed-form hand volume to 6+ decimals.
- **Table 2 (`stage1_curved.tsv`, 83 cells): 25 wrong exacts on `main`**, all belonging to `main`'s known equal-distance chamfer defect (rolling-ball radius instead of equal-distance rails, already under repair in `chamfersize1`):
  - **14 cylinder-flat cells** (`cyl_h-5_s1..2`, `cyl_h0_s1..6`, `cyl_h5_s8`, `cyl_h10_s1..4`, `cyl_h15_s2..8`; errors from `-629.78` to `+851.02 mm³`, e.g. `cyl_h5_s8` exact `31329.515` vs hand `31694.236`).
  - **3 frustum-flat cells** (`frustum_x0_s1, s2, s4`; errors `-2.37`, `-21.98`, `-255.55 mm³`).
  - **8 non-90° flat prism controls** (`ctrl_prism_{60,120,149,150}` at Size 2 and 4; errors `-277.13` to `+92.38 mm³`).
- No *new* wrong-exact class outside `chamfersize1` was found.
- **Fault 1 replays on `main`:** Cube `[0,20]^3` + Fillet `R=2` at `(10,0,20)` + Chamfer `Size=2` at `(20,10,20)` returns `exact=false`, `raw=7972.529545`, `corr=7972.559455`, `err=0.029910`, `step=0.1`, written `"about 7972.6"`, `reason="the exact surface failed its triangle check"`, corner `(20,20,20)` distance `0.000000` (hand `7906.643063`).

---

## Executive surprise from the probes

The hypothesis that Fault 1 happens because the triangle route fails to follow a smooth tangent chain is **refuted by the probes**:

1. On **all 8 smooth tangent-chain stocks** in Table 1 (126 cells), `makepad_csg_cad::feature_edges` **already merges the entire tangent chain into one single `EdgeChain`** (`EdgeShape::Curve`). Picking one straight, the arc, the other straight, two members, or all members selects that exact same `EdgeChain` and produces **bit-for-bit identical meshes (`0 of 126` cells change under Option (i))**.
2. Fault 1 (`cube_fillet_R2 s=2` -> `"about 7972.6"`, corner `(20,20,20)` intact) is **not** a partial bevel that stopped at the Fillet arc — **it bevelled ZERO edges of the chain** (not even the picked straight edge `(20,10,20)`!). Because `finish::fit` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L206-L210)) checks `setback >= radius` **only** on `EdgeShape::Circle` and never on `EdgeShape::Curve`, any convex arc with `Size >= R` sends a **self-intersecting** swept cutter from `cad::edge_tool` into `Op::Boolean(Difference)`. The mesh boolean fails silently, leaves an **open non-manifold mesh (`29`–`208` boundary/non-manifold edges)** with a hole punched out of the `x=20` face (missing `2.91 mm²` on `R=2 s=2`, dropping the unclosed divergence-theorem volume sum by `10.23 mm³` from stock `7982.76` to `7972.53`!), and `check_blend_bounds` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L297-L307)) checks only the bounding box.
3. `feature_edges` **does** split a tangent chain only at a **degree > 2 sharp vertex** (a third sharp crease meeting the tangent vertex), verified separately on `split_vertex` (`probe_nm_and_split.rs`).

---

## 1. Table 1: `stage1_chain.tsv` — the tangent chain (126 cells)

Full per-cell data in [stage1_chain.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_chain.tsv) (and Option (i) all-chain expansion in [stage1_chain_opt1.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_chain_opt1.tsv)). Every hand figure is closed-form (0 integration error).

- **Totals (126 cells across 8 stocks × picks × `{under, at, over}` radius):**
  - `same part within its doubt`: **29** (all `nm=0`, all chain members bevelled by section check)
  - `same part outside its doubt`: **25** (all `nm=0`, all chain members bevelled, all 25 inside half the written step, outside `shown_volume.error` by 1.1×–2.0× due to `edge_tool`'s slight cross-section enlargement)
  - `other part`: **72** (**every single `Size >= R` cell on convex arcs**; all 72 have `non_manifold_edges` = `29`–`208`; 67 of 72 have **zero** bevelled edges, and the 5 cells of `cube_fillet_R5 s=5` have `39` non-manifold edges, corner `(20,20,20)` still present, and an inverted `-26.22 mm³` face)
  - `failed`: **0** (not even `closed_chain_stadium_R5 s=6` where `2s = 12 > width 10` and the exact route hard-failed!)
  - Exact route on `main`: **79 exact** (0 wrong exacts), **41 approx**, **6 failed**.

| Stock (chain members, radius `R`) | `size_rel` (size) | Cells | Exact route | Triangle `nm` | Section bevelled | Triangle verdict |
|---|---|---:|---|---:|---|---|
| `cube_fillet_R1` (3 open, `R=1`) | under (0.5) / at (1) / over (1.5) | 5 / 5 / 5 | exact / exact / approx | 0 / 39 / 39 | all 3 / none / none | 5 outside doubt / 5 other part / 5 other part |
| `cube_fillet_R2` (3 open, `R=2`) | under (1) / at (2) / over (3) | 5 / 5 / 5 | exact / approx / approx | 0 / 37 / 35 | all 3 / none / none | 5 outside doubt / 5 other part / 5 other part |
| `cube_fillet_R3` (3 open, `R=3`) | under (1.5) / at (3) / over (4) | 5 / 5 / 5 | exact / exact / approx | 0 / 40 / 31 | all 3 / none / none | 5 outside doubt / 5 other part / 5 other part |
| `cube_fillet_R5` (3 open, `R=5`) | under (2) / at (5) / over (6) | 5 / 5 / 5 | exact / exact / approx | 0 / 39 / 29 | all 3 / corrupt / none | 5 outside doubt / 5 other part / 5 other part |
| `slot_cutout_R4` (4 closed concave, `R=4`) | under (2) / at (4) / over (5) | 6 / 6 / 6 | exact / exact / exact | 0 / 0 / 0 | all 4 / all 4 / all 4 | **18 within doubt** (concave arcs expand outward, never self-intersect) |
| `rounded_rect_R4` (8 closed sketch, `R=4`) | under (2) / at (4) / over (5) | 5 / 5 / 5 | exact / exact / approx | 0 / 193 / 146 | all 8 / none / none | 5 within doubt / 5 other part / 5 other part |
| `plate_fillet_all_round_R4` (8 closed Fillet, `R=4`) | under (2) / at (4) / over (5) | 5 / 5 / 5 | exact / exact / approx | 0 / 208 / 114 | all 8 / none / none | 5 outside doubt / 5 other part / 5 other part |
| `closed_chain_stadium_R5` (4 closed boss, `R=5`) | under (2) / at (5) / over (6) | 6 / 6 / 6 | exact / approx / failed | 0 / 171 / 111 | all 4 / none / none | 6 within doubt / 6 other part / 6 other part |

---

## 2. Table 2: `stage1_curved.tsv` — a face that curves across the bevel (83 cells)

Full per-cell data in [stage1_curved.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_curved.tsv). True volumes: closed-form (0 error) for `cyl_flat`, `sphere_cut`, `sweep_cap`, and all controls; composite Simpson quadrature with verified refinement error `< 2.3e-10 mm³` for `cone_flat`, `< 3.8e-9 mm³` for `torus_cut`, `< 4.0e-8 mm³` for `loft_side`. All built cells have `nm_edges = 0`.

| Group | Cells | Triangle built | Outside `err` | Outside half step | Max `|miss|` vs `err` | Exact route wrong exacts on `main` |
|---|---:|---:|---:|---:|---|---:|
| `cyl_flat` (reviewer's 35 cells) | 35 | 35 | **20** | **13** | `+198.81` vs `1.96` (`cyl_h5_s8`), `+236.65` vs `2.31` (`cyl_h10_s8`), `+855.23` vs `581.77` (`cyl_h15_s8`) | 14 |
| `cone_flat` (`frustum_x0` s=1,2,4,6) | 4 | 4 | **2** | **2** | `+98.52` vs `20.54` (`frustum_x0_s6`) | 3 |
| `sphere_cut` (`h=-5,0,5`, s=1,2,4,6) | 12 | 12 | **6** | **5** | `+240.98` vs `64.35` (`sphere_h5_s6`) | 0 (approx) |
| `torus_cut` (`outer` s=1..6, `inner` s=1..4) | 7 | 7 | **2** | **1** | `+269.72` vs `69.78` (`torus_outer_s6`) | 0 (approx) |
| `sweep_cap` (`outer`/`inner` s=1,2,4,6) | 8 | 8 | **8** | **7** | `+44.51` vs `1.43` (`outer_s6`), `-34.82` vs `1.49` (`inner_s6`, opposite sign!) | 0 (approx) |
| `loft_side` (`loft_cs_top` s=1,2,4) | 3 | 3 | **0** | **0** | `+10.39` vs `33.25` (large stock `err` masks bevel miss) | 0 (approx) |
| **Curved subtotal** | **69** | **69** | **38** | **28** | | **17** |
| `ctrl_box` (s=1,2,4) | 3 | 3 | 0 | 0 | `0.000` vs `0.000` | 0 |
| `ctrl_prism` (60°, 120°, 149°, 150°; s=2,4) | 8 | 6 (2 fail at 150°) | 0 | 1 (`149° s=2`*) | `0.000` on 60°/120°; `+442.63` vs `442.63` on `149° s=2` | 8 |
| `ctrl_cyl_rim` (s=1,2,4) | 3 | 3 | 0 | 0 | `-6.93` vs `56.62` | 0 |
| **Controls subtotal** | **14** | **12** | **0** | **1** | | **8** |

*\*Notes on `ctrl_prism`:*
- `150°` fails on the triangle route (`"The edge is no longer at the stored point"`) because its exterior turn is `180° - 150° = 30.0° == CREASE_DEG` ([display.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/display.rs#L13)), and `feature_edges` requires strict `> 30°`.
- `149°` builds (`raw = 4099.703`, exact to 6 decimals), but each bevel-to-wall angle is `15.5° < 30°`, so `flat_patches` merges the bevel with the adjacent walls into one smooth non-planar patch, inflating `err` to `442.63` (`corr = 4542.33`, written `"about 5000"`, inside 1 step `1000`, outside half step `500`).
- On `sweep_cap`, the un-chamfered bent Sweep stock itself is `+8.01 mm³` oversized (miters in [sweep.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/sweep.rs#L64) circumscribe the arc), and `facet_shortfall` adds another `+15.4 mm³` assuming inscribed chords (`+23.4 mm³` at `s=1` before Chamfer curvature error even grows; on `sweep_cap_inner_s6`, the concave curved wall flips the bevel error negative to `-34.82 mm³`).

---

## 3. Table 3: `stage1_reach.tsv` — when a person meets this build

Full table with code locations, exact sentences, and built examples in [stage1_reach.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_reach.tsv) (28 code paths audited: **22 built as approximate Chamfer**, **2 hard-failed on both routes**, **1 stayed exact**, **3 time/panic paths code-inspected/not run**).

### Summary of every code path that routes a Chamfer to triangles
1. **Engine mode / transient preview:** `SOLID_ENGINE=mesh` / `MeshEngine::mesh_only()` (`mesh_engine.rs:114,354`: `"mesh-only mode is selected"`), plus transient UI preview (`DisplayWorker` / `MeshEngine::for_command()`).
2. **Timeouts & panic:** `FIRST_ALLOWANCE = 5s` (`mesh_engine.rs:97,353`: `"the exact build timed out"`, built via `build_within(Duration::ZERO)`); `LAST_ALLOWANCE = 120s` (`"the exact build did not finish in two minutes of processor time..."`, not run); elapsed watchdog (`"the exact build stopped at its elapsed time limit..."`, not run); kernel panic (`mesh_engine.rs:413`: `"an internal error stopped the exact build"`, not triggered naturally).
3. **Exact route Chamfer-specific refusals** (note: when `finish_width::shortage` finds a narrow face, it returns `FeatureRefusal::FinishWidth` which **hard-fails** without falling back; only unclassified/non-width refusals fall back!):
   - Size outside `[0.05, 100000]` (`exact/recipe.rs:477,830` -> `"the exact kernel could not verify this shape"`): built (`Box 20, s=0.02` -> `"about 7999.996"`).
   - Closed rim `size * TAU >= length` (`exact/recipe.rs:507` -> `"the finish is too large for this rim. Try a smaller size"`): built (`4x4 rounded rect R=0.5, s=2.5` -> `"about 141"`, non-manifold garbage!).
   - `> MAX_EDGES` (`96`) (`exact/recipe.rs:503`): **cannot reach a triangle Chamfer** because `finish.rs:348` also hard-fails (`"This body has 420 sharp edges. Pick the ones to bevel, at most 96 at a time"`).
   - Facade `NoRoom` (`ops.rs:551` -> `"The exact kernel reports that the {size} mm chamfer does not fit: a face it runs onto is narrower than that..."`): built (`cube_fillet_R2 s=3`).
   - Facade `EdgeProblem` (`ops.rs:554` -> `"The exact kernel reports that the {size} mm chamfer cannot be built along a selected edge (Fillet Surface Computation Failure)."`): built (`cyl_h-15_s4`).
   - Facade `VertexProblem` / `CornerUnsupported` (`ops.rs:553,599-605` -> `"The exact kernel reports that the {size} mm chamfer cannot end at ..., where the selected edge ends."`, plus 4 sibling corner sentences): built (`frustum_x0_s6`).
   - Facade `BadMerge`/`BadTrim`/`BadInt` (`ops.rs:552` -> `"...runs into a neighbouring face it cannot trim against..."`): on a flat 2 mm step (`step_stock s=3`), `finish_width::shortage` intercepted it as a hard `FeatureRefusal::FinishWidth`.
   - Facade `check_solid` (`ops.rs:495,626` -> `"The exact kernel reports that chamfer: the result is not a closed solid."`): built (`cyl_h-15_s2`).
   - Exact `check_blend_bounds` (`exact/recipe.rs:547` -> `"the exact kernel could not verify this shape"`): built (`cyl_h5_s1`).
   - Exact `finish_volume` (`exact/recipe.rs:556; acceptance.rs:77` -> `"the exact finish could not be verified. Try a smaller size"`): built (`cyl_h-15_s1`).
   - Exact `Triangles` check (`exact.rs:240-262; acceptance.rs:8` -> `"the exact surface failed its triangle check"`): built (`cube_fillet_R2 s=2`, Fault 1!).
   - Exact `TriangleBudget` / `Volume` (`exact.rs:226,237`): `Cylinder R=10000 H=10000 s=10` stayed exact (`3141589513045.786`).
4. **Input body already approximate** (all 11 built and verified as approximate Chamfers in `stage1_reach.tsv`): `Sphere` (`"a ball inside a combination..."`), `Torus` (`"a torus inside a combination..."`), pointed `Cone` (`"a pointed cone inside a combination..."`), bent `Sweep` (`"this sweep needs a straight path..."`), `Loft` round-to-straight, twisted-rect, and 3-section (`loft.rs:17-29`), non-circular `DraftedExtrude` (`recipe.rs:359`), revolved circle (`recipe.rs:437`), upstream approximate `Shell` (`narrow-neck`), upstream approximate `Fillet` (`cyl + R=6 Fillet`). *(Also: `>64` steps, `>EXACT_GROUP_LIMIT` tools/copies, `CurvedRibContact`, sketch details `<0.05` mm.)*
5. *(Context, not on `main`):* `chamfersize1` adds two more exact Chamfer refusals (curved face across bevel, rail off Size), routing all 35 cylinder cells and cone flats to the triangle route.

### Tracked parts and demo scripts today
- **Tracked `.solid` files (`git ls-files '*.solid'`):** **1,345** tracked files; **235** files (129 unique contents) contain **249** Chamfer rows. Evaluated via `Document::from_json` + `MeshEngine::new()` (with `Document::build_history` recovery for rows whose upstream sibling failed, matching the app):
  - **Exact:** `234` (`193` via `solid_of` + `41` recovered via `build_history`)
  - **Built from triangles (`approx`):** **`0`**
  - **Failed:** `14` (lost pick / width refusal / upstream base failure)
  - **Suppressed:** `1`
- **Demo scripts (`demos/*.sh`, `demos/lib/*.py`, `demos/fixtures/*.solid`):** **`0` Chamfer rows** are built from triangles today (every Chamfer in `v0.4`, `v0.6`, `v0.9`, `v0.14`, `v0.16`, `v0.21`, `v0.26`, `v0.34` and both fixture `.solid` files builds exact).

---

## 4. The cause, shown by probes

### Cause 1: Tangent-chain Chamfer (`Fault 1` + secondary degree->2 split)
- **Edge selection pipeline:**
  - `crates/engine/src/mesh_engine.rs:791-797`: `Solid::Chamfer` calls `finish::blend` then `finish::check_blend_bounds` (does **not** call `check_boolean` / `mesh_boolean::check_volume`, unlike `Boolean`, `Hole`, `Pattern`).
  - `crates/engine/src/finish.rs:329` -> `crates/engine/src/topology.rs:94`: `sharp_chains` calls `makepad_csg_cad::feature_edges(mesh, CREASE_DEG)` (`CREASE_DEG = 30.0`, `display.rs:13`).
  - `crates/engine/src/finish.rs:334-345`: marks `chosen[i] = true` for the single nearest `EdgeChain` per pick, with no cross-chain expansion (unlike `crates/engine/src/exact/chains.rs:46-119` -> `vendor/csg_brep_model/src/names.rs:663-705`, which chains across any shared vertex whose tangents match within `3°`).
- **Primary cause of Fault 1 (`cube_fillet_R2 s=2`, measured by `probe_cause.rs`):**
  1. `feature_edges` **already merges** the 3-edge chain `(20,20,20) -> arc -> (20,0,0)` into **1 `EdgeChain`** (`shape = EdgeShape::Curve`, `42` points, `len = 39.1407`).
  2. `finish::fit` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L206-L210)) checks `setback >= radius` **only** for `EdgeShape::Circle`, skipping `EdgeShape::Curve` completely.
  3. `finish::blend` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L365-L369)) passes the `Curve` chain to `cad::edge_tool(c, Chamfer(size), &tol)`. For any convex arc with `size >= R` (note `edge_tool` also slightly enlarges its cross-section: `x_min = 17.97` for `s = 2`, which also causes the `-0.01` to `-0.48 mm³` overrun on `Size < R` Fillet stocks), the swept inner rail crosses the arc's center of curvature `(20, 2, 18)` and **self-intersects**.
  4. `Op::Boolean(Difference)` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L384)) subtracts the self-intersecting cutter and **fails silently**: zero bevel faces are created, corner `(20,20,20)` remains at distance `0.000000`, and an **open non-manifold hole** (`37` boundary edges, `2.9086 mm²` missing from the `x=20` face vs `x=0`'s `399.1380 mm²`) is left. `mass_properties` sums the unclosed mesh about `(10,10,10)`, losing `~2.91 * 10 / 3 = 9.7 mm³` (total `10.23 mm³`) -> `7972.53`, written `"about 7972.6"`.
  5. `finish::check_blend_bounds` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L297-L307)) checks **only** the bounding box (`[0,20]^3`), letting the broken non-manifold mesh pass.
- **Secondary cause (degree > 2 sharp vertex):** `probe_nm_and_split.rs` (`split_vertex`, triangular boss touching `(10,20,20)`) shows `feature_edges` breaks a collinear edge at a degree-4 vertex into two 10 mm chains (`#5` and `#7`), so picking `(5,20,20)` bevels only one half (`8097.333` vs `8074.667` for both halves).

### Cause 2: Doubt does not hold on a curved face (`Fault 2`)
- **Where corrected figure and estimated error are made:**
  - `crates/engine/src/display.rs:198-204`: `display_vertices` computes `mass_properties`, classifies flat faces via `display/faces.rs:191-225` (`flat_patches`), sets `planar[t] = face_info[f].normal.is_some()`, and calls `facet_shortfall` (`display.rs:212-383`).
  - `crates/engine/src/digits.rs:76-86,108-112,277-285`: `Mesh::shown_volume` adds `FacetSide::shortfall` (`even` branch `0.62..=0.71` uses `FACET_SPREAD_EVEN = 0.06` of `volume`; else `max(standoff, held, estimate) / 2`) plus `FACET_ROUNDING * area * size`. `shown_step` (`digits.rs:344`) picks `10^ceil(log10(2*error)).max(0.001)`.
- **What it bounds, and why it fails (`cyl_h5_s8`, measured by `probe_cause.rs`):**
  1. `facet_shortfall` bounds **only tessellation chord shortfall** of curved faces (`display.rs:215-225`), skipping all planar faces (`display.rs:278`: `if planar[t] { continue; }`) and assuming every mesh vertex lies on the true intended surface.
  2. `finish::straight_tool` ([finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L407-L413)) places the two chamfer rails at `u * d` and `f2 * d` along the **tangent planes of the two edge facets** (`c.n1`, `c.n2`). On `cyl_h5_s8`:
     - `rail2` on flat face `x=5`: `(5.0000, 11.3576)` -> distance **`8.0073 mm`** (requested `8.0000`).
     - `rail1` along cylinder tangent plane: `(-2.8104, 21.0891)` -> radius **`21.2756 mm`**, sitting **`1.2756 mm` outside the `R=20` cylinder in empty air**!
     - Because `rail1` lies in air, the flat bevel plane exits the cylinder early at `(-1.8625, 19.9082)`, giving cylinder arc rail length **`6.9193 mm`** instead of `8.0000 mm` (**`1.0807 mm` short**), leaving **`+198.806 mm³`** extra material inside the part.
  3. In `facet_shortfall`, the bevel face (`face #4`, `438.55 mm²`) is `planar = true` and contributes **`0.000 mm³`**. The remaining cylinder (`face #3`, `2640.01 mm²`) takes the `even` branch, adding `+32.608 mm³` with error `0.06 * 32.608 = 1.957 mm³` (`"about 31890"` for `31694.236` — **miss is `101.6 ×` the estimate**!). The same tangent-plane offset in `cad::edge_tool` causes the misses on `sphere_cut` and `torus_cut`, and reverses sign (`-34.82 mm³`) on concave `sweep_cap_inner_s6`.

---

## 5. Table 5: `stage1_options.tsv` — what each repair would move

Baseline over all **209 cells** (Table 1: `126`, Table 2: `69` curved + `14` controls): **72 right today** (`29` T1 + `31` T2 curved + `12` T2 controls), **135 wrong today** (`72` T1 `other part` + `25` T1 `outside doubt` + `38` T2 curved), **2 failed today** (`ctrl_prism_150`). Full table in [stage1_options.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1_options.tsv).

All curved-face checks below were measured directly in `probe_options.rs` using a 20-line BVH standoff probe on the stock mesh: `delta_across = max(dist(mid + s * d1, stock), dist(mid + s * d2, stock))`, `cbound = 2 * sum(seg_len * delta_across * s / sin_th)`. It has **`0` false positives** on all 12 built controls (including `ctrl_cyl_rim`) and on Table 1's clean chains (`delta_across = 0.000000`).

| Option | Scope (cells) | Wrong -> Right | Wrong -> Failed | **Right -> Failed** | Still Wrong |
|---|---:|---:|---:|---:|---:|
| **(i) Chain selector expansion** | T1 (126) / T2 (83) / All (209) | 0 / 0 / **0** | 0 / 0 / **0** | 0 / 0 / **0** | 97 / 38 / **135** |
| **(ii-a) Curved-face bound only (`cbound`)** | T1 (126) / T2 (83) / All (209) | 0 / 34 / **34** | 0 / 0 / **0** | 0 / 0 / **0** | 97 / 4* / **101** |
| **(ii-b) `cbound` + `EdgeShape::Curve` overhang bound** | T1 (126) / T2 (83) / All (209) | 25 / 34 / **59** | 0 / 0 / **0** | 0 / 0 / **0** | 72 / 4* / **76** |
| **(iii-a) Check A (`nm>0`/un-bevelled) + refuse curved-across (`delta > 1e-5*s`)** | T1 (126) / T2 (83) / All (209) | 0 / 0 / **0** | 72 / 38 / **110** | 0 / 31† / **31** | 25 / 0 / **25** |
| **(iii-a-1e-3) Check A + refuse `delta > 1e-3*s`** | T1 (126) / T2 (83) / All (209) | 0 / 0 / **0** | 72 / 37 / **109** | 0 / 21† / **21** | 25 / 1 / **26** |
| **(iii-b) Check A + refuse when `cbound > err`** | T1 (126) / T2 (83) / All (209) | 0 / 0 / **0** | 72 / 35 / **107** | 0 / 10† / **10** | 25 / 3 / **28** |
| **Hybrid A:** Check A + Option (ii-b) | All (209) | **59** | **72** | **0** | **4*** |
| **Hybrid B (proposed):** Check A + Option (iii-a) + `EdgeShape::Curve` overhang bound | All (209) | **25** | **110** | **31†** | **0** |

*\*The 4 remaining wrong cells in (ii) and Hybrid A are `sweep_cap_{outer,inner}_s{1,2}`, whose `+23.4 mm³` miss comes from `sweep.rs`'s circumscribed stock + `facet_shortfall`, not from Chamfer.*
*†All 31 (or 21 / 10) lost right cells are small-`s` curved-across-bevel cells in Table 2; **`0` controls, `0` Table 1 right cells, `0` tracked `.solid` rows, and `0` demo rows** are lost.*

### Proposed narrowest repair (and what it leaves)
**Propose Hybrid B** (entirely inside `crates/engine/src/finish.rs` + `mesh_engine.rs` + `digits.rs` — zero `vendor/` or file changes):
1. **Check A (post-boolean validity in `finish::check_blend_bounds` + `finish::fit`):** Reject any triangle Chamfer result that is non-manifold (`non_manifold_edges > 0`), fails `mesh_boolean::check_volume`, or fails to cut back the picked edge (and reject `setback >= local_radius` on convex `EdgeShape::Curve` arcs in `fit`). Returns `MeshFinish` so `approximation::finish_error` surfaces the exact kernel's refusal sentence (or `"The triangle model could not verify the {size} mm chamfer."`) and **shows no broken part**. Fixes all **72 of 72** `other part` cells with **0 right cells lost**.
2. **Check B (curved-across-bevel refusal in `finish::blend`):** Run the BVH rail-standoff check `dist(mid + s * d_k, stock) > 1e-5 * s` on both sides of each picked Chamfer edge. When a face curves across the bevel, fail the triangle Chamfer with its refusal sentence (instead of producing a geometrically short bevel with a 100×-too-small `"about ..."` doubt). Eliminates all **38 of 38** curved-face misses (`0` controls, `0` Table 1 right cells, `0` tracked `.solid`, `0` demos lost; `31` small-`s` curved-face cells no longer build approximate). *(Alternative if keeping small-`s` chamfers on balls/tori/sweeps/lofts is preferred: **Hybrid A** adds `cbound` to `Facets` instead of refusing — **0 right cells lost**, leaving large curved bevels geometrically short with wider `"about ..."` steps.)*
3. **`EdgeShape::Curve` overhang bound (in `finish` / `Facets`):** Account for `edge_tool`'s slight cross-section enlargement on valid `nm=0` `EdgeShape::Curve` chamfers, moving all **25** `Size < R` Fillet-stock cells from `same part outside its doubt` to `same part within its doubt`.

**What this repair leaves:**
- Degree > 2 sharp-vertex tangent-chain splits (like `split_vertex`) still stop at the vertex in `feature_edges` (rare; only affects approximate bodies with a 3rd sharp crease meeting a tangent vertex, fixable separately if ever needed).
- `150°` prism edges remain invisible to `feature_edges` because `CREASE_DEG = 30.0` (separate from Chamfer).
- Bent `Sweep` stock's own `+23.4 mm³` circumscription/`facet_shortfall` error (`sweep.rs` / `aboutdigits1`).
- The 25 `main` wrong exacts (already owned by `chamfersize1`).

---

## What was not run

- No GUI windows were launched (not needed for stage 1).
- `LAST_ALLOWANCE` (120 s CPU `Stuck`), `Watchdog`, and injected kernel `Panicked` paths in `stage1_reach.tsv` were audited from code (`mesh_engine.rs:94-97, 413, 943-994`) and not run live.
- Full `cargo test` suites and `tools/gate/demos.sh` / `tools/gate/volumes.sh` were not run (stage 1 makes no source changes).
- `chamfersize1` and `aboutdigits1` branches were not checked out or measured (out of scope per brief).

---

## Final worktree state

```
$ git status --short
(empty)

$ git log --oneline -1
7c22c3a4 (HEAD -> chamferabout1) Decision N-517 (repeattoggle1 has review CG's two items in; its trial with today's main made and gated, on a node; review CG's second read queued; chamferabout1 starts as a measurement on the agy place), the engineer's report, the second-read message and the measurement brief
```

