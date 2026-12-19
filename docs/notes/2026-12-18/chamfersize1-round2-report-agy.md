# chamfersize1, round 2: the agy engineer's hand-back (head `1540feb7`)

Handed back on 2026-12-18 at 22:38; saved here at 22:39. The engineer's report, kept as it came. Its tables are in `chamfersize1-round2-evidence/` beside this note.

---

# `chamfersize1`, round 2 hand-back report (N-465)

**All four go-on conditions held on `round2_table.tsv` before any commit:**
1. **Condition 1 (reviewer's 6 bump rows):** PASS — all five bump rows (`0.01`, `0.04`, `0.1`, `0.04 half=6`, `0.04 centre=68`) are refused in plain words via knot-span sampling (`388–865` samples, spreads `0.089°–7.770°`); the no-bump row is exact at `dV = 256.000000000` with both rails at `2.000000 mm`.
2. **Condition 2 (tracked scan byte-identical):** PASS — `tracked_round2.tsv` (pre-commit measurement) and `tracked_round2_final.tsv` (final HEAD) are both byte-identical (`61,698` bytes, `cmp` exit 0) to Stage 2's `tracked_after.tsv`.
3. **Condition 3 (Stage 2 tests unchanged):** PASS — every assertion of `vendor/csg_brep_model/tests/chamfer_size.rs` (5/5) and `crates/engine/tests/chamfer_size.rs` (5/5) passed unchanged.
4. **Condition 4 (sample cap <= 20,000):** PASS — the largest sample count across all 479 measured edges is **865** (at `peak=0.1, centre=64, half=3`).

- **Date / times (`date`):** started `Fri Dec 18 21:15:13 PST 2026`; finished `Fri Dec 18 22:37:13 PST 2026`.
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyC` on `chamfersize1` (HEAD `1540feb7`, 3 new commits on top of Stage 2 `e890483b`).
- **Report folder & tables:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`
  - `report3.md` (this report)
  - `round2_table.tsv` — 479 edge rows across all four measurement groups
  - `tracked_round2.tsv`, `tracked_round2_final.tsv` — byte-identical to `tracked_after.tsv`
  - `progress.md`

---

## 1. Measurement summary (`round2_table.tsv`)

| Group | Edge rows | Law (a) simple (`17` samples) | Law (b) knot-span (`17–865` samples) | Law (c) unknown | Max samples | Outcome |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `review_by_bumps` (6 rows) | 6 | 1 (no-bump, `plane(planar)/plane(planar)`) | 5 (`bspline/bspline`) | 0 | 865 | no-bump exact (`dV=256.000000000`), all 5 bumps refused |
| `review_by_right_angle` (10 bodies) | 20 | 18 | 2 (bent sweep cap `bspline/plane`, 0 crossed interior knots -> 17 samples) | 0 | 17 | all 10 exact, volumes identical to `main` to 12 decimals |
| `stage2_facade` (`chamfer_size`) | 29 | 28 | 1 (3.5 twisted loft `bspline/plane`, 17 samples, spread `23.165°`) | 0 | 17 | 5/5 tests pass unchanged |
| `stage2_engine` (`chamfer_size`) | 31 | 31 | 0 | 0 | 17 | 5/5 tests pass unchanged |
| `tracked` (235 `.solid` files / 249 rows) | 393 | 393 | 0 | 0 | 17 | byte-identical to `tracked_after.tsv` |
| **Total** | **479** | **471** | **8** | **0** | **865** | **all 4 conditions pass** |

### The 8 non-simple edges in `round2_table.tsv` (Law (b) kernel knot counts)

| Group / Case | Face 1 / Face 2 | `curve` knots | `trim1` knots | `trim2` knots | `surf1` U+V knots | `surf2` U+V knots | Samples | Spread (°) | Verdict | `dV` (mm³) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `review_by_bumps` (`0.01, c=64, h=3`) | `bspline` / `bspline` | 44 | 2 | 2 | 46 | 46 | 388 | `8.937400e-2` | refused | — |
| `review_by_bumps` (`0.04, c=64, h=3`) | `bspline` / `bspline` | 69 | 2 | 2 | 71 | 71 | 613 | `1.397789e0` | refused | — |
| `review_by_bumps` (`0.1, c=64, h=3`) | `bspline` / `bspline` | 97 | 2 | 2 | 99 | 99 | 865 | `7.769841e0` | refused | — |
| `review_by_bumps` (`0.04, c=68, h=3`) | `bspline` / `bspline` | 70 | 2 | 2 | 72 | 72 | 622 | `1.398351e0` | refused | — |
| `review_by_bumps` (`0.04, c=64, h=6`) | `bspline` / `bspline` | 61 | 2 | 2 | 63 | 63 | 541 | `4.580496e-1` | refused | — |
| `review_by_right_angle` (bent sweep cap #0) | `bspline` / `plane` | 2 | 2 | 2 | 84 | 0 | 17 | `2.620777e-12` | exact | `18.647888670` |
| `review_by_right_angle` (bent sweep cap #2) | `plane` / `bspline` | 2 | 2 | 2 | 0 | 84 | 17 | `2.709833e-12` | exact | `18.647888670` |
| `stage2_facade` (3.5 twisted loft) | `bspline` / `plane` | 2 | 2 | 2 | 4 | 0 | 17 | `2.316526e1` | refused | — |

On the bent sweep cap edges (`bspline / plane`), the sweep side has 84 V-knots along the path and only 2 U-knots across the cap; bringing crossed surface knots to the edge's parameter `t` yields 0 interior crossings (1 span, 17 samples, spread `2.7e-12°`, exact `V = 4571.229705715392`). On the no-bump straight sweep (`peak = 0`), both side faces are recognized as planar (`is_planar(k, 1e-9)`), taking Law (a) (17 samples, spread `0`, exact `dV = 256.000000000`).

---

## 2. Changes by commit and file

Nothing under `vendor/csg_brep/` was modified. `ops::fillet` is untouched. Nothing under `crates/engine/src/`, `crates/model/src/`, `app/`, or `crates/viewport/` was modified.

1. **`1e668d98` — `Exact chamfer: sample every knot span on non-simple faces (N-465)`** (facade alone):
   - `vendor/csg_brep_model/src/tess.rs` (+294 / -52 lines):
     - Replaced `edge_dihedral_angle_range` with `edge_dihedral_angle_samples(k, b, e) -> Result<EdgeAngle, BrepError>` (`EdgeAngle::{Unclassified, Unknown, Known(Vec<(f64, Option<bool>)>)}`).
     - Law (a): `is_simple_surface` accepts `Plane`, `Cone` (includes cylinders), `Sphere`, `Torus`, and any face where `surface.is_planar(k, 1e-9)` is true; when both adjacent faces are simple, samples the exact same 17 evenly spaced points as Stage 2.
     - Law (b): otherwise gathers interior breaks from `curve.knots_with_status`, both trims' `knots_with_status` (requiring `ks.status.is_ok()` and `>= 2` finite knots), and both surfaces' `knots_with_nurb` in U and V (`BSpline`, `SurfOfRevolution`, `SurfOfExtrusion`, and `OffsetSurface` falling back to `base_surface`); maps crossed surface U/V knot lines to edge parameter `t` by 4-substep bracketing + bisection; samples every span's two ends plus 8 interior points (15 interior when there is only 1 span).
     - Law (c): returns `EdgeAngle::Unknown` if any of the five break queries fails or for surface kinds whose piece breaks the kernel cannot report (`CurveBounded`, `SrfInVolume`, and `StepSurface` whose base is not simple, since `StepSurface::knots` returns only the outer `[lo, hi]` domain).
   - `vendor/csg_brep_model/src/ops.rs`:
     - Extracted `pub(crate) fn chamfer_radius_from_samples(samples: &[(f64, Option<bool>)], size: f64) -> Result<f64, BrepError>` holding the spread (`0.001°`), `mixed` convexity, `1e-12` right-angle line, and `size * tan(a/2)` rule.
     - Updated `chamfer_radii` to refuse `EdgeAngle::Unknown` with the existing plain-words sentence (`"an exact chamfer needs an edge whose angle stays the same along its length"`).
2. **`363f4209` — `Add round 2 chamfer tests for bumped sweeps, STEP fallback, and mixed convexity (N-465)`**:
   - `vendor/csg_brep_model/tests/chamfer_size.rs` (+139 lines):
     - `bumped_sweep_table_refuses_every_bump_and_keeps_plain_sweep_exact`: all 6 rows of review BY's bump table (`Size = 2`), asserting `dV = 256.0` to `1e-6` and both long rails at `2.000000 mm` to `1e-6` across 2001 samples on the plain sweep, and plain-words refusal on all 5 bump rows.
     - `real_convex_to_concave_loft_edge_is_refused`: real degree-1 loft from a convex 4-gon to a concave dart whose vertical edge turns from an outside to an inside corner, asserting plain-words refusal.
   - `vendor/csg_brep_model/src/ops.rs` (+37 lines, `#[cfg(test)] mod chamfer_verdict_tests`):
     - `mixed_convexity_with_identical_angle_is_refused`: feeds `[(FRAC_PI_2, Some(true)), (FRAC_PI_2, Some(false))]` directly to `chamfer_radius_from_samples` so dropping `mixed` is caught independently of any angle spread.
     - `constant_non_right_angles_scale_by_tan_half_and_spread_above_tol_is_refused`: checks `60°`/`120°` scaling and spread just above `CHAMFER_ANGLE_SPREAD_TOL`.
   - `crates/engine/tests/chamfer_size.rs` (+205 lines):
     - `bumped_sweep_step_body_falls_back_to_mesh_with_doubt_holding_hand_figure`: builds an AP214 Part 21 STEP solid for a `20 × 20 × 128 mm` clamped cubic B-spline prism (`129` poles, `127` knots, `peak = 0.1` bump centred at `y = 64`, `half = 3`), imports it via `import_step` as an exact `Solid::Imported` (`V0 = 51531.451263`), and applies `Solid::Chamfer` (`Size = 2.0`) through `MeshEngine::new()`. At 17 even samples this prism has exact `0.000°` spread (so Stage 2 built it exact with wrong rails); with Law (b) it builds approximately (`!built.exact`), reports `VARYING_REASON`, and `shown_volume(0.0)` holds the hand-integrated Law-C volume (`51274.517835 mm³`) within its written doubt and step.
3. **`1540feb7` — `Update chamfer changelog for knot-span sampling and open-file behavior (N-465)`**:
   - `CHANGELOG.md` (+26 / -14 lines): updated the `chamfersize1` entry under `## v0.34.6 (in work, untagged)` to state accurately what builds exact (simple faces and knot-span-verified free-form faces), what is refused (angle varying `> 0.001°`, outside-to-inside turn, or surfaces whose piece breaks the kernel cannot report), and the two previously unsaid open/save behaviors (no star in title and no "about" in Properties when an older non-90° part opens as the new shape; Save rewrites identical bytes so an older build opens the same file as the old shape).

---

## 3. Tests and what was red before (and note on F3)

- **F1 facade bump table (`bumped_sweep_table_refuses_every_bump_and_keeps_plain_sweep_exact`):** red at Stage 2 (`e890483b`) — 4 of the 5 bump rows (`0.01`, `0.04`, `0.1`, `0.04 half=6`) built exact with short rails (down to `1.7498 mm` and `dV = 254.900 mm³`). Now green (all 5 refused, plain row exact `256.000000` with rails at `2.000000`).
- **F1 engine STEP bumped prism (`bumped_sweep_step_body_falls_back_to_mesh_with_doubt_holding_hand_figure`):** red at Stage 2 — at 17 even samples the spread is `0.000°`, so Stage 2 built the chamfer exact with rolling-ball rails. Now green (`!built.exact`, plain-words reason, `shown_volume(0.0)` covers `51274.517835 mm³` within its written doubt and step).
- **F3 (`mixed` convexity):** We built a real convex-to-concave edge (`real_convex_to_concave_loft_edge_is_refused`: degree-1 loft from convex 4-gon to concave dart), and it is refused; however, on any smooth real edge turning from outside to inside corner, the dihedral angle continuously crosses `180°`, so the angle-spread check fires too (`hi - lo > 0.001°`). No real edge was found where convexity flips without `hi - lo` also exceeding `0.001°`. Therefore `mixed` itself is held by the unit test `ops::chamfer_verdict_tests::mixed_convexity_with_identical_angle_is_refused` on `chamfer_radius_from_samples`, which fails cleanly when `mixed` is dropped.

---

## 4. Take-outs (tree restored to `git status --short` empty after each)

1. **Take-out (1) — rule (b) reverted to 17 even samples** (`if true || (is_simple_surface(k, s1) && is_simple_surface(k, s2))` in `vendor/csg_brep_model/src/tess.rs:991`):
   - `makepad-csg-brep-model --test chamfer_size` (6 passed, 1 failed):
     `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:568:75: bump peak=0.01 centre=64 half=3 must refuse: ()`
   - `solid-engine --test chamfer_size` (5 passed, 1 failed):
     `panicked at crates/engine/tests/chamfer_size.rs:587:5: bumped prism chamfer must NOT be exact`
2. **Take-out (2) — rule (c) taken out:** not applicable — **0 rows** in `round2_table.tsv` rested on rule (c) (`unknown_pieces`), because every non-simple face in the measurement table (`BSpline`) returned valid kernel knots.
3. **Take-out (3) — `mixed` check dropped** (`if hi - lo > CHAMFER_ANGLE_SPREAD_TOL` in `vendor/csg_brep_model/src/ops.rs:619`):
   - `makepad-csg-brep-model --lib chamfer_verdict_tests` (1 passed, 1 failed):
     `panicked at vendor/csg_brep_model/src/ops.rs:954:14: flipping from convex to concave must be refused even at equal bevel angle: 2.0`

---

## 5. Verification runs on final HEAD (`1540feb7`)

All commands ran offline in release mode with `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one heavy run at a time.

| Command | Exit | Passed | Failed | Ignored | Wall (s) | Notes |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size` | 0 | 7 | 0 | 0 | 3 | Includes bump table + convex-to-concave loft |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 473 | 0 | 0 | 400 | Includes STEP bumped-prism fallback test (6/6 in `chamfer_size`) |
| 235-file tracked `.solid` Chamfer scan (`scan_all_tracked_chamfer_files`) | 0 | 1 | 0 | 0 | 254 | `tracked_round2_final.tsv` byte-identical to `tracked_after.tsv` (`cmp` exit 0) |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 269 | `volumes: 39 bodies compared, 0 not compared, all as recorded` (`302.7 s` CPU) |
| `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` | 0 | 55 | 0 | 10 | 2140 | Includes 2 new unit tests (`chamfer_verdict_tests`), 7 `chamfer_size` tests, 900s watchdog test, 823.6s `kernel_tangent_end`; 10 pre-existing ignored tests |

---

## 6. What was not run

- The app's crate (`cargo test --release --offline -p solid`), its source guards, and `tools/gate/demos.sh` on the merged tree (explicitly excluded by the brief: "The app's crate, its guards and the demos on the merged tree are the architect's, on another machine: do not run them.").
- The rest of `solid-model` beyond the 235-file tracked Chamfer scan and `tools/gate/volumes.sh`.
- Any `solid` binary window (no app window was started in this round).

---

## 7. Worktree state

### `git status --short`

```
(empty)
```

### `git log --oneline main..chamfersize1`

```
1540feb7 Update chamfer changelog for knot-span sampling and open-file behavior (N-465)
363f4209 Add round 2 chamfer tests for bumped sweeps, STEP fallback, and mixed convexity (N-465)
1e668d98 Exact chamfer: sample every knot span on non-simple faces (N-465)
e890483b Document exact chamfer size rule in changelog (N-445)
82b5e884 Add chamfer size and varying-angle fallback tables to engine tests (N-445)
f097d509 Add exact chamfer size tables to brep-model tests (N-445)
6b11972e Exact chamfer: scale radius by tan(a/2) on constant-angle edges (N-445)
```
