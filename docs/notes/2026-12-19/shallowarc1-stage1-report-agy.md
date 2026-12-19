# shallowarc1, stage 1 (measurement, N-518): the agy engineer's report

Handed back on 2026-12-19 at 09:04; saved here at once. Kept as it came (`report.md` in its folder).

---

# shallowarc1, Stage 1 Measurement Report

- **Started:** `Sat Dec 19 08:22:18 PST 2026`
- **Finished:** `Sat Dec 19 09:01:53 PST 2026`
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` (branch `shallowarc1`, no source changed, nothing committed)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/`
  - Tables: `stage1_replay.tsv`, `stage1_class.tsv`, `stage1_reach.tsv`, `stage1_options.tsv` (supporting raw outputs: `pilot40.tsv`, `options_raw.tsv`, `tracked_solids.txt`)
  - Probes: `probe/src/main.rs` (replay + exact shell diagnostic), `probe/src/bin/class_matrix.rs` (704-cell matrix), `probe/src/bin/cause.rs` (threshold & cause probe), `probe/src/bin/reach.rs` (1,345-file corpus + STEP + user routes), `probe/src/bin/options.rs` + `compute_options.py` (repair-option simulations), `window_replay.py` (hidden-window verifier)
  - Progress log: `progress.md`

---

## Reference Volume Formulas

For a rectangle of width $w$ (chord along $X$) and height $h$ (along $Y$) whose top edge ($y = h$, $x \in [0, w]$) is replaced by a circular arc of signed sagitta $s$ ($s > 0$ bowed out, $s < 0$ bowed in), extruded depth $d$ along $+Z$:

- **Arc geometry:** $R = \frac{(w/2)^2 + s^2}{2|s|}$, $\theta = 2\arcsin\!\left(\frac{w}{2R}\right)$, circular segment area $A_{\text{seg}} = \operatorname{sgn}(s)\cdot\frac{1}{2}R^2(\theta - \sin\theta)$ (using the Taylor series $\frac{\theta^3}{6}(1 - \frac{\theta^2}{20} + \frac{\theta^4}{840} - \frac{\theta^6}{60480})$ for $\theta < 10^{-3}$ to avoid cancellation). Outer cross-sectional area $A_{\text{out}} = wh + A_{\text{seg}}$.
- **Extrude, Cut, Pattern (2 copies), Mirror (across $X=0$, keep both), Revolve (360° about $X=0$):**
  - $V_{\text{ext}} = A_{\text{out}}\,d$
  - $V_{\text{cut}} = V_{\text{ext}} - c_w c_h d$ (rectangular through-cut centered at $(w/2, h/2)$)
  - $V_{\text{pattern}} = V_{\text{mirror}} = 2 V_{\text{ext}}$
  - $V_{\text{revolve}} = \pi w A_{\text{out}}$ (exact by Pappus's theorem since the circular segment is symmetric about $\bar{x} = w/2$)
- **Shell (wall $t$, concentric inner arc radius $R_{\text{in}} = R - \operatorname{sgn}(s)\,t$):**
  - Inner area on $x \in [x_1, x_2]$, $y \ge y_0$: $A_{\text{in}}(x_1, x_2, y_0) = (x_2 - x_1)(h - t - y_0 + s) - \operatorname{sgn}(s)\,[I(x_2 - w/2) - I(x_1 - w/2)]$ where $I(u) = \int_0^u (R_{\text{in}} - \sqrt{R_{\text{in}}^2 - \xi^2})\,d\xi = R_{\text{in}}^2\!\left(z - \frac{1}{2}z\sqrt{1-z^2} - \frac{1}{2}\arcsin z\right)$ ($z = u/R_{\text{in}}$, Taylor series $\frac{z^3}{6} + \frac{z^5}{40} + \frac{z^7}{112} + \frac{5z^9}{1152} + \frac{7z^{11}}{2816}$ for $|z| < 10^{-2}$).
  - $V_{\text{shell1}} = V_{\text{ext}} - A_{\text{in}}(t, w-t, t)\,(d - t)$; $V_{\text{shell2}} = (A_{\text{out}} - A_{\text{in}}(t, w-t, t))\,d$; $V_{\text{shell3}} = (A_{\text{out}} - A_{\text{in}}(t, w, t))\,d$.
  - True midspan inner wall position at $(w/2, d/2)$: $y_{\text{in,true}} = h + s - t$.
- **Fillet & Chamfer (size $f$ on bowed face's top edge, bounded by vertical side planes $x=0$ and $x=w$):** 256-point midpoint integration over $z \in [d-f, d]$ of $(A_{\text{out}} - A_{\text{in,top}}(u(z)))$ (with smooth substitution $d-z = f(1-\cos\phi)$ for Fillet; exact to $< 10^{-13}\text{ mm}^3$).
- **Through-Hole (diameter $D_h = 2a$ along $-Y$ centered at $(w/2, d/2)$):** $V_{\text{hole}} = V_{\text{ext}} - \pi a^2(h+s) + \operatorname{sgn}(s)\cdot 4a^2 \int_0^{\pi/2} \frac{a^2\sin^2\phi}{R + \sqrt{R^2 - a^2\sin^2\phi}}\cos^2\phi\,d\phi$ (1024-point periodic midpoint rule, exact to $< 10^{-14}\text{ mm}^3$).

---

## 1. Table 1: Replay of the Three Cells on `main` (`stage1_replay.tsv`)

Outline: $40 \times 20$ mm on `Plane::Xy`, upper edge bowed out by `0.001` mm at `(20, 20.001)`, extruded `10` mm, shelled inward `2` mm. Built through `MeshEngine::new()`, `MeshEngine::mesh_only()`, and `MeshEngine::for_command()` (all three give identical numbers), and verified word-for-word in one hidden window (`replay_all.solid`, PID `36316`, Part 1 at $X=0$, Part 2 at $X=60$, Part 3 at $X=120$).

| Cell | Open faces | Route | Built volume (mm³) | Properties `measure` (verbatim) | Properties `body_mass` | Properties `mass_note` (verbatim) | Properties `build_state` (verbatim) | Engine `error` (mm³) | Written step (mm³) | Hand volume (mm³) | Miss (mm³) | Verdict |
| --- | --- | --- | ---: | --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `shell_1open` | `+Z` | triangles | `3392.000000000000` | `about 40 x 20 x 10 mm, about 3392 mm3` | `Mass about 3.392 g` | `about 3632 mm2, centre (20, 10, 3.642) (approximate)` | `approximate: the exact kernel could not verify a normal offset of 2 mm on every shell face` | `1.664e-7` | `0.001` | `3392.056427444` | `-0.056427444` | `off outside its written doubt` |
| `shell_2open` | `+Z,-Z` | triangles | `2240.000000000000` | `about 40 x 20 x 10 mm, about 2240 mm3` | `Mass about 2.24 g` | `about 2688 mm2, centre (80, 10, 5) (approximate)` | `approximate: the exact kernel could not verify a normal offset of 2 mm on every shell face` | `1.232e-7` | `0.001` | `2240.003867639` | `-0.003867639` | `off outside its written doubt` |
| `shell_3open` | `+Z,-Z,+X` | triangles | `1920.000000000000` | `about 40 x 20 x 10 mm, about 1920 mm3` | `Mass about 1.92 g` | `about 2344 mm2, centre (136.833, 10, 5) (approximate)` | `approximate: the exact kernel could not offset the shell walls inward by 2 mm` | `1.074e-7` | `0.001` | `1920.001934486` | `-0.001934486` | `off outside its written doubt` |

Key observations from Table 1:
- **Exact Extrude alone** on the same outline succeeds as `exact`: `40 x 20.001 x 10 mm, volume 8000.27 mm3` (built `8000.266666668`, hand `8000.266666667`, `error = 1.201e-3`, `step = 0.01`). Its **preview** (`MeshEngine::mesh_only()`) is already flattened to `8000.000000000` (`about 40 x 20 x 10 mm, about 8000 mm3`, `error = 1.283e-7`, `step = 0.001`, miss `-0.266667`).
- All three Shell cells ARE written with `"about"` and `"approximate: ..."`, **NOT** as exact — however, the Properties panel prints no separate numerical doubt, and rounds to `shown_step(vol.error) = 0.001 mm³` (because `vol.error` is only `1.1e-7..1.7e-7 mm³` on the flattened all-flat mesh). All three miss outside `shown_step` (by 56.4×, 3.87×, and 1.93× `0.001 mm³`, and by `1.8e4`×–`3.4e5`× `vol.error`), lose the `0.001 mm` bow in `Size` (`40 x 20 x 10` instead of `40 x 20.001 x 10`), and put the inner wall at `y = 18.000` instead of `18.001`.

---

## 2. Table 2: How Wide (`stage1_class.tsv`, 704 cells)

Grid: 4 chords (`w = 5, 20, 40, 200`; with `(h, d, t, f, cut, hole_d) = (5,5,0.5,0.25,1,1)`, `(10,10,1,0.5,4,2)`, `(20,10,2,1,8,4)`, `(100,50,5,2.5,40,10)`) × 8 sagittas (`1e-7, 1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.1, 1`) × 2 bow directions (`out`, `in`) × 11 operations = **704 cells** (`class_matrix.rs`, 48.51 s).

**Splines:** A Solid sketch (`Curve` in `crates/engine/src/sketch/geometry.rs`, `Segment` in `crates/engine/src/sketch.rs`) can hold only `Line`, `Circle`, and `Arc` — it cannot hold a spline. (Imported STEP B-splines are tested in Section 4.)

### Overall Verdict Counts (704 cells)

| Verdict | Count | Share |
| --- | ---: | ---: |
| `right to the written digit` | **572** | 81.3% |
| `off within its written doubt` | **23** | 3.3% (8 exact, 15 triangles) |
| `off outside its written doubt` | **69** | 9.8% (all 69 triangles) |
| `off and written as exact` | **33** | 4.7% (32 exact-NURBS-flattened on `w=200`, 1 non-shallow `w=200 sag=1 shell_1open`) |
| `failed with a sentence` | **7** | 1.0% (all 7 bowed-out `shell_3open` with `segs >= 2`) |

### Verdict Counts by Operation (64 cells per operation)

| Operation | `right to the written digit` | `off within its written doubt` | `off outside its written doubt` | `off and written as exact` | `failed with a sentence` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `extrude` | 58 | 2 | 0 | 4 | 0 |
| `shell_1open` | 42 | 4 | 15 | 3 | 0 |
| `shell_2open` | 52 | 2 | 10 | 0 | 0 |
| `shell_3open` | 42 | 3 | 12 | 0 | 7 |
| `cut` | 58 | 2 | 0 | 4 | 0 |
| `fillet` | 54 | 1 | 5 | 4 | 0 |
| `chamfer` | 47 | 3 | 10 | 4 | 0 |
| `hole` | 45 | 2 | 13 | 4 | 0 |
| `pattern` | 56 | 2 | 2 | 4 | 0 |
| `mirror` | 56 | 2 | 2 | 4 | 0 |
| `revolve` | 62 | 0 | 0 | 2 | 0 |
| **Total** | **572** | **23** | **69** | **33** | **7** |

### Key Finding: It Is NOT Shell Alone
- **Exact-route silent flattening (`off and written as exact`: 32 cells on `w = 200` at `sag = 1e-6` and `1e-5`, plus 4 `off within its written doubt` on `w = 40` at `sag = 1e-6`):** Affects **every** operation (`extrude`, `cut`, `fillet`, `chamfer`, `hole`, `pattern`, `mirror`, `revolve`, `shell_1open`). Example: `w = 200, sag = 1e-5, out, extrude` is written as `200 x 100 x 50 mm, volume 1000000 mm3` (exact, `step = 0.001`), where true volume is `1000000.066667` (miss `-0.066533`, 66.5× step); `pattern`/`mirror` miss `-0.133 mm³` written as exact `2000000 mm3`.
- **Triangle-route silent flattening (`off outside its written doubt`: 69 cells):** Affects **Shell** (37 cells: 15 `shell_1open`, 10 `shell_2open`, 12 `shell_3open`), **Hole** (13 cells, up to `+668.78 mm³` miss at `w = 200, sag = 0.1, in` with `step = 100`!), **Chamfer** (10 cells, up to `-0.2667 mm³` at `w = 40, sag = 0.001` with `step = 0.001`), **Fillet** (5 cells, up to `-0.3025 mm³` at `w = 40, sag = 0.001` with `step = 0.1`), and **Pattern/Mirror** (4 cells at `w = 200, sag = 1e-7` when exact blew up).
- **Shell inner wall midspan (`x = w/2, z = d/2`):** Every flattened Shell cell puts the outer bowed wall at `y = h` and the inner wall at `y = h - t` instead of `h + s` and `h + s - t` — an error of `-s` (up to **`-0.100 mm`** on `w = 200, sag = 0.1, out, shell_3open`, where `in_y = 95.000` vs true `95.100`, `out_y = 100.000` vs true `100.100`, miss `-1.260 mm³`, written `about 122500 mm3` with `step = 0.001`). Every non-flattened exact Shell puts the inner wall at `h + s - t` (within display chord sag `<= 0.036 mm` on `sag = 1`).
- **Separate non-shallow finding (flagged per stop/report rule):** One of the 33 `off and written as exact` cells is NOT a shallow arc: `w = 200, sag = 1, out, shell_1open` (`R = 5000.5 mm`, exact `231191.392019` vs hand `231191.381671`, miss `+0.010348 mm³`, `error = 1.35e-4`, `step = 0.001`). Its inner floor (`z = 5`) area is `17232.786773` vs hand `17232.787074` (`-0.000301 mm²`, equivalent to a `1.2e-6 mm` radial offset/SSI drift on the inner cylinder-to-floor intersection), while `shell_2open` (no floor SSI) matches hand to `1.1e-8 mm³`. `digits.rs::fitted_trims` does not add fitted-edge error because `R = 4995.5 < 50 * 200`. No feature in Table 2 landed on a wrong face or in an unrelated place (max relative volume error across all 704 cells is `0.153%`).

---

## 3. The Cause, Shown by a Probe (`cause.rs`)

Shallow arcs are lost in **three distinct places** across the two engines, with a **fourth** trigger in exact Shell verification:

### Cause A — Triangle-route flattening: `makepad_csg_cad::Tolerance::segments` capped by `max_segments = 512`
- **Where:** `crates/engine/src/sketch.rs:121-123` (`tolerance() -> cad::Tolerance { min_segments: 72, ..Default::default() }`, which yields `Tolerance { chord: 0.02, min_segments: 72, max_segments: 512 }`), called by `Outline::contour` (`sketch.rs:219`), `Profile::sketch_cancellable` (`sketch.rs:581`), `mesh_profile` (`sketch.rs:687`), `SweepPath::stations` (`sketch.rs:453`), `unfinished_lines` (`sketch.rs:756`), and `anchored_contour` (`sketch/contact.rs:261`), and evaluated inside `makepad_csg_cad` when tessellating `cad::Seg::ArcThrough`.
- **Tolerance & comparison:** `max_segments = 512` caps full-circle subdivision at 512 segments ($360^\circ / 512 = 0.703125^\circ = 0.012271846\text{ rad}$ per segment), and `chord = 0.02` mm sets the chord sagitta tolerance. Any arc with $\theta \le 2\pi/512$ (i.e. $s / w \le \frac{1}{2}\tan(\pi/1024) = 0.001533986$) — or on small chords (`w = 5`), $s \le 0.019834\text{ mm}$ ($\theta \le 1.818^\circ$) — receives **`segments(r, sweep) == 1`**: zero interior points are emitted, collapsing the arc to its chord.
- **Probe proof (`cause.rs` §1):**
  - `w = 5`: `segs == 1` (`outer.len() == 4`) for `sag <= 0.019834 mm` (`sag/w <= 0.003967`)
  - `w = 20`: `segs == 1` (`outer.len() == 4`) for `sag <= 0.030680 mm` (`sag/w <= 0.001534`)
  - `w = 40`: `segs == 1` (`outer.len() == 4`) for `sag <= 0.061359 mm` (`sag/w <= 0.001534`)
  - `w = 200`: `segs == 1` (`outer.len() == 4`) for `sag <= 0.306797 mm` (`sag/w <= 0.001534`) — **even a 0.30 mm bow is flattened!**
- **Downstream amplification on the triangle route:**
  1. Because `outer` is a 4-vertex rectangle, `display::faces` (`crates/engine/src/display/faces.rs:8-9`, `PLANE_DISTANCE_MM = 1e-5`, `MIN_NORMAL_DOT = 1 - 1e-10`) gives every face `face.normal = Some(...)`.
  2. `crates/engine/src/shell.rs:251-255` (`exact_shell`) checks `known_planar(solid) || (open.len() > 1 && display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some()))`, so even though `known_planar` returned `false` (seeing `Segment::Arc`), the all-flat display mesh fools `shell.rs` into treating the curved body as a planar prism/block (including 2- and 3-opening shells that normally refuse curved bodies!).
  3. `crates/engine/src/display.rs:178, 198-218` (`facet_shortfall`) marks every triangle `planar[t] = true`, producing zero shortfall and zero facet error; `Mesh::shown_volume` (`crates/engine/src/digits.rs:297`) reports only `FACET_ROUNDING * area * size` ($\sim 10^{-7}\text{ mm}^3$), giving `shown_step = 0.001 mm³`.
- **Routes that pass through it:** Every `MeshEngine::mesh_only()` preview, every exact-to-triangle fallback in `MeshEngine::new()` / `for_command()` (Shell, Fillet, Chamfer, Hole, Revolve, Extrude/Cut/Pattern/Mirror when exact fails), 2D sketch display (`sketch_mesh`), and `SweepPath::stations`.
- **Routes that do NOT pass through it:** Accepted exact B-rep builds (`crates/engine/src/exact.rs`), and `ImportedBody::preview_mesh()` (which uses `vendor/csg_brep_model::tess::tessellate(chord = 0.05)`).

### Cause B — Exact `Shell` false rejection: `shell_check::verify` compares refitted cone centers 200 m away
- **Where:** `vendor/csg_brep_model/src/ops/shell_check.rs:48-77` (`Carrier::read` calls `Cone::is_nurb_surface_cone(k, net, 1.)` -> `vendor/csg_brep/src/curve/curve/p5.rs:1475-1536` `is_arc_base`) and `shell_check.rs:130-154` (`Carrier::matches` checks `shift.cross(self.axis).length() <= DIST` and `|a - b - wall| <= DIST` with `DIST = 1e-6` mm at line 17).
- **What happens:** For shallow arcs (`R = 2e5..5e7 mm`), `shell_brep_simple` **already builds the exact, accurate B-rep shell** on all **66/66** `shell_check`-rejected cells in Table 2 (e.g. `w = 40, s = 0.001`: `1open` raw exact volume `3392.056427432` vs hand `3392.056427444`; `2open` raw `2240.003867623` vs hand `2240.003867639`). However, `is_arc_base` refits a 3-point circle on the short arc (`w = 40`, `R = 200,000`), causing the refitted center/radius to drift by `5.15e-4 mm` (at `w = 40, s = 0.001`) up to `0.380 mm` (at `w = 200, s = 0.001`) — far exceeding `DIST = 1e-6 mm` — or fails `radius > approx_length_of_arc / EFF_ZERO_SQRT` (`p5.rs:1532`, `EFF_ZERO_SQRT = 1e-6`). `shell_check::verify` therefore rejects a valid exact shell, forcing fallback to the triangle route (Cause A).
- **Separate exact Shell failure on `shell_3open` (bowed out):** For bowed-out `shell_3open` (`sag >= 1e-4`), `shell_brep_simple` itself returns an unclosed sheet (`vol = 0.0`, `"shell: the result is not a closed solid"`), forcing fallback to Cause A for `segs == 1` or failing with `"This curved multi-opening shell needs the exact kernel."` for `segs >= 2`.
- **Other exact fallbacks that expose Cause A:**
  - `Hole`: `crates/engine/src/exact/drill.rs:54-58` refuses any non-planar entry face (`"a hole on a curved face needs a flat entry for an exact cut"`), sending every curved bowed-face `Hole` to the triangle route (Cause A).
  - `Fillet` & `Chamfer`: exact kernel refuses or fails verification on shallow arcs at `sag = 1e-4..1e-3` (and `1e-5` on `w = 20`), falling back to Cause A.

### Cause C — Exact-kernel NURBS flattening: `quadratic_arc_tol` -> `isect_line_line` (`ZERO_COEFFICIENT_TOL = 1e-12`)
- **Where:** `vendor/csg_brep_model/src/profile.rs:64` (`BSplineCurve::create_circle_segment(..., Quadratic)`) -> `vendor/csg_brep/src/nurbs/b_spline_curve/p1.rs:1478` -> `vendor/csg_brep/src/nurbs/crv_common.rs:142, 180-189` (`quadratic_arc_tol`) -> `vendor/csg_brep/src/nurbs/geom.rs:106, 380, 394-397` (`isect_line_line`).
- **Tolerance & comparison:** `quadratic_arc_tol` finds the quadratic NURBS middle control point `p1` by intersecting the two endpoint tangent lines `l0`, `l2` via `isect_line_line`. In `geom.rs:394-395`, `den = a00*a11 - a01*a01 = sin^2(dtheta)` is compared against `ZERO_COEFFICIENT_TOL = 1.0e-12`. Whenever `sin^2(dtheta) < 1e-12` ($\Delta\theta < 10^{-6}\text{ rad}$, i.e. $s / w < 1.25 \times 10^{-7}$), `isect_line_line` returns `Ok(None)`, and `crv_common.rs:185` **silently sets `p1 = combine2_pts(0.5, p0, 0.5, p2)`** (the straight chord midpoint), turning the exact NURBS arc into a straight line (`actual_sag = 0.0`, `is_linear(1e-9) = true`).
- **Probe proof (`cause.rs` §2):**
  - `w = 5`: flattens at `s = 1e-7` ($\sin^2\theta = 2.56 \times 10^{-14}$, `actual_sag = 0`); kept at `s = 1e-6` ($\sin^2\theta = 2.56 \times 10^{-12}$).
  - `w = 20, 40`: flattens at `s = 1e-7, 1e-6` ($\sin^2\theta \le 4 \times 10^{-13}$); kept at `s = 1e-5`.
  - `w = 200`: flattens at `s = 1e-6, 1e-5` ($\sin^2\theta \le 1.6 \times 10^{-13}$), producing **32 `off and written as exact` cells**; at `s = 1e-7` ($R = 5 \times 10^{10}$ mm), angle wrap/precision breaks the arc (`actual_sag = -1.0e11`, `end_err = 200`), causing exact verification failure on all 11 ops.
- **Routes that pass through it:** Every exact B-rep feature built from a sketch (`Extrude`, `Revolve`, `Loft`, `Sweep`, and every downstream `Cut`, `Shell`, `Fillet`, `Chamfer`, `Hole`, `Pattern`, `Mirror`).

---

## 4. Table 4: When a Person Meets It (`stage1_reach.tsv`)

| Category | Route / Source | Reachable? | Threshold hit | Measured count / example | Features standing on it |
| --- | --- | --- | --- | --- | --- |
| User route | Three-point Arc (`Sketch Arc` / `Path`) | Yes | Both (triangle + exact NURBS) | `w=40, sag=1e-3..1e-7` all accepted (`sketch.rs:141` only rejects `|2*(bx*cy-by*cx)| < 1e-12`; U/V fields accept 6 decimals) | Any feature on sketch |
| User route | `Sketch Fillet` on nearly straight corner | Yes | Triangle (and near exact) | `turn=0.5° r=5` -> `sweep=1.0°, sag=1.9e-4, segs=1`; `turn=0.01° r=5` -> `sweep=0.02°, sag=7.6e-8, segs=1` (`fillet.rs:82` rejects only `|cross| <= 1e-12`) | Any feature on sketch |
| User route | `Radius` Dimension on an arc | Yes | Both | `Constraint::Radius(arc, 200000)` on `w=40` accepted | Any feature on sketch |
| User route | `LooseCurve::Arc` / Point U,V edit | Yes | Both | `LooseCurve::Arc` with `R=200000` accepted | Any feature on sketch |
| User route | Sketch `Trim` / `Offset` | Yes | Triangle | Trimming a large circle/arc to sweep `<= 0.703°` | Any feature on sketch |
| User route | Imported STEP (`Document::from_step`) | Partial | Preview NOT flattened; `1open`/`2open` exact; `3open` refused | Exported + re-imported `w=40, sag=0.001` (`B_SPLINE_CURVE`): exact `8000.267`, preview `8000.200` (5 flat faces), `shell_1open` exact `3392.06`, `shell_2open` exact `2240.00`, `shell_3open` refused with sentence | `Shell`, `Fillet`, `Chamfer`, `Hole`, `Boolean` |
| Tracked `.solid` | `git ls-files '*.solid'` (**1,345 files**, all opened) | Yes (1 test fixture) | Both (`segs=1` and `sin²<1e-12`) | **1 of 1,345 files** (**1 of 1,531 arcs** across 496 files with arcs): `crates/model/tests/shown-as-tag/arc6.solid` (`chord=5e-10 mm, R=12.5 mm, sweep=1.375e-9°`, open sketch). All other 1,530 arcs have `sweep >= 45.0°`, `segs >= 9`, `R <= 39.145 mm`. | **None** (`outlines=[]`, 0 features) |
| Embedded STEP | `Kind::Imported` in tracked `.solid` | No | None | **0 of 38** imported items (484 edges, 132 B-splines, 0 `CIRCLE` with `R > 50,000 mm`) | None |
| Demo scripts | `demos/*.sh` (**34 scripts**) | No | None | **0 of 34** demos (7 draw arcs, 4 import STEP; all demo arcs have `sweep >= 90°`) | None |

---

## 5. Table 5: What Each Repair Would Move (`stage1_options.tsv`, over all 704 cells of Table 2)

Baseline on `main`: **102 off** (`69 off outside its written doubt` + `33 off and written as exact`), **23** `off within its written doubt`, **572** `right to the written digit`, **7** `failed with a sentence`.

| Option | Repair | Off -> Right (of 102) | Off -> Within doubt | Off -> Failed | Off still Off | Right unchanged (of 572) | Right changed digits | Right -> Within doubt | Right -> Failed | Off Shell geom fixed (of 40) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `1_arc_kept_tri` | Keep arc as `>=4` chords on triangle route (no exact changes) | 40 | 7 | 22 | 33 | 519 | 26 | 2 | 25 | 15 |
| `2_shell_verify_exact` | Fix `shell_check::verify` surface-distance check (`vendor/csg_brep_model`) | 30 | 0 | 0 | 72 | 540 | 32 | 0 | 0 | 30 |
| `3_shell_verify_plus_arc_tri` | **Option 2 + Option 1** (no `vendor/csg_brep` edit) | **55** | **7** | **7** | **33** | **519** | **46** | **2** | **5** | **30** |
| `4_arc_kept_both_routes` | **Option 3 + fix `quadratic_arc_tol` in `vendor/csg_brep`** | **87** | **7** | **7** | **1** | **416** | **149** | **2** | **5** | **32** |
| `5_about_doubt_tri` | Add flattened-arc volume doubt on triangle route (geometry stays flat) | 63 | 6 | 0 | 33 | 512 | 38 | 9 | 0 | 0 |
| `6_about_doubt_both` | Option 5 + demote exact-flattened arcs to `about` with doubt (geometry stays flat) | 94 | 7 | 0 | 1 | 409 | 141 | 9 | 0 | 0 |
| `7_refuse_tri_fallback` | Refuse any triangle fallback with flattened arc (`segs <= 1`) | 0 | 0 | 69 | 33 | 484 | 0 | 0 | 88 | 0 |
| `8_refuse_sketch_gate` | Refuse any outline with `segs <= 1` at sketch/feature entry | 0 | 0 | 101 | 1 | 145 | 0 | 0 | 427 | 0 |
| `9_shell_verify_plus_refuse_tri` | Option 2 + refuse remaining flattened triangle fallbacks | 30 | 0 | 39 | 33 | 484 | 32 | 0 | 56 | 30 |

*(Note: under `1_arc_kept_tri`, `3_shell_verify_plus_arc_tri`, and `4_arc_kept_both_routes`, `0` right-today cells move to `off`. Under `2_shell_verify_exact`, all 66/66 `shell_check`-rejected cells build exact and right to the written digit, moving 30 off + 4 within-doubt -> right and upgrading 32 right-today triangle shells to exact without any failures. Under `4_arc_kept_both_routes`, 103 of the 149 `Right changed digits` are `s <= 1e-6` exact cells on `w = 5, 20, 40` whose step coarsens via `fitted_trims` once the arc is no longer flattened to a plane.)*

### Proposed Narrowest Repair, and What It Leaves
- **Narrowest repair that fixes both the geometry (inner wall position) and the numbers without modifying `vendor/csg_brep`:** **Option 3 (`3_shell_verify_plus_arc_tri`)**:
  1. **`vendor/csg_brep_model/src/ops/shell_check.rs`**: when an analytic cone refit fails or its center drifts on a large-radius arc (`Carrier::read` / `Carrier::matches`), verify the offset face by sampling points on the shell face and checking normal distance to the parent surface (`|dist - t| <= DIST`, reversed normal within `ANGLE`). Rescues all **66/66** rejected exact shells (including Table 1's `shell_1open` -> exact `3392.06 mm³` and `shell_2open` -> exact `2240.00 mm³`, inner wall at `18.001 mm`).
  2. **`crates/engine/src/sketch.rs`** (triangle route): never emit fewer than 4 chords for a `Segment::Arc` (or subdivide to chord error $\le \min(0.02, |s|/4)$ without letting `max_segments = 512` collapse small sweeps to 1). Eliminates all **69/69** triangle-route `off outside its written doubt` cells across Shell, Fillet, Chamfer, Hole, Pattern, and Mirror, with only **5** right-today cells changing to `"This curved multi-opening shell needs the exact kernel."` (bowed-out `shell_3open` at `sag = 1e-4..1e-3`, which previously only built a flat box).
- **What Option 3 leaves open:**
  1. **32 `off and written as exact` cells** on `w = 200, sag = 1e-6..1e-5` from Cause C (`vendor/csg_brep/src/nurbs/crv_common.rs:180` flattening $\sin^2\Delta\theta < 10^{-12}$). If the architect approves a small kernel commit (decision N-085) — **Option 4** — computing `p1` directly from the arc midspan (`mid_chord + (2*sag / (1 + cos(dtheta/2))) * normal`) instead of `isect_line_line` fixes those 32 cells too (or, without touching `vendor/csg_brep`, `profile.rs` can refuse/demote arcs with $\sin^2\Delta\theta < 10^{-12}$).
  2. **12 bowed-out `shell_3open` cells** (`sag >= 1e-4`, including Table 1's `shell_3open`), where `shell_brep_simple` fails to close the solid; with Option 3 they fail honestly with `"This curved multi-opening shell needs the exact kernel."` instead of returning a flattened rectangular box.
  3. **1 non-shallow cell** (`w = 200, sag = 1, out, shell_1open`, `+0.0103 mm³` exact inner-floor SSI drift).

---

## 6. What Was Not Run

- **Spline-through-three-points outlines in Table 2:** Not run because Solid sketches (`Curve` / `Segment`) do not support splines.
- **Workspace test suites, source guards, `tools/gate/demos.sh`, and `tools/gate/volumes.sh`:** Not run because no source in the worktree was modified (Stage 1 measurement only).
- **Hidden-window runs for Table 2's 704 cells:** Only Table 1's three cells were verified in a hidden window; Table 2 was built directly through `MeshEngine::new()`.

---

## 7. Windows Started and How Each Ended

1. **PID `35767`** (`target/release/solid --remote .../replay_all.solid`, first attempt inside sandbox): exited immediately with `[E] ... hal: the HAL refused to open a session`; `pgrep -x solid` confirmed gone.
2. **PID `36316`** (`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=.../data SOLID_LOCK_DIR=.../locks target/release/solid --remote .../replay_all.solid`, outside sandbox): opened `replay_all.solid`, selected `Shell 1`, `Shell 2`, `Shell 3`, read full `ui json=1` readouts, stopped via `./target/release/solid-remote 36316 quit` (reply `{"ok":1}`, exit code `0`), and confirmed gone by `pgrep -x solid` (`no solid processes`).

---

## 8. Repository State

- `git status --short`: *(empty)*
- `git log --oneline -1`:
  `0e6a0769 (HEAD -> shallowarc1) Decision N-518 (timeoutmask1 round 3 in, its facade commit read by the architect, the trial with today's main made and gated, on the Mac mini; review CF's second read queued; chamfersize1 round 4 resumed after a refused command; shallowarc1 starts as a measurement), the engineer's report with its evidence, the two messages and the brief`

