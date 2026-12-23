# Review DW of `chamferweld2` (`4e9ff9d7`, on the trial `1291f2e3` against the batch `28e2667e`): the report (agy), 2026-12-23

Saved by the architect from the reviewer's `report.md` as written (a fresh agy reviewer, 2026-12-23 00:49 to 02:45; its last message read "Waiting for Item 8 take-out 7 and the restored green run", and the report on disk holds both). Its probes, tables and window results are in `review-dw-chamferweld2-evidence/`. The architect's reading is decision N-733.

---

Not clean

# Review DW: `chamferweld2` (`4e9ff9d7`) on batch `ready22s`

- **Trial worktree (`1291f2e3`):** `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`
- **Base worktree (`28e2667e`):** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm`
- **Review folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw`

## Confirmed Findings (against `chamferweld2`)

All three findings occur on **exact** builds where `chamferweld2` replaces round 1's whole-skin charge with `planar::local` (tight by construction, `vendor/csg_brep_model/src/ops/weld/planar.rs`, `vendor/csg_brep_model/src/engine.rs`, `crates/engine/src/exact.rs`), causing written figures to miss the true body by hand.

### Finding 1 — Keeping `weld.local` through `BrepOp::Place` rotations and Z-separated copies writes wrong exact volume and centre (`vendor/csg_brep_model/src/engine.rs:813-841,951-953`)

`planar::local` computes the volume residual `|V_stock - V_cut - V_actual|` in the stock's pre-placement frame (`planar.rs:174-175`). The kernel's non-watertight divergence integrator (`z * n_z` for volume, `0.5 * z^2 * n_z` about `z_mid` for first moment) is **not** invariant under rigid rotation or Z-separation when a welded trim leaves a gap:

1. **Rotation breaks volume and centre on a whole-side weld where BASE PASSES (`F1_whole_side_RotateXz90_Union`, probe `probes/dw_regressions_vs_base.rs`, tables `tables/{trial,base}-regressions.tsv`):**
   - **Recipe:** Take round 1's own upright (`(0,0)-(20,0)-(20,1.5)-(16,10)-(0,10)` sketched on `Plane::Xz`, extruded `200 mm` along `+Y`), Chamfer edge `(20,0,0)-(20,200,0)` (midpoint `(20,100,0)`) at `Size = 1.49999` (whole-side weld, gap `-1e-5`), rotate two copies `+90°` about X (`BrepOp::Place`, `scale = [1,1,1]`), translate copy 2 by `[50,0,0]`, and `Union` (`separated_union = true`). On `Plane::Xz`, the welded gap has `n_z = 0`, so `planar::local` records `local[0] ≈ 6.9e-9 mm³`; after rotating `+90°` about X, the gap faces `+Z` and the actual volume miss jumps to **`0.008000 mm³`**.
   - **Hand figure:** `V = 72750.005999980 mm³`, `A = 23133.689386181 mm²`, `C = (34.1311610995, 4.8253133265, 100.0000000000)`.
   - **Base (`28e2667e`, PASSES):** exact, `V = 72749.997999980 ± 2.349e-1 mm³` (step `1`, covers hand), `A = 23133.685306 ± 1.315e-1 mm²` (covers hand), `C` miss `1.049e-6 ± 1.370e-3 mm` (covers hand).
   - **Trial (`1291f2e3`, FAILS):** exact, **`V = 72749.997999980 ± 1.379e-8 mm³`** (step `0.001`, writes **`72749.998`** vs hand **`72750.006`** — miss **`0.008000 mm³`**, **580,000× doubt**, 8 written steps wrong), `C` miss **`1.049e-6 ± 8.045e-11 mm`** (**13,000× doubt**).

2. **Rotation on a V-notch (`RotateXz90_Union_vnotch`, probe `probes/dw_item4_5.rs`, tables `tables/{trial,base}-item4.tsv`):**
   - **Recipe:** Extrude V-notch `(0,0)-(30,0)-(30,6)-(15,2)-(0,6)` on `Plane::Xz` by `20 mm`, Chamfer edge `(0,0,0)-(30,0,0)` at `Size = 1.999955`, rotate two copies `+90°` about X, translate copy 2 by `[40,0,0]`, `Union`.
   - **Hand figure:** `V = 4680.005399939 mm³`, `A = 3323.641544805 mm²`, `C = (35.0, 2.205128095, 10.239315284)`.
   - **Trial (`1291f2e3`, built & reopen identical, FAILS):** exact, **`V = 4679.991900014 ± 9.250e-10 mm³`** (step `0.001`, writes **`4679.992`** vs hand **`4680.005`** — miss **`0.013500 mm³`**, **14.6×10⁶× doubt**, 13.5 written steps wrong); `C` miss **`1.511e-5 ± 3.268e-11 mm`** (**462,000× doubt**).
   - **Base (`28e2667e`):** exact, `V = 4679.991900014 ± 1.653e-10 mm³` (notch weld unseen on base).

