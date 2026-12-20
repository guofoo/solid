# chamferabout1, stage 1b (a second measurement, N-521): the agy engineer's report

Handed back on 2026-12-19 at 09:20; saved here at once. Kept as it came (`report1b.md` in its folder).

---

# chamferabout1, stage 1b: measurement on the `aboutdigits1` trial (`18ea0829`), arm audit, Fillet tables, Check (A) trial, and bent Sweep stock

- **Date / time (`date`):** started `Sat Dec 19 08:44:49 PST 2026`; completed `Sat Dec 19 09:18:18 PST 2026`.
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` at detached HEAD `18ea0829` (`trial/aboutdigits1-main3`), no source kept, nothing committed, `git status --short` empty.
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/`
  - Tables: [stage1b_chain.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_chain.tsv), [stage1b_curved.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_curved.tsv), [stage1b_arms.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_arms.tsv), [stage1b_fillet.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_fillet.tsv), [stage1b_checkA.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_checkA.tsv), [stage1b_sweep.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_sweep.tsv)
  - Uncommitted Check (A) diff (saved and reverted): [checkA.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/checkA.diff)
  - Progress log: [progress.md](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/progress.md)
  - Probes: [probe_1b_chain.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_chain.rs), [probe_1b_curved.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_curved.rs), [probe_1b_fillet.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_fillet.rs), [probe_1b_sweep.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_sweep.rs), [probe_1b_tracked.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_tracked.rs), [probe_1b_open_arms.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_open_arms.rs), [probe_1b_open_arms2.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_open_arms2.rs), [probe_1b_open_arms3.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/probe_1b_open_arms3.rs), [build_checkA_table.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/build_checkA_table.py)

## Headline findings

