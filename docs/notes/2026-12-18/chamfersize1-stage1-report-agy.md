# chamfersize1, stage 1: the agy engineer's measurement (2026-12-18, 16:06 to 16:56)

The engineer's report (`report.md` in its folder), kept as it came; its tables and probes are in `chamfersize1-stage1-evidence/` beside this note. No source changed, no commit.

---

# `chamfersize1`, stage 1 measurement report

- **Date / times (`date`):** started `Fri Dec 18 16:06:37 PST 2026`; finished `Fri Dec 18 16:56:01 PST 2026`.
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyC` on `chamfersize1` (at `df78d684`, no source changes kept).
- **Report folder & tables:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`
  - `report.md` (this report)
  - `q1_flat_angles.tsv` — flat-face 60°, 90°, 120°, 135° probe measurements (exact B-rep, `solid-engine` exact, `solid-engine` mesh, hand formulas)
  - `q3_curved_varying.tsv` — curved and varying-angle edge probe measurements and refusal texts
  - `all_chamfers.tsv` — all 249 `Kind::Chamfer` rows across all 235 tracked `.solid` files
  - `non90_chamfers.tsv` — filtered non-90° exact Chamfer table (0 rows)
  - `volumes_chamfers.tsv` — all 13 Chamfer rows in the 12 `tools/gate/volumes.txt` files that contain a Chamfer
  - `probes/chamfersize1_probe.rs` and `probes/chamfersize1_scan.rs` — archived copies of the two temporary test probes (removed from the worktree after running)

---

## 1. The exact rule, stated

### Rule name and mechanism

The exact Chamfer follows the **constant-radius rolling-ball tangent-rail rule** (also called the **inscribed-cylinder / equal-offset-plane rule**): it offsets both adjacent surfaces inward (for convex edges, outward for concave edges) by perpendicular distance $R = \text{Size}$, intersects those two offset surfaces to find the rolling-ball centre curve, drops that centre curve orthogonally back onto the two base surfaces to get the two **tangent rails** (the exact same rails a circular Fillet of radius $R = \text{Size}$ uses), and connects the two rails with a ruled linear cross-section (`FilletSurfaceGeneratorType::Linear` / `LinearCrossSectionFsg`).

**Code evidence:**
- `vendor/csg_brep_model/src/ops.rs:596-602` (`chamfer`) calls `blend(k, b, edges, size, FilletSurfaceGeneratorType::Linear, true)`.
- `vendor/csg_brep_model/src/ops.rs:474-489` (`blend`, shared with `fillet` at line 587) calls `session.prepare_per_edge_constant_radius(k, edges, &vec![size; edges.len()], &vec![generator; edges.len()], 1, 1.0)?;` — explicitly instantiating `FilletSolverType::ConstRadius` (`ConstantRadiusFs` / `ConstantRadiusAssistedFs`, `vendor/csg_brep/src/blend/fillet_standard_solver/p1.rs:586-646`, `741-764`, `815-916`) with offset distance `size` on both rails, and setting bevel corners (`set_corner_bevel(corner, true)`).
- `crates/engine/src/exact/recipe.rs:483-552` passes `size` unchanged into `Op::Chamfer { size, edges }`.
- By contrast, the mesh Chamfer (`crates/engine/src/finish.rs:185`, `402`) uses **equal distance along each face** (`cad::EdgeOp::Chamfer(d) => (d, vec![u * d, f2 * d])`), placing each rail at distance $\text{Size}$ from the edge along each face.
- Note also two places in `crates/engine/src/exact/` and `vendor/csg_brep_model/src/ops.rs` that already assume "Size along each face":
  - `crates/engine/src/exact/finish_width.rs:69-74` sets `need = size` when `!round` (and `size * sqrt((1 - cos)/(1 + cos))` only for fillets).
  - `vendor/csg_brep_model/src/ops.rs:548-550` (`narrowest_face_beside`) compares face width against `size` directly.
  - `crates/engine/src/exact/acceptance.rs:77-83` (`finish_volume`) bounds volume change by `size^2 * length`, which the rolling-ball rule actually exceeds on composite bodies for acute edges below $\approx 67.5^\circ$ (at $60^\circ$, $\Delta V_{\text{ball}} = \frac{3\sqrt{3}}{4} s^2 L \approx 1.299\,s^2 L > s^2 L$), whereas "Size along each face" always has $\Delta V_{\text{face}} = \frac{1}{2} s^2 \sin\alpha \cdot L \le 0.5\,s^2 L$.

