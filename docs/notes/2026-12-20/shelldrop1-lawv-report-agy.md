# Report 3: `shallowarc1` round 3 (Law V) and `shelldrop1` commit round (N-567, N-587)

- **Branch / worktree:** `shelldrop1` at `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` (base `4e4d8471`, final HEAD `e55c29da`)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/`
- **Times (`date`):**
  - `shelldrop1` commit round started: `Sat Dec 19 16:40:00 PST 2026` (paused 16:46, resumed 17:12, paused 20:33 at `cbfc0379`)
  - Law V round (N-587) started: `Sat Dec 19 23:56:51 PST 2026` (resumed after 00:33 permission refusal at `Sun Dec 20 00:40:34 PST 2026`)
  - Completed: `Sun Dec 20 03:49:41 PST 2026`
- **Stops:** None (all go-on rules held; zero right rows regressed, zero cells lost under Law V, all 7 final suite runs green on `e55c29da`).
- **Permission refusal noted:** At `00:33` PST, an unsandboxed multi-line command (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4\ncargo test --release --offline -p makepad-csg-brep-model --lib ops::shell_check -- --nocapture`) was denied by permission mode. Noted in `progress.md`; thereafter ran sandboxed first (`BypassSandbox: false`) and used plain single-line `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo ...` invocations (retried with `BypassSandbox: true` only when the sandbox blocked `../mp/makepad` or worktree `.git`).

---

## Part 1: A Shell with no opening (measurement only, nothing changed)

Saved in `part1_closed_shell.tsv` (probe `probe/src/bin/closed_shell.rs`, 1 thread). Tested the 10 × 10 × 10 prism of the kernel test (`prism10`, one vertical edge bevelled `c`) and the 80 × 60 × 40 block of the `shelldrop1` class (`edge`, one top edge chamfered `c`), wall `t = 2`, `c/t ∈ {0.6, 0.75, 0.9}` (`c ∈ {1.2, 1.5, 1.8}`), closed hollow (`open = []`), through both facade `ops::shell(&mut k, &stock, 2.0, &[])` and engine `MeshEngine::new().build(&solid)`, on `4e4d8471` and `cbfc0379`.

Hand formulas (closed hollow, `b = c - t(2 - √2) > 0`, dropped-bevel corner wall `(2t - c)/√2`):
- `prism10`: $V_{\text{hand}} = (100 - \frac{1}{2}c^2)\cdot 10 - (36 - \frac{1}{2}b^2)\cdot 6$; dropped $V_{\text{drop}} = (100 - \frac{1}{2}c^2)\cdot 10 - 216$.
- `edge`: $V_{\text{hand}} = (4800 - \frac{1}{2}c^2)\cdot 40 - (4256 - \frac{1}{2}b^2)\cdot 36$; dropped $V_{\text{drop}} = (4800 - \frac{1}{2}c^2)\cdot 40 - 153216$.

