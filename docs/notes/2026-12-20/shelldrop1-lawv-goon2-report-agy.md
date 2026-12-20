# shelldrop1, the law V go-on after the architect's read: the engineer's report (agy, 06:14 to 07:45), 2026-12-20

Saved by the architect from the engineer's `report4.md`, whole and as written. Its logs and tables (`part4_*`) are in its session folder (`agy/shallowarc1/`).

---

# `shelldrop1`, Law V — architect read follow-up report (decisions N-085, N-587, N-608)

- **Start:** `Sun Dec 20 06:14:32 PST 2026`
- **End:** `Sun Dec 20 07:45:01 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`, branch `shelldrop1`
- **Head commit:** `8ae1e6ec` (one facade commit over `e55c29da`, touching only `vendor/csg_brep_model/src/ops/shell_check.rs`; nothing under `vendor/csg_brep`, `crates/`, `app/`, `docs/`, or `CHANGELOG.md`)
- **Real Shells changing route:** **None (0 cells lost).** Across `matrix60` (63/72 exact), `extra312` (288/312 exact), the 109 tracked Shells (109/109 identical; `shelled-fillet.solid` timed out at the 5 s first allowance inside `tracked_shells` under load and rebuilt `exact` byte-for-byte identical on `DisplayWorker` retry), and the 704-cell matrix (704/704 byte-for-byte identical), zero real Shells changed route or digits. `solid-model` whole crate and demo scripts are therefore not owed per N-608, and `CHANGELOG.md` stays unchanged.

---

## A. `rev_bound_against_cone`: refuse generator range outside curve knots (v2)

**Sentence beside the code** (`vendor/csg_brep_model/src/ops/shell_check.rs:881`–887, `939`):
> `/// Law V whole-face proof (surface of revolution against a cone): ... decomposing the 1D generator curve clipped strictly inside its knot range into Bezier segments ...`
> `// Refuse if the face's generator range is empty or leaves the curve's knot range (v2).`

**Real Shells checked:** On `history-plate.solid` (the only tracked Shell hitting `rev_bound_against_cone`), both revolved faces stay strictly inside their generator knots: `FaceId(13)` has `g=[0.0, 1.0], k=[0.0, 1.0]`, and `FaceId(30)` has `g=[0.390524292, 0.609475708], k=[0.390524292, 0.609475708]`. **0 real Shells changed route.**

**Diff** (from `8ae1e6ec`, `vendor/csg_brep_model/src/ops/shell_check.rs`):

```diff
@@ -906,25 +935,26 @@ fn rev_bound_against_cone(
         let k_all = nurb.knots();
         let k_lo = k_all[p];
         let k_hi = k_all[nurb.n() + 1];
-        let clip_to_dom = g1 > g0
-            && g0 >= k_lo - 1e-9 * (k_hi - k_lo).max(1.0)
-            && g1 <= k_hi + 1e-9 * (k_hi - k_lo).max(1.0);
+        let tol_g = 1e-9 * (k_hi - k_lo).max(1.0);
+        // Refuse if the face's generator range is empty or leaves the curve's knot range (v2).
+        if !(g1 > g0) || g0 < k_lo - tol_g || g1 > k_hi + tol_g {
+            return Ok(None);
+        }
         let rat = nurb.is_rational();
         let mut out = Vec::new();
         for seg in bez {
             let ks = seg.knots();
             let (ka, kb) = (ks[0], *ks.last().unwrap());
-            let (s0, s1) = if clip_to_dom {
-                if kb <= g0 + 1e-14 || ka >= g1 - 1e-14 {
-                    continue;
-                }
-                if !(kb > ka) {
-                    return Ok(None);
-                }
-                (((g0 - ka) / (kb - ka)).clamp(0.0, 1.0), ((g1 - ka) / (kb - ka)).clamp(0.0, 1.0))
-            } else {
-                (0.0, 1.0)
-            };
+            if kb <= g0 + 1e-14 || ka >= g1 - 1e-14 {
+                continue;
+            }
+            if !(kb > ka) {
+                return Ok(None);
+            }
+            let (s0, s1) = (
+                ((g0 - ka) / (kb - ka)).clamp(0.0, 1.0),
+                ((g1 - ka) / (kb - ka)).clamp(0.0, 1.0),
+            );
             if s1 <= s0 + 1e-14 {
                 continue;
             }
@@ -950,6 +980,9 @@ fn rev_bound_against_cone(
                 let Some(v) = clip_nurb_curve(nurb)? else { return Ok(None) };
                 v
             } else {
+                if !(g1 > g0) {
+                    return Ok(None);
+                }
                 vec![(vec![l.evaluate_point(g0), l.evaluate_point(g1)], vec![1.0, 1.0], false)]
             }
         }
```