### Hand formulas (edge between two flat faces at angle $\alpha$, length $H$, $\text{Size} = s$)

For a convex edge with interior solid angle $\alpha$ (or a concave edge with bevel-gap angle $\alpha = 360^\circ - \alpha_{\text{solid}}$):
- **Target rule ("Size along each face", equal distance):**
  $$d_1 = d_2 = s, \qquad \Delta V_{\text{face}} = \frac{1}{2} s^2 \sin(\alpha)\,H$$
- **Current exact kernel rule (constant-radius rolling ball, $R = s$):**
  $$d_1 = d_2 = \frac{s}{\tan(\alpha/2)}, \qquad \Delta V_{\text{ball}} = \frac{1}{2}\left(\frac{s}{\tan(\alpha/2)}\right)^2 \sin(\alpha)\,H = s^2 \cot(\alpha/2)\cos^2(\alpha/2)\,H$$

They agree **only** at $\alpha = 90^\circ$ ($\tan 45^\circ = 1$). On an acute edge the kernel cuts **more** (at $60^\circ$, $\sqrt{3}\times$ the setback and $3\times$ the volume); on an obtuse edge it cuts **less** (at $120^\circ$, $1/\sqrt{3}\times$ the setback and $1/3\times$ the volume; at $135^\circ$, $(\sqrt{2}-1)\times$ the setback and $(3 - 2\sqrt{2})\approx 0.1716\times$ the volume).

### Probe measurements (`q1_flat_face_angles_probe`, `Size = 2 mm`, prism height `H = 20 mm`, side `30 mm`)

Convex flat-face edges (all exact chamfer faces built as `Plane`):

| Angle $\alpha$ | Exact B-rep $d_1, d_2$ (mm) | Hand rolling-ball $s/\tan(\alpha/2)$ (mm) | Hand face-dist $s$ (mm) | Exact B-rep / `solid-engine` $\Delta V$ (mm³) | Hand rolling-ball $\Delta V_{\text{ball}}$ (mm³) | Hand face-dist $\Delta V_{\text{face}}$ (mm³) | Mesh $d_1, d_2$ (mm) | Mesh $\Delta V$ (mm³) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 60.0° | 3.464101615 | 3.464101615 | 2.000000000 | 103.923048454 | 103.923048454 | 34.641016151 | 2.000000 | 34.641016 |
| 90.0° | 2.000000000 | 2.000000000 | 2.000000000 | 40.000000000 | 40.000000000 | 40.000000000 | 2.000000 | 40.000000 |
| 120.0° | 1.154700538 | 1.154700538 | 2.000000000 | 11.547005384 | 11.547005384 | 34.641016151 | 2.000000 | 34.641016 |
| 135.0° | 0.828427125 | 0.828427125 | 2.000000000 | 4.852813742 | 4.852813742 | 28.284271247 | 2.000000 | 28.284271 |

Concave (reflex) flat-face edges (`Size = 2 mm`, `H = 20 mm`, volume added) follow the identical rule with $\alpha = 360^\circ - \alpha_{\text{solid}}$:

| Gap angle $\alpha$ (solid angle) | Exact `solid-engine` $\Delta V_{\text{added}}$ (mm³) | Hand rolling-ball $\Delta V_{\text{ball}}$ (mm³) | Hand face-dist $\Delta V_{\text{face}}$ (mm³) | Mesh $\Delta V_{\text{added}}$ (mm³) |
| ---: | ---: | ---: | ---: | ---: |
| 60.0° (300.0°) | 103.923048454 | 103.923048454 | 34.641016151 | 34.641016 |
| 90.0° (270.0°) | 40.000000000 | 40.000000000 | 40.000000000 | 40.000000 |
| 120.0° (240.0°) | 11.547005384 | 11.547005384 | 34.641016151 | 34.641016 |
| 135.0° (225.0°) | 4.852813742 | 4.852813742 | 28.284271247 | 28.284271 |

Every exact B-rep and `solid-engine` exact figure matches the rolling-ball formula to all 9 printed decimal places; every mesh figure matches "Size along each face" to all 6 printed decimal places.

---

## 2. Which tracked parts change

**Result: 0 tracked `.solid` files and 0 of the 39 parts in `tools/gate/volumes.txt` change.**

