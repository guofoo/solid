# Review DJ of `shellwalls1` round 5 (`40d617b9`, on the trial `1918e7a2` against `main` `ae2b5f97`): the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at its end (a fresh agy reviewer, 06:59 to 09:05), verbatim from its `report.md`. Its probes, their outputs, the take-out logs and its saved documents are in `review-dj-shellwalls1-r5-evidence/` beside this note. The brief is `review-dj-shellwalls1-r5-brief.md`.

---

Not clean

Review DJ: `shellwalls1` round 5 (`40d617b9`) on trial `1918e7a2` against `main` (`ae2b5f97`).
Reviewed 2026-12-22 (`07:14` to `09:02` PST). Evidence, probe outputs, take-out logs, and saved `.solid.unchecked` documents are in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/`.

Why it is not clean: four user-reachable findings remain where a body built with normal app commands writes a volume, area, or centre outside its stated step (three of them directly inside round 5's stated class — "every step that works a body's corners out again at another place" — and one a direct gap in Review DE's Finding 2 on the exact route). All four are also present on `main` (`ae2b5f97`), with exact `main` rows shown below. Everything round 5 did repair (Pattern and stock-frame counting on the triangles' route, the exact route's `moved_through` charge without `4ε·size`, the `walls.rs` text check, all 12 take-outs, all owed tests, and the hidden-window Properties readout) holds.

## Findings (all user-reachable with app commands, all also present on `main`)

1. **Review DE's Finding 2 (`bool_roundtrip`) still writes a wrong exact volume on `MeshEngine::new()` (`exact = true`) at `p = 2e9` and `p = 2.5e9` — 5 steps outside its step (`7677.595` at step `0.001` for hand `7677.6`).**
   - **Reachability:** User-reachable with app commands (Box, Shell, Move, Combine Union, Combine Cut). Holds the merge under N-645; also present on `main` (`ae2b5f97`).
   - **Saved document:** `out/f2_bool_exact_2.5e9.solid.unchecked` (0.2 mm Box at `[p, p, p]`, 200 × 240 × 120 mm Box at origin shelled 0.05 mm open ±Y, `Union(cube, shell)`, `Cut(union, eraser)` with 40 mm eraser at `[p, p, p]`).
   - **Cause:** The exact kernel's Boolean (`vendor/csg_brep/src/boolean/merge/p1.rs:886`, `temporary_brep_transform` / `SmTemporaryBrepTransform`) translates **both** operands by `-center` of their combined bounding box (`[-1.25e9, -1.25e9, -1.25e9]`) whenever `|center| > 1000 mm` and translates the result back by `+center`. That rounds the origin Shell's 0.05 mm walls at `1.25e9` mm. Meanwhile `exact.rs::moved_through` counts only `BrepOp::Place` and `BrepOp::Mirror` — it does not count `BrepOp::Boolean`'s internal temporary shift, and because the placed cube at `2.5e9` is cut away leaving `end = [100, 120, 60]` and `after = 0`, `fitted.standing` is near zero (`Ve = 1.208e-7`).
   - **Rows (`p = 2.5e9`, hand `7677.6` mm³):**
     - Trial (`1918e7a2`) `new` (`exact = true`): `V = 7677.595` (`raw 7677.595425`, `Ve = 1.2083e-7`, `step = 0.001`) — **5.0 steps off**. (Same at `p = 2e9`: `7677.595`, `step = 0.001`, 5.0 steps off.)
     - `main` (`ae2b5f97`) `new` (`exact = true`): `V = 7677.595` (`raw 7677.595425`, `Ve = 1.1512e-7`, `step = 0.001`) — **5.0 steps off**.
     - On `mesh` (`exact = false`), `main` wrote `7677.629` at `step = 0.001` (`Ve = 1.0292e-4`, 29 steps off) and trial repairs it to `7680` at `step = 10` (`Ve = 1.6291`).

2. **`Solid::Sweep` with an off-axis path frame is missing from round 5's class on BOTH routes — writes up to 18,646 steps off on `exact = true` and 37,292 steps off on `mesh`, and negative volume `-5,760,000` on `mesh` at `4.58e10`.**
   - **Reachability:** User-reachable with app commands (two Sketches, Move/Rotate Sketch, Sweep; single feature, zero Booleans). Holds the merge under N-645; also present on `main` (`ae2b5f97`).
   - **Saved document:** `out/sweep_tilted_5.5e12.solid.unchecked` (200 × 240 mm Rect on `Plane::Xy` at `[0, 0, 0]` rotated `[0, 45, 0]`, swept along a 120 mm line along the profile normal on `Plane::Xz` placed at `[p, 0, -p]`, so the swept block sits at the origin, hand `V = 5,760,000` mm³, `A = 201,600` mm²).
   - **Cause:** On the triangles' route, `crates/engine/src/sweep.rs:144-156, 279` maps the profile into `path.frame` at `p` and back to the origin without recording the move in `picks.spread`. On the exact route, `crates/engine/src/exact/recipe.rs:413-417` computes `sweep_span(end - start, n)` through `path.frame.position` at `p` while emitting `BrepOp::Extrude` with `at = [0, 0, 0]`, so `moved_through` sees no move. In addition, an unrotated 200 × 240 Rect at `[0, 0, 0]` swept along a straight 120 mm path at `[p, p, 0]` (`2B_SWEEP1_OFFPATH`) inverts on `mesh` at `4.58e10` and `5.5e12` and writes **`-5,760,000` mm³** at step `0.001` (`err = 6.753e-5`).
   - **Rows (`sweep_tilted_5.5e12.solid.unchecked`, hand `V = 5760000`, `A = 201600`):**
     - Trial `new` (`exact = true`): `V = 5759981.354` (`Ve = 1.3052e-7`, `step = 0.001`, **18,646 steps off**); `A = 201599.658` (`step = 0.001`, **342 steps off**).
     - `main` `new` (`exact = true`): `V = 5759981.354` (`Ve = 5.7600e-8`, `step = 0.001`, **18,646 steps off**); `A = 201599.658` (`step = 0.001`, **342 steps off**).
     - Trial `mesh` (`exact = false`): `V = 5759962.708` (`Ve = 8.0717e-5`, `step = 0.001`, **37,292 steps off**); `A = 201599.192` (`step = 0.001`, **808 steps off**). Already **3 steps off** (`5759999.997` at `step = 0.001`) at `p = 1e9`.
     - `main` `mesh` (`exact = false`): `V = 5759962.708` (`Ve = 8.0640e-5`, `step = 0.001`, **37,292 steps off**); `A = 201599.192` (`step = 0.001`, **808 steps off**).

3. **`Solid::Loft` with a far first section frame is missing from round 5's class — writes 67 steps off (`9604400.433` at step `0.001` for hand `9604400.5`) on BOTH `MeshEngine::new()` and `MeshEngine::mesh_only()`.**
   - **Reachability:** User-reachable with app commands (three Sketches, Move Sketch 1, Loft, Box, Combine Intersect). Holds the merge under N-645; also present on `main` (`ae2b5f97`).
   - **Saved document:** `out/loft3_frac_1e10.solid.unchecked` (3-section `Loft` of `200.05 × 240.05` mm Rects at `[-p, -p, -1000]`, `[0, 0, -500]`, `[0, 0, +500]`, then `Intersect` at the origin with `400 × 400 × 200` mm covering `z ∈ [-100, +100]`, 400 mm clear of every section plane; exact hand `V = 200.05 × 240.05 × 200 = 9,604,400.5` mm³).
   - **Cause:** `crates/engine/src/sections.rs:246-282` projects every section into `sections[0].frame` at `-p` (`delta = section.frame.position - base.position`, `q = along(delta, ...)`) and transforms the loft vertices back to the origin (`w = base.position + ...`) without counting the round-trip in `picks.spread`. Because the Loft spans `[-p, 0]`, `boolean_in_stock_frame` on the subsequent `Intersect` sees `origin = [0, 0, 0]` and skips.
   - **Rows (`loft3_frac_1e10.solid.unchecked`, hand `V = 9604400.5` mm³, `exact = false` on both engines):**
     - Trial `new` and `mesh`: `V = 9604400.433` (`raw 9604400.432846`, `Ve = 1.0104e-4`, `step = 0.001`) — **67.0 steps off**. Already **4.0 steps off** (`9604400.496` at `step = 0.001`) at `p = 3.35e8`.
     - `main` `new` and `mesh`: `V = 9604400.433` (`raw 9604400.432846`, `Ve = 1.0094e-4`, `step = 0.001`) — **67.0 steps off**.

4. **`Solid::Rib` on the triangles' route calls `csg::Op::Boolean` directly without `boolean_in_stock_frame` or `check_boolean` (`crates/engine/src/mesh_engine.rs:782`) — silently drops the entire `12,000` mm³ rib at `p = 1e10`.**
   - **Reachability:** User-reachable with app commands (L-bracket Extrude + Rib at `1e10`, Mirror back to origin; shows in triangle preview / `mesh` route; exact route builds `exact = true` at the right volume). Holds the merge under N-645 (or tracks as an existing `main` fault); also present on `main` (`ae2b5f97`).
   - **Saved document:** `out/rib_mirrorback_1e10.solid.unchecked` (60 × 60 × 40 mm L-bracket of 10 mm walls at `x = 1e10` + 15 mm thick diagonal Rib `12,000` mm³, mirrored back across `X = p/2`, hand `V = 56,000` mm³; also tested with 50 × 50 L-bracket `40,000 + 12,000 = 52,000` mm³ in `out/p2_deep2.out`).
   - **Rows (`mesh` route, `exact = false`):**
     - Trial (`p2_deep2.out`, hand `52,000`): writes `V = 40000` (`step = 1`, **12,000 steps off**), `A = 12198.8` vs `13165.685` (`step = 0.1`), `Cy = 24.167` vs `19.359` (`step = 0.001`). (`new` builds `exact = true` at `52000`.)
     - `main` (`rib_mirrorback_1e10.solid.unchecked`, hand `56,000`): writes `V = 44000` (`step = 0.001`, `Ve = 1.1334e-6`, **12,000,000 steps off**), `A = 12081.633` vs `13048.528`. (`new` builds `exact = true` at `56000`.)

---

## Found without being asked

- **Why Review DE's two Pattern documents (`pat_roundtrip_335000000` and `pat_roundtrip_3000000000`) are refused with `"The intersection is empty"`:** inspecting the JSON files shows both have `"whole_body": false` on `Linear Pattern 2`, so the second pattern repeats the Cut tool rather than the body and never brings the shell back to the origin. The other two (`10000000000` and `45848969577`) omit `"whole_body"` (default `true`) and build.
- **Why `round_trips.rs` missed Finding 1:** `Out::StockFrame` uses `PLACES = [1e8, -334664010.61363024, 4.5848969577067345e10, 5.5e12]`. At `1e8`, `exact = true` builds `7677.599714` which happens to round to `7677.600` (within 0.001); at the other three places the exact kernel falls back to `exact = false` where `boolean_in_stock_frame` covers it. Between `1e9` and `2.5e9`, `exact = true` succeeds and misses by up to 5 steps.
- **Git merge verification on `crates/engine/src/mesh_engine.rs`:** the trial merge `1918e7a2` cleanly kept both `main`'s changes (`LAST_ALLOWANCE`, `final_answers::replacement()`, `Approximation::Panicked`) and round 5's changes (`count_moves`, `boolean_in_stock_frame`, `Blend.moves`, `open_shell` turns, Pattern `picks.spread.moved`).
- **Compiler warning in `app/src/mass_properties.rs:2`:** `warning: unused import: show_number` during release builds of `solid`.
- **Minor comment slip in `crates/model/tests/shell_documents/round_trips.rs:239`:** comment says `"open at +X"` while line 246 opens `normal: [-1., 0., 0.]` (`-X`); the hand centroid formula on line 251 matches `-X`.

---

## 1. Replay

Replayed all 6 Review DE saved documents (verified byte-for-byte identical between `reviewQ/crates/model/tests/shell_documents/review_de/` and `review-de/out/`) plus Findings 1 (`F1_PAT`) and 2 (`F2_BOOL_diag`, `F2_BOOL_asym`) at 11 distances (`1e7`, `1e8`, `-3.35e8`, `7.5e8`, `2.5e9`, `7.5e9`, `2e10`, `-4.58e10`, `1e11`, `5e11`, `1e12`, `5.5e12` mm) and along Y and Z at `4.58e10`, on both `MeshEngine::new()` and `MeshEngine::mesh_only()` (`out/p12.out`, follow-up `out/p2_deep.out`).

- **Review DE's 6 documents:**
  - `bool_roundtrip_335000000`: `exact = false`, `V = 7678` (`step = 1`, `raw 7677.602`, `err = 2.179e-1`), `A = 307168` (`step = 0.1`), `C = (0, 0, 0)` (`step = 0.1`) — OK on both engines.
  - `bool_roundtrip_10000000000`: `exact = false`, `V = 7700` (`step = 100`, `raw 7677.483`, `err = 6.502`), `A = 307170` (`step = 10`), `C = (0, 0, 0)` (`step = 10`) — OK on both engines.
  - `pat_roundtrip_335000000`, `pat_roundtrip_3000000000`: refused (`"The intersection is empty"`) on both engines (same as `main`; `"whole_body": false` in the saved JSON).
  - `pat_roundtrip_10000000000`: `new` (`exact = true`) `V = 7678` (`step = 1`, `err = 3.410e-1`); `mesh` (`exact = false`) `V = 7680` (`step = 10`, `err = 1.772`) — OK on both engines.
  - `pat_roundtrip_45848969577`: `new` (`exact = true`) `V = 7680` (`step = 10`, `err = 1.564`); `mesh` (`exact = false`) `V = 7700` (`step = 100`, `err = 8.125`) — OK on both engines.
- **New places on Finding 1 (Pattern out-and-back, X/Y/Z, `1e7..5.5e12`):** all rows OK on both engines.
- **New places on Finding 2 (Boolean stock-frame out-and-back):** **FAILS on `new` (`exact = true`) at `p = 2e9` and `p = 2.5e9`** (Finding 1 above: `7677.595` at `step = 0.001` for hand `7677.6`, `Ve = 1.208e-7`, 5.0 steps off). At `1e9` (`new`, `exact = true`) raw is `7677.601144` (`7677.601` at `0.001`, 1.0 step off — right at the cliff). All `mesh` rows OK.

## 2. The class, one step aside

Audited `crates/engine/src/mesh_engine.rs`, `sections.rs`, `sweep.rs`, `exact/recipe.rs`, `exact/import.rs`, `finish.rs`, and probed every coordinate-moving or frame-changing construction omitted from the engineer's 13-item list (`out/p12.out`, `out/p2_deep.out`, `out/p2_deep2.out`):

| Construction tested | Places | Result |
|---|---|---|
| `Solid::Loft` (3 sections, section 0 at `[-p, -p, -1000]`, sections 1 & 2 at origin, intersected at origin) | `1e8`, `3.35e8`, `1e9`, `1e10`, `4.58e10` | **FAILS (Finding 3)** on both `new` and `mesh` (`exact = false`): 4 steps off at `3.35e8` (`9604400.496`), **67 steps off** at `1e10` (`9604400.433` vs `9604400.5`, `step = 0.001`). (`2A2_LOFT2_OUTBACK` placed out and back was OK because `Placed` counted it.) |
| `Solid::Sweep` (tilted profile at origin, straight path on `Plane::Xz` at `[p, 0, -p]`) | `1e5..5.5e12` | **FAILS (Finding 2)** on both `new` (`exact = true`) and `mesh` (`exact = false`): `mesh` 3 steps off from `1e9` (`5759999.997`), and at `5.5e12` `new` is **18,646 steps off** (`5759981.354`) and `mesh` **37,292 steps off** (`5759962.708`), area 342 / 808 steps off. |
| `Solid::Sweep` (unrotated profile at origin, straight Z path at `[p, p, 0]`, `2B_SWEEP1_OFFPATH`) | `1e8..5.5e12` | **FAILS (part of Finding 2)** on `mesh` at `4.58e10` and `5.5e12`: inverted mesh writes **`-5,760,000` mm³** (`step = 0.001`). (`new` `exact = true` OK.) |
| `Solid::Rib` (L-bracket + Rib at `p`, mirrored back to origin) | `0`, `1e8`, `1e10` | **FAILS (Finding 4)** on `mesh` at `1e10`: `40000` vs `52000` (`step = 1`, drops entire `12,000` mm³ rib silently); `new` (`exact = true`) OK. |
| Feature copied by a Mirror (`2E_FEATMIRROR_CUT`, mirrored feature Cut) | `1e8`, `4.58e10` | OK on `new` (`exact = true`) and `mesh` at `1e8`; refused cleanly by `check_boolean` on `mesh` at `4.58e10`. |
| Imported STEP body (`Document::from_step`) placed out to `p` and mirrored back (`2F_IMPORTED_PLACED_MIRRORBACK`) | `1e8`, `1e10`, `4.58e10` | OK on both `new` (`exact = true`, `step = 0.01..10`) and `mesh` (`step = 0.1..10`). (`2F2` STEP export of a body at `1e8` refused by exporter.) |
| `Combine` of bodies standing apart (`2G_COMBINE_APART`, two copies at `0` and `p`, far one cut away) | `1e8`, `1e10` | OK on both engines (`7678` step `1` at `1e8`, `7700` step `100` at `1e10`). |

## 3. The four counts with no red test

Built real documents where each of `Revolve`, `Hole`, `Blend`, and `ShellTurn` is the **only** step that reaches far (zero `Placed`, `Mirror`, `Pattern`, or `Combine`), and ran them both with all four counts intact (`out/p3_with.out`) and with all four counts removed together (`out/p3_without.out`, then restored and verified clean):

- **Revolve (`mesh_engine.rs:885`):** sketched at the sketch limit (`9.9e7` mm) — ring revolved about a vertical line at `9.9e7`, ring about a 37°-tilted line at `9.9e7`, and a thin `0.05 mm` washer (`r = 1..5e7`) about `4.9e7`. Result: **OK even with count removed**. `V_err` changed only from `2.227e12` to `2.224e12` on the washer and stayed `1.720e1` (`step = 100`) on the rings because curved-facet shortfall (`FacetSide`) overwhelms coordinate rounding by 4–6 orders of magnitude.
- **Hole (`mesh_engine.rs:998`):** origin-spanning `Box` `[-p, +p]` at `p = 1e8` and `p = 1e10` (so `boolean_in_stock_frame` sees `origin = [0, 0, 0]` and skips) with a single `Ø20` Hole drilled at `x = p - 50`. Result: **OK even with count removed**. `V_err` changed from `6.409e6` to `6.406e6` (`1e8`, `step = 1e8`) and `6.409e10` to `6.406e10` (`1e10`, `step = 1e12`) because `FACET_ROUNDING * A * size` + `Mesh::standing()` on the origin-spanning stock dwarfs the cutter's rounding. On any non-origin-spanning stock, `boolean_in_stock_frame` already counts the cutter at the same reach.
- **Blend (`mesh_engine.rs:912`):** `Extrude` sketched at `[9.9e7, 0]` with `rounded_box` (`Fillet` `r = 0.05` and `r = 10` on all 12 edges) and stock-frame `Chamfer` (`s = 0.05` and `s = 1.0`). Result: **OK even with count removed**. `V_err` stayed `1.784e2` (`r = 0.05`), `2.501e4` (`r = 10`), `1.615e-1 -> 1.538e-1` (`s = 0.05`, `step = 1`), and `6.001e1 -> 6.000e1` (`s = 1`, `step = 1000`): facet shortfall (`rounded_box`) and `finish_spread` blend change (`Chamfer`) dominate by 4–6 orders of magnitude.
- **ShellTurn (`mesh_engine.rs:1056`):** `Circle` (`r = 30`) sketched at `[0, 9.9e7]` on `Plane::Yz`, extruded `90` mm, shelled `1` mm open at `-X` (forcing sampled `open_shell`'s 90° turn and back). Result: **OK even with count removed**. `V_err` stayed `2.403e1` (`step = 100`) because curved-cylinder facet shortfall dominates by 5 orders of magnitude.

Conclusion: confirmed the engineer's claim — no real document was found where removing any of these four counts alone turns a figure wrong, because the sketch limit (`1e8`) bounds non-moved reach and curved-facet / blend / stock-span doubt already dominates there.

## 4. The exact route's charge

- **Code audit (`exact.rs::moved_through` vs kernel):**
  - Checked `vendor/csg_brep_model/src/ops.rs` (`place`), `vendor/csg_brep/src/topology/brep/p5.rs` (`transform`), `mirror.rs`, `surface/plane/p2.rs`, `surface/cone/p1.rs`, `surface/surface/p2.rs`, `geom/axis2_placement.rs`, and `boolean/merge/p1.rs`.
  - For pure `Place` and `Mirror`: `p5::transform` and `mirror::mirror` work point-by-point on vertices, curve control points, and surface frames/control points (with `Plane::transform` re-deriving plane axes from transformed points and `mirror::mirror` rebuilding UV trims/NURBs). Nothing is summed across the whole body in `Place` or `Mirror`.
  - **What `moved_through` leaves out:**
    1. `BrepOp::Boolean` (`boolean/merge/p1.rs:886`, `temporary_brep_transform`), which shifts BOTH operands by `-center` of their combined bounding box whenever `|center| > 1000 mm` and shifts the result back by `+center` — this directly causes **Finding 1**.
    2. `BrepOp::Extrude` emitted by `Solid::Sweep` when `path.frame.position` is far (`exact/recipe.rs:413-417`), where `sweep_span` subtracts endpoints computed at `p` — this directly causes the exact-route half of **Finding 2**.
- **Independent measurement (`out/p4.out`):**
  - 11 distinct exact bodies (`thin_plate`, `skinny_rod`, `pent_prism`, `turned_pent`, `chamf_box`, `fillet_box`, `l_shell`, `cyl_tube`, `frustum`, `rev_ring`, `drilled`) × 3 origin mirrors + 6 distances (`1e3..1e10`) × 8 moves (`tx`, `diag`, `mirror`, `turn_at`, `tx_back`, `diag_back`, `mirror_back`, `turn_back`) = **393 exact rows**.
  - **0 rows** exceeded `ve` or `charge_v + ve0`.
  - Largest share of total volume error and largest share of move charge above home noise: **`0.3725`** (margin **`2.68×`**) on `skinny_rod` (`1 × 1 × 1000` mm) `turn_at r = 1e5` (`mv = 4.798e-7`, `cv = 1.288e-6`, `ve0 = 1.000e-11`).
  - All 33 origin-mirror (`offset = 0`) rows had `mv ≤ 1e-12 · V0` despite NURBs/UV-trim rebuilding.
- **Worst-path recipes (`out/p4.out`, `out/p6_extra_trial.out`, `out/p6_extra_main.out`):**
  - `4W1_DIFF_TOGETHER` (0.1 mm thin tube from A moved `±X` minus B moved `±Y`, then moved `±Z`): exact through `1e10`, max share `0.0609` (no missing addition).
  - `4W2_PAT_OF_PAT_XY` (Linear Pattern of Linear Pattern): `mv = 0`.
  - `4W2_CIRC_OF_LIN_DISJOINT` (Circular Pattern of Linear Pattern about `[0, 500, 0]`): exact at `1e5` (`share = 0.0012`) and `1e7` (`share = 0.0037` on trial vs `234.69×` on `main`!).
  - `4W3_FAR_CUTAWAY` (solid box/thin_plate at origin unioned with cube at `p`, cube cut away): solid shapes stayed within `Ve`, while the thin Shell variant (`F2_EXACT`, **Finding 1**) broke at `2e9` and `2.5e9` because `temporary_brep_transform` is not in `moved_through`.

## 5. The cost

- **Three rows and 410-row sweep (`out/p56_main.out` vs `out/p56_trial.out`, compared by `compare_p56.py`):**
  - Three rows (`MeshEngine::new()`, `exact = true`):
    - 4 m Box moved 100 mm: `main` `Ve = 6.4000e-4` (`step = 0.01`), trial `Ve = 6.6238e-4` (`step = 0.01`) — same.
    - 2 m Box moved 100 m: `main` `Ve = 8.0000e-5` (`step = 0.001`), trial `Ve = 3.4912e-4` (`step = 0.001`) — same.
    - 8 × 6 × 4 m L shelled 0.057 moved 12.3 m: `main` `Ve = 1.2800e-3` (`8207857.04`, `step = 0.01`), trial `Ve = 1.8370e-3` (`8207857.04`, `step = 0.01`) — same.
    - 32 Boxes 3 m apart: `step = 0.001` on both (also tested by `moves.rs`).
  - Sweep (410 rows): **393 same, 17 coarser, 0 finer, 0 refdiff** — confirming the exact 17 rows the engineer reported, all exact volume only (`Vs` coarser by 10× solely from `moved_through`'s turn/mirror/far-translation charge):
    - `0.001 -> 0.01`: `cube2000` (`turn12m`, `mirror50000`), `slab4000` (`turn12m`, `mirror50000`).
    - `0.01 -> 0.1`: `cube7000` (`x50m`, `x100m`, `diag100m`, `turn12m`, `turnonly`, `mirror5000`, `mirror50000`), `slab10000` (`turn12m`, `mirror50000`), `L8m` (`turn12m`, `mirror50000`), `Lshell8m` (`turn12m`, `mirror50000`).
  - **Is `main`'s finer figure right to its last digit on those 17 rows?** **Yes, on all 17 of 17.** The largest raw miss on `main` across all 17 is `6.104e-4` (`cube7000 diag100m` against step `0.01`, written `343000000000.0` exact), and on `Lshell8m` (`turn12m` / `mirror50000`) `main`'s raw miss is `4.578e-5` / `6.104e-5` (written `8207857.04` for `8207857.044724`, well inside `0.01`). The charge buys safety against worst-case turned/mirrored thin-walled or slender parts at the same reach (`skinny_rod` reached 37% of the charge), not error already visible on these 17 thick/axis-aligned sweep bodies.
- **4 m Box moved 100 mm (`step = 0.01` on both `main` and trial):**
  - The term making it `0.01` on **both** trees is `EXACT_ROUNDING * self.summed()` (`crates/engine/src/digits.rs:321-331`). For a 4000 mm cube, `summed()` adds both `±Z` faces: `2 × 4000² × 2000 = 6.4e10`, giving `1e-14 × 6.4e10 = 6.4e-4`, so `2 × 6.4e-4 = 1.28e-3 > 1e-3` -> `step = 0.01`.
  - Review DE's `3.2e-4` (`step = 0.001`) was a hand-calculation slip counting only one of the two Z faces (missing the factor of 2). `EXACT_ROUNDING * summed()` is already on `main` and is needed to bound exact integration rounding on large flat-faced bodies.
- **Five ordinary parts of our own choosing within 100 m (`out/p56_main.out` vs `out/p56_trial.out`):**
  - `Bracket_L` (100 × 80 × 30 mm), `Flange` (Ø120 × 20 mm with Ø60 bore), `Right_Plate` (80 × 60 × -25 mm on `Plane::Yz`), `Chamf_Block` (60 × 40 × 30 mm with 2 mm top chamfers), `Thin_Tray` (120 × 90 × 25 mm shelled 1.5 mm open +Z) — each alone, linear-patterned, circular-patterned, grid-patterned, unioned, cut, and mirrored at `0`, `100`, `1e4`, `1e5` mm on both `new` and `mesh`: **280 / 280 same, 0 coarser, 0 finer**.

## 6. The platform's far Boolean

Tested at the sketch limit (`1e8` mm) with two bodies separated by `0.05 mm` (half of `plane_tolerance = 1e-9 × 1e8 = 0.1 mm`) on both `main` (`ae2b5f97`) and trial (`1918e7a2`), both `new` and `mesh` (`out/p56_main.out`, `out/p56_trial.out`, `out/p6_extra_main.out`, `out/p6_extra_trial.out`). Results are **identical on both trees and both engines (`exact = false`)**:

| Case (all built with normal commands at `1e8`, gap or wall `0.05 mm`) | Result on BOTH `main` and trial (`new` & `mesh`) |
|---|---|
| `S6A_SKETCH_1E8_{Union,Cut}`: two 20 mm boxes at `1e8` separated by `0.05 mm` (stock does not span 0) | **RIGHT** (`Union` `V = 16000`, `Cut` `V = 8000`) — `boolean_in_stock_frame` shifts both to the stock's corner near 0 before calling the mesh Boolean. |
| `S6B_SPAN_1E8_Union` & `S6C_PAT_1E8_GAP005`: stock spans `0..1e8` (or `Pattern` at `1e8` with spacing `20.05`), so `boolean_in_stock_frame` sees `origin = [0, 0, 0]` and skips | **REFUSED** by `check_boolean`: platform welds the `0.05 mm` gap (`+20 mm³`), caught as `24,020` vs `15,998..24,002` and `16,020` vs `7,998..16,002`. |
| `S6_CUT_SPAN_WALL005`: stock spans `0..1e8`, Cut leaves a `0.05 mm` wall at `1e8` (hand `V = 8020`, `A = 3204`) | **WRONG WITH NO WORD:** writes `V = 8000` (`step = 0.001`), `A = 2400` (`step = 0.001`) — the `0.05 mm` wall (`20 mm³`) is silently erased while staying inside `check_boolean`'s `[0, stock]` band. |
| `S6_UNION_SPAN_GAP005_SILENT`: stock spans `0..1e8`, tool overlaps near `0` by `4000 mm³` and sits `0.05 mm` from the far end at `1e8` (hand `V = 28000`, `A = 8000`) | **WRONG WITH NO WORD:** writes `V = 28020` (`step = 10`), `A = 7200` (`step = 10`, raw `7204`) — the welded `+20 mm³` hides inside the `4000 mm³` overlap slack of `check_boolean`. |

**How to list it:** In a triangle Boolean (`Combine` Union/Cut/Intersect or `Pattern`) whose operands span or reach far from the origin without a local stock-frame shift (for instance a body spanning `0` to `100 km`, or a `Pattern` whose copies stand `100 km` apart), the platform's mesh Boolean treats faces within `10⁻⁹ × max coordinate` (`0.1 mm` at `100 km`, `5.5 m` at `5.5 × 10¹² mm`) as coincident. Disjoint unions near that gap are usually refused by the volume check, but a `Cut` that leaves a thin wall (`0.05 mm` at `100 km`) or a `Union` that already overlaps elsewhere can silently weld or erase the feature and report a wrong volume and area with no warning.

## 7. Take-outs

All 12 take-outs (round 5's 5 + round 4's 7) were applied one at a time, verified **RED** (`exit 101`) on the named test, immediately restored (with mtime updated), and verified `git status --short` empty (`out/takeouts/*.log`):

| # | Take-out | Test | Start | Exit | Elapsed | Panic line |
|---|---|---|---:|---:|---:|---|
| 1 | `pattern` (`mesh_engine.rs`) | `round_trips::bodies_patterned_out_and_back_are_written_within_their_step` | `08:07:05` | 101 | 83s | `round_trips.rs:377:5: 5 of 96 rows: Shell 0.05 open 2 sent out by Linear at 45848969577.067345, back by Pattern (mesh, exact false): volume written 7677.776 vs 7677.599999999999 step 0.001` |
| 2 | `stock_frame` (`mesh_engine.rs`) | `round_trips::bodies_taken_to_the_stock_frame_and_back_are_written_within_their_step` | `08:08:29` | 101 | 9s | `round_trips.rs:377:5: 2 of 32 rows: Shell 0.05 open 2 sent out by StockFrame at -334664010.61363024, back by Own (exact, exact false): volume written 7677.602 vs 7677.599999999999 step 0.001` |
| 3 | `exact_size` (`exact.rs`) | `moves::a_moved_exact_body_pays_for_its_move_and_not_for_its_size` | `08:08:39` | 101 | 5s | `moves.rs:180:5: 32 Boxes 3 m apart: exact true written 184320000 step 0.01 where it wrote step 0.001 (hand 184320000, error 0.0006025450632511537)` |
| 4 | `exact_path` (`exact.rs`) | `moves::a_moved_exact_body_pays_for_its_move_and_not_for_its_size` | `08:08:44` | 101 | 7s | `moves.rs:180:5: 32 Boxes 3 m apart: exact true written 184320000 step 0.01 where it wrote step 0.001 (hand 184320000, error 0.002068946168794643)` |
| 5 | `walls_text` (`app/src/mass_properties/about/walls.rs`, count=1) | `tests::seam::every_bounded_writer_has_a_digit_table` | `08:38:58` | 101 | 39s | `app/src/tests/seam.rs:428:5: assertion left == right failed: Check none, one and all digits at each writer` (`.shown(` in `walls.rs`) |
| 6 | `size_f32` (`digits.rs`) | `places::shells_at_the_edge_of_the_refusal_on_the_mesh_route_scale_1` | `08:08:51` | 101 | 31s | `places.rs:488:5: 11 rows: six open 3 wall 0.05 scale 1 ratio 0.98 place [574438727833.2274, ...] after true: centre X written 574438727824.082 vs 574438727824.0847 step 0.001` |
| 7 | `exact_moved` (`exact.rs`) | `moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land` | `08:09:22` | 101 | 128s | `moves.rs:141:5: 32 of 400 rows: Shell 0.05 open 2 scale 10 placed out and mirrored back at 45848969577.067345 (exact): volume written 7677.776 vs 7677.599999999999 step 0.001` |
| 8 | `mirror` (`mesh_engine.rs`) | `moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land` | `08:11:31` | 101 | 101s | `moves.rs:141:5: 14 of 400 rows: Shell 0.05 open 2 scale 10 mirrored out and back at 45848969577.067345 (mesh): volume written 7677.776 vs 7677.599999999999 step 0.001` |
| 9 | `moved_all` (`finish_spread.rs`) | `moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land` | `08:13:12` | 101 | 112s | `moves.rs:141:5: 28 of 400 rows: Shell 0.05 open 2 scale 10 placed out and mirrored back at 45848969577.067345 (mesh): volume written 7677.776 vs 7677.599999999999 step 0.001` |
| 10 | `join_noise` (`mesh_engine.rs`) | `moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land` | `08:15:04` | 101 | 93s | `moves.rs:141:5: 4 of 400 rows: Shell 0.05 open 2 scale 10 patterned at 5500000000000 (exact): refused, The approximate result of this join could not be trusted: it holds 15,360 mm3, where this stock and tool allow 7,678 to 15,359 mm3` |
| 11 | `cells` (`shell/direct/cells.rs`) | `places::flat_shells_at_every_scale_and_place_are_written_within_their_step` | `08:16:38` | 101 | 7s | `places.rs:424:5: 35 rows: L open 1 wall 0.057 scale 100 place [12345.678, -2345.6, 777.7]: volume written 8207840 vs 8207857.044740772 step 10` |
| 12 | `world_centre` (`app/src/mass_properties.rs`, count=1) | `a_shell_placed_far_and_turned_is_written_within_its_step_where_it_stands` | `08:40:22` | 101 | 9s | `app/src/mass_properties/about/walls.rs:574:5: placed 10000000000000 turned 0 forced false: centre X written 9999999999976.943 vs 9999999999976.943 step 0.001, doubles 0.001953125 apart` |

## 8. The app

- `mass_properties::` and `export::`: **66 passed, 0 failed, 0 ignored** (`app_test_count = 1`, `768s`).
- 25 source-guard filters (`notes/app-source-guards.txt`): **136 passed, 0 failed, 0 ignored** (`app_test_count = 1`, `419s`).
- **Hidden window:**
  - Start: `Tue Dec 22 08:18:02 PST 2026`, `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote .../win/far_outback.solid.unchecked` (copy of `pat_roundtrip_45848969577.solid.unchecked`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), PID `65706`.
  - Selected `Part 1`, waited for exact build, read Properties via `ui json=1`, grabbed `win/far_outback.png`:
    - `200 x 240 x 120 mm, volume 7680 mm3`
    - `Mass 7.68 g`
    - `area 307168 mm2, centre (0, 0, 0)`
    - Matches the engine's exact output (`V = 7680` step `10`, `A = 307168` step `1`, `C = (0, 0, 0)` step `1`).
  - Quit: `./target/release/solid-remote 65706 quit` -> `{"ok":1}`, exited `0` at `Tue Dec 22 08:18:05 PST 2026`.

## 9. The changelog

`git diff ae2b5f97..1918e7a2 -- CHANGELOG.md` is **empty** — round 5 did not edit `CHANGELOG.md` (as instructed in `shellwalls1-round5-message.md`: "I word them at the merge"). Against the trial build:

- **Lines 138–145 (`Still open`, `shellwalls1` 280,000 km centre):** now closed on the trial build (centres round at least to the ulp of their world coordinate).
- **Lines 146–152 (`Still open`, `shellwalls1` 335 km moved Shell):** closed for `Placed`, `Mirror`, `Pattern`, and `mesh` stock-frame moves, but **still open** for exact Boolean far-operand shifts (Finding 1, at `2e9..2.5e9`), `Sweep` with an off-axis path (Finding 2), `Loft` with a far first section (Finding 3), and `Rib` far mesh Booleans (Finding 4).
- **Lines 47–55 (`Shell on flat faces`) and lines 278–282 (`spreadplace1`, "No part within 100 m of the origin is known on which a person sees the difference"):** now apply to **every** moved, mirrored, or patterned body (exact or approximate, not only Shells or Fillets/Chamfers), and large moved/turned/mirrored exact bodies (2–10 m, the 17 sweep rows) now lose one volume digit within 100 m (e.g., 2 m cube turned at 12 m or mirrored at 50 m: `0.001 -> 0.01`; 7 m cube moved 50 m: `0.01 -> 0.1`).
- **Line 175 (`Shell accepts walls from 0.05 to 100000 mm`):** does not mention that far from the origin Shell refuses walls inside that range once doubles can no longer resolve the wall (about 560,000 km for a 0.05 mm wall; line 132 mentions only the refusal wording).
- **What a person should be told and is not yet listed:**
  1. Platform far-Boolean face welding (`10⁻⁹ × max coordinate`, `0.1 mm` at `100 km`) and its silent wrong Cut/Union results when a stock spans the origin (Step 6).
  2. Pattern's proposed spacing far out (`patternfar1`, Review DE item 6).
  3. Any of Findings 1–4 that remain unfixed at merge time (exact Boolean temporary shift on far operands, `Sweep` off-axis path, `Loft` far first section, `Rib` far mesh union).

---

## Runs

All cargo commands ran with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time.

| Run | Start (`date`) | Exit | Counts | Seconds |
|---|---|---:|---|---:|
| Owed model `shell_documents` + `shell_walls` | `Tue Dec 22 07:14:03 PST 2026` | 0 | `22 + 3` passed, 0 failed, 0 ignored | 281s (`261.71s + 0.14s`) |
| Probe `zz_dj_p12` (Steps 1–2, trial) | `Tue Dec 22 07:22:35 PST 2026` | 0 | 2 passed, 0 failed | 25s (`23.33s`) |
| Probe `zz_dj_p2_deep` run 1 (Steps 1–2, trial) | `Tue Dec 22 07:24:57 PST 2026` | 0 | 2 passed, 0 failed | 2s (`0.41s`) |
| Probe `zz_dj_p2_deep` run 2 (Steps 1–2, trial) | `Tue Dec 22 07:26:25 PST 2026` | 0 | 1 passed, 0 failed | 2s (`0.22s`) |
| Probe `zz_dj_p3` with 4 counts (Step 3, trial) | `Tue Dec 22 07:27:56 PST 2026` | 0 | 1 passed, 0 failed | 14s (`12.50s`) |
| Probe `zz_dj_p3` without 4 counts (Step 3, trial) | `Tue Dec 22 07:29:19 PST 2026` | 0 | 1 passed, 0 failed | 20s (`11.93s`) |
| Probe `zz_dj_p4` (Step 4, trial, 393 exact rows + worst-path) | `Tue Dec 22 07:31:22 PST 2026` | 0 | 2 passed, 0 failed | 868s (`863.22s`) |
| Probe `zz_dj_p56` (Steps 5–6 + findings, trial) | `Tue Dec 22 07:46:25 PST 2026` | 0 | 3 passed, 0 failed | 24s |
| Probe `zz_dj_p56` (Steps 5–6 + findings, `main`) | `Tue Dec 22 07:47:29 PST 2026` | 0 | 3 passed, 0 failed | 26s |
| Probe `zz_dj_p6_extra` (Step 6 silent weld + circ-of-lin, trial) | `Tue Dec 22 07:48:37 PST 2026` | 0 | 1 passed, 0 failed | 2s (`0.10s`) |
| Probe `zz_dj_p6_extra` (Step 6 silent weld + circ-of-lin, `main`) | `Tue Dec 22 07:49:17 PST 2026` | 0 | 1 passed, 0 failed | 2s (`0.12s`) |
| Owed engine `shell_flat` | `Tue Dec 22 07:50:04 PST 2026` | 0 | 14 passed, 0 failed, 0 ignored | 995s (`993.42s`) |
| 10 non-app take-outs (`run_10_takeouts.sh`, sequential) | `Tue Dec 22 08:07:05 PST 2026` | 101 each | 10/10 red (individual timings in Step 7) | 580s total |
| Release build `solid` + `solid-remote-client` | `Tue Dec 22 08:17:25 PST 2026` | 0 | built both binaries | 11s (`11.19s`) |
| Hidden window (`pat_roundtrip_45848969577`) | `Tue Dec 22 08:18:02 PST 2026` | 0 | 1 window, `quit` `{"ok":1}` | 3s |
| Probe `zz_dj_rib` (Finding 4 on `main`) | `Tue Dec 22 08:20:51 PST 2026` | 0 | 1 passed, 0 failed | 1s (`0.02s`) |
| App take-out `walls_text` (`app_test_count = 1`) | `Tue Dec 22 08:38:58 PST 2026` | 101 | 0 passed, 1 failed | 39s (`0.11s`) |
| App take-out `world_centre` (`app_test_count = 1`) | `Tue Dec 22 08:40:22 PST 2026` | 101 | 0 passed, 1 failed | 9s (`0.10s`) |
| Owed app `mass_properties::` + `export::` (`app_test_count = 1`) | `Tue Dec 22 08:41:11 PST 2026` | 0 | 66 passed, 0 failed, 0 ignored, 1619 filtered | 768s (`760.13s`) |
| Owed app 25 source-guard filters (`app_test_count = 1`) | `Tue Dec 22 08:54:38 PST 2026` | 0 | 136 passed, 0 failed, 0 ignored, 1549 filtered | 419s (`418.68s`) |

## Probes not run and why

- Whole `solid-model`, `solid-engine`, `solid`, and kernel crates, plus `demos/` and `tools/gate/volumes.sh`: explicitly marked not owed in the brief (run on another machine).
- `Round` primitive scale/rotation edge cases outside `exact.rs::moved_through`: `Round::identify` handles only origin-centered unrotated spheres/cylinders/cones/tori, so it never moves coordinates.
- Multi-segment curved Sweep paths (`Arc` + `Line` bends) at `1e8+`: `2B_SWEEP1_OFFPATH` and `SWEEP_TILTED` already confirmed that even a single straight-segment Sweep with an off-axis path frame breaks both routes; curved paths add facet error on top.

## State at end

- `git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewQ status --short`: *(empty)* (`HEAD` at `1918e7a2`)
- `git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewQm status --short`: *(empty)* (`HEAD` at `ae2b5f97`)
- Nothing of mine is still running (`ps` confirmed no `solid`, `cargo`, or probe processes of ours remain).