3. **Z-separation breaks centre doubt quadratically (`LinearZ200_Xy_vnotch`, `LinearZ2000_Xy_vnotch`, `UnionZ200_Xy_vnotch`, probe `probes/dw_item4_5.rs`):**
   - **Recipe:** Extrude V-notch `(0,0)-(30,0)-(30,6)-(15,2)-(0,6)` on `Plane::Xy` along `+Z` by `20 mm`, Chamfer `(0,0,0)-(30,0,0)` at `Size = 1.999955`, then form 2 copies spaced `D` along Z (Linear Pattern or Union). The signed gap error shifts `(z - z_mid)^2` in the kernel's first-moment integral (`∝ D^2`) while `digits.rs` computes centre doubt as `2 * dv * diag / V` (`∝ D`).
   - **Hand figure at `D = 200 mm`:** `V = 4680.005399939 mm³`, `C_z = 110.239315284 mm`.
     - **Trial (`1291f2e3`, built & reopen identical, FAILS):** exact, `V` holds (`± 1.350e-2`), but `C_z` misses by **`1.457e-3 mm > 1.281e-3 mm`** doubt (both `LinearZ200` and `UnionZ200`).
     - **Base (`28e2667e`):** exact, `C_z` misses `1.457e-3 mm > 6.935e-11 mm` (notch weld unseen on base).
   - **Hand figure at `D = 2000 mm`:** `V = 4680.005399939 mm³`, `C_z = 1010.239315284 mm`.
     - **Trial (`1291f2e3`, built & reopen identical, FAILS):** exact, `V` holds (`± 1.350e-2`), but **`C_z` misses by `0.144246 mm` against doubt `0.011655 mm`** (**12.38× doubt**, written Z coordinate wrong by `0.14 mm`).
     - **Base (`28e2667e`):** exact, `C_z` misses `0.144246 mm > 5.792e-9 mm`.

### Finding 2 — Keeping `weld.local` through `BrepOp::Mirror` (`keep: false`, `keep: true`, and `PatOfMirror`) writes wrong exact volume (`vendor/csg_brep_model/src/engine.rs:941-953`)

Reflecting a welded body reverses orientation, changing the non-watertight boundary integral on the mirrored copy so its volume miss exceeds `local[0]` measured on the unreflected body:

- **Recipe (`probes/dw_item4_5.rs`, `tables/{trial,base}-item4.tsv`):** Extrude trapezoid-notch plate `(0,0)-(30,0)-(30,6)-(20,6)-(17,2)-(13,2)-(10,6)-(0,6)` on `Plane::Xy` along `+Z` by `20 mm`, Chamfer edge `(0,0,0)-(30,0,0)` at `Size = 1.99997` (before Mirror: `V_raw = 2979.997300` vs hand `2980.001800`, miss `0.004500 mm³ = local[0]`). Then apply:
  - **`MirrorDrop` (`Plane3::Xz`, offset `-5`, `keep: false`):**
    - Hand: `V = 2980.001799986 mm³`.
    - **Trial (`1291f2e3`, built & reopen identical, FAILS):** exact, **`V = 2979.996700007 ± 0.004500 mm³`** (step `0.01`, miss **`0.005100 mm³`**, **1.13× doubt**).
    - **Base (`28e2667e`):** exact, `V = 2979.996700007 ± 5.905e-11 mm³` (notch weld unseen on base).
  - **`MirrorKeepClear` (`Plane3::Xz`, offset `-5`, `keep: true`, half clear of plane):**
    - Hand: `V = 5960.003599973 mm³`.
    - **Trial (`1291f2e3`, built & reopen identical, FAILS):** exact, **`V = 5959.994000011 ± 0.009000 mm³`** (step `0.1`, miss **`0.009600 mm³`**, **1.07× doubt**).
    - **Base (`28e2667e`):** exact, `V = 5959.994000011 ± 1.181e-10 mm³`.
  - **`PatOfMirror` (Linear Pattern of `MirrorKeepClear`, 2 copies spaced `40 mm` along X):**
    - Hand: `V = 11920.007199946 mm³`.
    - **Trial (`1291f2e3`, built & reopen identical, FAILS):** exact, **`V = 11919.988000023 ± 0.018000 mm³`** (step `0.1`, miss **`0.019200 mm³`**, **1.07× doubt**).
    - **Base (`28e2667e`):** exact, `V = 11919.988000023 ± 4.217e-10 mm³`.

### Finding 3 — `exact.rs` combines `local` with pre-existing fitted-trim doubt using `.max()` instead of `+=`, dropping fitted-trim error on curved faces outside the cut (`crates/engine/src/exact.rs:531-532`)

`planar::local` permits curved faces/edges wholly outside the bevel cut. Because `planar::local` subtracts `V_stock - V_actual` (`planar.rs:174-175`) and `residual[i] -= a` (`planar.rs:182`), any pre-existing fitted-trim quadrature error on untouched curved intersections (e.g. crossing cylinders on a far wall) cancels out of `local`, leaving `local` covering **only** the bevel weld error (plus `1e-9 * (v0 + cut.work)`, which does not cover `fitted_trims` quadrature error ~`1e-4`). `crates/engine/src/exact.rs:531-532` then writes:
```rust
mesh.fitted.volume = mesh.fitted.volume.max(volume);
mesh.fitted.area = mesh.fitted.area.max(area);
```
instead of `+=`, discarding `mesh.fitted.volume` / `mesh.fitted.area` whenever `local` is larger — so when the two errors have the same sign, the combined miss exceeds `max(fitted, local)`:

- **Recipe (`curved_inside_fitted_trim`, probe `probes/dw_item2_3.rs`, tables `tables/{trial,base}-item3.tsv`):** Extrude V-notch `(0,0)-(30,0)-(30,6)-(15,2)-(0,6)` on `Plane::Xy` along `+Z` by `20 mm`, union a `30 × 8 × 20` back block (`y ∈ [6, 14]`) with two crossing cylinders (`r = 2`, perpendicular, centered at `(15, 10, 10)`) cut from it (all curved faces lie in `y ≥ 8`, far outside the `y ≤ 2` bevel cut; every flat face has 1 loop, so `planar::local` activates). Chamfer edge `(0,0,0)-(30,0,0)`.
- **Control (`Size = 2.000000`, no weld, identical on both trees):** exact, `V_raw - V_hand = +1.490e-5 mm³` (covered by `fitted.volume = 3.415e-4`), `A_raw - A_hand = -8.596e-6 mm²` (covered by `fitted.area = 1.734e-4`).
- **Trial (`1291f2e3`, 5 of 6 welded rows FAIL):**
  - `Size = 1.999955`: exact, `A = 2813.158688 ± 6.8352e-4 mm²` vs hand `2813.159372` (**miss `6.8360e-4 > 6.8352e-4`**).
  - `Size = 1.999970`: exact, `A = 2813.158590 ± 4.5852e-4 mm²` vs hand `2813.159048` (**miss `4.5860e-4 > 4.5852e-4`**).
  - `Size = 2.000010`: exact, `V = 7020.794973 ± 1.5075e-3 mm³` vs hand `7020.793458` (**miss `1.5149e-3 > 1.5075e-3`**).
  - `Size = 2.000030`: exact, `V = 7020.796773 ± 4.5075e-3 mm³` vs hand `7020.792258` (**miss `4.5149e-3 > 4.5075e-3`**).
  - `Size = 2.000045`: exact, `V = 7020.798123 ± 6.7575e-3 mm³` vs hand `7020.791358` (**miss `6.7649e-3 > 6.7575e-3`**).