### Method and verification (`scan_all_tracked_chamfer_files`)

- Source list: `git grep -l -i chamfer -- '*.solid'` — **235** tracked `.solid` files (**129** unique file contents; **249** `Kind::Chamfer` rows in total).
- Every file opened cleanly (`0` open errors) and every file contained at least one `Kind::Chamfer` row (`0` false text hits). None used all-edge chamfering (`picks == 0`); every row had explicit picks (with `size` between `0.5` and `15` mm).
- Each Chamfer row's input (`source`), the Chamfer row itself, and every root body using it were built via `MeshEngine::new().build_within(..., hang-seconds)`. When an upstream feature failed (e.g., `seed_off/review_ab/*-seedfail.solid`), `Document::build_history` was also run so Chamfer rows that still build exact on surviving stock were measured too.
- On every exact Chamfer (`before` exact and `after` exact), actually chamfered edges were identified by disappearance of the input sharp edge midpoint in the chamfered body (`d_after > 1e-2 mm`), cross-checked against `after_m.finish_runs` total length (**0** rows had `gone_len < finish_run_len`), and measured at up to 16 sampled segments per edge using exact analytical normals (`face_info.normal` for planar faces, barycentric-interpolated `mesh.normals` for curved faces) with **0 unmeasured edges**.

### Breakdown of all 249 Chamfer rows across 235 tracked files

| Category | Rows | Distinct files | Notes |
| --- | ---: | ---: | --- |
| Built exact on a non-90° edge (`|eff_angle - 90°| > 0.02°`) | **0** | **0** | `non90_chamfers.tsv` has 0 data rows |
| Built exact on 90° edges only (direct build) | 193 | 179 | All chamfered edges measure `90.000°` |
| Built exact on 90° edges only (via `build_history`, upstream failure omitted) | 41 | 41 | `review_ab/*`, `app/src/export/seedfail.solid`, `link-redraw*.solid`; all `90.000°` |
| Built approximate | 0 | 0 | — |
| Suppressed | 1 | 1 | `docs/notes/2026-12-03/by-hand-8/parts/clamp-nochamfer.solid` (`Chamfer 1 #12`) |
| Failed (Chamfer itself fails, or upstream fails with no surviving stock) | 14 | 13 | None in `tools/gate/volumes.txt` (see details below) |
| **Total** | **249** | **235** | **0 unmeasured rows, 0 `gone_len < finish_run_len` mismatches** |

Notable checks from the scan:
- **`docs/notes/2026-12-06/by-hand-11/parts/{hinge,hinge-a,hinge-changed}.solid`:** These parts contain a concave `221.410°` edge where a knuckle cylinder meets the plate bottom, near the stale legacy pick coordinate `[30, 1, 20]` saved before the plate was widened. Direct inspection (`inspect_suspects`) confirmed the exact build resolves `Chamfer 1 #12` (`size = 0.5`) via its lasting `pick_names` to the two `90.000°` hole rims at $x = \pm 45$ (`edge #52`, `L = 4.9558`, and `edge #53`, `L = 15.7080`; sum `20.6638 == finish_runs.length 20.663746`); the `221.410°` edge is untouched (`d_after = 0.0000`).
- **`docs/notes/2026-12-06/review-ai-parts/bracket-draft80.solid`:** The only tracked file with a non-zero draft (`Extrude 1`, `draft = 60.0`) and a Chamfer (`Chamfer 1 #14`, `size = 1`, picking `Extrude 1 edge (Line 5 / Line 6)`). It does **not** build: `Plane 1` fails upstream (`Plane 1: could not verify the end of Extrude 1.`), so `Chamfer 1 #14` fails on both direct build and `build_history`.
- **The 12 files in `tools/gate/volumes.txt` that contain a Chamfer (13 Chamfer rows; full table in `volumes_chamfers.tsv`):**

