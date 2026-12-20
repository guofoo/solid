# chainend1, stage 2 report: table of curve turns (Part A) and reach under `opt4_kink.diff` (decision N-556)

- **Started:** `Sat Dec 19 16:27:57 PST 2026`
- **Finished:** `Sat Dec 19 16:52:39 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` on `chamferabout1` at `6df5f7f8` (unchanged; nothing committed; `chainend1` branch NOT created)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/`

---

## STOP — Part A go-on rule not met; Part B not executed

Part A's go-on rule requires that **every open curve's largest turn is below the open threshold (`9.0°`)** and **every closed circle's largest turn is below the closed threshold (`12.0°`)**, with margins stated, and that the full 562-row reach changes no row's chain except toward the exact route's own tangent run.

**Three makers fail the Part A turn rule — and all three equal or exceed the smallest flat-face corner of Stage 1 (`poly_170` = `10.000°`), so no pure-angle threshold pair can separate all triangle-route curves from all flat-face corners without either breaking curves or passing through corners:**

1. **`bool_torus_tube_plane` (`open`):** `CROSS_SEGMENTS = 36` (`crates/engine/src/mesh_engine.rs:25,738`), fixed 36 segments around the 360° tube cross-section regardless of radius (`0.1..1000 mm`). Closed it sits at `10.000°` (`+2.000°` under `12.0°`), but cut open by a plane (an 18-segment open `EdgeShape::Curve`) every interior vertex turns **`10.000°`** — **`-1.000°` past the `9.0°` open threshold**, and equal (`0.000°` separation) to `poly_170`'s `10.000°` flat-face corner.
2. **`fillet_curved_transverse` (`open`):** `cad::edge_tool` (`crates/engine/src/finish.rs:552`, documented at `finish.rs:589`: *"The platform deliberately enlarges its arc to intersect the faces at an angle"*). When a curved-edge Fillet (e.g. a filleted cylinder rim) is cut open by a plane, the fillet's transverse arc meets the adjacent wall/cap at **`11.727°–13.771°`** across `r = 1..1000 mm` — **`-4.771°` past the `9.0°` open threshold** (and above `poly_170`'s `10.0°`), at a `ROUND`-to-non-`ROUND` vertex that `opt4_kink.diff`'s `is_round_seg(i) && is_round_seg(j)` guard does not skip.
3. **`step_import_sphere_cut` (`closed` and `open`):** `crates/engine/src/exact/import.rs:235` calls `tess::tessellate` (`vendor/csg_brep_model/src/tess.rs:29-39, 278-323`) with `CHORD = 0.05 mm` (`crates/engine/src/exact/recipe.rs:8`). Unlike B-rep edges (`sample_params`, `tess.rs:108-109`, which enforces `angular_chord = dist3(a,b) * 0.5 * tan(1.25°)` -> `<= 2.97°`), surface interiors (`interior_points`, `tess.rs:297-300`) have **no angular cap** — only `depth < 4` plus `along_u > chord` / `along_v > chord`. Cutting an imported STEP sphere by a plane yields:
   - at `r = 1 mm`: **`21.598°`** max turn (`11.701°` median) on both the closed 30-segment circle (**`-9.598°` past `12.0°`**) and the open 15-segment semicircle (**`-12.598°` past `9.0°`**) — exceeding `poly_170` (`10°`), `prism_24` (`15°`), and `poly_160` (`20°`);
   - at `r = 10 mm`: **`10.269°`** max turn on a 49-segment open chain (**`-1.269°` past `9.0°`**, above `poly_170`'s `10.0°`);
   - at `r = 0.1 mm`: interior stops at `depth = 4` (octahedron), so the plane cut is a `90°` square already broken into single segments by `feature_edges`'s `35°` limit.

**Secondary finding on micro-chord thinning:** At `r = 1000 mm`, raw (unthinned) boolean intersection slivers (`< 1e-3 mm`) spike to **`68.761°`** on `fillet_arc_on_flat` (`0.722°` thinned) and **`45.181°`** on `sketch_arc_cut` (`0.724°` thinned), confirming micro-chord thinning is mandatory; at `r = 0.1 mm` on `bool_sphere_offcenter_x`, absolute `1e-3 mm` thinning slightly raises max turn from `5.237°` to `6.132°` because real chords are `~0.003 mm`, whereas scale-relative thinning (`min(1e-3, 1e-4 * chain_len)`) keeps it at `5.237°`.

Per Part A's rule, I stopped here without creating `chainend1` or committing Part B, leaving the worktree clean on `chamferabout1` at `6df5f7f8`.

---

## 1. Part A: table of makers, rules, turns across `0.1..1000 mm`, and margins (`stage2_turns.tsv`)

Full 227-row table (`0` errors): [stage2_turns.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage2_turns.tsv). Probe: [probe_stage2_turns.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/probes/probe_stage2_turns.rs).

**Notes on makers with no native sketch primitive:**
- Solid's sketch model (`crates/model/src/document/sketch/drawing.rs:12-16`, `crates/engine/src/sketch.rs:77-84`) and `SweepPath` (`crates/engine/src/sections.rs:47-52`) support only `Line`, `Circle`, and `Arc` (slots lower to 2 `Line` + 2 `Arc` in `crates/model/src/document/sketch/loops.rs:44`; `Rib` accepts only `Segment::Line` in `crates/engine/src/rib.rs:233`). There is no native sketch ellipse or sketch spline primitive: oblique ellipses appear via slanted cone/cylinder cuts (`bool_cone_aslant`) and STEP import (`CurveKind::Ellipse`, `CurveKind::BSpline`, tessellated by `sample_params` in `vendor/csg_brep_model/src/tess.rs:88-115` with `angular_chord` giving `<= 2.97°`); for Sweep we measured both a circular arc (`sweep_arc`) and a tangent S-curve of two opposing arcs (`sweep_s_curve`).
- Platform constants (`../mp/makepad`, read-only and not opened by file tool) enter through `crates/engine/src/sketch.rs:120-121` (`cad::Tolerance { min_segments: 72, ..Default::default() }`), `crates/engine/src/mesh_engine.rs:483`, `crates/engine/src/display.rs:15` (`CREASE_DEG = 30.0`), and `crates/engine/src/topology.rs:97` (`feature_edges(mesh, CREASE_DEG)`).
- Radii tested: `0.1, 1, 10, 100, 1000 mm` for every maker (`step_import_cone` uses the tracked fixture `cone-apex.step` at `r = 2 mm`; `step_import_cylinder` and `step_import_sphere_cut` scale `cylinder-seam.step` and `sphere-seam.step` across all 5 radii). Margins below are computed against `opt4_kink.diff`'s thresholds (`12.0°` closed, `9.0°` open) using scale-relative micro-chord thinning (`thin_rel_max_deg`); raw spikes are shown beside thinned values where they differ by `> 0.01°`.

| Maker | Rule (`file:line`) | Size-dependent? | Closed segs (`0.1..1000`) | Closed max° (`raw / thin`) | Margin vs `12.0°` | Open segs (`0.1..1000`) | Open max° (`raw / thin`) | Margin vs `9.0°` |
| --- | --- | --- | --- | ---: | ---: | --- | ---: | ---: |
| `sketch_circle_extrude` | `sketch.rs:120` `min_segments=72` (`Tolerance`) | yes (`r >= 100`) | `72/72/72/158/497` | `5.000` | `+7.000°` | `36/36/36/80/250` | `5.000` | `+4.000°` |
| `sketch_circle_cut` | `sketch.rs:120` `min_segments=72` (`Tolerance`) | yes (`r >= 100`) | `144/144/144/318/996` | `5.000` | `+7.000°` | `72/72/72/160/500` | `5.000` | `+4.000°` |
| `sketch_arc_extrude` | `sketch.rs:120` `min_segments=72` (`Tolerance`) | yes (`r >= 100`) | `-` | `-` | `-` | `36/36/36/79/249` | `5.000` | `+4.000°` |
| `sketch_arc_cut` | `sketch.rs:120` `min_segments=72` (`Tolerance`) | yes (`r >= 100`) | `-` | `-` | `-` | `72/72/72/159/499` | `45.181 / 5.000` | `+4.000°` |
| `sketch_slot_extrude` | `sketch.rs:120` `min_segments=72` (`Tolerance`) | yes (`r >= 100`) | `75/74/74/160/500` | `5.000` | `+7.000°` | `39/38/38/81/251` | `5.000` | `+4.000°` |
| `sketch_slot_cut` | `sketch.rs:120` `min_segments=72` (`Tolerance`) | yes (`r >= 100`) | `152/150/150/322/1002` | `5.000` | `+7.000°` | `78/76/76/162/502` | `5.000` | `+4.000°` |
| `revolve_axis` | `mesh_engine.rs:774` `Op::Revolve` (`tol min=72`) | yes (`r >= 100`) | `72/72/72/223/512` | `5.000` | `+7.000°` | `36/36/36/112/256` | `5.000` | `+4.000°` |
| `revolve_profile_arc` | `sketch.rs:120` + `Op::Revolve` | yes (`r >= 100`) | `-` | `-` | `-` | `37/36/36/79/249` | `5.000` | `+4.000°` |
| `sweep_arc` | `sketch.rs:453`, `sweep.rs:177` `tolerance().segments` | yes (`r >= 100`) | `74/74/74/160/500` | `5.000` | `+7.000°` | `19/19/19/41/126` | `5.000` | `+4.000°` |
| `sweep_s_curve` | `sketch.rs:453`, `sweep.rs:177` `tolerance().segments` | yes (`r >= 100`) | `-` | `-` | `-` | `38/38/38/82/252` | `5.000` | `+4.000°` |
| `loft_circles` | `sections.rs:249` + `sketch.rs:120` (`tol min=72`) | yes (`r >= 100`) | `72/72/72/278/882` | `5.000` | `+7.000°` | `36/36/36/140/442` | `5.000` | `+4.000°` |
| `hole_rim` | `mesh_engine.rs:23,863` `ROUND_SEGMENTS=72` | no (fixed 72) | `72/72/72/72/72` | `5.000` | `+7.000°` | `36/36/36/36/36` | `5.000` | `+4.000°` |
| `hole_countersink` | `mesh_engine.rs:23,863` `ROUND_SEGMENTS=72` | no (fixed 72) | `72/72/72/72/72` | `5.000` | `+7.000°` | `36/36/36/36/36` | `5.000` | `+4.000°` |
| `draft_round` | `mesh_engine.rs:753` `Op::Extrude` (`tol min=72`) | yes (`r >= 100`) | `72/72/72/158/497` | `5.000` | `+7.000°` | `36/36/36/80/250` | `5.000` | `+4.000°` |
| `shell_inside_cyl` | `mesh_engine.rs:23,726` `ROUND_SEGMENTS=72` + `shell.rs:344` | no (fixed 72) | `144/144/144/144/144` | `5.001` | `+6.999°` | `72/72/72/72/72` | `5.001` | `+3.999°` |
| `fillet_arc_on_flat` | `finish.rs:610` `tol.segments(r,sweep).max(4)` | yes (`r >= 100`) | `-` | `-` | `-` | `41/41/41/82/253` | `68.761 / 4.740` | `+4.260°` |
| `fillet_closed_rim` | `finish.rs:552` `cad::edge_tool` (`tol min=72`) | yes (`r >= 100`) | `145/72/72/72/72` | `5.001` | `+6.999°` | `-` | `-` | `-` |
| **`fillet_curved_transverse`** | `finish.rs:552,589` `cad::edge_tool` (enlarged arc) | yes (`r >= 100`) | `-` | `-` | `-` | `5/33/61/125/191` | **`13.771`** | **`-4.771°` FAIL** |
| `mirror_open_arc` | `mesh_engine.rs:726,938` `ROUND_SEGMENTS=72` | no (fixed 72) | `-` | `-` | `-` | `36/36/36/36/36` | `5.000` | `+4.000°` |
| `pattern_open_arc` | `mesh_engine.rs:726,955` `ROUND_SEGMENTS=72` | no (fixed 72) | `-` | `-` | `-` | `36/36/36/36/36` | `5.000` | `+4.000°` |
| `bool_cyl_cyl` | `mesh_engine.rs:23,726` `ROUND_SEGMENTS=72 x 72` | no (fixed 72) | `212/212/212/212/212` | `7.067` | `+4.933°` | `106/106/106/106/106` | `6.778` | `+2.222°` |
| `bool_cone_aslant` | `mesh_engine.rs:23,726` `ROUND_SEGMENTS=72` | no (fixed 72) | `144/144/144/144/144` | `6.821` | `+5.179°` | `72/72/72/72/72` | `6.791` | `+2.209°` |
| `bool_sphere_meridian` | `mesh_engine.rs:25,730` `CROSS_SEGMENTS=36` rings (`180°/36=5°`) | no (fixed 36 rings) | `72/72/72/72/72` | `5.000` | `+7.000°` | `36/36/36/36/36` | `5.000` | `+4.000°` |
| `bool_sphere_offcenter_x` | `mesh_engine.rs:23,25,730` `ROUND=72`, `rings=36` | no (fixed 72×36) | `208/208/208/208/208` | `5.237` (`1e-3: 6.132`) | `+6.763°` | `104/104/104/104/104` | `5.237` (`1e-3: 6.132`) | `+3.763°` |
| **`bool_torus_tube_plane`** | `mesh_engine.rs:25,738` `CROSS_SEGMENTS=36` (`360°/36=10°`) | no (fixed 36) | `36/36/36/36/36` | `10.000` | `+2.000°` | `18/18/18/18/18` | **`10.000`** | **`-1.000°` FAIL** |
| `step_import_cylinder` | `exact/import.rs:235`, `tess.rs:108` `CHORD=0.05` + `1.25°` edge cap | yes (`r = 1000 -> 512`) | `18*/128/128/128/512` | `2.966` | `+9.034°` | `18*/64/64/64/256` | `2.966` | `+6.034°` |
| `step_import_cone` | `exact/import.rs:235`, `tess.rs:108` `CHORD=0.05` + `1.25°` edge cap | yes (`r = 2`) | `128` | `2.966` | `+9.034°` | `64` | `2.966` | `+6.034°` |
| **`step_import_sphere_cut`** | `exact/import.rs:235`, `tess.rs:297-300` `CHORD=0.05` (no interior angle cap) | **yes** | `1*/30/49*/182*/445*` | **`21.598`** (`r=1`) | **`-9.598°` FAIL** | `1*/15/49/182/445` | **`21.598`** (`r=1`), **`10.269`** (`r=10`) | **`-12.598°` FAIL** |

*(`*` indicates the chain was already open/split by `feature_edges` before `opt4_kink.diff`: `step_import_cylinder r=0.1` splits into an 18-seg open arc; `step_import_sphere_cut r=0.1` is a 4-sided `90°` square so each chain is 1 segment; `step_import_sphere_cut r=10..1000` splits at the B-rep sphere seam vertex.)*

### From the other side: smallest flat-face corners that Stage 1's class must end

| Flat-face corner (from `stage1_chain.tsv` & replay) | Chain shape before split | Corner exterior turn | Margin above `9.0°` (open) / `12.0°` (closed) | Separation from worst failing curve |
| --- | --- | ---: | ---: | ---: |
| `poly_170` (`170°` polygon top rim) | open `Curve` | **`10.000°`** | `+1.000°` (above `9.0°`) | **`0.000°`** vs `bool_torus_tube_plane open` (`10.0°`); **`-11.598°`** vs `step_import_sphere_cut r=1` (`21.6°`) |
| `cut_split_15deg` (`165°` split ramp) | open `Curve` | **`15.000°`** | `+6.000°` (above `9.0°`) | **`-6.598°`** vs `step_import_sphere_cut r=1` (`21.6°`) |
| `prism_24` (`24`-gon rim) | closed `Circle` | **`15.000°`** | `+3.000°` (above `12.0°`) | **`-6.598°`** vs `step_import_sphere_cut closed r=1` (`21.6°`) |
| `poly_160` (`160°` polygon top rim) | open `Curve` | **`20.000°`** | `+11.000°` (above `9.0°`) | **`-1.598°`** vs `step_import_sphere_cut r=1` (`21.6°`) |
| Replay `corner_cut` after F1 + `item1` | open `Curve` | **`20.0° / 25.0°`** | `+11.0° / +16.0°` | overlaps `step_import_sphere_cut r=1` (`21.6°`) |
| `prism_16` (`16`-gon rim) | closed `Circle` | **`22.500°`** | `+10.500°` (above `12.0°`) | `+0.902°` |
| `loft_40x20_to_20x10` (`bot_then_side`) | open `Curve` | **`24.095°`** | `+15.095°` | `+2.497°` |
| `prism_12` (`12`-gon rim) | closed `Circle` | **`30.000°`** | `+18.000°` (above `12.0°`) | `+8.402°` |
| `wedge_30x20x20` (`leg_top_then_hyp_top`) | open `Curve` | **`33.690°`** | `+24.690°` | `+12.092°` |

### Why a pure angle pair cannot hold without maker changes or face/edge marks

- If the three failing makers are addressed directly — **(1)** bump `CROSS_SEGMENTS` from `36` to `72` for Torus (`mesh_engine.rs:25,738`, dropping torus tube turns from `10.0°` to `5.0°`), **(2)** treat `ROUND`-to-flat transitions on `fillet_curved_transverse` (`finish.rs:558`) with a mark or higher transition allowance, and **(3)** add `angular_chord` to `interior_points` (`vendor/csg_brep_model/src/tess.rs:297-300`, or tag imported curved faces) — then **every** curve maker in `stage2_turns.tsv` drops to **`<= 7.067°`** (margin `>= +1.933°` under `9.0°` and `>= +4.933°` under `12.0°`), with a clean `2.933°` gap below `poly_170`'s `10.000°` corner.
- Alternatively, marking smooth/curved faces (or flat-face polygon corners) directly in `TriMesh.tags` removes the angle threshold clash altogether and also handles flat corners flatter than `9°` (`> 171°`).

---

## 2. Full 562-row reach under `opt4_kink.diff` (`stage2_reach_opt4.tsv`)

Full 562-row table under `opt4_kink.diff` (558 tracked finish rows across 321 `.solid` files + 4 demo fixture rows across 3 files, `real 810.41s`, `user 718.60s`, `sys 4.52s`): [stage2_reach_opt4.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage2_reach_opt4.tsv), diffed against Stage 1 baseline [stage1_reach.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage1_reach.tsv) by [analyze_stage2_reach.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/probes/analyze_stage2_reach.py).

| Metric (across all 562 rows: 558 tracked + 4 demo fixtures) | Baseline (`6df5f7f8`) | Under `opt4_kink.diff` | Changed |
| --- | ---: | ---: | ---: |
| `same_chain` (446 tracked + 4 demo fixtures) | 450 | 450 | 0 |
| `more_than_picked` (16 `lever`/`link` on triangle stock) | 16 | 16 | 0 |
| `less_than_picked` (1 `corner-C5R3-chain-r2 #4`) | 1 | 1 | 0 |
| `src_tri_failed` | 85 | 85 | 0 |
| `pick_lost_failed` | 9 | 9 | 0 |
| `suppressed` | 1 | 1 | 0 |
| Rows whose `tri_chains`, `tri_len`, or `verdict` changed | — | — | **0** (`0` toward exact, `0` away, `0` other) |
| Rows whose `app_status` or `app_vol` changed | — | — | **0** |
| Rows whose `fc_status` or `fc_vol` changed | — | — | **0** |

The reach half of Part A's go-on rule **passes** cleanly (`0/562` regressions or unintended moves; `0` tracked parts and `0` demo fixtures change what they build). The STOP is triggered solely by the three curve makers in Section 1 (`bool_torus_tube_plane`, `fillet_curved_transverse`, `step_import_sphere_cut`).

---

## 3. Part B (commits, take-out, runs) and probes not run

- **Part B not run (stopped on Part A go-on rule):**
  - Branch `chainend1` was not created; `chamferabout1` remains at `6df5f7f8` with no commits added.
  - Kink-split commit, new engine tests, changelog entry, take-out run, whole `solid-engine` crate test, whole `solid-model` crate test, app `finish::` + seven source guards, and `tools/gate/volumes.sh` were not run because Part A stopped before Part B.
- **Makers not native to Solid sketches:** Sketch ellipse and sketch spline do not exist as sketch entities (`drawing.rs:12-16`, `sketch.rs:77-84`); `step_import_cone` was measured at its fixture radius `r = 2 mm` rather than `0.1..1000 mm`.

---

## 4. Repository state

### `git log --oneline 6df5f7f8..HEAD`

```text
(empty — still on chamferabout1 at 6df5f7f8)
```

### `git status --short`

```text
(empty)
```