| Rev | Stock | c/t | Hand vol (mm³) | Dropped vol / wall | Facade `ops::shell(&[])` | Engine `MeshEngine::build` (route, vol, shown, min wall, reason) |
| --- | --- | ---: | ---: | --- | --- | --- |
| `4e4d8471` | `prism10` | 0.60 | 776.802424 | 776.800 / 1.980 | **ok**, 776.800000, wall 1.979899 | **exact**, 776.800000, `776.8`, wall 1.979899 |
| `4e4d8471` | `prism10` | 0.75 | 773.073593 | 772.750 / 1.768 | **ok**, 772.750000, wall 1.767767 | **exact**, 772.750000, `772.75`, wall 1.767767 |
| `4e4d8471` | `prism10` | 0.90 | 768.984762 | 767.800 / 1.556 | **refused**: `a wall of 2 mm is thicker than the part allows at [8.0 8.0 8.0]: its inside faces would cross there` | **triangles**, 768.984762, `768.985`, wall 2.000000, same reason |
| `4e4d8471` | `edge` | 0.60 | 38755.214546 | 38755.200 / 1.980 | **ok**, 38755.200000, wall 1.979899 | **exact**, 38755.200000, `38755.2`, wall 1.979899 |
| `4e4d8471` | `edge` | 0.75 | 38740.941559 | 38739.000 / 1.768 | **ok**, 38739.000000, wall 1.767767 | **exact**, 38739.000000, `38739`, wall 1.767767 |
| `4e4d8471` | `edge` | 0.90 | 38726.308572 | 38719.200 / 1.556 | **refused**: `a wall of 2 mm is thicker than the part allows at [38.0 28.0 -18.0]: its inside faces would cross there` | **triangles**, 38726.308572, `about 39000` (err 64.8), wall 2.000000, same reason |
| `cbfc0379` | `prism10` | 0.60 | 776.802424 | 776.800 / 1.980 | **refused**: `the shell wall measures 1.991 mm at [8.0 8.0 8.0], thinner than 2 mm` | **triangles**, 776.802424, `776.802`, wall 2.000000, `the shell wall measures 1.999474 mm at [8.0 8.0 2.0], thinner than 2 mm` |
| `cbfc0379` | `prism10` | 0.75 | 773.073593 | 772.750 / 1.768 | **refused**: `the shell wall measures 1.895 mm at [8.0 7.8 2.3], thinner than 2 mm` | **triangles**, 773.073593, `773.074`, wall 2.000000, `the shell wall measures 1.895 mm at [8.0 7.8 2.3], thinner than 2 mm` |
| `cbfc0379` | `prism10` | 0.90 | 768.984762 | 767.800 / 1.556 | **refused**: `a wall of 2 mm is thicker than the part allows at [8.0 8.0 8.0]: its inside faces would cross there` | **triangles**, 768.984762, `768.985`, wall 2.000000, same reason |
| `cbfc0379` | `edge` | 0.60 | 38755.214546 | 38755.200 / 1.980 | **refused**: `the shell wall measures 1.999043 mm at [38.0 28.0 -1.8], thinner than 2 mm` | **triangles**, 38755.214546, `about 38800` (err 28.8), wall 2.000000, `the shell wall measures 1.999569 mm at [38.0 28.0 -18.0], thinner than 2 mm` |
| `cbfc0379` | `edge` | 0.75 | 38740.941559 | 38739.000 / 1.768 | **refused**: `the shell wall measures 1.995 mm at [37.7 28.0 -18.0], thinner than 2 mm` | **triangles**, 38740.941559, `about 38700` (err 45.0), wall 2.000000, `the shell wall measures 1.989 mm at [37.7 28.0 -1.8], thinner than 2 mm` |
| `cbfc0379` | `edge` | 0.90 | 38726.308572 | 38719.200 / 1.556 | **refused**: `a wall of 2 mm is thicker than the part allows at [38.0 28.0 -18.0]: its inside faces would cross there` | **triangles**, 38726.308572, `about 39000` (err 64.8), wall 2.000000, same reason |

**Findings:**
- On `4e4d8471`, `c/t = 0.6` and `0.75` published **exact and thin** (4 of 6 cells); `c/t = 0.9` had corner wall `1.556 < 2 - 0.400001` and was already caught by `crossing()`.
- On `cbfc0379`, **0 of 6** closed hollows are published exact and thin: F (`wall_too_thin`) refuses all four `c/t = 0.6, 0.75` cells with the measured thin wall, and the engine builds all 6 via triangles at the true hand volume and full `2.000000 mm` wall.
- **Why K's selection is limited to Shells with an opening:** `OffsetExecutive::do_solid_offset` (`vendor/csg_brep/src/offset/offset_executive/p2.rs:564`) is shared by both `offset_brep` (general negative solid offset) and `shell_brep` (via `run_shell_offset`), and both construct the executive with `OffsetOperation::SolidOffset`. Inside `do_solid_offset`, `!self.shell_faces().is_empty()` is the only state that separates a Shell call from a plain inward `offset_brep` call, so guarding `cavity_regions` on `self.inset() && !self.shell_faces().is_empty()` matched N-567 ("when the offset is an inset with shell faces") without altering plain `offset_brep`. Closed hollows pass `faces = &[]`, skip K, and are caught by F so they never come out exact and thin. Nothing was changed for Part 1.

---

## Part 2: Review CQ of `shallowarc1`, and Law V (N-587)

### Item 1 — What the fallback accepts today (measured on `cbfc0379` before Law V)

Saved in `part2_fallback_kinds.tsv` (331 fallback-accepted faces across `matrix60` [72 builds, 63 exact], `extra312` [312 builds, 288 exact], and `tracked109` [108 non-suppressed Shells, 108 exact]; 321 in exact builds and 10 outer faces in refused `extra312` builds).