- **Base (`28e2667e`):** notch weld unseen (`v_err = 3.415e-4`, `a_err = 1.734e-4`), 6/6 welded rows miss. Base `exact.rs` used `+=` (`mesh.fitted.volume += weld.volume`), never `.max()`.

---

## Pre-existing Fault (same on base, listed apart — not a finding against `chamferweld2`)

- **`pocket_floor_at_bevel` (`probes/dw_item4_5.rs`, Item 5, tables `tables/{trial,base}-item5.tsv`):** A `30 × 12 × 20 mm` box with a `10 × 6 × 2 mm` blind pocket cut into the top/back (`x ∈ [10,20], y ∈ [2,8], z ∈ [0,2]`) whose floor sits at `(y=2, z=0)` directly inside the bevel sweep for `Size > 2.0`. For `Size = 2.000010, 2.000030, 2.000045, 2.000100, 2.001000` (including `+0.001 mm`, well outside the weld band), the exact kernel builds the bevel without breaking through the pocket floor (bit-for-bit identical on base `28e2667e` and trial `1291f2e3`, 10/10 built+reopen rows miss volume/area/centre). At `Size = 2.001`: `V = 4283.939985 ± 6.757e-11` vs hand `4283.939988`, `A = 2340.831239 ± 2.341e-6` vs hand `2340.810753`.

## Code-Inspection Notes (brief items)

- In `vendor/csg_brep_model/src/ops/weld.rs:60-79`, `separation` propagates topology lookup errors (`p1::edges`, `edge::start_end_vertices`, `body.edge`, `edge::curve`, `body.vertex`) via `?`, which fail the Chamfer step; `curve.evaluate_point(k, t)` errors are silently skipped (`let Ok(q) = ... else { continue };`).

---

## 1. App modules on trial (`1291f2e3`)