---

## B. `rev_bound_against_cone`: axis-mismatch bound

**Sentence beside the code** (`vendor/csg_brep_model/src/ops/shell_check.rs:881`–887, `1072`–1075):
> `/// Law V whole-face proof (surface of revolution against a cone): when the revolution axis and cone axis differ by lateral shift shift_axis and angle ang_axis, revolving a generator point at height z and radius r moves against the cone by at most 2 * (shift_axis + (z_max + |slope| * r_max) * ang_axis); ...`
> `// Revolving a point at axial distance z and radius r about a shifted/tilted axis can move it by up to 2 * (shift_axis + z_max * ang_axis) radially and 2 * r_max * ang_axis axially (projected by |slope| into cone normal distance).`

**Diff** (from `8ae1e6ec`, `vendor/csg_brep_model/src/ops/shell_check.rs`):

```diff
@@ -853,9 +879,12 @@ fn nurb_bound_against_cylinder_with_depth(
 }
 
 /// Law V whole-face proof (surface of revolution against a cone): when the revolution axis
-/// coincides with the cone axis, decomposing the 1D generator curve into Bezier segments and
-/// checking every control point's radial-axial offset and meridian hodograph bounds distance
-/// and normal tilt over the whole revolved surface by the convex-hull property.
+/// and cone axis differ by lateral shift `shift_axis` and angle `ang_axis`, revolving a
+/// generator point at height `z` and radius `r` moves against the cone by at most
+/// `2 * (shift_axis + (z_max + |slope| * r_max) * ang_axis)`; decomposing the 1D generator
+/// curve clipped strictly inside its knot range into Bezier segments and checking every
+/// control point's radial-axial offset plus that axis-mismatch term and the 1D meridian
+/// hodograph bounds distance and normal tilt over the whole revolved surface by convex hull.
```

```diff
@@ -1010,6 +1043,7 @@ fn rev_bound_against_cone(
 
         let mut x_min = f64::INFINITY;
         let mut y_max = 0.0_f64;
+        let mut r_max = 0.0_f64;
         let mut e_max = 0.0_f64;
         let mut z_max = 0.0_f64;
         let mut p_scale = origin.length() + radius.abs() + wall.abs();
@@ -1024,6 +1058,7 @@ fn rev_bound_against_cone(
             p_scale = p_scale.max(p.length() + origin.length() + radius.abs() + (slope * z).abs() + wall.abs());
             x_min = x_min.min(x);
             y_max = y_max.max(y.abs());
+            r_max = r_max.max(x.hypot(y));
             z_max = z_max.max((p - r_origin).dot(axis).abs());
             let e = (x - (radius + slope * z)) / hyp + sign * wall;
             e_max = e_max.max(e.abs());
@@ -1034,7 +1069,10 @@ fn rev_bound_against_cone(
         if x_min <= DIST {
             return Ok(None);
         }
-        let axis_err = shift_axis + z_max * ang_axis;
+        // Revolving a point at axial distance `z` and radius `r` about a shifted/tilted axis
+        // can move it by up to `2 * (shift_axis + z_max * ang_axis)` radially and
+        // `2 * r_max * ang_axis` axially (projected by `|slope|` into cone normal distance).
+        let axis_err = 2.0 * (shift_axis + (z_max + slope.abs() * r_max) * ang_axis);
         let d_round = 128.0 * UNIT_ROUND * p_scale;
         let d_bound = e_max + (y_max * y_max) / (2.0 * x_min * hyp) + axis_err + d_round;
```

---

## C. Map equivalence and trim coverage: measurement, choice, and test

Measured across all **331** faces accepted by the bounded routes in `matrix60`, `extra312`, `tracked109`, and `50_shells` (`part4_itemc.tsv`, `part4_itemc_raw.log`):
- 7 × 7 grid at thirds and sevenths (`[1/7, 2/7, 1/3, 4/7, 2/3, 5/7, 6/7]`) inside `uv_domain`: largest `|surface.evaluate_point(uv) - nurb.eval(uv)|` (mm).
- 9 stations (`0/8 .. 8/8`) along every edge of the face, projected onto `surface` via `surface_closest_point`: largest relative excess outside `uv_domain`.