| Count | Suite | Role | Candidate surface | Cand deg `(p,q)` | Cand spans | Cand rational | Parent surface | Parent deg `(p,q)` | Parent spans | Parent rational |
| ---: | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 83 | `extra312` | inner | `BSpline` | (2, 1) | 1×1 | true (vary) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 72 (62 ex / 10 ref) | `extra312` | outer | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false |
| 48 | `extra312` | inner | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false |
| 23 | `extra312` | inner | `Cone` | (2, 1) | 1×1 | true (vary) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 20 | `matrix60` | inner | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 11 | `extra312` | inner | `BSpline` | (3, 3) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 10 | `matrix60` | inner | `BSpline` | (2, 1) | 1×1 | true (vary) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 9 | `matrix60` | inner | `BSpline` | (3, 3) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 9 | `matrix60` | inner | `Cone` | (2, 1) | 1×1 | true (vary) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 8 | `extra312` | inner | `BSpline` | (2, 1) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false |
| 8 | `extra312` | inner | `BSpline` | (2, 1) | 1×1 | true (const w) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 6 | `extra312` | inner | `BSpline` | (3, 3) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false |
| 6 | `matrix60` | inner | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false |
| 6 | `matrix60` | inner | `SurfOfExtrusion(BSpline)` | (3, 1) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 6 | `matrix60` | outer | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | false |
| 5 | `extra312` | inner | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) | `SurfOfExtrusion(BSpline)` | (2, 1) | 1×1 | true (vary) |
| 1 | `tracked109` | inner | `SurfOfRevolution` | (2, 3) | 4×1 | true (vary) | `SurfOfRevolution` | (2, 1) | 4×1 | true (vary) |

The 1 tracked face is `demos/fixtures/history-plate.solid:13` `FaceId(30)` (the surviving inside bevel cone kept by K) matched against parent `FaceId(13)` (a `SurfOfRevolution` with linear generator recognized as an analytic `Cone`). Every one of the 330 shallow-arc faces has `1×1` Bezier span of degree ≤ (3, 3) against a `SurfOfExtrusion(BSpline)` `deg=(2, 1)` `1×1` parent.

---

### Item 2 — The Law V repair (`f81a1a47`) and architect's read details

The polynomial arithmetic (`Bern2`, `VecBern2`, `bern1_*`, `binom`, `MAX_BERN_DEG`, and unit tests) is split into `vendor/csg_brep_model/src/ops/bernstein.rs` (477 lines, loaded via `#[path = "bernstein.rs"] mod bernstein;` inside `shell_check.rs`); `verify`, `ParentRef`, `RefSurface`, and the whole-face proofs live in `vendor/csg_brep_model/src/ops/shell_check.rs`. Both files are committed together as a single `vendor/` commit `f81a1a47`. `wall_too_thin` (F) is unchanged (v4).

#### Whole-face bounds by accepted surface kind (sentence beside the code + proof argument)

1. **Plane (`RefSurface::Plane` — any NURB-backed candidate `BSpline`, `SurfOfExtrusion`, `SurfOfRevolution`, or analytic `Plane`, and any spline parent per v3):**
   - *Sentence beside `check_cylinder_bezier_patch` (`shell_check.rs:467`–474):* On every Bezier patch covering the face's UV domain, the algebraic signed-distance numerator `Q = R · n0` and the normal-orthogonality numerators `T_s · n0`, `T_t · n0` are exact Bernstein polynomials whose outward-rounded convex hull and Euclidean Lagrange norm bound distance and normal tilt over the whole patch, tightened only by exact de Casteljau subdivision when evaluated points already pass; reaching `max_depth` without a hull proof refuses the face (v2).
   - *Why it encloses the whole face (not stations):* `decompose_srf` splits the NURB into exact Bezier patches on every knot span, clipped via exact de Casteljau blossoming to the face's UV domain (refusing if `uv_domain` leaves the NURB's knot bounds). Because all weights `w_{i,j} > 0` and Bernstein basis functions are non-negative and sum to 1, `|R(s,t) · n0| ≤ max_{i,j} |Q_{i,j}|` everywhere on `[0, 1]^2`, so `|d(s,t)| ≤ max|Q| / w_min`. For the normal, Lagrange's identity gives `||(T_s × T_t) × n0|| = ||(T_s · n0) T_t - (T_t · n0) T_s||`, bounded by the Euclidean quadratic form `sqrt((A_s,max T_t,max)^2 + (A_t,max T_s,max)^2 + 2 A_s,max A_t,max |T_s · T_t|_max) / (J_min V_min)` where `J_min` and signed orientation `(T_s × T_t) · (orient · n0) > 0` are lower-bounded over `[0, 1]^2` from the convex hulls of `T_s, T_t`. A hidden bump in any span (like Review CQ's `[0.10, 0.15]`) is its own Bezier patch whose control coefficients immediately exceed `DIST` and is refused. For a spline parent (v3), `build_parent_ref` runs the exact same whole-face proof on the parent first, storing `(dist_bound, ang_bound)` and subtracting them from the candidate's budgets by the metric triangle inequality.

