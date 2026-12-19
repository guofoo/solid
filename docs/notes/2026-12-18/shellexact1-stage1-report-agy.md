# shellexact1, stage 1: the agy engineer's measurement (2026-12-18, 16:28 to 16:57)

The engineer's report (`report.md` in its folder), kept as it came; its tables, its hand sum and its probes are in `shellexact1-stage1-evidence/` beside this note. No source changed, no commit.

---

# `shellexact1`, stage 1 measurement report

- **Date / time (from `date`)**: started `Fri Dec 18 16:28:06 PST 2026`, finished `Fri Dec 18 16:57:21 PST 2026`.
- **Worktree / branch**: `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` on `shellexact1` (no source changed, no commits, `vendor/` untouched).
- **Report folder**: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/`
  - Tables beside this report: `faces.tsv`, `accuracy.tsv`, `loft_shells_reach.tsv`, `volumes_reach.tsv`.
  - Archived probes & scripts: `analytic.py`, `probes/shellexact1_probe.rs`, `probes/shellexact1_uv_probe.rs`, `probes/shellexact1_reach.rs`, `probes/shellexact1_volumes_probe.rs`.

## Summary of the root cause

The `-0.0013958 mm³` volume shortfall (and `+0.0003672 mm²` area excess) on the exact Shell of the double-size flat Loft is **not an integrator accuracy failure** — raising `volume_area` / `brep_volume_centroid` accuracy from `1e-9` to `1e-12` leaves the volume at `40096.756137806 mm³` (still `-0.0013958 mm³` low) while increasing CPU cost 3.5× (and `1e-13` fails with `SM_ERR 1001` because `1e-13 < EFF_ZERO` clamps to `EFF_ZERO_SQ = 1e-24`).

Instead, the error is baked into the **2D UV trim curves (`edgeuse.uv_trim_curve`)** of the four slanted inner corner edges on the four inner wall faces:

1. The Loft's four tapered side walls are created as planar bilinear B-spline surfaces `BSpline(p=1, q=1, n=1, m=1)` (not `SurfaceKind::Plane`).
2. When `shell_brep_simple` offsets those walls inward by 4 mm, `copy_and_add_analytics` (`vendor/csg_brep/src/nurbs/b_spline_surface/p2.rs:382-425`) recognises each wall as a `Plane` (`Plane::is_nurb_surface_plane`), but `analytic_or_exact_copy` (WR-450, `analytic_copy_keeps_parameterization`) **rejects** `Plane` because a `Plane`'s rectangular UV grid differs from the trapezoid's converging bilinear UV grid. The four inner walls therefore stay `BSpline(1,1)`.
3. Intersecting two adjacent inner `BSpline(1,1)` walls marches their intersection at `approx_tol_3d = 1e-5 mm`. The resulting **3D edge curves** lie on the exact straight line to `<= 3.19e-14 mm`, and all 8 inner vertices lie on the exact mitred corners to `<= 1.87e-14 mm`. However, in `(u, v)` parameter space of a tapered bilinear patch, a straight 3D line that does not follow a constant-`v` ruling is a **rational hyperbola** $v(u) = v_{\text{mid}} \pm \frac{1}{2}(1 - c / X_{\text{out}}(u))$. Its fitted **non-rational cubic B-spline UV trim** (`deg=3`, 16 knots) is exact at every knot (`<= 1.9e-14 mm`), and on every span bows **strictly outward** (`+2.1e-7` to `+3.093e-6 mm`) because the hyperbola's 4th derivative has the same negative sign on every span of both sides of all four inner walls.
4. `brep_volume` and `brep_area` integrate over `edgeuse.uv_trim_curve`, so the 8 outward-bowed UV strips add coherently: `+3.6718e-4 mm²` of extra inner-wall area and `-1.3958e-3 mm³` of extra cavity volume subtracted from the solid. `tess::tessellate` samples the exact 3D edge curves instead, so it recovers the true analytical solid (`40096.757533628 mm³`, `20765.722767547 mm²`).
5. The engine's error bound (`crates/engine/src/digits.rs`) misses this completely: `tess::face_kind` (`vendor/csg_brep_model/src/tess.rs:757-776`) promotes planar `BSpline(1,1)` to `("plane", Some(normal))`, and `query::edges` (`vendor/csg_brep_model/src/query.rs:245`) classifies the 3D-straight `BSpline(deg=3)` edges as `"line"`. Both `integrated_area()` and `fitted_trims()` therefore compute `0`, leaving `volume_error = 1.3441e-9 mm³` (pure rounding) — **1.04 million times smaller** than the actual `-1.3958e-3 mm³` discrepancy.

---

## 1. Reproduction

**Part definition** (from `docs/notes/2026-12-16/review-bu-evidence/parts/Double.solid.unchecked`):
- **Sketch 1** on `Plane::Xz` at `y = 0`: centered rectangle `32 × 16 mm` (`x ∈ [-16, 16]`, `z ∈ [-8, 8]`).
- **Sketch 2** on `Plane::Xz` at `y = 80`: centered rectangle `60 × 30 mm` (`x ∈ [-30, 30]`, `z ∈ [-15, 15]`).
- **Loft 1**: straight two-section Loft through `[Sketch 1, Sketch 2]`.
- **Shell 1**: inward Shell on `Loft 1`, `thickness = 4.0 mm`, 1 opening on the top face (`point = [6, 80, 4]`, `normal = [0, 1, 0]`).

**Probe** (`probes/shellexact1_probe.rs`, run via `cargo test --release --offline -p solid-engine --test shellexact1_probe -- --nocapture`):

| Measure | Engine / Kernel value | Engine allowance (`digits.rs`) | Window step (`shown_step`) | Window text (`app/src/mass_properties.rs:48-60`, `app/src/fields.rs:6`) |
| --- | ---: | ---: | ---: | --- |
| Exact flag | `true` | — | — | no `"about"` prefix |
| Volume | `40096.756137811200 mm³` | `1.344099105288701e-9 mm³` | `0.001 mm³` | `40096.756 mm3` |
| Area | `20765.723134724863 mm²` | `2.076572313472487e-5 mm²` | `0.001 mm²` | `20765.723 mm2` |
| Centre | `(-3.4682e-8, 43.728719051, -7.3076e-9) mm` | `6.999472271191313e-12 mm` | `0.001 mm` | `(0, 43.729, 0)` |
| Bounds | `[-30, 0, -15]` to `[30, 80.00000000000003, 15]` | — | `0.001 mm` | `60 x 80 x 30 mm` |
| Engine display mesh (7,264 tris, `chord=0.02`) | `40096.757533628661 mm³`, `20765.722767547610 mm²` | — | — | — |

The direct kernel build (`ops::loft` + `ops::shell` with `ops::new_kernel()`) gives the identical numbers bit-for-bit (`volume = 40096.756137811200460`, `area = 20765.723134724863485`).

---

## 2. Independent verification of the hand figure and tessellation convergence

### Is the exact Shell's inner wall the surface assumed by the reviewer's sum?

**Yes.** Direct inspection of the kernel's B-rep (`probes/shellexact1_uv_probe.rs`) confirms:
- All 4 inner wall surfaces (`FaceId` 7, 8, 9, 11) are planar to `<= 2.665e-15 mm` (`is_planar(k, 1e-9)`), with outward normals matching the exact inward-offset wall normals `(±1, a, 0)/√(1+a²)` and `(0, b, ±1)/√(1+b²)` where `a = 14/80 = 0.175` and `b = 7/80 = 0.0875`.
- The inner floor (`FaceId` 10) is an exact `Plane` at `y = 4.0 mm`.
- All 8 inner corners (at `y = 4` and `y = 80`) lie on the exact mitred plane intersections `x = ±(16 + a y - 4√(1+a²))`, `z = ±(8 + b y - 4√(1+b²))` to `<= 1.865e-14 mm`.
- All 4 slanted inner corner 3D edge curves (`EdgeId` 16, 18, 19, 21) lie on those straight lines to `<= 3.189e-14 mm`.

### Independent analytical derivation (`analytic.py`)

With $X_0 = 16$, $X_1 = 30$, $Z_0 = 8$, $Z_1 = 15$, $H = 80$, $t = 4$, $a = 7/40 = 0.175$, $b = 7/80 = 0.0875$, $s_a = \sqrt{1+a^2} = 1.015197025212348$, $s_b = \sqrt{1+b^2} = 1.003820825645693$:
- **Method A (closed-form polynomial integration, independent of Simpson's rule)**:
  $$V(x_0, z_0; y_1, y_2) = 4\int_{y_1}^{y_2}(x_0 + a y)(z_0 + b y)\,dy = 4\left[x_0 z_0(y_2 - y_1) + \frac{x_0 b + z_0 a}{2}(y_2^2 - y_1^2) + \frac{a b}{3}(y_2^3 - y_1^3)\right]$$
  - $V_{\text{outer}} = V(16, 8; 0, 80) = 87253.333333333328\text{ mm}^3$
  - $V_{\text{inner}} = V(16 - 4 s_a, 8 - 4 s_b; 4, 80) = 47156.575799705352\text{ mm}^3$
  - **$V_{\text{shell}} = V_{\text{outer}} - V_{\text{inner}} = 40096.757533627977\text{ mm}^3$** (matches the reviewer's `40096.757533628`).
- **Method B (face-by-face Divergence Theorem $\sum_F \iint_F z\, n_z\, dA$ and exact trapezoid areas across all 11 faces)**:
  - Only the 4 Z-facing walls have $n_z \ne 0$: $2 \times (+43626.666666666664) + 2 \times (-23578.287899852676) = \mathbf{40096.757533627977\text{ mm}^3}$.
  - Total surface area of all 11 faces: **$A_{\text{total}} = 20765.722767547344\text{ mm}^2$**.

### Kernel tessellation convergence (`tess::tessellate` on direct kernel B-rep)

| Tessellation `chord` (mm) | Triangles | Signed tri volume $\sum \frac{a\cdot(b\times c)}{6}$ (mm³) | $\sum \iint_T (z-z_0)n_z\,dA$ (mm³) | Tri area (mm²) | Tess CPU (ms) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `0.02000` (engine display) | 7,264 | `40096.757533628661` | — | `20765.722767547610` | — |
| `0.02000` (direct `tess`) | 14,112 | `40096.757533628937` | `40096.757533627868` | `20765.722767547206` | 95.368 |
| `0.00500` | 56,184 | `40096.757533627664` | `40096.757533627373` | `20765.722767547755` | 626.666 |
| `0.00100` | 265,072 | `40096.757533624805` | `40096.757533628370` | `20765.722767547250` | 3722.560 |
| `0.00020` | 1,842,936 | `40096.757533618438` | `40096.757533628617` | `20765.722767546111` | 28379.695 |
| **Analytical exact** | — | **`40096.757533627977`** | **`40096.757533627977`** | **`20765.722767547344`** | — |

### Verdict on which figure is the body's

**`40096.757533627977 mm³` (area `20765.722767547344 mm²`) is the true measure of the 3D solid.** Every face surface lies on its exact offset plane to `<= 2.67e-15 mm`, every 3D edge curve lies on the exact intersection line to `<= 3.19e-14 mm`, and every tessellation from `chord = 0.02` down to `0.0002` (1.84M triangles) agrees with the closed-form figure to `12+` significant digits (`< 1e-8 mm³`). The kernel's `40096.7561378112 mm³` (window `40096.756`, `1.534` last digits low) and `20765.723134724863 mm²` (`+3.67e-4 mm²` high, `17.7×` over `area_error`) are artefacts of integrating the non-watertight 2D UV trim loops, which extend up to `3.093e-6 mm` past the 3D corner edges on all four inner walls.

---

## 3. Where the difference arises

### Face-by-face breakdown (full table in `faces.tsv`)

All integrals are taken about the bounding-box midpoint `(0, 40, 0)` (so `origin_z = 0`), matching `brep_volume` (`vendor/csg_brep/src/mass/integrator/properties.rs:736`).

| `FaceId` | Role | Kernel `SurfaceKind` | `tess::face_kind` | Trim curves | Kernel area `@1e-9` (mm²) | Analytic area (mm²) | Area diff (mm²) | Kernel `vol_z` `@1e-9` (mm³) | Analytic `vol_z` (mm³) | `vol_z` diff (mm³) |
| ---: | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | outer −X | `BSpline(1,1)` | `plane` | 4× `deg=1` | `1867.962526390720` | `1867.962526390720` | `0.000e0` | `0.000000000000` | `0.000000000000` | `0.000e0` |
| 1 | outer +Z | `BSpline(1,1)` | `plane` | 4× `deg=1` | `3694.060638376149` | `3694.060638376149` | `0.000e0` | `+43626.666666666664` | `+43626.666666666664` | `0.000e0` |
| 2 | outer +X | `BSpline(1,1)` | `plane` | 4× `deg=1` | `1867.962526390720` | `1867.962526390720` | `0.000e0` | `0.000000000000` | `0.000000000000` | `0.000e0` |
| 3 | outer −Z | `BSpline(1,1)` | `plane` | 4× `deg=1` | `3694.060638376149` | `3694.060638376149` | `0.000e0` | `+43626.666666666657` | `+43626.666666666664` | `-7.28e-12` |
| 4 | outer bottom | `Plane` | `plane` | 4× `deg=1` | `512.000000000000` | `512.000000000000` | `0.000e0` | `0.000000000000` | `0.000000000000` | `0.000e0` |
| 5 | top rim | `Plane` | `plane` | 8× `deg=1` | `660.260423734227` | `660.260423734226` | `+6.82e-13` | `0.000000000000` | `0.000000000000` | `0.000e0` |
| **7** | **inner −X** | **`BSpline(1,1)`** | `plane` | 2× `deg=1`, **2× `deg=3` (k=16)** | `1181.970573299047` | `1181.970483988472` | **`+8.931e-5`** | `0.000000000000` | `0.000000000000` | `0.000e0` |
| **8** | **inner −Z** | **`BSpline(1,1)`** | `plane` | 2× `deg=1`, **2× `deg=3` (k=16)** | `2943.162805813038` | `2943.162717428333` | **`+8.838e-5`** | `-23578.288570227083` | `-23578.287899852676` | **`-6.704e-4`** |
| **9** | **inner +X** | **`BSpline(1,1)`** | `plane` | 2× `deg=1`, **2× `deg=3` (k=16)** | `1181.970579221631` | `1181.970483988472` | **`+9.523e-5`** | `0.000000000000` | `0.000000000000` | `0.000e0` |
| 10 | inner bottom | `Plane` | `plane` | 4× `deg=1` | `219.149611445770` | `219.149611445771` | `-4.55e-13` | `0.000000000000` | `0.000000000000` | `0.000e0` |
| **11** | **inner +Z** | **`BSpline(1,1)`** | `plane` | 2× `deg=1`, **2× `deg=3` (k=16)** | `2943.162811677415` | `2943.162717428333` | **`+9.425e-5`** | `-23578.288625295027` | `-23578.287899852676` | **`-7.254e-4`** |
| **SUM** | all 11 | — | — | — | `20765.723134724863` | `20765.722767547344` | **`+3.672e-4`** | `40096.756137811200` | `40096.757533627977` | **`-1.396e-3`** |

All 7 other faces match the analytical formula to `<= 7.3e-12`. **100% of the `+3.6718e-4 mm²` area excess comes from the 4 inner walls (`FaceId` 7, 8, 9, 11), and 100% of the `-1.3958e-3 mm³` volume deficit comes from the 2 Z-facing inner walls (`FaceId` 8 and 11).** (The slight asymmetry between `FaceId` 7/8 and `FaceId` 9/11 comes from `EdgeId` 21 having a slightly different knot spacing and max bow `2.53e-6 mm` vs `3.06–3.09e-6 mm` on `EdgeId` 16, 18, 19, which also produces the nonzero `centre.x = -3.47e-8 mm` and `centre.z = -7.31e-9 mm`.)

### Proof that the UV trim curves themselves carry the entire discrepancy

Evaluating each of the four inner walls' `S(uv_trim(t))` densely (4,000 samples per trim curve, independent of `OdeIntegrator`, in `probes/shellexact1_uv_probe.rs`):
- On `FaceId` 8 (`inner -Z`): `trim[1]` (`len = 77.441 mm`) has `dev_from_chord ∈ [-2.65e-12, +3.059e-6] mm`, `strip_area = +4.41924e-5 mm²`; `trim[3]` has `dev_from_chord ∈ [-2.63e-12, +3.059e-6] mm`, `strip_area = +4.41924e-5 mm²`. Total `S(uv_trim)` loop minus 4-corner trapezoid: `dArea = +8.83846e-5 mm²` (kernel: `+8.83847e-5`), `dVol_z = -6.70376e-4 mm³` (kernel: `-6.70374e-4`).
- On `FaceId` 11 (`inner +Z`): `trim[1]` (`EdgeId` 21) has `max = +2.535e-6 mm`, `strip_area = +5.00567e-5 mm²`; `trim[3]` (`EdgeId` 18) has `max = +3.059e-6 mm`, `strip_area = +4.41924e-5 mm²`. Total `S(uv_trim)` loop minus 4-corner trapezoid: `dArea = +9.42488e-5 mm²` (kernel: `+9.42491e-5`), `dVol_z = -7.25446e-4 mm³` (kernel: `-7.25442e-4`).
- Sampling `FaceId` 8 `trim[1]` at its 16 knots vs its 15 span midpoints shows `|dev(knot)| <= 1.9e-14 mm` at every knot (except `-1.15e-11` at knot 1), and `dev(mid) = +2.1e-7` to `+3.059e-6 mm` strictly positive on every single span (largest on spans 4–7 where $\Delta t \approx 7.48$ vs $3.74$ on spans 8–14, scaling as $O(h^4)$ cubic Hermite/spline interpolation error of a hyperbola with constant-sign 4th derivative).

### How `volume_area` / `volume_centre` integrates those faces, what accuracy is asked, and accuracy vs cost

- **Code path**:
  - Display properties (`crates/engine/src/exact.rs:233` -> `vendor/csg_brep_model/src/engine.rs:924`) call `query::volume_centre(k, copy)` (`vendor/csg_brep_model/src/query.rs:39`) -> `brep_volume_centroid(k, b, DISPLAY_ACCURACY, &attrs)` with **`DISPLAY_ACCURACY = 1e-9`** (`query.rs:15`). Face areas come from `query::faces` (`query.rs:276`) -> `face_centroid(k, b, id, DISPLAY_ACCURACY)` with **`1e-9`**.
  - `query::volume_area` (`query.rs:66`) calls `brep_volume` and `brep_area` at the caller's `accuracy` (`query::measure` passes `ACCURACY = 1e-6`, `ops::shell_wrong` passes `SHELL_CHECK_ACCURACY = 1e-3`).
  - Inside `vendor/csg_brep/src/mass/integrator/properties.rs`:
    - `selected_properties` (`:586-667`) checks `translated_in_v(k, surface)` (`:253-270`). For a tapered bilinear patch, `p[1] - p[0]` varies across the two rows, so `translated_in_v` is `false`. Therefore `face_flags` is widened to `PPF_ALL` (`:645-649`) and `OdeArea::evaluate_boundary` (`vendor/csg_brep/src/topology/face/p2.rs:2113-2180`) takes the nested adaptive Cash–Karp Runge–Kutta path (splitting at the trim curve's 16 knots via `trim_curve_breaks`, integrating `v` from `base_v` to `p0.y` with `iso_curve_accuracy = accuracy / 10.0`, and integrating `t` along each knot span with `accuracy / 10.0`).
- **Does the kernel meet what it is asked?**
  **Yes, on the UV trim loop it integrates.** From `1e-3` to `1e-12`, the integral of `FaceId` 8's area is already constant to 15 digits (`2943.162805813039`) and the body volume converges to `40096.756137806180 mm³` (at `1e-9` it is within `5.0e-9 mm³`, relative `1.2e-13`, of the `1e-12` limit). Asking a finer accuracy **never moves the answer toward `40096.757533628`**; at `1e-13`, `boundary_properties` (`properties.rs:302`) sees `accuracy < EFF_ZERO` (`1e-12`, `vendor/csg_brep/src/math.rs:44`), clamps `accuracy = EFF_ZERO_SQ = 1e-24`, and aborts with `SM_ERR 1001`.

**Accuracy vs figure vs counted work and CPU time** (full table in `accuracy.tsv`, CPU from `cost::thread_cpu`, outer ODE step & `OdeArea::evaluate` counts on `FaceId` 8 from `probes/shellexact1_uv_probe.rs`):

| `accuracy` | Body vol (mm³) | `vol - analytic` | Body area (mm²) | `FaceId` 8 outer steps (good / red) | `FaceId` 8 outer evals | `FaceId` 8 CPU (ms) | Body `brep_volume` CPU (ms) | Body `brep_area` CPU (ms) | Worker `volume_area` CPU (ms) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `1e-3` | `40096.756137803139` | `-1.395825e-3` | `20765.723134724863` | `64 / 0` | 384 | 1.995 | 10.224 | 5.675 | 18.126 |
| `1e-6` | `40096.756137803153` | `-1.395825e-3` | `20765.723134724863` | `64 / 0` | 384 | 1.926 | 10.695 | 4.961 | 16.749 |
| `1e-7` | `40096.756137803182` | `-1.395825e-3` | `20765.723134724863` | `64 / 0` | 384 | 1.880 | 11.352 | 5.767 | 16.929 |
| `1e-8` | `40096.756137830569` | `-1.395797e-3` | `20765.723134724863` | `71 / 5` | 481 | 2.384 | 13.535 | 6.098 | 20.108 |
| **`1e-9`** | **`40096.756137811200`** | **`-1.395817e-3`** | **`20765.723134724863`** | **`85 / 20`** | **730** | **3.672** | **19.836** | **6.966** | **28.172** |
| `1e-10` | `40096.756137806617` | `-1.395821e-3` | `20765.723134724863` | `125 / 30` | 1,080 | 5.497 | 31.567 | 10.699 | 42.902 |
| `1e-11` | `40096.756137806238` | `-1.395822e-3` | `20765.723134724863` | `211 / 30` | 1,596 | 8.206 | 45.376 | 19.487 | 63.380 |
| `1e-12` | `40096.756137806180` | `-1.395822e-3` | `20765.723134724863` | `335 / 30` | 2,340 | 12.473 | 69.619 | 26.621 | 91.129 |
| `1e-13` | `ERR (SM_ERR 1001)` | — | `ERR (SM_ERR 1001)` | `525* / 30` | 3,505 | 135.458 | 157.307 | 128.415 | `ERR (SM_ERR 1001)` |

---

## 4. How far it reaches

### A. Shells on other Lofts (11 cases, full table in `loft_shells_reach.tsv`)

Run via `probes/shellexact1_reach.rs` (tessellation `chord = 0.002 mm`, comparing `kernel_vol` against both fine tessellation and independent analytical formulas):

| Case | Exact? | Faces (`Plane` / `BSpline(planar)` / other) | Max UV gap (mm) | Kernel vol (mm³) | Hand vol (mm³) | `kernel - hand` (mm³) | Engine `vol_err` (mm³) | `|diff| / vol_err` | Window shown vs true |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `flat-1x-t2-open1` (16×8→30×15, H=40, t=2) | yes | `3 / 8 / 0` | `3.051e-6` | `5012.094281` | `5012.094692` | **`-4.102e-4`** | `1.680e-10` | `2.44e6` | `5012.094` vs `5012.095` |
| `flat-2x-t4-open1` (Double: 32×16→60×30, H=80, t=4) | yes | `3 / 8 / 0` | `3.097e-6` | `40096.756138` | `40096.757534` | **`-1.396e-3`** | `1.344e-9` | `1.04e6` | `40096.756` vs `40096.758` |
| `flat-5x-t20-open1` (80×40→150×75, H=200, t=20) | yes | `3 / 8 / 0` | `2.592e-6` | `1065812.445343` | `1065812.448910` | **`-3.567e-3`** | `1.661e-8` | `2.15e5` | `1065812.445` vs `1065812.449` |
| `flat-2x-t1-open1` (Double, thin wall t=1) | yes | `3 / 8 / 0` | `2.567e-6` | `11222.376902` | `11222.378922` | **`-2.021e-3`** | `1.633e-9` | `1.24e6` | `11222.377` vs `11222.379` |
| `flat-2x-t4-closed` (Double, 0 openings) | yes | `4 / 8 / 0` | `3.092e-6` | `44522.876959` | `44522.878299` | **`-1.340e-3`** | `1.300e-9` | `1.03e6` | `44522.877` vs `44522.878` |
| `flat-steep-t3-open1` (20×10→80×20, H=60, t=3) | yes | `3 / 8 / 0` | `3.225e-6` | `21864.497771` | `21864.498756` | **`-9.850e-4`** | `7.414e-10` | `1.33e6` | `21864.498` vs `21864.499` |
| `flat-square-t4-open1` (32×32→60×60, H=80, t=4) | yes | `3 / 8 / 0` | `2.530e-6` | `56915.046654` | `56915.049843` | **`-3.190e-3`** | `2.921e-9` | `1.09e6` | `56915.047` vs `56915.050` |
| `flat-const-t4-open1` (32×16→32×16, H=80, t=4) | yes | `11 / 0 / 0` | `1.432e-14` | `26368.000000` | `26368.000000` | `0.000e0` | `5.555e-10` | `0.013` | `26368` (exact) |
| `round-taper-t4-open1` (Ø32→Ø60, H=80, t=4) | yes | `3 / 0 / 2 Cone` | `3.445e-13` | `44700.975617` | `44700.975617` | `-6.461e-9` | `2.695e-5` | `2.4e-4` | `44700.976` (exact) |
| `flat-2x-t4-open-bot`, `flat-2x-t4-open2`, `flat-3sec-curved-t4`, `flat-hex-t4-open1` | no | approximate | — | — | — | — | — | — | refused by exact route |

**Key findings from the Loft+Shell sweep:**
- **Every exact tapered straight-sided Loft Shell (7 of 7)** — including a **square** frustum (`flat-square-t4-open1`, `-3.190e-3 mm³`, 3.34 last digits low), a **closed** cavity (`flat-2x-t4-closed`, `-1.340e-3 mm³`), a **thin** wall (`flat-2x-t1-open1`, `-2.021e-3 mm³`, 2.02 last digits low), a **half-size** part (`flat-1x-t2-open1`, `-4.102e-4 mm³`), and a **5×** part (`flat-5x-t20-open1`, `-3.567e-3 mm³`, 3.91 last digits low) — reproduces the exact same `BSpline(1,1)` UV-trim bow (`2.53–3.23e-6 mm`), exceeding `volume_error` by `2.15e5` to `2.44e6×` and exceeding `area_error` by `7×` to `40×`.
- Because the UV fit tolerance is a fixed `1e-5 mm` length while strip area scales with edge length $L$ and volume error scales with $L \cdot |z| \propto L^2$, larger or thinner-walled tapered Lofts show progressively more wrong last digits (`3.91` last digits low at 5×).
- **Controls**: A constant-section rectangular Loft (`flat-const-t4-open1`) is lowered to `Extrude` (`11 Plane` faces) and has `0.0` error; a round tapered Loft (`round-taper-t4-open1`) produces analytic `Cone` faces (`0` planar `BSpline`s) and matches its analytical volume to `-6.46e-9 mm³`.

### B. Tracked parts in `tools/gate/volumes.txt` (all 39 entries, full table in `volumes_reach.tsv`)

Run via `probes/shellexact1_volumes_probe.rs` (36 exact bodies, 2 approximate, 1 failed; fine tessellation at `chord = 0.002 mm`):
- **0 of 36 exact tracked parts** contain any `BSpline` face (`bs_plan = 0`, `bs_curv = 0` on all 36) or any `OffsetSurface` face (`offset = 0` on all 36). Every exact tracked part is built exclusively of analytic faces (`Plane`, `Cone`, `SurfOfExtrusion`, `SurfOfRevolution`).
- Even the two tracked parts containing a `Shell` (`tools/gate/parts/enclosure.solid`: 52 `Plane`, 17 `Cone`, 4 `SurfOfRevolution`, `max_uv_gap = 3.04e-13 mm`; `crates/model/tests/fixtures/recheck-border.solid`: 11 `Plane`, 8 `Cone`, 2 `SurfOfRevolution`, `max_uv_gap = 8.56e-14 mm`) have no `BSpline` faces because their stock is extruded/filleted, not lofted.
- Eight exact tracked parts have curved intersection edges with `max_uv_gap = 1.66e-6` to `3.58e-6 mm` (`cap.solid`, `knob-hole-timeout.solid`, `knob2.solid` ×2, `samples/flange.solid`, `pb2.solid`, `pillow-160-approx.solid`, `pillow-v1.solid`, `pillow.solid`); on all eight, those edges are curved in 3D (`EdgeShape::Curve`) and are already accounted for by `digits.rs:fitted_trims()` (`vol_err = 1.87e-4` to `4.63e-1 mm³`).
- On `tools/gate/parts/f9.solid` (all 6 faces `Plane`), `fine_vol = kernel_vol = 60000.000000000 mm³` (`diff = 0.0`). On the other 35 exact tracked parts, `kernel_vol - fine_vol` (`0.0098` to `7.96 mm³`) shrinks ~10× from `mesh_tri_vol` (`chord = 0.02`) to `fine_vol` (`chord = 0.002`), reflecting ordinary polygonal chord sag of curved analytic surfaces rather than a UV-trim bow.

---

## 5. What a repair would touch, and the two honest options

First, **a non-option ruled out by measurement**: asking `volume_area` / `volume_centre` for a finer integration `accuracy` (`1e-10` to `1e-12`) in `vendor/csg_brep_model/src/query.rs:15` (`DISPLAY_ACCURACY`) **does not fix the bug** (see Section 3: volume remains `40096.756137806 mm³`, area remains `20765.723134725 mm²`, CPU rises 3.5×, and `1e-13` fails). The fault is in the B-rep's UV trim curves / non-analytic planar representation, not in the ODE integrator's step tolerance.

### Option A — Kernel repair: put planar faces on `Plane` (eliminates the error and restores exactness)

Because `SurfaceKind::Plane` uses an affine UV parameterization, every straight 3D intersection between two planar walls has an exact degree-1 UV trim (`0` bow, `0` integration error, `translated_in_v = true`, and ~28 display triangles instead of 14,112).

Functions that would change (by file and line):
1. **`vendor/csg_brep/src/offset/offset_executive/p2.rs`** (`put_planar_face_on_its_plane`, lines `1841-1950`, already implemented for sheet side walls under `thicken_planar_side_walls` at lines `1788-1806`): either promote planar faces of the solid shell (or planar `BSpline(1,1)` loft faces before/after shelling) onto `Plane` via `put_planar_face_on_its_plane` (which replaces the surface with `Plane` and rebuilds exact linear UV trims via `topology::brep::p2::replace_surface`), **or**:
2. **`vendor/csg_brep/src/primitive/primitive_creation/p2/skin.rs`** (`skin_with_scratch`, lines `138+`, called by `create_skin_primitive` at `vendor/csg_brep/src/sweep/api_surfaces.rs:162`): replace planar bilinear side faces of a straight-sided Loft with `Plane` (with re-projected UV trims) at Loft creation time, so both the Loft and every downstream Shell, Boolean, Fillet, or Chamfer on it see exact `Plane` faces (and `offset_geometry_creation.rs:1596` offsets a `Plane` directly to an exact `Plane`!).
3. *(Alternative within the kernel if surfaces stay `BSpline(1,1)`)*: **`vendor/csg_brep/src/nurbs/b_spline_surface/p2.rs:382-425`** (`BSplineSurface::copy_and_add_analytics` / `analytic_or_exact_copy`) — note this intentionally rejects `Plane` when UV parameterizations differ (WR-450, because callers like `MakeEdgeInFaceWithVU` keep old UV trims), so changing `analytic_or_exact_copy` globally is risky without re-projecting trims; promoting via `put_planar_face_on_its_plane` (which calls `replace_surface(..., true)` to re-project trims) is the safer kernel path. *(A further kernel-only alternative in `vendor/csg_brep/src/mass/integrator/properties.rs:206-235` would integrate planar faces directly from 3D edge loops, bypassing UV trims — smaller blast radius, though it leaves the UV trims bowed for other queries and leaves 14,112 triangles on a flat box-like frustum.)*

*Trade-off*: Option A touches `vendor/csg_brep` (architect review required per N-085), fixes both volume (`40096.757534 -> 40096.758`) and area (`20765.722768 -> 20765.723`) to ~14 digits, and also fixes the 500× triangle inflation on planar `BSpline(1,1)` faces. Because zero tracked parts in `tools/gate/volumes.txt` have `BSpline` faces, `tools/gate/volumes.txt` will not change.

### Option B — Engine allowance: measure UV-trim-to-3D deviation and report what the kernel delivers (no `vendor/csg_brep` edit)

If `vendor/csg_brep` is not changed, the engine's exact error bound must account for fitted UV trims on edges that are straight in 3D:

Functions that would change (by file and line):
1. **`vendor/csg_brep_model/src/query.rs:234-265`** (`edges`) and **`vendor/csg_brep_model/src/engine.rs`** (`entities_of` / `Want::Display`, lines `924-939`): measure the actual 3D-vs-UV trim deviation `max |S(uv_trim(t)) - C_3d(t)|` across each edge's edgeuses (at least when `uv_trim_curve` has `degree > 1` on a non-`Plane` face), and carry that bound on `BrepEntity` (or expose it on `DisplayProperties`).
2. **`crates/engine/src/digits.rs:146-184`** (`fitted_trims`), **`:195-211`** (`integrated_area`, `volume_error`), and **`:229-231`** (`area_error`), plus **`crates/engine/src/exact.rs:354`**: include edges with nonzero UV-trim deviation (even when `e.kind == "line"`!) in `fitted.area` (`len * uv_gap`) and `fitted.volume` (`len * uv_gap * reach`), or treat faces whose underlying surface is not `SurfaceKind::Plane` as non-exact in `integrated_area`.
   - For `Double.solid`: 4 inner corner edges (`len = 77.44 mm`), 2 faces each, `uv_gap ≈ 3.1e-6 mm`, `reach ≈ 11 mm` gives `fitted.area ≈ 1.92e-3 mm²` (vs actual `+3.67e-4 mm²`, ~5× margin) and `fitted.volume ≈ 0.021 mm³` (vs actual `-1.40e-3 mm³`, ~15× margin). `shown_step(0.021) = 0.1 mm³`, so the window writes `40096.8 mm3` (true to its last digit, instead of false-precision `40096.756 mm3`).

*Trade-off*: Option B avoids editing `vendor/csg_brep` (only `vendor/csg_brep_model` + `crates/engine`, or `crates/engine` via `read_body`), keeps every displayed digit honest, but coarsens exact Loft Shell readouts from `0.001 mm³` to `0.1 mm³` (and `0.01 mm²` for area) while leaving the underlying `-0.0014 mm³` kernel bias and 14k-triangle tessellation in place.

---

## What was not measured and why

- **No hidden window / `solid` binary runs**: explicitly forbidden by the brief ("Nothing starts the application in this task: do not run the `solid` binary"). The window text (`40096.756 mm3`) was verified from `Mesh::shown_volume(0.0)` and `app/src/mass_properties.rs:48-60` + `app/src/fields.rs:6` (matching `review-bu-evidence/smoke.out:2`).
- **Inner (iso-`v`) ODE step counts inside `OdeArea::evaluate`**: `runge_kutta_ode_integrate` in `vendor/csg_brep/src/topology/face/p2.rs` is private, and `vendor/` was not edited. Outer ODE step counts (`good`/`reduced`), outer `OdeArea::evaluate` call counts, and exact kernel thread CPU times (`cost::thread_cpu`) were measured directly without touching `vendor/`.
- **Non-Shell operations on tapered straight-sided Lofts** (e.g., an oblique Boolean Cut or Chamfer across a tapered Loft's `BSpline(1,1)` wall): not separately benchmarked; by the same mechanism, any operation creating a non-constant-`v` cubic UV trim on a tapered `BSpline(1,1)` face will exhibit the same one-sided bow.
- **No experimental patch in a private `vendor/` copy**: unnecessary for Stage 1 because all mechanisms and exact figures were established directly from read-only inspection and probes.

---

## End state

- **Time (`date`)**: `Fri Dec 18 16:57:21 PST 2026`
- **`git status --short`**: *(empty)*
- **`git log --oneline main..shellexact1`**: *(empty)*
