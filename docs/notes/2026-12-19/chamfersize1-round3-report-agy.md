# chamfersize1 round 3 (N-477): the agy engineer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

# chamfersize1, round 3 hand-back (decision N-477)

- **Branch / worktree:** `chamfersize1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
- **Base -> Head:** `1540feb7` -> `afb7e81a` (3 new commits; 10 commits ahead of `main`)
- **Start / end (`date`):** `Sat Dec 19 00:20:29 PST 2026` -> `Sat Dec 19 03:06:13 PST 2026`
- **Nothing under `vendor/csg_brep/` was modified. `ops::fillet` is untouched.**
- **All three stop conditions passed before any source was kept.**

---

## 1. The three measurement tables, rail matching, and chosen tolerance

All three tables are saved beside this report in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`:

- `round3_rails.tsv` (795 measured exact chamfer edges, 0 missing rails)
- `round3_lost.tsv` (20 refused edges — exclusively Review CB's wrong bodies; 0 tracked, 0 `volumes.txt`, 0 demo fixtures, 0 existing tests)
- `round3_about.tsv` (10 approximate builds: 3 cut cylinders, 3 cut spheres, 4 degree-17 aliased prisms)

### How pre-blend faces/edges are kept and how rails are found after `blend`

`blend` (`do_filleting` + `p5::stitch_and_orient`) rebuilds topology and does **not** preserve `FaceId`s (as already documented in `vendor/csg_brep_model/src/names.rs`). Therefore:

1. **Pre-blend snapshot (`tess::snapshot_chamfer_faces`):** After all selected edges pass the early dihedral-angle check (`tess::inspect_chamfer_edge`), every face of the pre-blend body is snapshotted into `ChamferOldFace { surface, uv_domain, outward, plane: Option<(Point3, Vec3)>, bbox_min, bbox_max }`, and each selected edge is snapshotted into `ChamferTarget { curve, interval, knots, f1_idx, f2_idx }`.
2. **Post-blend geometric classification (`tess::measure_chamfer_rails`):** For every face `f` of the post-blend body, an interior point `p_int` (`face_internal_point`, falling back to `uv_domain.mid()`) and outward unit normal `n_after` are tested against every pre-blend `ChamferOldFace` (`gap <= 1e-5 mm`, `n_old · n_after >= 0.99999`, and AABB padded by `2 * size + 1e-2 mm`). Faces matching no pre-blend face are classified as **new** (chamfer faces and corner patches); surviving faces retain the indices of matching pre-blend faces.
3. **Rail pairing & sampling (`tess::measure_one_rail`):** Every edge between a new face and a surviving face is collected on that new face. Each new face is paired with the `ChamferTarget` whose `f1_idx` and `f2_idx` both bound it, disambiguating multiple targets sharing the same face pair (e.g., two parallel straight edges where one plane cuts a cylinder wall) by mean midpoint distance to `t.curve`. Each rail edge is sampled at **33 points per knot span** of the rail curve plus the pre-chamfer edge's interior knots dropped onto the rail curve.
4. **Rail distance and midpoint straightness:** Each rail sample `p` is dropped onto the bounded pre-chamfer edge `(t.curve, t.interval)` to obtain `(tq, q_bounded, d_bounded)`. Where `tq` lands on an endpoint of `t.interval` (as happens legitimately when a mitered rail at an obtuse `120°`/`135°` corner or a concentric circular rail at a slit/keyway bore rim overhangs the pre-chamfer edge's vertex), `closest_on_extended_carrier` projects `p` analytically onto the infinite `Line` or full 360° circle (`Ellipse` with `radius_x == radius_y`), giving `q_use` and `d_use = |p - q_use|`. Then `mid = 0.5 * (p + q_use)` is dropped onto `old_face` to measure `max_mid_gap`. Across all 795 edges in `round3_rails.tsv`, every target matched both rails (`0` missing rails).

### Table 1 summary (`round3_rails.tsv`, 795 edges)

Populations measured:
- `facade_tests` (22 edges: `chamfer_size`, `corners`, `corpus`, `unmade_refused`)
- `engine_tests` (95 edges: `chamfer_size`, `slit_chamfers`, `finish`, `exact`, `enclosure`, `rib`, `by_hand`, `names`, `edge_members`, `copy_names`, `hole_profiles`, `sketch`, `step`, `step_import`)
- `volumes_txt` (23 edges across all 12 Chamfer files in `tools/gate/volumes.txt`)
- `demo_fixture` (3 edges across `demos/fixtures/*.solid` with a Chamfer)
- `tracked` (630 edges across the remaining tracked `.solid` files in `chamfer_files.txt`)
- `review_cb_facade` (15 edges: 3 cut cylinders, 2 cut spheres, torus h=5 × 2 edges, 30->10 square Loft, 4 bent Sweep cap edges, plain Sweep, 2 single-side bumped Lofts; note `sphere_h0` and `sphere_h10_t30` fail in the kernel's own `blend`)
- `review_cb_solid` (7 edges: `cyl10.solid`, `cyl-10.solid`, `cyl0.solid`, `high0.0005.solid`, `high0.001.solid`, `high0.003.solid`, `high0.01.solid`; `twist.solid` is already approximate upstream at Loft)

| Population | Edges | Max `\|d - Size\|` (mm) | Max `mid_gap` (mm) |
|---|---:|---:|---:|
| Right-by-hand (all tracked, `volumes.txt`, demos, facade/engine tests, `loft_30_10`, `sweep_plain`) | 775 | `7.635e-13` (`link-built.solid`) | `4.738e-12` (`link-built.solid`) |
| Wrong — `loft_one_0.01` (smallest wrong overall) | 1 | `3.701e-05` | `1.825e-05` |
| Wrong — `high0.0005.solid` (smallest `high*`) | 1 | `5.000e-05` | `2.023e-09` |
| Wrong — `loft_one_0.04` | 1 | `6.523e-05` | `1.847e-05` |
| Wrong — `high0.001` / `high0.003` / `high0.01.solid` | 3 | `1.000e-04` .. `1.000e-03` | `1.763e-09` .. `1.958e-09` |
| Wrong — `bent_sweep_cap` (4 edges) | 4 | `5.520e-05` .. `2.056e-02` | `2.251e-03` .. `2.632e-03` |
| Wrong — cut cylinders (`cyl-10`, `cyl0`, `cyl10`, facade + `.solid`) | 6 | `1.954e-01` .. `3.437e-01` | `3.015e-02` .. `3.436e-02` |
| Wrong — cut spheres (`sphere_hm10`, `sphere_h10`) | 2 | `1.954e-01` .. `3.437e-01` | `3.015e-02` .. `3.437e-02` |
| Wrong — cut torus (`torus_h5`, 2 edges) | 2 | `8.541e-01` | `1.023e-01` .. `1.024e-01` |

### Tolerance choice and gap

- **Largest right-by-hand error** (`max(|d - Size|, mid_gap)` across all 775 right-by-hand edges): **`4.738e-12 mm`**
- **Smallest wrong error overall** (`loft_one_0.01`): **`3.701e-05 mm`** (**`7.81 × 10^6×`** larger)
- **Smallest `high*` wrong error** (`high0.0005.solid`): **`5.000e-05 mm`** (**`1.06 × 10^7×`** larger)
- **Smallest cut-cylinder wrong error** (`cyl-10.solid`): **`1.954e-01 mm`** (**`4.12 × 10^10×`** larger)
- **Chosen tolerance:** **`CHAMFER_RAIL_TOL = 1e-6 mm`** (applied to both `|d - Size|` and `mid_gap`). It sits cleanly in the middle of the 7-decade gap: **`211,000×` above** the worst right-by-hand edge and **`37×`–`195,400×` below** every wrong edge.

### Table 2 summary (`round3_lost.tsv`)

At `CHAMFER_RAIL_TOL = 1e-6 mm`, **20 edges** stop being exact:
- **0** from `tools/gate/volumes.txt`
- **0** from `demos/fixtures/`
- **0** from the 235 tracked `.solid` files
- **0** from existing facade or engine test suites
- **20** exclusively from Review CB's wrong bodies: `cyl_h10`, `cyl_hm10`, `cyl_h0`, `sphere_h10`, `sphere_hm10`, `torus_h5` (×2), `bent_sweep_cap` (×4), `loft_one_0.04`, `loft_one_0.01`, `cyl10.solid`, `cyl-10.solid`, `cyl0.solid`, `high0.0005.solid`, `high0.001.solid`, `high0.003.solid`, `high0.01.solid`.

### Table 3 summary (`round3_about.tsv`)

Approximate (triangle) build on the refused bodies:

| Case | Hand Law-C V (mm³) | Mesh V (mm³) | Shown V ± doubt (mm³) | Written (step) | In doubt / step | Mesh rails (mm) |
|---|---:|---:|---:|---:|:---:|---|
| `cyl10.solid` (`120°`) | `40366.027248` | `40325.147196` | `40365.763 ± 2.437` | `40370` (`10`) | true / true | flat `2.000000`, cyl arc `1.973` |
| `cyl-10.solid` (`60°`) | `9758.456636` | `9738.336821` | `9763.195 ± 24.858` | `9800` (`100`) | true / true | flat `2.000000`, cyl arc `1.983` |
| `cyl0.solid` (`90°`) | `25051.541829` | `25021.035225` | `25060.098 ± 39.063` | `25100` (`100`) | true / true | flat `2.000000`, cyl arc `1.981` |
| `sphere_h=10` | `28081.047200` | `28002.315406` | `28079.135 ± 5.030` | `28100` (`100`) | true / true | (already approx at Boolean) |
| `sphere_h=-10` | `5060.578303` | `5041.301511` | `5061.686 ± 20.385` | `5100` (`100`) | true / true | (already approx at Boolean) |
| `sphere_h=0` | `16508.855205` | `16460.822399` | `16517.636 ± 56.814` | `17000` (`1000`) | true / true | (already approx at Boolean) |
| `high0.0005.solid` | `50944.000000` | `50944.000000` | `50944.000000 ± 1e-6` | `50944.000` (`0.001`) | true / true | `2.000000` / `2.000000` |
| `high0.001.solid` | `50944.000000` | `50944.000000` | `50944.000000 ± 1e-6` | `50944.000` (`0.001`) | true / true | `2.000000` / `2.000000` |
| `high0.003.solid` | `50944.000000` | `50944.000000` | `50944.000000 ± 1e-6` | `50944.000` (`0.001`) | true / true | `2.000000` / `2.000000` |
| `high0.01.solid` | `50944.000000` | `50944.000000` | `50944.000000 ± 1e-6` | `50944.000` (`0.001`) | true / true | `2.000000` / `2.000000` |

Every written "about" figure holds the hand Law-C figure within its own doubt/step, and the triangle route places both rails at Size (exact `2.000000` on flat faces; `1.973–1.983` on the 100-segment cylinder polygon, converging to `2.000`).

---

## 2. Commits on `chamfersize1`

Round 3 commits (on top of `1540feb7`):
- `7f331fac` **Exact chamfer: verify built rails stand at Size along straight faces (N-477)**
  - `vendor/csg_brep_model/src/tess.rs`: removed `collect_surface_knot_crossings`, `surface_uv_knots`, and `EdgeAngle::Unknown` (eliminating F3 and Law (c) up-front refusal); added early-exit `inspect_chamfer_edge` (17 samples on simple faces, edge-curve + trim-curve knot spans on others, stops at the first differing angle or convexity flip); added pre-blend geometric face snapshot (`snapshot_chamfer_faces`) and post-blend rail measurer (`measure_chamfer_rails` with 33 samples/span + old edge knots, analytical `Line`/`Circle` carrier extension at overhang endpoints, and midpoint face gap with early exit on curved faces).
  - `vendor/csg_brep_model/src/ops.rs`: added `ChamferAngleAcc` (early exit on spread `> 0.001°` or convexity flip), `CHAMFER_RAIL_TOL = 1e-6`, `verify_chamfer_rails`, and plain-words refusal sentences (`"an exact chamfer needs both faces to stay straight across the bevel"` when `mid_gap > 1e-6`; `"an exact chamfer could not keep the requested size along both faces"` when `|d - Size| > 1e-6` or a rail is missing).
- `01d6fdfd` **Add round 3 chamfer rail verification tests (N-477)**
  - `vendor/csg_brep_model/tests/chamfer_size.rs`: added cylinder rim dense rail check to `1e-6` alongside cone rims 3.1/3.2 (`cone_rims_put_both_rails_at_size_and_match_hand_volume`); `curved_across_bevel_cuts_are_refused_by_rail_measure` (3 cut cylinders, 2 cut spheres, torus h=5, bent Sweep cap); `unknown_piece_surface_is_not_refused_up_front` (`StepSurface` and `SrfInVolume`, verifying Law (c)'s up-front `VARYING_REFUSAL` is gone and `blend` itself is reached); `many_bump_sweep_exits_early_and_refuses` (Review CB's 1,041-station 64-bump Sweep).
  - `crates/engine/tests/chamfer_size.rs`: added `cut_cylinders_fall_back_to_mesh_with_curved_reason_and_doubt_holding_hand_figure` (`h = 10, -10, 0` against hand figures `40366.027248`, `9758.456636`, `25051.541829`); `high_degree_aliased_step_prisms_fall_back_to_mesh` (`high0.0005`, `high0.001`, `high0.003`, `high0.01` as Part 21 STEP texts); `returning_trim_extrusion_from_probe_a_is_not_exact` (Review CB's exact `SURFACE_OF_LINEAR_EXTRUSION` with tight knots `0.5..0.50008` intersected with the parabolic returning trim `u(t) = 0.5 + 0.4*(t - 1/32)^2, v(t) = t` as Part 21 STEP solids).
- `afb7e81a` **Update chamfer changelog for post-blend rail verification (N-477)**
  - `CHANGELOG.md`: updated the `chamfersize1` entry to state that exactness rests on measuring the built rails (`1e-6 mm` on rail distance and midpoint straightness), list curved-across-bevel and hidden-bump "about" fallbacks, allow for fit/kernel/triangle failures, and note writer normalisation on first save of hand-authored files.

Full `git log --oneline main..chamfersize1`:
```
afb7e81a Update chamfer changelog for post-blend rail verification (N-477)
01d6fdfd Add round 3 chamfer rail verification tests (N-477)
7f331fac Exact chamfer: verify built rails stand at Size along straight faces (N-477)
1540feb7 Update chamfer changelog for knot-span sampling and open-file behavior (N-465)
363f4209 Add round 2 chamfer tests for bumped sweeps, STEP fallback, and mixed convexity (N-465)
1e668d98 Exact chamfer: sample every knot span on non-simple faces (N-465)
e890483b Document exact chamfer size rule in changelog (N-445)
82b5e884 Add chamfer size and varying-angle fallback tables to engine tests (N-445)
f097d509 Add exact chamfer size tables to brep-model tests (N-445)
6b11972e Exact chamfer: scale radius by tan(a/2) on constant-angle edges (N-445)
```

All stage 2 and round 2 test assertions pass unchanged (none were removed; Round 2 had no shipped test holding Law (c)'s `EdgeAngle::Unknown` refusal or `collect_surface_knot_crossings`). Note on `unknown_piece_surface_is_not_refused_up_front`: `vendor/csg_brep`'s `fillet_solver` (`is_bspline_surface` / `test_analytic_surface`) itself rejects `StepSurface`, `CurveBoundedSurface`, and `SrfInVolume` inside `blend`, so the test verifies `ops::chamfer` no longer refuses them up front with `VARYING_REFUSAL` and reaches `blend` (and would verify rails if `blend` ever succeeds on them).

---

## 3. Take-outs (exact panic lines; tree restored to clean `git status --short` after each)

### Take-out 1: post-blend rail verification (`verify_chamfer_rails`) removed from `ops::chamfer`

- **Facade (`makepad-csg-brep-model --test chamfer_size`):** 9 passed, **1 failed**:
  - `curved_across_bevel_cuts_are_refused_by_rail_measure`:
    `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:685:18: cylinder cut h=10 must be refused by rail measure: ()`
- **Engine (`solid-engine --test chamfer_size`):** 6 passed, **3 failed**:
  - `cut_cylinders_fall_back_to_mesh_with_curved_reason_and_doubt_holding_hand_figure`:
    `panicked at crates/engine/tests/chamfer_size.rs:644:9: cyl h=10 (120 deg): cut cylinder chamfer must NOT be exact`
  - `high_degree_aliased_step_prisms_fall_back_to_mesh`:
    `panicked at crates/engine/tests/chamfer_size.rs:835:9: high0.0005: chamfer must NOT be exact`
  - `returning_trim_extrusion_from_probe_a_is_not_exact`:
    `panicked at crates/engine/tests/chamfer_size.rs:1174:13: probe (a) returning-trim chamfer must NOT be exact`

### Take-out 2: mixed-convexity flip check dropped from `ChamferAngleAcc::push`

- **Facade lib (`makepad-csg-brep-model --lib chamfer_verdict_tests`):** 1 passed, **1 failed**:
  - `ops::chamfer_verdict_tests::mixed_convexity_with_identical_angle_is_refused`:
    `panicked at vendor/csg_brep_model/src/ops.rs:1014:14: flipping from convex to concave must be refused even at equal bevel angle: 2.0`

---

## 4. Final verification runs on head `afb7e81a`

All run offline, release, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one heavy run at a time:

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size` | 0 | 10 | 0 | 0 | 14 |
| `cargo test --release --offline -p makepad-csg-brep-model --lib chamfer_verdict_tests` | 0 | 2 | 0 | 0 | 2 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 476 | 0 | 0 | 384 |
| 235-file tracked scan (`chamfersize1_spread_tracked`, `scan_all_tracked_chamfer_files`) -> `tracked_round3_final.tsv` | 0 | 1 | 0 | 0 | 326 |
| `tools/gate/volumes.sh` (`39 bodies compared, 0 not compared, all as recorded`; 303.5 s CPU) | 0 | 39 | 0 | 0 | 317 |
| `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` (includes 900 s idle test) | 0 | 58 | 0 | 10 | 2294 |

- **Tracked scan comparison:** `tracked_round3_final.tsv` is **byte-for-byte identical** (`cmp -s`, 61,698 bytes) to `tracked_round2_final.tsv`: 235 files, 249 Chamfer rows, 234 `exact_90_only` (max spread `1.563194019e-13°`), 0 `EXACT_NON90`, 0 `approximate`, 1 `suppressed`, 14 `failed/err`.

---

## 5. What was not run

- App crate (`-p solid`), app source guards, and `tools/gate/demos.sh` on the merged tree (the architect's, per brief).
- No `solid` application window was started.

---

## 6. `git status --short`

```
(empty)
```