2. **Circular cylinder (`RefSurface::Cylinder` — `SurfOfExtrusion`, `BSpline`, `Cone` cylinder, rational or parabolic):**
   - *Sentence beside `check_cylinder_bezier_patch` (`shell_check.rs:467`–474):* Same function with `kappa_w = kappa / (1 - kappa * wall)`, `m_w = mid - wall * n0`, cancellation-free algebraic residual `Q = W*(R_perp · n0) + (kappa_w / 2) * ||R_perp||^2` of exact degree `(2p, 2q)`, and unnormalized normal polynomial `V = W * n0 + kappa_w * R_perp` of degree `(p, q)`.
   - *Why it encloses the whole face:* In midpoint-curvature coordinates (which avoid forming centers at `R = 200,000 mm`), the exact signed distance from `x` to the offset cylinder is `2 g / (1 + sqrt(1 + 2 kappa_w g))` where `g = Q / W^2`. Both `Q` and the orthogonality numerators `T_s · V`, `T_t · V` are exact bivariate Bernstein polynomials whose convex hulls bound `|g|` and `||n_S × n_C||` everywhere on `[0, 1]^2`. Both the parent (`SurfOfExtrusion` verified at `wall = 0` against its exact 3-point circumcircle cylinder, yielding `(p_dist, p_ang)`) and the candidate (verified against the remaining budget `DIST - p_dist` and `ANGLE - p_ang - kw * p_ang / (1 - kw)`) are bounded across their whole UV domains (v3).