Both commands ran in the foreground with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, after confirming the running app-test binary count (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`) was `≤ 1`.

- **`mass_properties::` and `export::`:** pre-check count `1`; start `Wed Dec 23 00:51:14 PST 2026`, end `Wed Dec 23 01:03:08 PST 2026` (714 s wall; 56.91 s compile, 656.81 s test), exit `0`, **`73 passed; 0 failed; 0 ignored; 0 measured; 1640 filtered out`**.
- **25 source-guard filters (`notes/app-source-guards.txt`):** pre-check count `0`; start `Wed Dec 23 01:04:28 PST 2026`, end `Wed Dec 23 01:09:58 PST 2026` (330 s wall; 0.16 s compile, 330.09 s test), exit `0`, **`138 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out`**.

## 2. Inside the charge's conditions (own stocks)

Probe: `probes/dw_item2_3.rs` (`item2_inside_conditions`), tables: `tables/trial-item2.tsv`, `tables/base-item2.tsv`.
18 stocks of our own × 9 Sizes (`contact + {-1e-4, -5e-5, -3e-5, -1e-5, 0, +1e-5, +3e-5, +5e-5, +1e-4}`) = **162 rows**: trapezoid notch (`trap_notch`), two notches on one rail (`two_notches`), notches on both side faces (`both_faces_sep`), notch reaching across the bevel into the other face (`notch_across_bevel`), step in side face (`step_in_side`), slanted end face (`slanted_end_xy`, `slanted_end_xz`), non-convex M-section (`non_convex_m`), face angles at `60°`, `120°`, and `150°` (both whole-side and notched), `2 mm` (`small_2mm`) and `2,000 mm` (`large_2000mm`) parts, parts `1 km` (`far_1km`) and `100 km` (`far_100km`) from the origin. Hand figures are computed analytically in the probe by polygon clipping and exact degree-2 Green's theorem / tetrahedron integration (and closed-form integral for `slanted_end_xz`); sizes over a whole side's width (up to `+5e-5`) are compared against the cut at the width (N-694 a), and sizes at notches against the plane at `Size` (N-715 c).

- **Routes (identical on both trees):** `111 exact`, `8 about`, `43 refused` (0 route changes; `notch_across_bevel` refuses all 9 on both trees; `far_100km` gives `4 about, 5 refused` on both trees).
- **Trial (`1291f2e3`):** **`0 / 119` misses** (every exact and about build covers hand volume, area, and centre).
- **Base (`28e2667e`):** **`62 / 119` misses** across 12 families (`trap_notch` 4, `two_notches` 4, `slanted_end_xy` 5, `non_convex_m` 6, `small_2mm` 5, `large_2000mm` 6, `far_1km` 5, `both_faces_sep` 6, `slanted_end_xz` 5, `ang60_notch` 6, `ang120_notch` 5, `ang150_notch` 5).
- **Outside band (`±1e-4` and `0`):** `54 / 54` exact rows match bit-for-bit on both trees (`0` diffs).

## 3. At the edge of the conditions

Probe: `probes/dw_item2_3.rs` (`item3_condition_edges`), tables: `tables/trial-item3.tsv`, `tables/base-item3.tsv`.
16 condition-boundary families × 6 welded offsets (`±4.5e-5, ±3e-5, ±1e-5`) + 1 zero-gap control = **97 rows**: stock beyond edge end (`end_inside` vs `end_outside_tiny`, `end_outside_far`, `end_outside_hit`), stock outside the wedge (`wedge_outside_L_cross`, `wedge_outside_boss_near`, `wedge_outside_boss_far`, `wedge_outside_tiny`), side face loop count (`loops_inside_blind`, `loops_outside_hole_far`, `loops_outside_hole_near`), curved face outside vs reaching cut (`curved_inside_clear`, `curved_outside_reaches`, `curved_inside_fitted_trim`), multi-edge (`two_edges_parallel`, `chain_tangent`).

- **Routes (identical on both trees):** `91 exact`, `3 about`, `3 refused`.
- **Fallback check:** Every condition-outside family (`end_outside_*`, `wedge_outside_*`, `loops_outside_hole_far`, `two_edges_parallel`, `chain_tangent`) fell back to the whole-skin charge (`v_err ≈ 8.25e-2` to `1.13e-1 mm³`, step `1`) and held all hand figures (`0` misses). Every inside-condition family (`end_inside`, `curved_inside_clear`, `curved_inside_fitted_trim`) took the tight `planar::local` charge (`v_err ≈ 6.75e-3 mm³`, step `0.1`).
- **Trial (`1291f2e3`):** **`5 / 94` misses** — ALL 5 are `curved_inside_fitted_trim` (**Finding 3** above).
- **Base (`28e2667e`):** **`84 / 94` misses** across 14 families.

## 4. It follows the body

Probes: `probes/dw_item4_5.rs` (`item4_follow`, 100 rows = 50 cases × built + save/reopen in `TempPlace` as `.solid.unchecked`) and `probes/dw_scale_probe.rs` (`item4_place_scale_2`, 3 stocks via `BrepOp::Place` scale `2.0`), plus `probes/dw_regressions_vs_base.rs` (`F1_whole_side_RotateXz90_Union`). Tables: `tables/{trial,base}-item4.tsv`, `tables/trial-item4-scale2.tsv`.

- **Cases tested:** `MirrorKeepClear`, `MirrorKeepTouch`, `MirrorKeepCross`, `MirrorKeepCross_StepWeld`, `MirrorDrop`, `LinearApart`, `LinearTouch`, `LinearOverlap`, `CircularApart`, `CopyInHollow`, `PatOfMirror`, `UnionWeldedApart`, `UnionWeldedTouch`; then after each tight-keeping feature (`MirrorKeepClear`, `MirrorDrop`, `LinearApart`, `CircularApart`, `PatOfMirror`, `UnionWeldedApart`), each of `+Hole`, `+CutWelded`, `+Fillet`, `+Shell`, `+SecondChamfer`; Undo/Redo of Chamfer Size `1.99` → `1.99997` → Undo → Redo → Undo; plus rigid-motion/Z-separation probes (`RotateXz90_Union_vnotch`, `LinearZ200_Xy_vnotch`, `LinearZ2000_Xy_vnotch`, `MirrorZ_m20_Xy_vnotch`, `UnionZ200_Xy_vnotch`).
- **Routes (identical on both trees):** `92 exact`, `2 about`, `6 refused` (`*+Shell` on thin notched bodies).
- **Save/reopen on trial:** `0` diffs across all 47 built/reopen pairs.
- **Undo/Redo on trial:** all 5 steps hold and toggle cleanly between `v_err = 4.756e-11` (step `0.001`) outside the band and `4.500e-3` (step `0.01`) inside it.
- **`BrepOp::Place` scale `2.0` (`tables/trial-item4-scale2.tsv`):** on all 3 welded stocks (`trap_notch`, `two_notches`, `step_in_side`), `local` is cleared (`true → false`) and the scaled whole-skin bound (`v_err = 0.403–0.476 mm³`) holds volume, area, and centre.
- **Later features dropping `local`:** `MirrorKeepTouch`, `MirrorKeepCross`, `LinearTouch`, `LinearOverlap`, `CopyInHollow`, `UnionWeldedTouch`, and every `+Hole`, `+CutWelded`, `+Fillet`, `+SecondChamfer` dropped `local` to whole-skin (`v_err = 0.055–0.433 mm³`, step `1`) and held (`0` misses).
- **Trial (`1291f2e3`):** **`14 / 94` misses** (7 built + 7 identical reopens) — **Finding 1** (`RotateXz90_Union_vnotch`, `LinearZ200_Xy_vnotch`, `LinearZ2000_Xy_vnotch`, `UnionZ200_Xy_vnotch`) and **Finding 2** (`MirrorDrop`, `MirrorKeepClear`, `PatOfMirror`).
- **Base (`28e2667e`):** **`82 / 94` misses** (notch welds unseen on base). On a whole-side weld (`F1_whole_side_RotateXz90_Union`), **base passes** while **trial fails** (Finding 1).

## 5. A weld the measure does not see

Probe: `probes/dw_item4_5.rs` (`item5_unseen_welds`), tables: `tables/{trial,base}-item5.tsv`.
136 rows (68 cases × built + reopen): contact on both rails at once (`both_rails_same_x`, `both_rails_bar`), two edges chamfered together near contacts (also covered in Item 3), Loft spline side (`loft_spline_side`), arc tangent to rail from inside face (`arc_slot_tangent`), cross-bore tangent (`bore_tangent_bevel`), blind pocket floor at bevel (`pocket_floor_at_bevel`), contact at picked edge end (`end_step_1mm`), acute `3°` slanted neighbour (`slanted_3deg`), and large/far tolerance-growth regimes (`far_10km`, `huge_20m`).

- **Routes (identical on both trees):** `86 exact`, `26 about`, `24 refused`.
- **Save/reopen on trial:** `0` diffs across all 56 built/reopen pairs.
- **Trial (`1291f2e3`):** **`10 / 112` misses** — ALL 10 are `pocket_floor_at_bevel` at `+1e-5, +3e-5, +4.5e-5, +1e-4, +1e-3` (bit-for-bit identical on base; pre-existing kernel breakthrough bug, listed apart). **Zero** unseen welds found on any of the other 9 families (including `3°` oblique slide, `10 km` far, `20 m` huge, dual-rail contacts, and two-edge welds).
- **Base (`28e2667e`):** **`44 / 112` misses** (`both_rails_same_x` 12, `pocket_floor_at_bevel` 10, `slanted_3deg` 6, `far_10km` 8, `huge_20m` 8).

## 6. Nothing is lost

Probe: `probes/dw_item6_7_9.rs` (`item6_ordinary_chamfers`, `item6_tracked_parts`), `MeshEngine::build_within(..., 120 s)`. Tables: `tables/{trial,base}-item6-ordinary.tsv`, `tables/{trial,base}-item6-tracked.tsv`.

- **Own corpus of 50 ordinary Chamfers far from contacts** (8 boxes, 8 steps, 8 cylinder rims, 6 Loft faces, 6 after Shell, 6 after Pattern, 4 two-edge, 4 tangent chains): **`50 / 50` exact on both trees, `50 / 50` bit-for-bit identical** across route, raw volume, written volume, volume doubt, volume step, raw area, written area, area doubt, area step, centre, centre doubt, and sentence (`0` diffs).
- **All 237 tracked roots from `notes/chamferweld2-evidence/parts3.tsv`:** `181 exact`, `56 refused` on both trees; **`237 / 237` bit-for-bit identical** across route, volume, area, centre, doubts, steps, and sentences (`0` diffs, including `0` area diffs).

## 7. The from-triangles route (`built as before`)

Probe: `probes/dw_item6_7_9.rs` (`item7_from_triangles`), tables: `tables/{trial,base}-item7-triangles.tsv`.
30 rows: prisms at `45°, 60°, 120°, 135°, 150°, 160°` (4 sizes each) plus 6 leaning-Loft + Fillet + Chamfer cases (`64.98°, 76.87°, 103.13°, 115.02°, 119.54°, 124.99°`, sizes `1.999` and `1.995` outside the weld band).

- **Rows hitting `"built as before"` (`about`):** 7 rows (`prism_150_s1.99995` inside the band, plus all 6 leaning-Loft+Fillet cases outside the band).
- **Coverage:** Trial **`0 / 7` misses** (all 7 hold both volume and area); Base **`7 / 7` misses** (every single one missed hand area on base).
- **Price (all 7 rows written coarser on area, for architect's ruling & changelog):**

| Case | Angle (°) | Size (mm) | Hand area (mm²) | Raw area (mm²) | Base doubt / step | Trial doubt / step |
|---|---:|---:|---:|---:|---:|---:|
| `prism_150_s1.99995` | 150.00 | 1.99995 | 4372.768854 | 4379.114981 | 2.441e-7 / `0.001` | 267.244 / `1000` |
| `loft_fillet_obtuse_105` | 103.13 | 1.999 | 3293.179344 | 3299.320203 | 1.769 / `10` | 59.494 / `1000` |
| `loft_fillet_obtuse_115` | 115.02 | 1.999 | 5366.744955 | 5375.031066 | 1.415 / `10` | 97.654 / `1000` |
| `loft_fillet_obtuse_125` | 124.99 | 1.999 | 8124.922859 | 8133.201748 | 1.179 / `10` | 122.769 / `1000` |
| `loft_fillet_acute_75` | 76.87 | 1.999 | 3234.562462 | 3208.818210 | 1.521 / `10` | 168.012 / `1000` |
| `loft_fillet_acute_65` | 64.98 | 1.999 | 5232.336438 | 5137.648841 | 1.336 / `10` | 568.587 / `10000` |
| `loft_fillet_obtuse_far` | 119.54 | 1.995 | 6461.413716 | 6469.846069 | 1.316 / `10` | 109.474 / `1000` |

## 8. Take-outs (trial `1291f2e3`, each alone, restored clean after each)

All five engineer take-outs (`notes/chamferweld2-evidence/r3/{old,gap,skin,area,free}.diff`) turned red with the exact expected panic lines. Neither of our two own take-outs (`probes/takeout6_mirror.diff`, `probes/takeout7_union.diff`) is caught by any existing test.

1. **Old measure (`r3/old.diff`, `vendor/csg_brep_model/src/ops/weld.rs`):** **RED** (`chamfer_weld -- along_the_rail`, exit `101`, `72.38 s`):
   > `thread 'contact::along_the_rail' panicked at crates/model/tests/chamfer_weld/contact.rs:488:5: 430 of 1942 outside, first rim -0.000045 built: hand Figures { v: 5181.124582744218, a: 2185.36816268463, c: [0.0, -0.9712847664001037, 0.0] }, got Bounded { value: 5181.110445643882, error: 0.0012201606502135324 } Bounded { value: 2185.365372595029, error: 0.00030703670182160274 } [2.5873253888335765e-10, -0.9713092453618666, 5.69259627950197e-11] ± 0.00001631604358702127`
2. **Transverse gap (`r3/gap.diff`, `vendor/csg_brep_model/src/ops/weld.rs`):** **RED** (`makepad-csg-brep-model --lib the_move_along_the_trim`, exit `101`, `0.09 s`):
   > `thread '<unnamed>' panicked at vendor/csg_brep_model/src/ops/weld.rs:225:9: angle, gap, slide, measured: [(15.0, 3e-5, 0.00011591109915468821, 3.0000000219156508e-5), (15.0, 4.5e-5, 0.00017386664873203232, 4.500000021903273e-5)]`
3. **Whole skin (`r3/skin.diff`, `vendor/csg_brep_model/src/ops/weld.rs`, `local = None`):** **RED** (`chamfer_weld -- along_the_rail`, exit `101`, `74.17 s`):
   > `thread 'contact::along_the_rail' panicked at crates/model/tests/chamfer_weld/contact.rs:488:5: 10 of 1942 outside, first pattern_mirror -0.00001 built volume step 10000 exceeds 100`
4. **From-triangles area term (`r3/area.diff`, `crates/engine/src/mesh_engine.rs`):** **RED** (`chamfer_weld -- along_the_rail`, exit `101`, `91.48 s`):
   > `thread 'contact::along_the_rail' panicked at crates/model/tests/chamfer_weld/contact.rs:488:5: 2 of 1942 outside, first ang150 -0.00005 built: hand Figures { v: 16385.59825435607, a: 4372.768854473458, c: [13.10007220999261, 6.666096620418169, 22.5] }, got Bounded { value: 16428.80117488592, error: 65.70179578822795 } Bounded { value: 4379.114980615548, error: 2.4410897118617123e-7 } [13.137715769988421, 6.65004335176043, 22.5] ± 0.4456888853685311`
5. **All weld charges removed (`r3/free.diff`, `crates/engine/src/exact.rs`):** **RED** (`chamfer_weld`, exit `101`, `97.65 s`, both tests failed):
   > `thread 'the_last_strip' panicked at crates/model/tests/chamfer_weld/main.rs:424:5: 673 rows outside doubt or short of a sweep, first 90 0 200 20 1.5 1.4999500390625 new hand Figures { v: 36375.01498803164, a: 11566.849494685757, c: [9.13116109951885, 4.825313326521541, 100.0] }, volume Bounded { value: 36374.99500365664, error: 2.054685016576598e-9 } (minimum doubt 0), area Bounded { value: 11566.848343772635, error: 1.1566848343772637e-5 }, centre [9.13115586072448, 4.825313596823857, 100.0] ± 0.000000000022735254435407218`
   > `thread 'contact::along_the_rail' panicked at crates/model/tests/chamfer_weld/contact.rs:488:5: 978 of 1942 outside, first ang60 -0.00003 built: hand Figures { v: 12278.540628975847, a: 3829.108521230605, c: [10.464547046061877, 5.9080077110540765, 22.5] }, got Bounded { value: 12278.534831767185, error: 1.5304185573135945e-10 } Bounded { value: 3829.106913576887, error: 3.829106913576887e-6 } [10.464541914451974, 5.9080077519647585, 22.5] ± 0.000000000001353956588298014`
6. **Own take-out 6 — `Mirror { keep: true }` box test removed (`probes/takeout6_mirror.diff`, `vendor/csg_brep_model/src/engine.rs:941-949`, keeping `weld.local` through every `Mirror { keep: true }`):** **CAUGHT BY NO TEST.**
   - `makepad-csg-brep-model --lib -- --skip a_worker_that_never_replies`: exit `0`, `44 passed; 0 failed` (`13.93 s`).
   - `solid-model --test chamfer_weld`: exit `0`, `2 passed; 0 failed` (`99.20 s`).
   - Reason: no test in the suite creates a touching or overlapping `Mirror { keep: true }` of a welded body.
7. **Own take-out 7 — `separated_union` box test removed (`probes/takeout7_union.diff`, `vendor/csg_brep_model/src/engine.rs:813-840`, keeping `weld.local` through every `Union`):** **CAUGHT BY NO TEST.**
   - `makepad-csg-brep-model --lib -- --skip a_worker_that_never_replies`: exit `0`, `44 passed; 0 failed` (`13.00 s`).
   - `solid-model --test chamfer_weld`: exit `0`, `2 passed; 0 failed` (`121.62 s`).
   - Reason: no test in the suite creates a touching or overlapping `Union` (or overlapping Pattern) of welded bodies.
8. **Restored clean (`git checkout -- .`, `git status --short` empty):** **GREEN** — `makepad-csg-brep-model --lib the_move_along_the_trim` (`1 passed; 0 failed`, `0.11 s`), `solid-model --test chamfer_weld` (`2 passed; 0 failed`, `142.96 s`).

## 9. The price and the cost

- **Outside the band:** Across Items 2, 3, 4, 5, all `81 / 81` outside-band exact rows (`54` Item 2 + `1` Item 3 + `6` Item 4 + `20` Item 5) have identical raw values, doubts, and written steps to the base (`0` diffs).
- **Inside the band (volume step changes, base → trial):**
  - **Finer (tight `local` replacing round-1 whole-skin):** 15 rows in Item 2 (best: `ang60_whole` `1 → 0.01`, `step_in_side` `1 → 0.1` and `0.1 → 0.01`) and 12 rows in Item 5 (`both_rails_bar` `0.1 → 0.01` and `0.01 → 0.001`).
  - **Coarser (newly detected welds that base missed):** 41 rows in Item 2 (coarsest: `large_2000mm ±5e-5` `0.001 → 1000 mm³`), 84 rows in Item 3 (coarsest: `1.0 mm³`), 82 rows in Item 4 (coarsest: `1.0 mm³`), 34 rows in Item 5 (coarsest: `huge_20m +4.5e-5` `0.1 → 100000 mm³` where `V = 2.98×10¹² mm³`).
- **Engineer's two changelog sentences (`probes/dw_regressions_vs_base.rs`, `tables/{trial,base}-regressions.tsv`, and Item 10 hidden windows):**
  1. **V-notch at `Size = 1.999955`:** Base writes `2339.996 mm³` (`2339.995950 ± 4.428e-11`, step `0.001`, misses hand `2340.002700`). Trial computes `2339.995950 ± 6.750e-3`, step `0.1` (rounds to `2340.0`, covers `2340.002700`). Note: in the real hidden window Properties strips the trailing `.0` and displays **`volume 2340 mm3`** (where the changelog says `"reads 2340.0 mm³"`).
  2. **2 m stock (`size_2000mm`) at `Size = 14.99995`:** Base has `v_err = 748.1 mm³`, step **`10,000 mm³`**. Trial has `v_err = 20.000078 mm³`, step **`100 mm³`** (both cover hand `3605775001.50`). **Confirmed.**
- **CPU cost (`probes/dw_item6_7_9.rs` `item9_cpu_cost`, `CLOCK_PROCESS_CPUTIME_ID`, `--test-threads=1`, tables `tables/{trial,base}-item9-cpu.tsv`):**

| Large part | Base route / CPU (s) | Trial route / CPU (s) | Ratio |
|---|---:|---:|---:|
| `large_10hole_ordinary` | exact / 1.1523 | exact / 1.0923 | 0.9480× |
| `large_12hole_welded` | exact / 1.6022 | exact / 1.5369 | 0.9592× |
| `large_8hole_flange` | exact / 1.1749 | exact / 1.1240 | 0.9567× |
| `large_comb_4x_welded` | exact / 0.2230 | exact / 0.2116 | 0.9487× |
| `large_shelled_enclosure` | exact / 1.7956 | exact / 1.6438 | 0.9155× |
| **Total** | **5.9479 s** | **5.6086 s** | **0.9429× (−5.71%)** |

  No build that the base finished inside its 120 s CPU allowance ran out on the trial (all 5 large parts and all 237 tracked parts finished with identical routes).

## 10. Runs and windows

### Hidden windows on both trees (`probes/dw_windows.py`, `windows/{trial,base}/results.json`)

Plate with V-notch 2 mm from edge `(5,0,0)–(35,0,0)` (shifted +5 mm in X so Right plane `x = 0` Mirror is clear; density `1.0 g/cm³`), started hidden with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, file `vnotch.solid.unchecked`. Clicked edge in Bottom view at `(650, 665)`, pressed `Chamfer`, typed `1.2` then `1.999955` with `json=1` full readback before Return, pressed `Mirror` → `Right plane` (keeping original), pressed `Save` (`1930` bytes), tested `Undo` ×2 and `Redo` ×2, then reopened `vnotch.solid.unchecked` in a second hidden window.

- **Shutdowns (all 4 windows ended cleanly via `solid-remote <pid> quit` and confirmed absent via `ps`):**
  - Trial session 1 (`pid=88551`): `solid-remote quit` rc `0` (`{"ok":1}`), process exit `0`.
  - Trial session 2 reopen (`pid=88850`): `solid-remote quit` rc `0` (`{"ok":1}`), process exit `0`.
  - Base session 1 (`pid=88870`): `solid-remote quit` rc `0` (`{"ok":1}`), process exit `0`.
  - Base session 2 reopen (`pid=89156`): `solid-remote quit` rc `0` (`{"ok":1}`), process exit `0`.

| Step (Hand figure) | Trial `1291f2e3` Properties | Base `28e2667e` Properties |
|---|---|---|
| Base `Extrude 1` (`V=2400`, `A=1700.967`, `C=(20,2.167,10)`, `2.4 g`) | `volume 2400 mm3`; `Mass 2.4 g`; `area 1700.967 mm2, centre (20, 2.167, 10)` | `volume 2400 mm3`; `Mass 2.4 g`; `area 1700.967 mm2, centre (20, 2.167, 10)` |
| `Chamfer 1` `1.999955` (`V=2340.0027`, `A=1661.8208`, `C=(20,2.205,10.239)`, `2.34 g`) | `volume 2340 mm3`; `Mass 2.34 g`; `area 1661.82 mm2, centre (20, 2.205, 10.239)` | `volume 2339.996 mm3`; `Mass 2.34 g`; `area 1661.82 mm2, centre (20, 2.205, 10.239)` |
| `Mirror 1` Keep Original (`V=4680.0054`, `A=3323.6415`, `C=(0,2.205,10.239)`, `4.68 g`) | `volume 4680 mm3`; `Mass 4.68 g`; `area 3323.64 mm2, centre (0, 2.205, 10.239)` | `volume 4679.992 mm3`; `Mass 4.68 g`; `area 3323.64 mm2, centre (0, 2.205, 10.239)` |
| `Undo` → `Chamfer 1` `1.999955` | `volume 2340 mm3`; `Mass 2.34 g`; `area 1661.82 mm2, centre (20, 2.205, 10.239)` | `volume 2339.996 mm3`; `Mass 2.34 g`; `area 1661.82 mm2, centre (20, 2.205, 10.239)` |
| `Undo` → `Chamfer 1` `1.2` (`V=2378.4`) | `volume 2378.4 mm3`; `Mass 2.378 g`; `area 1678.439 mm2, centre (20, 2.183, 10.087)` | `volume 2378.4 mm3`; `Mass 2.378 g`; `area 1678.439 mm2, centre (20, 2.183, 10.087)` |
| `Redo` → `Chamfer 1` `1.999955` | `volume 2340 mm3`; `Mass 2.34 g`; `area 1661.82 mm2, centre (20, 2.205, 10.239)` | `volume 2339.996 mm3`; `Mass 2.34 g`; `area 1661.82 mm2, centre (20, 2.205, 10.239)` |
| `Redo` → `Mirror 1` `1.999955` | `volume 4680 mm3`; `Mass 4.68 g`; `area 3323.64 mm2, centre (0, 2.205, 10.239)` | `volume 4679.992 mm3`; `Mass 4.68 g`; `area 3323.64 mm2, centre (0, 2.205, 10.239)` |
| Reopen `Mirror 1` / `Chamfer 1` | Identical (`4680 mm3` / `2340 mm3`, `4.68 g` / `2.34 g`, same area & centre) | Identical (`4679.992 mm3` / `2339.996 mm3`, `4.68 g` / `2.34 g`, same area & centre) |

### Runs (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, serial foreground)

| Run | Start (2026-12-23 PST) | Wall (s) | Test / CPU (s) | Exit | Result / Counts |
|---|---:|---:|---:|---:|---|
| App `mass_properties::` + `export::` (trial) | 00:51:14 | 714 | 656.81 | 0 | 73 passed, 0 failed, 0 ignored |
| App 25 source-guard filters (trial) | 01:04:28 | 330 | 330.09 | 0 | 138 passed, 0 failed, 0 ignored |
| `dw_item2_3` (`item2`) + `dw_item4_5` (trial) | 01:17:05 | 150 | — | 0 | 162 + 100 + 136 rows |
| `dw_item2_3` (`item3`) + `dw_item6_7_9` (trial) | 01:21:02 | 609 | 22.16 + 584.33 | 0 | 97 + 50 + 237 + 30 + 5 rows |
| `dw_item6_7_9` (item6a/7/9) + `dw_scale_probe` (trial) | 01:32:42 | 17 | 13.70 + 0.04 | 0 | 50 + 30 + 5 + 3 rows |
| `dw_item2_3` + `dw_item4_5` + `dw_item6_7_9` (base) | 01:34:37 | 269 | 22.89 + 11.77 + 212.06 | 0 | 162 + 97 + 100 + 136 + 50 + 237 + 30 + 5 rows |
| `dw_regressions_vs_base` (trial) | 01:40:02 | 10 | 8.45 | 0 | 1 passed (11 rows) |
| `dw_regressions_vs_base` (base) | 01:40:12 | 10 | 8.56 | 0 | 1 passed (11 rows) |
| Take-out 1 (`old.diff`) `chamfer_weld -- along_the_rail` | 01:40:56 | 77 | 72.38 | 101 | 0 passed, 1 failed (430 of 1942) |
| Take-out 2 (`gap.diff`) `the_move_along_the_trim` | 01:42:13 | 7 | 0.09 | 101 | 0 passed, 1 failed (2 of 9 slides) |
| Take-out 3 (`skin.diff`) `chamfer_weld -- along_the_rail` | 01:42:20 | 78 | 74.17 | 101 | 0 passed, 1 failed (10 step failures) |
| Take-out 4 (`area.diff`) `chamfer_weld -- along_the_rail` | 01:43:38 | 99 | 91.48 | 101 | 0 passed, 1 failed (2 of 1942) |
| Take-out 5 (`free.diff`) `chamfer_weld` | 01:46:02 | 101 | 97.65 | 101 | 0 passed, 2 failed (673 + 978) |
| Take-out 6 (`takeout6_mirror.diff`) facade + `chamfer_weld` | 01:50:38 | 123 | 13.93 + 99.20 | 0 | 44 + 2 passed, 0 failed (uncaught) |
| Take-out 7 (`takeout7_union.diff`) facade + `chamfer_weld` | 01:52:41 | 143 | 13.00 + 121.62 | 0 | 44 + 2 passed, 0 failed (uncaught) |
| Restored green `the_move_along_the_trim` + `chamfer_weld` | 01:55:04 | 159 | 0.11 + 142.96 | 0 | 1 + 2 passed, 0 failed |
| Build `solid` + `solid-remote-client` (trial) | 01:58:19 | 16 | — | 0 | built |
| Build `solid` + `solid-remote-client` (base) | 01:58:35 | 17 | — | 0 | built |
| Hidden windows `dw_windows.py` (trial + base) | 01:58:52 | 19 | — | 0 | 4 hidden windows, all quit rc 0 |
| `tools/gate/volumes.sh` (trial) | 01:59:44 | 127 | 296.1 CPU | 0 | 39 bodies compared, 0 not compared, all as recorded |
| `solid-model` `chamfer_runs` + `chamferend` + `shell_documents` (trial) | 02:01:51 | 545 | 52.28 + 92.50 + 393.91 | 0 | 19 + 2 + 30 = 51 passed, 0 failed |
| `solid-model` `every_tracked_part_round_trips` (trial) | 02:10:56 | 23 | 19.82 | 0 | 1 passed, 0 failed |
| `solid-engine` whole crate (trial) | 02:11:54 | 1845 | — | 0 | 57 binaries: 557 passed, 0 failed, 0 ignored |

## Not Run

- **Not owed (per brief, run on another machine):** the kernel's crate, the facade's whole crate, the model's whole crate, and the demo scripts.
- **`makepad-csg-brep-model --lib` deadline test during Take-outs 6 & 7:** skipped `a_worker_that_never_replies` (which idles `tools/gate/hang-seconds = 900 s` by design and tests worker cancellation, not Chamfer welds); all 44 other facade unit tests and both `chamfer_weld` tests ran in full.
- **`probes/dw_scale_probe.rs` on base:** run on trial only, because it inspects `ChamferWeld.local` which does not exist on base `28e2667e`.

## Worktree State and Running Processes

- Trial `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`: detached at `1291f2e36` (`1291f2e3`), `git status --short` is empty (all probe files copied into `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/probes/` and removed from both worktrees).
- Base `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm`: detached at `28e2667e2` (`28e2667e`), `git status --short` is empty.
- Nothing started by this review is still running (verified via `ps` at `Wed Dec 23 02:42:58 PST 2026`: all four hidden window PIDs `88551`, `88850`, `88870`, `89156` and all cargo/python processes have exited).