| File (in `tools/gate/volumes.txt`) | Chamfer row | Size (mm) | Root body | Chamfered edge angle(s) | Root volume now (mm³) | Volume under "Size along each face" (mm³) |
| --- | --- | ---: | --- | --- | ---: | ---: |
| `crates/model/tests/fixtures/by-hand-5/cap.solid` | `Chamfer 1 #13` | 1.0 | `Hole 2 #16` | 90.000° (1 circular edge) | 85877.942330 | unchanged (85877.942330) |
| `crates/model/tests/fixtures/by-hand-5/cap.solid` | `Chamfer 2 #17` | 1.0 | `Hole 2 #16` | 90.000° (1 circular edge) | 85877.942330 | unchanged (85877.942330) |
| `crates/model/tests/fixtures/recheck-border.solid` | `Chamfer 1 #11` | 1.5 | `Hole 3 #17` | 90.000° (1 circular edge) | 163441.273438 | unchanged (163441.273438) |
| `samples/bracket.solid` | `Chamfer 1 #13` | 2.0 | `Chamfer 1 #13` | 90.000° (1 circular edge) | 116586.567629 | unchanged (116586.567629) |
| `samples/flange.solid` | `Chamfer 1 #6` | 2.0 | `Union 1 #10` | 90.000° (1 circular edge) | 77851.393468 | unchanged (77851.393468) |
| `tools/gate/parts/bracket-session8.solid` | `Chamfer 1 #14` | 1.0 | `Fillet 1 #13` | 90.000° (1 straight edge) | 96115.920555 | unchanged (96115.920555) |
| `tools/gate/parts/enclosure.solid` | `Chamfer 1 #17` | 1.0 | `Chamfer 1 #17` | 90.000° (8-edge tangent loop) | 77973.774294 | unchanged (77973.774294) |
| `tools/gate/parts/flange.solid` | `Chamfer 1 #11` | 2.0 | `Cut 2 #15` | 90.000° (1 circular edge) | 255840.376074 | unchanged (255840.376074) |
| `tools/gate/parts/pb2.solid` | `Chamfer 1 #15` | 1.0 | `Chamfer 1 #15` | 90.000° (2 circular edges) | 248503.238908 | unchanged (248503.238908) |
| `tools/gate/parts/pillow-160-approx.solid` | `Chamfer 1 #15` | 1.0 | `Chamfer 1 #15` | 90.000° (2 circular edges) | 215555.397846 | unchanged (215555.397846) |
| `tools/gate/parts/pillow-h60-approx.solid` | `Chamfer 1 #15` | 1.0 | `Chamfer 1 #15` | 90.000° (2 circular edges) | 222167.666255 | unchanged (222167.666255) |
| `tools/gate/parts/pillow-v1.solid` | `Chamfer 1 #15` | 1.0 | `Chamfer 1 #15` | 90.000° (2 circular edges) | 191555.397846 | unchanged (191555.397846) |
| `tools/gate/parts/pillow.solid` | `Chamfer 1 #15` | 1.0 | `Chamfer 1 #15` | 90.000° (2 circular edges) | 215555.397846 | unchanged (215555.397846) |

The remaining 27 parts in `tools/gate/volumes.txt` contain no Chamfer.

---

## 3. What the kernel can do on curved and varying-angle edges

**Summary:** The kernel's exact Chamfer **does build** on curved edges, constant-angle flat-vs-cone edges, curved edges with continuously varying angles (tilted plane cutting a cylinder or a cone; unequal perpendicular cylinders union), and straight edges with continuously varying angles (flat cap against a twisted hyperbolic-paraboloid lofted face). In **every** case that builds, it follows the **constant-radius rolling-ball rule** ($R = \text{Size}$), so along a varying-angle edge the setback from the edge varies continuously as $\approx R / \tan(\alpha(t)/2)$ (up to $7.55\times$ variation along a single edge in Case 3.10). It refuses where a 4-edge corner reaches $180^\circ$ tangency (Case 3.8) or where the inflated rolling-ball setback exceeds a narrow adjacent face even though `Size` itself fits (Case 3.9).

Detailed probe results (`q3_curved_and_varying_angle_probe`, full table in `q3_curved_varying.tsv`):

1. **Flat face vs. cone, constant acute and obtuse circular rims (`Size = 2 mm`, frustum `r = 20`, `top = 10`, `h = 20`):**
   - **3.1 Bottom rim** (circular, $\alpha = \arctan 2 = 63.434949^\circ$ constant): **Builds exact** (`SurfOfRevolution` — analytic cone via `torus_fillet_geom_parts` under `k.fixes.fillet_chamfer_cone_on_arc`, `dV = 542.581887 mm³`; `solid-engine` `exact = true`). Both the Plane rail and Cone rail sit at distance **`3.236068 mm`** $= 2 / \tan(63.434949^\circ/2) = 2\phi$ from the rim (not `2.000 mm`).
   - **3.2 Top rim** (circular, $\alpha = 180^\circ - \arctan 2 = 116.565051^\circ$ constant): **Builds exact** (`SurfOfRevolution`, `dV = 41.954029 mm³`; `solid-engine` `exact = true`). Both rails sit at distance **`1.236068 mm`** $= 2 / \tan(116.565051^\circ/2) = 2/\phi$ from the rim (not `2.000 mm`).