1. **`aboutdigits1` (`18ea0829`) already resolves 25/25 Table 1 and 36/38 Table 2 Chamfer "outside its doubt" cells, but 0/72 `other part` cells, and does NOT hold for curved Fillets (13/69 outside doubt) or the bent Sweep stock itself (outside doubt with no finish).**
   - Because `FinishSpread::blend` ([finish_spread.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish_spread.rs#L47)) adds `|V(stock) - V(result)|` to `Facets::shortfall` ([digits.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/digits.rs#L116)) for every non-`parallel_box` triangle finish:
     - **Table 1 (`stage1b_chain.tsv`, 126 Chamfer cells):** all **25 of 25** `same part outside its doubt` moved to `same part within its doubt`; **0 of 72** `other part` cells were refused (all 72 remain open non-manifold meshes with 0 edges bevelled; e.g. Fault 1 `cube_fillet_R2 S1 s=2` now writes `about 8000` with `err=37.326` and `nm=37`).
     - **Table 2 (`stage1b_curved.tsv`, 69 curved + 14 control Chamfer cells):** **36 of 38** `same part outside its doubt` moved to `same part within its doubt`, including **20/20** on the reviewer's 35 cylinder cells (`0/35` outside `err`, `0/35` outside half written step; `cyl_h5_s8` now has `err=1152.983`, `step=10000`, `written="about 30000"`, `miss=+198.806`). The **only 2** remaining curved Chamfer cells outside `err` are `sweep_cap_outer_s1` (`miss=+23.425`, `err=11.546`) and `sweep_cap_inner_s1` (`miss=+23.541`, `err=11.595`), solely because the bent Sweep stock itself is already `+23.491 mm3` over truth.
     - **Table 3 (`stage1b_fillet.tsv`, 69 curved Fillet cells):** `|V(stock) - V(result)|` is **not enough** for Fillet on a curved face, where the true rolling-ball fillet can remove **2x–6x** as much volume as the tangent-plane mesh fillet (`ΔV_true - ΔV_mesh > ΔV_mesh`). On `18ea0829`, **13 of 69** curved Fillet cells remain `same part outside its doubt`: **9 non-sweep** (`5` `cyl_flat`, `2` `sphere_cut`, `2` `torus_cut` — up to `5.4x` outside `err` on `fillet_torus_inner_r4`, `miss=+2087.594` vs `err=389.347`) plus **4** `sweep_cap`.
2. **Table 5 (`stage1b_sweep.tsv`): the bent Sweep stock (no Chamfer) is outside its doubt on `18ea0829` — outside `err`, outside half-step, and outside a full written step.**
   - `table2_bent_sweep_90deg_R30_sq20` (`app` and `mesh_only` identical): `true = 18849.556`, `raw = 18857.568` (`+8.012` over truth already), `corr = 18873.047`, `err = 1.548`, `step = 10`, `written = "about 18870"`, `miss_corr = +23.491` (**15.2x** `err`), `miss_written = +20.444` (**4.1x** half-step, **2.0x** full step). All 3 additional bent Sweep checks fail `in_est`, `in_half_step`, and `in_full_step` too. Cause: `sweep::Rail::new` ([sweep.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/sweep.rs#L64-L65)) scales arc station offsets by `1 / cos(Δθ/2)`, making the raw polygonal sweep *oversized*, and `facet_shortfall` then adds `+15.479 mm3` in the wrong direction assuming inscribed facets.
3. **Check (A) (`stage1b_checkA.tsv`, `checkA.diff`) meets every stop-condition bar cleanly: `0` right cells failed, `0` tracked parts changed, `0` demo fixtures changed.**
   - Across **1,548 rows** (Tables 1, 2, Fillet, all 321 tracked `.solid` files with Chamfer/Fillet on both `app` and `mesh_only`, and all 3 demo fixtures on both `app` and `mesh_only`):
     - **`right -> failed`: `0`**
     - **Tracked parts & demo fixtures changed on `app`: `0`** (and **`0`** changed on `mesh_only`: all `251` tracked `approx_closed` finishes and `11` demo `approx_closed` rows kept their exact figure)
     - **Chamfer `other part -> failed`: `72 / 72` (`100%`)** — Fault 1 (`cube_fillet_R2 S1 s=2`) now fails on the `app` route with `"The 2 mm chamfer could not be closed as a solid body."` instead of showing `"about 8000"`.
     - **Fillet chain `other part -> failed`: `37 / 48`** — all `37/37` open/non-manifold Fillets fail; the remaining `11` (`rounded_rect_R4 r=5` and `closed_chain_stadium_R5 r=6`) and `8` curved impossible Fillets (`fillet_cyl_h-15_r4/6/8`, etc.) are closed manifold (`nm=0`) self-trimmed/through-cut meshes where Check (A) alone passes.
   - **No stop condition was hit.** (The 25 `main` wrong-exact Chamfers reported in Stage 1 on non-90° edges are unchanged on `18ea0829` because `chamfersize1` is not in this worktree; `FILLET_WRONG_EXACTS = 0`.)

---

## Table 1: `stage1b_chain.tsv` (Chamfer tangent-chain matrix on `18ea0829` vs `main`)

Full 126-cell table: [stage1b_chain.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_chain.tsv).

| Stock (cells) | `main` -> `18ea0829`: `within -> within` | `outside -> within` | `other -> other` | `other -> failed` |
| --- | ---: | ---: | ---: | ---: |
| `cube_fillet_R1` (15) | 0 | **5** | 10 | 0 |
| `cube_fillet_R2` (15) | 0 | **5** | 10 | 0 |
| `cube_fillet_R3` (15) | 0 | **5** | 10 | 0 |
| `cube_fillet_R5` (15) | 0 | **5** | 10 | 0 |
| `plate_fillet_all_round_R4` (15) | 0 | **5** | 10 | 0 |
| `rounded_rect_R4` (15) | 5 | 0 | 10 | 0 |
| `slot_cutout_R4` (18) | 18 | 0 | 0 | 0 |
| `closed_chain_stadium_R5` (18) | 6 | 0 | 12 | 0 |
| **Total (126)** | **29** | **25 / 25** | **72 / 72** | **0** |

- **All 25 of 25** `same part outside its doubt` cells moved inside doubt.
- **0 of 72** `other part` cells were refused; all 72 remain open (`nm = 29..208`) with zero edges bevelled.
- Fault 1 sample (`cube_fillet_R2`, pick `S1`):
  - `s=1`: `exact`, `mesh_only` `raw=7963.453`, `corr=7963.479`, `err=36.573`, `written="about 8000"`, `nm=0`, `same part within its doubt`.
  - `s=2`: `approx` fallback, `raw=7972.530`, `corr=7972.559`, `err=37.326`, `written="about 8000"`, `nm=37`, `bevelled=none`, `other part`.
  - `s=3`: `approx` fallback, `raw=7951.372`, `corr=7951.406`, `err=75.194`, `written="about 8000"`, `nm=35`, `bevelled=none`, `other part`.

---

## Table 2: `stage1b_curved.tsv` (Chamfer curved-face matrix + controls on `18ea0829` vs `main`)

Full 83-cell table (69 curved + 14 controls): [stage1b_curved.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_curved.tsv).

| Group (cells) | `within -> within` | `outside -> within` | `outside -> outside` | `failed -> failed` | Out of `err` (`18ea0829`) | Out of half-step (`18ea0829`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `cyl_flat` (35) | 15 | **20** | 0 | 0 | **0 / 35** | **0 / 35** |
| `cone_flat` (4) | 2 | **2** | 0 | 0 | 0 / 4 | 0 / 4 |
| `sphere_cut` (12) | 6 | **6** | 0 | 0 | 0 / 12 | 0 / 12 |
| `torus_cut` (7) | 5 | **2** | 0 | 0 | 0 / 7 | 1 / 7 |
| `sweep_cap` (8) | 0 | **6** | **2** | 0 | **2 / 8** | 4 / 8 |
| `loft_side` (3) | 3 | 0 | 0 | 0 | 0 / 3 | 0 / 3 |
| **Curved total (69)** | **31** | **36 / 38** | **2 / 38** | **0** | **2 / 69** | **5 / 69** |
| `ctrl_box` (3) | 3 | 0 | 0 | 0 | 0 / 3 | 0 / 3 |
| `ctrl_prism` (8) | 6 | 0 | 0 | 2 | 0 / 6 | 1 / 6 |
| `ctrl_cyl_rim` (3) | 3 | 0 | 0 | 0 | 0 / 3 | 0 / 3 |
| **Controls total (14)** | **12** | **0** | **0** | **2** | **0 / 12** | **1 / 12** |

- **36 of 38** curved `same part outside its doubt` cells moved inside `err`; the only 2 still outside `err` are:
  - `sweep_cap_outer_s1`: `true=18839.515`, `corr=18862.940`, `miss=+23.425`, `err=11.546`, `step=100`, `written="about 18900"`.
  - `sweep_cap_inner_s1`: `true=18839.643`, `corr=18863.185`, `miss=+23.541`, `err=11.595`, `step=100`, `written="about 18900"`.
- Note on `in_half_step` (`torus_inner_s2`, `sweep_cap_outer_s6`, `sweep_cap_inner_s6`, `ctrl_prism_149_s2`): all 4 are inside `err` (`in_est=true`) and inside one full `step` (`shown_step(err)` guarantees `|shown - true| <= step`, not `<= step/2`, because rounding adds up to `step/2` on top of `err <= step/2`).
- Reviewer cell `cyl_h5_s8`: `true=31694.236`, `raw=31860.434`, `corr=31893.042`, `err=1152.983` (was `1.957` on `main`), `step=10000`, `written="about 30000"`, `miss=+198.806`, `in_est=true`, `in_half_step=true`.

---

## Table 3 (class list): `stage1b_arms.tsv` (every triangle-route arm in `mesh_engine.rs`)

Full 20-row audit: [stage1b_arms.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_arms.tsv).

| `Solid::…` arm | `mesh_engine.rs` lines | Closed check | Manifold check | Boolean vol check | Other post-mesh checks |
| --- | --- | --- | --- | --- | --- |
| `Shell` | 845–888 | **yes** | **yes** | shell vol check | `shell::closure::closed` ([closure.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/shell/closure.rs#L9)), `0 < vol < stock`, `check_cavity` ([shell.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/shell.rs#L422-L482)) |
| `Hole` / `Holes` | 801–844 | no | no | **yes** | `mesh_boolean::check_volume` on heads & shafts ([mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L837-L842), [mesh_boolean.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_boolean.rs#L64)) |
| `Pattern` | 901–918 | no | no | **yes** | `mesh_boolean::check_volume` ([mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L916)) |
| `Boolean` | 919–931 | no | no | **yes** | `touching_pieces` + `mesh_boolean::check_volume` ([mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L924-L928)) |
| **`Fillet` / `Chamfer`** | **786–800** | **no** | **no** | **no** | **bounds only** (`check_blend_bounds`, [finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L297-L307)) + `fit()` (`Circle`-only radius check) |
| **`Rib`** | **702–708** | **no** | **no** | **no** | `rib::tool` contact checks only; `Op::Boolean(Union)` result unchecked ([mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L707)) |
| **`Mirror`** | **889–900** | **no** | **no** | **no** | finite offset only; `keep=true` union unchecked ([mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L899)) |
| `Sweep`, `Loft`, `Extrude`/`DraftedExtrude`, `Revolve`/`RevolveAbout` | 737–774 | no | no | no | pre-mesh geometry/cap checks (`sweep.rs`, `sections.rs`, `draft.rs`, `sketch/revolve.rs`) |
| `Box`, `Cylinder`, `Sphere`, `Torus`, `Placed`, `Embedded`/`Imported` | 673–674, 710–736, 775–785 | no | no | no | parameter validation / STEP import validation |
| Common display pass | 212 | no | no | no | `display_vertices`: finite coords, valid indices, non-empty non-degenerate tris ([display.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/display.rs#L30-L150)) |

Only **1 of 18** mesh-building arms (`Shell`) checks closure/manifold.

---

## Table 4 (Fillet + unchecked-arm probes): `stage1b_fillet.tsv`

Full 218-row table (126 Fillet chain + 69 Fillet curved + 23 unchecked-arm probes): [stage1b_fillet.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_fillet.tsv).
All quadrature checks (`frustum`, `sphere`, `torus`, `loft`) converged to `< 4e-7 mm3`; `FILLET_WRONG_EXACTS = 0`.

### 4a. Table 1 stocks with Fillet (126 cells)

| Stock (cells) | `same part within its doubt` | `same part outside its doubt` | `other part` | Notes on `other part` |
| --- | ---: | ---: | ---: | --- |
| `cube_fillet_R{1,2,3,5}` (60) | 40 (`under`, `at`) | 0 | **20** (`over`) | All 20 open (`nm=5..9`); R1/R2/R3 `bev=none`, R5 `bev=S1,A1,S2` |
| `plate_fillet_all_round_R4` (15) | 10 (`under`, `at`) | 0 | **5** (`over`) | All 5 open (`nm>0`) |
| `rounded_rect_R4` (15) | 10 (`under`, `at`) | 0 | **5** (`over`) | Closed self-trimmed (`nm=0`, impossible `r=5 > R=4`) |
| `closed_chain_stadium_R5` (18) | 12 (`under`, `at`) | 0 | **6** (`over`) | Closed pinched (`nm=0`, impossible `r=6 > R=5`; exact refuses width) |
| `slot_cutout_R4` (18) | 6 (`under`) | 0 | **12** (`at`, `over`) | **All 12 open (`nm=93` at `r=4`, `nm=10` at `r=5`)**, `bev=none`, volume *grows* (`+60` / `+7.5 mm3`) on a convex cut! |
| **Total (126)** | **78** | **0** | **48** | **37 open (`nm>0`), 11 closed impossible** |

### 4b. Table 2 curved groups with Fillet (69 cells)

| Group (cells) | `within doubt` | `outside doubt` | `other part` (impossible fillet built closed) | Worst miss vs `err` (`18ea0829`) |
| --- | ---: | ---: | ---: | --- |
| `cyl_flat` (35) | 24 | **5** | 6 (`h=-15 r=4,6,8`; `h=-10 r=6,8`; `h=-5 r=8`) | `cyl_h-5_r6`: `miss=+884.637`, `err=433.088` (**2.0x**); `cyl_h0_r8`: `miss=+911.258`, `err=596.652` |
| `cone_flat` (4) | 3 | 0 | 1 (`r=6`) | — |
| `sphere_cut` (12) | 10 | **2** | 0 | `sphere_h-5_r6`: `miss=+2152.121`, `err=1074.198` (**2.0x**) |
| `torus_cut` (7) | 4 | **2** | 1 (`outer r=6`) | `torus_outer_r4`: `miss=+3384.434`, `err=680.169` (**5.0x**); `torus_inner_r4`: `miss=+2087.594`, `err=389.347` (**5.4x**) |
| `sweep_cap` (8) | 4 | **4** | 0 | `outer_r1`: `miss=+23.555`, `err=5.865` (**4.0x**, stock error) |
| `loft_side` (3) | 3 | 0 | 0 | — |
| **Total (69)** | **48** | **13** | **8** | **9 non-sweep + 4 sweep still outside `err` on `18ea0829`!** |

Why `aboutdigits1` fails on curved Fillets: `straight_tool` / `edge_tool` places the fillet in the tangent plane (removing `ΔV_mesh`), while a rolling ball on a convex curved face reaches further around the curve and removes `ΔV_true` up to `6.4x` larger than `ΔV_mesh`. Adding `1 * |V_stock - V_result| = ΔV_mesh` to `err` only covers misses up to `ΔV_true <= 2 * ΔV_mesh`.

### 4c. Open-mesh probes on the other unchecked arms

Across 52 adversarial probes (`23` recorded in `stage1b_fillet.tsv` + `29` extra probes in `probe_1b_open_arms{,2,3}.rs`) covering `Rib`, `Mirror(keep=true)`, `Boolean`, `Hole`/`Holes`, `Pattern`, `Sweep`, `Loft`, `Extrude`, `DraftedExtrude`, and `Revolve` (coplanar/1e-6 offset Booleans, tangent cylinders/spheres/tori, touching boxes along an edge, grazing holes, countersinks grazing edges, self-crossing bow-ties, past-apex draft, tight bends, 90°/180° twisted lofts, ribs on filleted/tilted L-brackets):
- **0 produced an open boundary (`unbalanced edges = 0` on every built mesh).**
- `Mirror(keep=true)` of a 45°-rotated box touching the mirror plane along an edge, `Pattern` of edge-touching rotated boxes, and `Extrude` of two tangent circles produced non-manifold pinch edges (`pinch = 1..3`, 4 triangles on a shared line between two closed sheets — which `shell::closure::closed` permits via `contacts_close`).
- Two edge-case zero-volume Booleans (`bool_intersect_two_grazing_cyls` and `bool_diff_coincident_spheres_shifted_1e-7`) succeeded with `vol = 0.000`, `nm = 0`.
- Only `Fillet`/`Chamfer` produced open meshes (`nm = 5..208`), because `cad::edge_tool` sweeps a folded/self-intersecting cutter mesh directly into `Op::Boolean`.

---

## Table 5: `stage1b_checkA.tsv` — Check (A) measured as an uncommitted change

Full 1,548-row table: [stage1b_checkA.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_checkA.tsv). Diff saved at [checkA.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/checkA.diff).

### Check (A)'s uncommitted change (by file, function, and line)

- [crates/engine/src/shell/closure.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/shell/closure.rs#L9) (`closed`) and [crates/engine/src/shell.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/shell.rs#L468): widened visibility `pub(super)` -> `pub(crate)` so `finish.rs` reuses `Shell`'s exact welded/seam-split closed-manifold check.
- [crates/engine/src/finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs#L287-L473):
  - Added `BlendStep`, `Blend`, and `mesh_finish_error(message)` returning `BuildError { kind: BuildErrorKind::MeshFinish, .. }` (so `approximation::finish_error` still prefers an exact kernel `FinishDetail` sentence on fallback, and surfaces our measured sentence otherwise).
  - Updated `blend()` (lines 486–587) to return `Blend { node, uncertain, steps, chains }` recording each Boolean step (`Difference` cuts, `Union` fills) and every chosen `EdgeChain` (and all 12 chains on `rounded_box`).
  - Added `check_blend_body(result, chains, size, round)` + `chain_still_on_mesh` + `mesh_distance_below` + `point_triangle_dist2` (lines 308–473): checks (1) `crate::shell::closed(result)` -> `"The {size} mm {tool} could not be closed as a solid body."`; (2) up to 16 evenly spaced interior segment midpoints per chosen chain against `result`, requiring distance `>= (0.05 * expected_cutback).clamp(1e-5, 1e-2)` (angle-aware for both Chamfer `s*sin(β/2)` and Fillet `r*(1/cos(β/2) - 1)`) -> `"The {size} mm {tool} did not change one of the selected edges."`.
- [crates/engine/src/mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs#L797-L830) (`lower`, `Solid::Fillet | Solid::Chamfer` arm): calls `finish::check_blend_body`, verifies every cutter tool volume is finite & positive, runs `mesh_boolean::check_volume(step.mode, stock_vol, &tool_vols, res_vol)` on each `BlendStep` (wrapping errors with `mesh_finish_error`), then runs `check_blend_bounds`.

### Transition counts across all 1,548 cells

| Corpus & route (rows) | `other part -> failed` | `other part -> other part` | `right -> failed` | `right -> right` (same figure) | `failed/suppressed/unreached -> same` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `table1_chain` (`mesh_only`, 126) | **72** | 0 | **0** | **54** | 0 |
| `table2_curved` (`mesh_only`, 83) | 0 | 0 | **0** | **81** | 2 |
| `fillet_chain` (`mesh_only`, 126) | **37** | 11 | **0** | **78** | 0 |
| `fillet_curved` (`mesh_only`, 69) | 0 | 8 | **0** | **61** | 0 |
| `tracked_finish` — `app` (554 rows across 319 files) | 0 | 0 | **0** | **515** (`exact`, 0 `approx`) | 39 (38 `failed`, 1 `suppressed`) |
| `tracked_finish` — `mesh_only` (554 rows) | 0 | 0 | **0** | **251** (`approx_closed`) | 303 (302 `failed`, 1 `suppressed`) |
| `demo_fixture` — `app` (18 rows across 3 files) | 0 | 0 | **0** | **12** (`exact`: 2 Ch, 2 Fi, 8 Other) | 6 (2 `failed`, 4 `unreached`) |
| `demo_fixture` — `mesh_only` (18 rows) | 0 | 0 | **0** | **11** (`approx_closed`: 2 Ch, 2 Fi, 7 Other) | 7 (3 `failed`, 4 `unreached`) |
| **Total (1,548 rows)** | **109** | **19** | **0** | **1,063** | **357** |

- **All 109 failures caught by Check (A)** (`72` Chamfer + `37` Fillet) were refused at the very first gate (`!crate::shell::closed(&result)`).
- **On the `app` route for Table 1 (`checkA_chain.tsv`):** `79 exact`, `47 failed`, **`0 approx`** (Fault 1 `cube_fillet_R2 S1 s=2` fails with `"The 2 mm chamfer could not be closed as a solid body."`; `s=3` fails with the exact kernel's sentence `"The exact kernel reports that the 3 mm chamfer does not fit: a face it runs onto is narrower than that (a smaller size, or more material beside the edge)."`).
- **Zero tracked parts and zero demo fixtures changed status or volume figure** on either `app` or `mesh_only`.
- Note on tracked finish totals: 321 tracked `.solid` files (196 unique contents) contain 558 finish rows (`249` Chamfer + `309` Fillet) = `554` in `tracked_finish` + `4` (`2` Chamfer + `2` Fillet) in `demo_fixture` (`demos/fixtures/history-plate.solid`, `v034-shaft.solid`, `v034-sheave.solid`).
- Sanity test run under Check (A): `cargo test --release --offline -p solid-engine -- finish:: mesh_boolean:: shell:: digits::` — **11 passed, 0 failed**.

---

## Table 6: `stage1b_sweep.tsv` (bent Sweep stock alone, no Chamfer, on `18ea0829`)

Full table: [stage1b_sweep.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage1b_sweep.tsv). Both `app` and `mesh_only` build identical meshes (`exact=false`, `nm=0`).

| Case | True vol (mm3) | Raw vol (mm3) | Corrected vol (mm3) | `err` (mm3) | `step` | Written | `miss_corr` | `miss_written` | `in_est` | `in_half` | `in_full` |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: | --- | --- | --- |
| **`table2_bent_sweep_90deg_R30_sq20`** | **18849.556** | **18857.568** | **18873.047** | **1.548** | **10** | **`about 18870`** | **`+23.491`** | **`+20.444`** | **`false`** | **`false`** | **`false`** |
| `bent_sweep_180deg_R30_sq20` | 37699.112 | 37715.136 | 37746.641 | 3.151 | 10 | `about 37750` | `+47.529` | `+50.888` | `false` | `false` | `false` |
| `bent_sweep_90deg_R30_circR8` | 9474.820 | 9466.821 | 9486.851 | 2.257 | 10 | `about 9490` | `+12.031` | `+15.180` | `false` | `false` | `false` |
| `bent_sweep_90deg_R15_sq10` | 2356.194 | 2357.537 | 2360.118 | 0.258 | 1 | `about 2360` | `+3.923` | `+3.806` | `false` | `false` | `false` |

**Answer: Yes — the written figure (`about 18870` vs true `18849.556`) is outside its doubt (`err = 1.548`), outside half its written step (`5`), and outside a full written step (`10`).**

---

## What was not run

- Did not run `tools/gate/demos.sh` (windowed release demo scripts) or `tools/gate/volumes.sh` (no GUI window started; measurement stage with no source kept; demo fixtures were built through `Document::build_history` directly).
- Did not run the full `cargo test --release --offline` workspace suite under the uncommitted Check (A) patch (ran only `solid-engine` unit tests matching `finish:: mesh_boolean:: shell:: digits::`, 11/11 passed, plus all 1,548 cells of `stage1b_checkA.tsv`).
- For non-demo tracked `.solid` files (`tracked_finish`), `probe_1b_tracked.rs` ran `Document::build_history(finish_item_id, ...)` up to each Chamfer/Fillet row rather than unrelated downstream roots (to avoid 120 s intentional timeout holes downstream of the finish, e.g. `knob-hole-timeout.solid`); all 3 `demo_fixture` files ran full `doc.roots()` history.

## Worktree state (`git status --short` and `git log --oneline -1`)

```text
git status --short:
(empty)

git log --oneline -1:
18ea0829 (HEAD, trial/aboutdigits1-main3) Trial: main with aboutdigits1 (a217722c, round 4 continued); the changelog's two conflicts resolved by keeping both sides whole
```