| Suite | Candidate kind | Parent kind | Faces | Cand max map diff (mm) | Cand max trim excess (rel) | Parent max map diff (mm) | Parent max trim excess (rel) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| `matrix60` | `BSpline` | `SurfOfExtrusion` | 19 | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `matrix60` | `Cone` | `SurfOfExtrusion` | 9 | `1.650891e-09` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `matrix60` | `SurfOfExtrusion` | `SurfOfExtrusion` | 38 | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `extra312` | `BSpline` | `SurfOfExtrusion` | 116 | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `extra312` | `Cone` | `SurfOfExtrusion` | 23 | `3.301786e-09` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `extra312` | `SurfOfExtrusion` | `SurfOfExtrusion` | 125 | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `tracked109` | `SurfOfRevolution` | `SurfOfRevolution` | 1 | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` | `0.000000e+00` |
| `50_shells` | — | — | 0 | — | — | — | — |

**Cause of the `Cone` difference (`1.651e-09` to `3.302e-09` mm):** `Surface::evaluate_point` (`vendor/csg_brep/src/surface/surface/p2.rs:1946`) evaluates `BSpline`, `SurfOfExtrusion`, and `SurfOfRevolution` directly through their NURB (`0.000e+00 mm`), whereas `Cone` overrides evaluation via `Cone::evaluate_point` (`vendor/csg_brep/src/surface/cone/p1.rs:1472`), converting `(u, v)` with `convert_uv_from_nurbs_to_step` and evaluating `origin + r * (cos θ, sin θ)` at `R ~ 10^7 mm` (`~3e-9 mm` cancellation). Every edge trim across all 331 faces stayed inside `uv_domain` with `0.000e+00` excess.

**Choice & cost:**
- `BSpline`, `SurfOfExtrusion`, `SurfOfRevolution`: exact `0.000e+00 mm` map match and `0.000e+00` trim excess; kept clipped to `uv_domain` and held by unit test `ops::shell_check::tests::law_v_nurb_map_and_trims_match_uv_domain_across_real_kinds` over real bodies across all four kinds (`<= 1e-9 mm` and `<= 1e-9` of box).
- `Cone`: bounded over its NURB's **whole knot box** `[u_lo, u_hi] × [v_lo, v_hi]` (a superset of any trimmed face on the cone, no clipping to `uv_domain`) with `eval_round = 16.0 * UNIT_ROUND * (|origin| + |base_radius|)` deducted from `budget_d` and added to `max_d` (`shell_check.rs:744`–792, `866`–873). **Cost: 0 cells lost** (`matrix60: 63/63 exact`, `extra312: 288/288 exact`).

---

## D. Generated Law V class table (all three references) and three take-outs

In `vendor/csg_brep_model/src/ops/shell_check.rs` (`build_parent_ref` also gained a cone-fit fallback for multi-span / higher-degree `SurfOfRevolution` parents, verified across the whole parent generator with `rev_bound_against_cone`, v3):

| Reference | Test | Bumped cells (all refused) | Controls (all accepted) | Parameters |
| --- | --- | ---: | ---: | --- |
| **Plane** (existing) | `law_v_refuses_review_cq_four_synthetic_bumps`, `law_v_generated_class_table_refuses_every_hidden_bump`, `law_v_refuses_degree_above_cap_and_depth_above_cap` | 148 + 2 caps | 7 | 4 CQ + 6 modes × 2 sides × deg `{3, 4, 5}` × heights `{2e-6, 1e-5, 1e-3, 0.08}` + deg 9 / depth 5 |
| **Cylinder** (new) | `law_v_cylinder_class_refuses_hidden_bumps` | **32** | **8** | 2 real `matrix60` Shells (`mid_40_1e-3`: `w=40, s=1e-3, R=2e5`; `shallowest_40_1e-5`: `w=40, s=1e-5, R=2e7`) × 2 sides (`candidate`, `parent`) × 2 degrees (`native_deg`, `elevated_deg` +1) × 4 heights (`2e-6, 1e-5, 1e-3, 0.08` mm) on hidden span `[0.10, 0.15]` |
| **Cone** (new) | `law_v_cone_class_refuses_hidden_bumps` | **8** | **2** | Surviving inside bevel of `shelldrop1` chamfered cylinder (`r=12, h=20, c=1.5, t=2.0`) × 2 sides (`candidate`, `parent`) × 4 heights (`2e-6, 1e-5, 1e-3, 0.08` mm) on hidden generator span `[0.10, 0.15]` |
| **Item A** (new) | `law_v_cone_refuses_face_range_past_generator_knots` | **1** | **1** | Surviving inside bevel cone with `uv_domain` expanded ±0.05 past its generator curve's knot bounds `[k_lo, k_hi]` |

Every bumped cylinder and cone cell asserts `face_classify_uv(peak_uv) == PointClassType::Face`, verifies `|measured_h - height| <= 1e-8`, and prints `measured={measured_h:e}` in its assertion message.

### Three take-outs (each run alone, restored immediately, `git status --short` empty after each)

| # | Fault restored | Command / Test | Exit | Exact panic line |
| --- | --- | --- | ---: | --- |
| 1 | Cylinder branch of `check_cylinder_bezier_patch` made to accept (`if !is_plane { return Some((0.0, 0.0, 1)); }`) | `ops::shell_check::tests::law_v_cylinder_class_refuses_hidden_bumps` | `101` | `cylinder bump mid_40_1e-3 candidate native_deg h=2e-6 (measured=1.999973855086084e-6) must be refused` (`shell_check.rs:3361:33`, 0.19 s) |
| 2 | `rev_bound_against_cone` made to accept (`return Ok(Some((0.0, 0.0)));`) | `ops::shell_check::tests::law_v_cone_class_refuses_hidden_bumps` | `101` | `cone bump candidate h=2e-6 (measured=1.9999999973227494e-6) must be refused` (`shell_check.rs:3566:25`, 0.46 s) |
| 3 | Item A refusal removed (restored `clip_to_dom` fallback to `(0.0, 1.0)` in `rev_bound_against_cone`) | `ops::shell_check::tests::law_v_cone_refuses_face_range_past_generator_knots` | `101` | `revolved face with uv_domain past generator knots must be refused (Item A, v2)` (`shell_check.rs:3602:13`, 0.21 s) |

---

## Final runs on `8ae1e6ec` (one at a time, release, offline, 4 threads)

| Run | Command | Exit | Passed | Failed | Ignored | Wall (s) | CPU (user + sys) | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1. Facade | `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` | `0` | `60` | `0` | `10` | `2386.45` | `5122.22 + 11.04` | `part4_run1_facade.log` |
| 2. Kernel | `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline --manifest-path .../brep_run/Cargo.toml --target-dir .../target_brep --no-fail-fast` | `0` | `2590` | `0` | `0` | `20.63` | `25.08 + 0.30` | `part4_run2_kernel.log` |
| 3. Engine | `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-engine --no-fail-fast` | `0` | `493` | `0` | `0` | `516.55` | `991.73 + 47.24` | `part4_run3_engine.log` |
| 4. Volumes | `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 tools/gate/volumes.sh` | `0` | `39/39` | `0` | `0` | `123.75` | `292.97 + 2.94` | `part4_run4_volumes.log` |

### Four tables + 50-Shell CPU + max split patches on `8ae1e6ec`

| Table / Metric | Baseline (`e55c29da`) | Final (`8ae1e6ec`) | Delta / Notes |
| --- | --- | --- | --- |
| `matrix60` (72 builds) | `63/72` exact | **`63/72` exact** | `0` lost (`part4_matrix60.log`) |
| `extra312` (312 builds) | `288/312` exact | **`288/312` exact** | `0` lost (`part4_extra312.log`) |
| `tracked109` (109 Shells) | `109` rows | **`109/109` identical** | 108/109 byte-for-byte identical in single-allowance `tracked_shells` (`part4_tracked109.tsv`); `docs/notes/2026-12-05/review-w-work/parts/shelled-fillet.solid` hit the 5 s first allowance under load (`the exact build timed out`) and rebuilt `exact 2337.569250766 / 4679.327291710 / 2337.569250765818 / 0.001` byte-for-byte identical via `DisplayWorker` retry (`check_one_solid`) |
| `704` cells (`class_matrix`) | `704` rows | **`704/704` byte-for-byte identical** | `diff -q part2_704_lawv.tsv part4_704.tsv` exited `0` (`part4_704.tsv`) |
| **50-Shell CPU** (`drop_bench`, 3 batches median, user + sys) | `9.48 s` (`12.69 s` on `cbfc0379`, `11.90 s` on `4e4d8471`) | **`9.99 s`** (`9.95+0.04=9.99`, `9.61+0.03=9.64`, `9.98+0.03=10.01`; wall `10.89`, `9.77`, `10.14`) | `part4_50shell_cpu.txt` |
| **Most patches any one face was cut into** | `1` (600 calls), `0` on `50_shells` | **`1`** (`matrix60`: 126 calls, max 1; `extra312`: 474 calls, max 1; `50_shells`: 0 calls, max 0) | Every real `nurb_bound_against_cylinder` call proved at `depth = 0` (`part4_leaves_{matrix,extra,50}.log`) |

---

## Checks not run

- `solid-model` whole crate and demo scripts: omitted per N-608 ("Not yours this time: the model's whole crate and the demos"), and no real Shell changed route.
- No app window was started in this round.
- `CHANGELOG.md`: unchanged (all sentences of `e55c29da` remain true).

## Git state

```
$ git log --oneline cbfc0379..HEAD
8ae1e6ec shell_check: tighten cone bounds, bound Cone over full knot box, add Law V tests (N-608)
e55c29da changelog: plain-words entry for shallowarc1 after Law V (N-587)
f81a1a47 shell_check: replace sampled fallback with whole-face Law V Bernstein bounds (N-587)

$ git status --short
(empty)
```