2. **Flat face vs. cylinder / cone along a curved ellipse with continuously varying angle (`Size = 2 mm`):**
   - **3.3 Cylinder (`r = 20`) cut by 30°-tilted plane** ($\alpha$ varies continuously `60.000°..120.000°` around a 2-edge tangent elliptical loop): **Builds exact** (`BSpline` ruled surfaces, 2 faces, `dV = 315.603161 mm³`; `solid-engine` `exact = true`). Follows rolling-ball $R = 2$: setback varies from **`3.464102 mm`** at $60^\circ$ ($= 2/\tan 30^\circ$) through `~1.97–2.00 mm` near $91.5^\circ$ to **`1.154701 mm`** at $120^\circ$ ($= 2/\tan 60^\circ$) on both rails.
   - **3.4 Cone (`r = 25`, `top = 8`, `h = 34`) cut by 15°-tilted plane** ($\alpha$ varies continuously `101.565°..131.565°` around a 2-edge tangent elliptical loop): **Builds exact** (`BSpline`, 2 faces, `dV = 72.016247 mm³`; `solid-engine` `exact = true`). Follows rolling-ball $R = 2$: setback varies from **`1.632176 mm`** at $101.565^\circ$ ($= 2/\tan 50.783^\circ$) to **`0.899569 mm`** at $131.565^\circ$ ($= 2/\tan 65.783^\circ$).
   - **3.10 Cylinder (`r = 20`) cut by 50°-tilted plane** ($\alpha$ varies `40.000°..140.000°`): **Builds exact** (`BSpline`, 2 faces, `dV = 488.863882 mm³`). Setback varies by $7.55\times$ around one edge, from **`5.494955 mm`** at $40^\circ$ ($= 2/\tan 20^\circ$) to **`0.727940 mm`** at $140^\circ$ ($= 2/\tan 70^\circ$).
3. **Flat face vs. twisted Lofted face along a straight edge with continuously varying angle (`Size = 2 mm`):**
   - **3.5 Twisted square-to-square Loft** (`30×30` base at `y = 0`, `30×30` rotated `20°` at `y = 25`; straight bottom edge between `Plane` and ruled hyperbolic-paraboloid `BSpline`, $\alpha$ varies continuously `76.429°..99.594°`): **Builds exact in kernel `ops::chamfer`** both for 1 bottom edge (`BSpline` chamfer face, `dV = 64.778491 mm³`) and for all 4 bottom edges together (`dV = 248.091679 mm³`). Setback on the flat cap rail varies continuously from **`1.681722 mm`** at the $99.594^\circ$ end to **`2.527283 mm`** at the $76.429^\circ$ end (tracking $2/\tan(\alpha(t)/2) \in [1.690, 2.540]$ mm, with small twist-curvature shift because the rolling ball contacts the twisted side at $y \approx 1.66..2.46$ mm). (In `solid-engine`, this twisted Loft itself falls back to approximate before the Chamfer; a non-twisted tapered rect-to-rect Loft, Case 3.7, builds exact with an exact Chamfer, `dV = 48.954205 mm³`.)
4. **Curved cylinder-vs-cylinder saddle loops (varying concave angle, `Size = 1.5 mm`):**
   - **3.6 Unequal perpendicular cylinders (`r = 15` and `r = 10`):** Concave solid angle varies `228.190°..270.000°` (gap `90.000°..131.810°`). **Builds exact** (`BSpline`, 2 faces, `dV_added = 38.043588 mm³`; `solid-engine` `exact = true`). Follows rolling-ball $R = 1.5$: setback is **`1.500000 mm`** at $90^\circ$ gap and shrinks to **`0.621486–0.651820 mm`** at $131.810^\circ$ gap (close to $1.5/\tan(65.905^\circ) = 0.670820$, reduced slightly by convex cylinder curvature).
   - **3.8 Equal-radius perpendicular cylinders (`r = 15` and `r = 15`):** Concave intersection curves meet at 4-edge $180^\circ$ tangent crossings. **Refused by kernel** with exact words:
     > `the 1.5 mm chamfer cannot close the corner at (0.000, 0.000, 15.000), where 4 of the selected edges meet (Fillet Corner Error: Unable to Make Topology)`
     (`solid-engine` falls back to approximate, `dV_added = 6.078325 mm³`).