3. **Surface of revolution against a cone (`RefSurface::Cone` — `SurfOfRevolution` or `Cone`):**
   - *Sentence beside `rev_bound_against_cone` (`shell_check.rs:855`–859):* When the revolution axis coincides with the cone axis, decomposing the 1D generator curve into Bezier segments and checking every control point's radial-axial offset and meridian hodograph bounds distance and normal tilt over the whole revolved surface by the convex-hull property.
   - *Why it encloses the whole face:* By rotational symmetry about the shared axis, every point on the revolved surface has the radial distance `r(v) = sqrt(x(v)^2 + y(v)^2) ∈ [x(v), x(v) + y(v)^2 / (2 x_min)]` of its 1D meridian generator curve `gamma(v)` (clipped to the face's generator UV extent). Both meridian offset error `e(v)` and out-of-plane drift `y(v)` are linear in `gamma`, so their convex hulls bound `|d_cone + sign * wall|` everywhere; the exact 1D hodograph `T = W H' - W' H` bounds the meridian normal tilt everywhere; and if the parent itself is a `SurfOfRevolution` (as in `history-plate.solid`), `build_parent_ref` applies the same 1D proof to the parent's generator first (v3).

4. **All other kinds, degrees, or unproved subdivisions (v2):** Any other surface kind (e.g. freeform multi-span spline parent, `OffsetSurface`, `CurveBounded`, `Step`, `SrfInVolume`), any NURB with `p == 0 || q == 0 || p > MAX_BERN_DEG || q > MAX_BERN_DEG`, any face whose `uv_domain` leaves its NURB's knot bounds, or any patch that reaches `depth >= max_depth` without a convex-hull proof returns `None` and is refused with `main`'s sentence (`the exact kernel could not verify a normal offset of ... on every shell face`). No code path accepts on evaluated stations alone: stations at `{0, 0.5, 1}^2` are used **only** as an early-refusal witness before subdividing.

#### Every constant and refusal line

| Constant | Value | Location | Reason |
| --- | --- | --- | --- |
| `DIST` | `1e-6` mm | `shell_check.rs:28` | Existing exact offset position tolerance (unchanged). |
| `ANGLE` | `1e-10` rad | `shell_check.rs:29` | Existing exact offset normal-angle tolerance (unchanged). |
| `MAX_BERN_DEG` | `8` | `bernstein.rs:10` | Normal-orthogonality products reach degree `3 * MAX_BERN_DEG = 24`; `C(24, 12) = 2,704,156 < 2^53`, keeping every binomial coefficient exact in IEEE `f64`. Refusal lines: `shell_check.rs:745` (`if p == 0 || q == 0 || p > MAX_BERN_DEG || q > MAX_BERN_DEG { return Ok(None); }`) and `shell_check.rs:898` (`if p == 0 || p > MAX_BERN_DEG { return Ok(None); }`). |
| `MAX_SUBDIV_DEPTH` | `4` | `shell_check.rs:331` | Caps exact 2×2 de Casteljau refinement at `4^4 = 256` sub-patches per Bezier span (`O(4^-4) = 1/256` hull tightening) to bound worst-case CPU. Refusal line: `shell_check.rs:645` (`if depth >= max_depth { return None; }`). |
| `UNIT_ROUND` | `0.5 * f64::EPSILON` (`2^-53 ≈ 1.11e-16`) | `shell_check.rs:335` | IEEE-754 binary64 unit roundoff for outward rounding of all Bernstein sums/products. |
| `ROUND_OPS` | `256.0` | `shell_check.rs:340` | Conservative op-count bound per output coefficient across `Bern2::mul` (`<= 81` terms for deg ≤ 8), clipping, dot products, and up to 4 de Casteljau splits. |

#### Floating-point rounding margin

Every upper bound is padded outward and every denominator lower bound is shrunk inward by `UNIT_ROUND`:
- In `check_cylinder_bezier_patch` (`shell_check.rs:495, 514, 519–520, 529, 577, 581, 588–600`):
  - `w_min_safe = w_min * (1 - 64 u)`
  - `q_round = 256 u * (w_max * pt_scale + r_max)` (plane) or `256 u * (w_max * (w_max * pt_scale + r_max) + 0.5 |kappa_w| r_max^2)` (cylinder), where `pt_scale = max ||P_ij|| + ||m_w||` accounts for subtraction cancellation in `pt - m_w`
  - `d_bound = (2 g_bound / (1 + sqrt(1 - 2 |kappa_w| g_bound))) * (1 + 16 u)`
  - `j_min = j_mid_len - delta_j - 64 u * ts_max * tt_max`, `v_min = w_min_safe * sqrt(disc_lo) * (1 - 64 u)`
  - `as_max = a_s.max_abs() + 256 u * ts_max * v_max`, `at_max = a_t.max_abs() + 256 u * tt_max * v_max`, `dot_st = (t_s · t_t).max_abs() + 256 u * ts_max * tt_max`
  - `ang_bound = (num / (j_min * v_min)) * (1 + 16 u)`
  - At `w = 200 mm`, `q_round ≈ 1.1e-11 mm` (vs `DIST = 1e-6 mm`) and angle margin `≈ 3e-14 rad` (vs `ANGLE = 1e-10 rad`): covers every rounding bit at the tolerance edge without losing any valid cell.
- In `rev_bound_against_cone` (`shell_check.rs:1038, 1068, 1072`):
  - `d_round = 128 u * p_scale` added to `d_bound`, `t_min -= 64 u * t_max`, and `a_round = 128 u * (t_max / t_min + 1)` added to `a_bound`.

---

### Item 3 — Generated Law V class table (real bodies through `verify`, in `shell_check.rs`)

| Test / Group | Cells | Description | Result on `f81a1a47` |
| --- | ---: | --- | --- |
| `law_v_refuses_review_cq_four_synthetic_bumps` | 4 | Review CQ's 4 cases by name: `cq_case1_floor_bump_at_corner_span` (vol 5632.073728), `cq_case2_floor_bump_with_through_bore` (vol 5781.299379), `cq_case3_ridge_across_floor_with_bowed_edges` (vol 5634.764800), `cq_case4_bump_on_parent_underside_flat_candidate` (vol 5632.0, wall 1.92 mm) | **4/4 refused** with `could not verify a normal offset of 2 mm` |
| `law_v_generated_class_table_refuses_every_hidden_bump` (bumped) | 144 | Generated from lists: 6 modes (`whole_u_span`, `whole_v_span`, `whole_corner`, `bore_corner`, `ridge_u_bowed_edges`, `ridge_v_bowed_edges`) × 2 sides (`candidate`, `parent`) × 3 degrees (`3, 4, 5`) × 4 heights (`2e-6, 1e-5, 1e-3, 0.08` mm), every bump peak verified `PointClassType::Face` at exact `height` | **144/144 refused** |
| `law_v_generated_class_table_refuses_every_hidden_bump` (flat controls) | 6 | Unbumped (`height = 0`) 3-span B-splines: 3 degrees (`3, 4, 5`) × 2 sides (`candidate`, `parent`) | **6/6 accepted** |
| `law_v_refuses_degree_above_cap_and_depth_above_cap` (degree cap) | 2 | Identical geometric floor `z(s) = -3 + 6e-8 * 4s(1-s)` on 3000×3000×10 box (`max dz = 6e-8 > 1e-8`, `max slope = 8.01e-11 < 1e-10`), exact-degree-elevated to `u_degree = 8` vs `u_degree = 9` | **deg 8 accepted**, **deg 9 refused (v2)** |
| `law_v_refuses_degree_above_cap_and_depth_above_cap` (depth cap) | 2 | Cubic wave `z(s) = -3 + 0.998e-10 * L * (0.75s + 0.75s^2 - 0.75s^3)` on 1000×1000×10 box (peak slope `0.998e-10 < ANGLE` at non-dyadic `s = 1/3`, `max dz = 7.45e-8 < DIST`): `verify()` at `MAX_SUBDIV_DEPTH = 4` vs `nurb_bound_against_cylinder_with_depth(..., 5)` | **depth 4 refused (v2)**, **depth 5 proven** |
| `bernstein::tests::*` | 3 | Exact `binom` up to `C(24,12)`, `Bern2` mul/deriv/split/clip, `bern1_*` helpers | **3/3 passed** |

---

### Item 4 — What is kept, CPU, and split-patch counts

| Suite | Baseline (`cbfc0379` / Review CQ) | After Law V (`f81a1a47`) | Lost | Notes |
| --- | --- | --- | ---: | --- |
| `matrix60` (72 builds) | 63 exact (60 new) | **63 exact (60 new)** | **0** | `part2_matrix_final.log`; max split patches per face: **1** (126 calls) |
| `extra312` (312 builds) | 288 exact (192 new) | **288 exact (192 new)** | **0** | `part2_extra_final.log`; max split patches per face: **1** (474 calls) |
| `tracked109` (109 Shells) | 109 rows (`history-plate.solid` exact 20034.231 / 20737.472) | **109/109 identical** (`shelled-fillet.solid` also finished exact 2337.569251) | **0** | `part2_tracked_lawv.tsv`; 1 fallback face (`history-plate.solid:13`, 1 generator segment) |
| `shallowarc1` 704 cells | 704 rows (`stage3_704_base.tsv`) | **704/704 byte-for-byte identical** | **0** | `part2_704_lawv.tsv` (`diff` empty) |
| **50-Shell CPU** (`drop_bench`, 3 batches median, user + sys) | `12.69 s` on `cbfc0379` (`11.90 s` on `4e4d8471`) | **`9.48 s`** (`9.41+0.07`, `9.57+0.06`, `9.26+0.07`) | — | **0** fallback calls, **0** split patches |
| **64-gon refusal CPU** (10 calls to `verify`, 66 parents × 132 rotated/translated faces) | `59.44 ms/refusal` on `4e4d8471` (`5.80 ms` on `main`, 10.2×) | **`7.015 ms/refusal`** (`0.070147 s` / 10 calls) | — | **8.5× faster** than `4e4d8471` (`1.2×` `main`); midpoint early-reject avoids NURB decomposition on misses |
| **Most patches any one face was split into** | — | **`1`** across all 60 + 312 + 109 + 50 real Shells | — | All 600 real `nurb_bound_against_cylinder` calls proved at `depth = 0` (`1` patch, zero subdivisions) |

---

### Item 5 — Law V take-out (panic lines)

Restoring `cbfc0379`'s `face_samples` + `matches_parent_sampled` inside `verify()` while keeping the three Law V tests (`part2_takeout.log`, `exit = 101`, `0 passed; 3 failed`):
- `law_v_refuses_review_cq_four_synthetic_bumps`:
  `cq_case1_floor_bump_at_corner_span (vol=5632.073728, dz=0.07999999999999963): Law V must refuse hidden bump`
- `law_v_generated_class_table_refuses_every_hidden_bump`:
  `cell whole_u_span side=candidate deg=3 height=2e-6 (vol=5632.000009, dz=2.0000000011677344e-6) must be refused`
- `law_v_refuses_degree_above_cap_and_depth_above_cap`:
  `assertion left == right failed: degree-9 floor: expected ok=false, got None`

Tree restored immediately (`git status --short` empty).

---

## What `shelldrop1`'s commit round owed (N-567)

### Item 0 — `stage2_accepted_faces.tsv` vs `report2.md`

Verified directly from committed `face_samples` and `matches_parent_sampled` inside `shell_check::verify` (`item0_raw.log`, `stage2_accepted_faces_v2.tsv`):
- **66 faces** across the 60 cells, matching the 16:23 `stage2_accepted_faces.tsv` identically on all 66 rows.
- **`max_dn` = `4.972e-10 mm`** (`20, 1e-5, out, shell_1open, FaceId(9)`).
- **`max_ang` = `3.757e-11 rad`** (`20, 1e-5, out, shell_3open, FaceId(12)` = **37.6%** of `ANGLE = 1e-10 rad`).
- **Faces above `0.5 * ANGLE` (`5e-11 rad`):** **0** of 66.
- **Cause of mismatch:** An earlier run of `accepted_faces.rs` used `Kernel::new(&KernelOptions::default())` without `UpstreamFixes::all()` (producing `9.975e-11 rad`); when fixed to `ops::new_kernel()` at 16:23, `stage2_accepted_faces.tsv` updated to `3.757e-11 rad`, while 64 stale rows remained in `report2.md`.

### F(1) and F(3) measurements (on `4e4d8471` + K)

- **F(1) (K alone + existing fallback, zero cone special cases):** All **144 / 144** exact-off dropped-bevel rows (`131 new` + `13 for_command`) and both `history-plate.solid` states (`20034.231 / 20737.472` and `19688.656 / 20354.197`) came back **`exact, right`** with 0 thin/missing (`f1_k_alone.tsv`). Across all `2,582` exact-touching rows (`k_alone_exact.tsv`): `1,419` `exact, right` and `21` `exact, off` (thin, `boss/cone/cyl/rev t=0.5, 1.0`). All 21 were caught by F(2) (`wall_too_thin`) and returned to `triangles, right`.
- **F(3) (`ops.rs:845` `crossing()`):** Across all `1,163` non-exact rows in `kf_exact.tsv`, `crossing()` fired only **2 times** (at `t = 0.5`), and on both rows `shell_check::verify` also refused (`the inward offset does not reach the selected shell opening`). Thus `crossing()` decides **0** rows of the class independently once F(2) is in.

### `shelldrop1` four pre-commit measurement tables (K `ad86991e` + F `75e44560` vs `4e4d8471`)

1. **Class table (`stage3_class.tsv`, 5,712 rows):**
   - `right -> off`: **0**
   - `right -> refused`: **0**
   - `right` with digits changed: **212**
   - `off -> right`: **148** (`144` `exact, off` dropped bevels + `4` `triangles, off`)
   - `off -> refused`: **0**
   - `off` still `off`: **19** (all `triangles, off`; **0** `exact, off`, **0** exact thin)
   - `refused -> right`: **30**
2. **Tracked 109 Shells (`stage3_tracked_base.tsv` vs `stage3_tracked_after.tsv`):** Only `demos/fixtures/history-plate.solid` changed (`20030.879242908 / 20749.700067937` → `20034.230804637 / 20737.471600758`); all other 108 identical.
3. **704 `shallowarc1` cells (`stage3_704_base.tsv` vs `stage3_704_after.tsv`):** `704 / 704` identical.
4. **50-Shell CPU (`drop_bench`, 3-batch median user + sys):** baseline `11.9027 s` (`12.1541, 11.9027, 11.2578`) → K+F `12.6866 s` (`12.7833, 12.6866, 11.8419`), ratio `1.0659` (`+6.59%`, within 10%).
5. **`demos/v0.16.sh` STL allowance check (line 127):** Exported STL volume at Union 1 `X = -8` measured `19689.233641 mm³` (`+0.578 mm³` vs hand `19688.656`, well inside allowance `1`).

### `shelldrop1` take-outs (on `cbfc0379`)

- **K taken out:**
  - Kernel test `inset_shell_keeps_surviving_bevel_instead_of_excess_pocket`: **FAILED** (`exit = 101`, `volume 700.75 differs from hand figure 701.181458`).
  - Engine test `history_plate_keeps_inside_bevel_and_full_wall`: **FAILED** (`exit = 101`, `expected exact, got Some("the shell wall measures 1.989 mm at [15.4 27.7 -2.9], thinner than 2 mm")`).
- **F(2) taken out:**
  - Facade test `wall_check_refuses_dropped_inside_bevel_and_accepts_full_wall`: **FAILED** (`exit = 101`, `dropped inside bevel (wall 1.768 mm < 2 mm) must be refused`).
  - Engine test `thin_kernel_shells_are_refused_and_never_published_as_exact`: **FAILED** (`exit = 101`, `boss t=1 r=0.8 n=1` published exact `30758.972`).

---

## Commits on `shelldrop1` (`4e4d8471..HEAD`)

1. **`ad86991e`** (kernel K) — `offset: keep only cavity regions whose boundary stays at wall distance from stock (N-552, N-567)`
   - `vendor/csg_brep/src/offset/offset_executive/p2.rs` (+210 −1)
2. **`75e44560`** (facade F) — `shell_check: measure inside shell wall distance against non-opening stock trims (N-552, N-567)`
   - `vendor/csg_brep_model/src/ops/shell_check.rs` (+191 −5)
3. **`cbfc0379`** (engine tests, demo, changelog) — `tests, demo, changelog: verify surviving inside bevels and full shell wall (N-552, N-567)`
   - `crates/engine/tests/shelldrop.rs` (+647), `demos/v0.16.sh` (+3 −3), `CHANGELOG.md` (+8 −5)
4. **`f81a1a47`** (facade Law V) — `shell_check: replace sampled fallback with whole-face Law V Bernstein bounds (N-587)`
   - `vendor/csg_brep_model/src/ops/bernstein.rs` (+477), `vendor/csg_brep_model/src/ops/shell_check.rs` (+1662 −156)
5. **`e55c29da`** (changelog) — `changelog: plain-words entry for shallowarc1 after Law V (N-587)`
   - `CHANGELOG.md` (+11 −11)

### `git diff --stat cbfc0379 HEAD`

```text
 CHANGELOG.md                                 |   22 +-
 vendor/csg_brep_model/src/ops/bernstein.rs   |  477 +++++++
 vendor/csg_brep_model/src/ops/shell_check.rs | 1818 +++++++++++++++++++++++---
 3 files changed, 2150 insertions(+), 167 deletions(-)
```

---

## Final runs on `e55c29da` (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time)

| # | Suite | Exit | Passed | Failed | Ignored | Wall (s) | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | Kernel whole crate (`brep_run/Cargo.toml --no-fail-fast`) | 0 | 2590 | 0 | 0 | 42 | Includes `inset_shell_keeps_surviving_bevel_instead_of_excess_pocket` |
| 2 | Facade whole crate (`-p makepad-csg-brep-model --no-fail-fast`) | 0 | 56 | 0 | 10 | 2575 | 14 binaries (includes 900s idle test by design, 3 `bernstein` + 3 `law_v_*` tests) |
| 3 | Engine whole crate (`-p solid-engine --no-fail-fast`) | 0 | 493 | 0 | 0 | 760 | 50 binaries (includes `shelldrop.rs`, `shallowarc1.rs`) |
| 4 | Seven app source guards (`-p solid -- tests::seam:: ...`) | 0 | 44 | 0 | 0 | 88 | All 7 guard modules green |
| 5 | Volume gate (`tools/gate/volumes.sh`) | 0 | 39 | 0 | 0 | 88 | 39/39 all as recorded (242.5s CPU); **0 lines of `tools/gate/volumes.txt` changed** |
| 6 | Release build + 8 Shell demos (`v0.4, v0.6, v0.9, v0.14, v0.16, v0.21, v0.23, v0.28`) | 0 | 8 | 0 | 0 | 245 | `demos: 8 passed, 0 did not` (every demo window closed cleanly by demo script) |
| 7 | Model whole crate (`-p solid-model --no-fail-fast`) | 0 | 919 | 0 | 4 | 6010 | 102 binaries; `exact_profiles` passed on first run without timeout |

---

## Probes not run

- Non-Shell demos outside the 8 Shell demos (`v0.4, v0.6, v0.9, v0.14, v0.16, v0.21, v0.23, v0.28`) and the full `solid` app test crate outside the seven guards (not requested; no files under `app/` or `crates/viewport/` were modified).
- Direct `cargo test --manifest-path vendor/csg_brep/Cargo.toml` fails in a git worktree due to Cargo workspace walk-up; ran the exact same kernel crate via `brep_run/Cargo.toml` (all 2,590 tests).
- No manual hidden app windows were started beyond the 8 Shell demos run via `tools/gate/demos.sh`.

---

## Git state (`e55c29da`)

### `git log --oneline main..HEAD`

```text
e55c29da (HEAD -> shelldrop1) changelog: plain-words entry for shallowarc1 after Law V (N-587)
f81a1a47 shell_check: replace sampled fallback with whole-face Law V Bernstein bounds (N-587)
cbfc0379 tests, demo, changelog: verify surviving inside bevels and full shell wall (N-552, N-567)
75e44560 shell_check: measure inside shell wall distance against non-opening stock trims (N-552, N-567)
ad86991e offset: keep only cavity regions whose boundary stays at wall distance from stock (N-552, N-567)
4e4d8471 (trial/shallowarc1-main) Trial: main (3965e2f1) with shallowarc1 (40348f97); CHANGELOG resolved by hand, gated
40348f97 (shallowarc1) changelog: record shallowarc1 exact Shell check repair and what stays open (N-523)
0d048d2e tests: exact Shell replay and chord/bow table on shallow arcs (N-523)
5264d3bd shell_check: measure face offset directly when carrier refit fails or drifts (N-523)
```

### `git status --short`

```text
(empty)
```