5. **Narrow acute edge where equal-distance fits (`2.0 < 3.0 mm`) but rolling-ball does not (`3.464 > 3.0 mm`):**
   - **3.9 `60°` wedge of face width `3.0 mm`, `Size = 2.0 mm`:** **Refused by kernel** with exact words:
     > `the 2 mm chamfer cannot be built along a selected edge (Fillet Surface Computation Failure)`
     (`solid-engine` falls back to mesh, which succeeds and builds exact equal-distance volume `121.243557 mm³` $= 70\sqrt{3}$).

---

## 4. What a change would touch

No source change was made. Below are the exact functions that fix the chamfer rule, every caller sharing them (especially `Fillet`), and the two architectural choices for changing the rule.

### A. Where the rule is fixed today (and who shares it)

| File and lines | Function / symbol | Role in current chamfer | Other callers (shared with Fillet?) |
| --- | --- | --- | --- |
| `vendor/csg_brep_model/src/ops.rs:596-602` | `ops::chamfer` | Entry point for exact Chamfer; calls `blend(..., size, Linear, true)` | Called by `vendor/csg_brep_model/src/engine.rs:1277` (`BrepOp::Chamfer`), `crates/engine/src/exact/finish_width.rs:456` (test fixture), and `vendor/csg_brep_model/tests/{corners,kernel_fitted_edges}.rs` |
| `vendor/csg_brep_model/src/ops.rs:474-502` | `blend` (esp. line 480) | Calls `session.prepare_per_edge_constant_radius(k, edges, &vec![size; edges.len()], &vec![generator; edges.len()], 1, 1.0)` — **this is where `size` becomes the rolling-ball radius `R`** | **Shared with `ops::fillet` (`ops.rs:587-593`)** |
| `vendor/csg_brep/src/blend/fillet_executive/session.rs:1388-1470` | `prepare_per_edge_constant_radius`, `prepare_per_edge_constant_distance`, `prepare_per_edge` | Wires `FilletSolverType::ConstRadius` or `ConstDist` into `FilletParameters` | `prepare_per_edge_constant_radius` is called by `ops.rs:480` (Fillet + Chamfer) and `fillet_executive/api.rs:196` (`fillet_edges_per_edge`); `prepare_per_edge_constant_distance` is called only in `api.rs:706` unit test |
| `vendor/csg_brep/src/blend/fillet_executive/p2.rs:338-380`, `581-785` | `SolverSpec`, `set_fillet_parameters` | Maps `FilletSolverType` (`ConstRadius`, `ConstDist`, `VariableRadius`) to `SolverSpec` | Shared by every `FilletSession::prepare_*` (Fillet, VariableRadiusFillet, Chamfer) |
| `vendor/csg_brep/src/blend/fillet_executive/session.rs:209-245`, `372-425`, `3632-3860` | `SolverObject`, `calc_fillet_geom_with_context` dispatch, `live_solver_ops`, `allocate_*_solver`, `allocate_solver` | Holds concrete solver variants (`ConstantRadius`, `ConstantDistance`, `VariableRadius`, `SurfaceSurface`) and dispatches virtuals | Shared by all executive blends |
| `vendor/csg_brep/src/blend/fillet_standard_solver/p1.rs:586-646`, `741-764`, `815-916` | `constant_radius_from_edgeuse`, `ConstantRadiusAssistedFs::setup_offset_values`, `constant_radius_load_jacobian` | Sets both offset surfaces to `R * orientation` and solves `F(u1,v1) - G(u2,v2) = 0` | **Shared with `Fillet`** (`ConstantRadiusFs` / `ConstantRadiusAssistedFs` / `SurfaceSurfaceFs` / `PlainConstantRadiusFs` in `fillet_corner/p1.rs:2655`) |
| `vendor/csg_brep/src/blend/fillet_standard_solver/p2.rs:1008-1090` | `ConstantRadiusAssistedFs::point_on_plane_solve` | Specialized plane-intersection step for constant-radius rolling ball | **Shared with `Fillet`** |
| `vendor/csg_brep/src/blend/fillet_standard_solver/p1.rs:1045-1390`, `p2.rs:1251-1370`, `2322-2435` | `ConstantDistanceFs` (`from_edgeuse`, `load_jacobian`, `load_initial_values`, `impl FilletSolverOps`) | Existing 5-unknown (`u1, v1, u2, v2, R`) implicit-radius solver — **WARNING:** its 4th equation (`p1.rs:1311`) is `(p_f - p_g)·(p_f - p_g) - L^2 = 0`, which enforces **constant chord length $L$ across the chamfer face**, NOT constant distance from the edge along each face (even at $90^\circ$, `L = 2` gives setback $\sqrt{2} \approx 1.414$, not $2$). Do **not** simply switch `ops::chamfer` to `prepare_per_edge_constant_distance`! | Used by `fillet_executive/api.rs:361` (`chamfer_fillet`, upstream `SmApiChamferFillet`, unused by Solid) and kernel unit tests |
| `vendor/csg_brep/src/blend/fillet_solver/p1.rs:194-209`, `1930-2065`, `2579-2805` | `FilletSolverType`, `FilletSolverOps`, `FindClippedRadiusEfo` | Solver type enum, virtual dispatch trait, and boundary-clipping 1D Newton solver (`FindClippedRadiusEfo::evaluate` currently solves `p.distance(op) - target_distance = 0` for `ConstDist`) | Shared by `fillet_solver/p3.rs` and `p4.rs` |
| `vendor/csg_brep/src/blend/fillet_solver/p2.rs:863-950` | `torus_fillet_geom_parts` | Analytic fast path on circular arcs; when `k.fixes.fillet_chamfer_cone_on_arc && section == Linear` (`p2.rs:881-886`) and radius is constant (`p2.rs:906-910`), revolves rail segment `p0..p1` into a `SurfOfRevolution` cone | **Shared with `Fillet`** (torus on circular arc) |
| `vendor/csg_brep/src/blend/fillet_solver/p3.rs:403-480` | `step_solve` | Branches on `ops.solver_type()` for boundary clipping (`ConstDist` uses `FindClippedRadiusEfo`; `VariableRadius` projects onto curve; `ConstRadius` uses fixed offset) | Shared by all traced blends |
| `vendor/csg_brep/src/blend/fillet_solver/p4.rs:378-485`, `1865-1915`, `1940-2090` | `calc_fillet_geom_resolved`, `c3_try_analytic`, `c3_trace_setup`, `c4_trace` | Main geometry driver (analytic fast path -> offset-surface intersector trace -> post-process) | Shared by all blends |
| `vendor/csg_brep/src/blend/fillet_standard_solver/p1.rs:2148-2172`, `fillet_geom/p4.rs:2574-2585`, `fillet_geom/p2.rs:2401, 2549` | `LinearCrossSectionFsg::create_surface`, `calc_blending_geom` ruled-surface branch, cross-section curve creation | Connects the two solved rails with a linear ruled surface (`BSplineSurface::create_ruled_surface`) — independent of how the rails were solved | Chamfer-only (`FilletSurfaceGeneratorType::Linear`) |
| `vendor/csg_brep/src/blend/fillet_corner/topology/nx1_end.rs:68-125`, `247` | `find_surface_extension_dist_at_corner`, Nx1 end extension | Matches `SolverObject` to compute end-face extension distance (`7.5 * ext_dist`); line 247 applies small `0.1 * ext_dist` extension for `ConstantRadius` only | Shared by Fillet and Chamfer corners |

### B. Scope of a change (two options for the architect's decision)

1. **Facade-only per-edge constant-angle scaling (touches `vendor/csg_brep_model/src/ops.rs` only, zero changes in `vendor/csg_brep`):**
   - For each edge in `ops::chamfer`, measure its dihedral angle $\alpha$ along the edge: if $\alpha$ is constant along the edge (which covers all flat-face edges, prisms, drafted extrusions, and flat-vs-cone / flat-vs-cylinder circular rims), pass per-edge radius $R_i = \text{size} \cdot \tan(\alpha_i / 2)$ into the existing `prepare_per_edge_constant_radius`!
   - **Preserves:** 100% of `Fillet` untouched; analytic cone fast path (`torus_fillet_geom_parts`) works automatically; all bevel corners (`nx1_end.rs`, `ConstantRadius` path) work unchanged.
   - **Limitation:** Does **not** fix edges whose dihedral angle $\alpha(t)$ varies along the edge (tilted plane cutting cylinder/cone, twisted loft, cylinder-cylinder saddle) — on those it would either fall back to approximate/refuse or use a single approximate angle unless a variable-radius solver is used.
2. **True equal-setback variable-radius solver in `vendor/csg_brep` (general across varying-angle edges too):**
   - Add a new solver variant (or mode on `ConstantDistanceFs`, modeled directly on `ConstantDistanceFs`: 5 unknowns `[u1, v1, u2, v2, R]`, `offset_radii_can_change = true`, `can_make_analytic = true`) whose 4th equation enforces local equal setback $s$ along the tangent planes:
     $$\|p_f - p_g\|^2 - 2 s^2 (1 + n_f \cdot n_g) = 0 \quad \text{(equivalently } R = s\sqrt{\frac{1 + n_f \cdot n_g}{1 - n_f \cdot n_g}}\text{)}$$
     (note: for both convex and concave edges, with `n_f, n_g` oriented by `o0, o1` toward the ball centre as `ConstantDistanceFs::load_jacobian` already does, `n_f · n_g = -cos(alpha_eff)` in both cases).
   - Touches:
     - `vendor/csg_brep_model/src/ops.rs:474-502, 596-602` (dispatch `chamfer` to the new solver instead of `prepare_per_edge_constant_radius`)
     - `vendor/csg_brep/src/blend/fillet_solver/p1.rs` (`FilletSolverType`, `FilletSolverOps`, `FindClippedRadiusEfo`)
     - `vendor/csg_brep/src/blend/fillet_standard_solver/{p1,p2}.rs` (new solver struct + Jacobian + initial values + `FilletSolverOps` impl)
     - `vendor/csg_brep/src/blend/fillet_solver/p3.rs:403-442` (`step_solve` clipping branch)
     - `vendor/csg_brep/src/blend/fillet_executive/{p2.rs, session.rs}` (`SolverSpec`, `set_fillet_parameters`, `SolverObject`, `prepare_per_edge_*`, `allocate_*`)
     - `vendor/csg_brep/src/blend/fillet_corner/topology/nx1_end.rs:68-125, 247` (`find_surface_extension_dist_at_corner` and small-extension check)
   - Leaves `Fillet` (`ConstantRadiusFs` / `ConstantRadiusAssistedFs`) and upstream `chamfer_fillet` (`ConstantDistanceFs`) completely untouched.
   - Note: on curved surfaces (e.g., cylinder-cylinder saddle), tangent-plane setback $R = s\tan(\alpha/2)$ is exact on planes and cones/planes and differs by $O(s^2 / R_{\text{surf}})$ from geodesic surface distance on curved faces (exact geodesic distance from the edge curve would require a `CurveBasedFs`-style solver).

---

## What was not measured and why

- **Direct `ops::chamfer` prototype under a modified kernel:** per the brief ("Do not edit anything under `vendor/`, not even to try something", "Do not make the change"), no modified kernel was built or benchmarked; the target volumes in Section 1 were verified both by hand formula and against the existing mesh engine.
- **The 14 failed Chamfer rows and 1 suppressed Chamfer row among the 235 tracked files:** those Chamfers do not build an exact chamfered body today (13 fail on missing/broken picks or face-too-narrow test fixtures, 1 is `bracket-draft80.solid` where `Plane 1` fails upstream, and 1 is suppressed in `clamp-nochamfer.solid`), so they have no "exact chamfer built now" volume to compare.
- **Hidden-window UI / demo runs:** per the brief ("Nothing starts the application in this task: do not run the `solid` binary"), no `solid` binary was built or started.
- **Non-`.solid` fixtures or tests built purely in Rust code (`crates/engine/tests/`, `crates/model/tests/`, `vendor/csg_brep_model/tests/`):** Question 2 scoped the scan to tracked `.solid` files (`git grep -l -i chamfer -- '*.solid'`) and `tools/gate/volumes.txt`. (In-code Rust tests that call `ops::chamfer` or `Solid::Chamfer` on non-90° edges would only be checked if/when stage 2 runs the test suites.)

---

## Worktree state

### `git status --short`

```
(empty)
```

### `git log --oneline main..chamfersize1`

```
(empty)
```
