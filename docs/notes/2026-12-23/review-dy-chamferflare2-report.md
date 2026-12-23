# Review DY of `chamferflare2` (`992ae309`, on the trial `89bcaf78` against the batch `c4a52fbb`): the report (agy), 2026-12-23

Saved by the architect from the reviewer's `report.md` as written (a fresh agy reviewer, 2026-12-23 01:42 to 03:19; the brief is `docs/notes/2026-12-23/review-dy-chamferflare2-brief.md`; its last message read "Waiting for the release build…", and the report on disk is whole). Its probes, tables, logs and window results are in `review-dy-chamferflare2-evidence/`. The architect's reading is decision N-734.

---

Clean

Review DY of `chamferflare2` on the batch `ready22u` (trial detached at `89bcaf78`, base detached at `c4a52fbb`), 2026-12-23. All evidence files (probes, tables, logs, window captures) live under `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dy/`.

## Findings

No loss of work and no wrong part or number was found on the trial. Every app test in item 1 passed on the first run; across all 630 grid/stress rows, 894 tracked document roots, 39 volume-gate bodies, 59 adversarial guard probes, 35 side probes, and 53 model regression tests, zero rows regressed from base to trial.

**Documentation inconsistency (no wrong part or number):**
- **`CHANGELOG.md` lines 491–496 vs lines 435–440:** The branch added the new passage at lines 423–452 accurately describing that on the three-section Loft "The cut now follows the side edge round the Fillet and along the bottom edge, even when Solid builds the Loft entirely from triangles. The bottom edge moves in by 1 mm." However, lines 491–496 under `**Still open**` still retain the pre-branch claim that on a three-section Loft "a Chamfer picked on the side edge cuts that edge and part of the arc and leaves the bottom edge sharp". That stale sentence is now false on the trial and contradicts lines 435–440.

**Pre-existing faults also on the base (listed apart, not findings against the branch):**
- **59 triangle Fillet volumes outside doubt on a cylinder cut flat** (1 in the 522-row grid: `F-cyl--10-s4` at `9387.573 ± 464.665` for `8870.441`; 58 in the 108-row acute cylinder stress set, with 3 stress skins outside at `x = -18, -14, -8`). Identical on base and trial (`filletcurve1`).
- **3 exact integration exceptions** (`C-none-L10-a45-b45-h12-s8`, `C-none-L12-a0-b-15-h12-s4`, `F-cyl-5-s8`): all three are within half of their `0.001` written step and identical on base and trial.
- **16 width-equality refusals** at `height = size ∈ {4.001, 4.1, 6, 8}` (Chamfer and Fillet, with and without Hole) and full-height flared-plate refusals (`h=12 s=12`, `h=3 s=3`), identical on base and trial.

**Observations (not faults):**
- `crates/engine/src/exact/span.rs` projects all trims of the two planar faces within `width + pad`, not only trims connected to the picked edge. On a 100 mm plate notched into a 2 mm center finger (`split_finger2` in `tables/item6-guard-trial.tsv`), the bound scales to the full 100 mm span (`0.5·s²·100`), well above the 2 mm finger's removal. Across all 59 app-command adversarial cases tested in item 6, no wrong exact body was produced because the kernel's own width/topology checks and `surface`/`check_blend_bounds` rejected invalid cuts.
- On `chain_3_edges_F2` (3-edge Fillet chain on the flared plate in `tables/item8-side-trial.tsv`), `rails::polygon` splits the 3-edge chain into three `Line` edges joined at the two 135° corners, shifting the triangle central volume from `6559.100 ± 40.947` (base) to `6563.310 ± 46.701` (trial) for hand `6543.076` (both inside doubt; both write `about 6600`).

---

## 1. First run on the trial (`89bcaf78`)

All builds and app tests passed on the first attempt with zero failures.

- Release build (`cargo build --release --offline -p solid -p solid-remote-client`): exit 0, 1m 50s.
- Two updated app tests by name (`mass_properties::about::interpolated_lofts_and_exact_twins`, `mass_properties::about::review_bq_saved_files`): count before = 0; exit 0; **2 passed, 0 failed** in 34.61s (wall 1m 31s including test build). Log: `item1-two-tests.out`.
- App `mass_properties::`: count before = 0; exit 0; **47 passed, 0 failed** in 1059.36s (wall 17m 40s). Log: `item1-mass-properties.out`.
- App source guards (all 25 filters from `notes/app-source-guards.txt`): count before = 0; exit 0; **140 passed, 0 failed** in 431.59s (wall 7m 13s). Log: `item1-source-guards.out`.

## 2. The named parts, by independent arithmetic

Tables: `tables/item2-trial.tsv`, `tables/item2-base.tsv` (probe: `probes/review_dy_probe.rs`).

**Independent hand derivation:**
- **Named plate of N-711** (`docs/notes/2026-12-22/review-dd-chamfersize1-second-read-evidence/S-named-S-order-1-2-4.solid.unchecked`): 6-vertex XY sketch `(-1,0), (1,0), (11,10), (11,30), (-11,30), (-11,10)` extruded `h = 12` has base area `120 + 440 = 560 mm²`, perimeter `64 + 20√2 mm`, stock volume `6720 mm³`, stock area `1888 + 240√2 mm²`. Through-hole `r = 2` at `(0, 20)` removes `48π mm³` and adds `40π mm²`. Chamfer Size `s = 4` on `y = 0, z = 12` (`W(y) = 2 + 2y` for `y ∈ [0, 4]`) removes `∫₀⁴ (2 + 2y)(4 − y) dy = 112/3 = 37⅓ mm³`, top rail ends at `x = ±(1 + 4) = ±5`, area change `24√2 − (24 + 8 + 16√2) = 8√2 − 32 mm²`.
  - Hand: **V = `6531.870219294 mm³`**, **A = `2332.388669612 mm²`**, top rail `x ∈ [-5, 5]`.
- **Four-point trapezoid** (`(-0.25,0), (0.25,0), (10.25,10), (-10.25,10)`, `h = 3`, Chamfer Size 2): base area `105 mm²`, stock volume `315 mm³`, stock area `273 + 60√2 mm²`. Chamfer removes `∫₀² (0.5 + 2y)(2 − y) dy = 11/3 = 3⅔ mm³`, top rail ends at `x = ±2.25`, area change `√2 − 6 mm²`.
  - Hand (Chamfer 2): **V = `311.333333333 mm³`**, **A = `353.267027305 mm²`**, top rail `x ∈ [-2.25, 2.25]`.
  - Hand (Fillet R2): **V = `313.803833608 mm³`**, **A = `355.562038060 mm²`**, top rail `x ∈ [-2.25, 2.25]`.

| Part | Tree | Route | Shown V ± doubt (step, written) | Shown A ± doubt (step, written) | Top rail x | Inside hand? |
|---|---|---|---|---|---|---|
| Named plate (N-711) | Base | link2 | `6552.291 ± 19.714` (100, `6600`) | `2364.894 ± 29.786` (100, `2400`) | `[-1.00, 1.00]` | V: no, A: no |
| Named plate (N-711) | Trial | **exact** | `6531.870219 ± 4.78e-7` (0.001, `6531.870`) | `2332.388670 ± 2.33e-6` (0.001, `2332.389`) | **`[-5.00, 5.00]`** | **V: yes, A: yes** |
| Trapezoid Chamfer 2 | Base | link2 | `314.000 ± 1.000` (10, `310`) | `361.267 ± 5.414` (100, `400`) | `[-0.25, 0.25]` | V: no, A: no |
| Trapezoid Chamfer 2 | Trial | link2 | `311.333333 ± 3.667` (10, `310`) | `353.267027 ± 11.657` (100, `400`) | **`[-2.25, 2.25]`** | **V: yes, A: yes** |
| Trapezoid Fillet R2 | Base | link4 | `314.573 ± 0.435` (1, `315`) | `359.153 ± 3.326` (10, `360`) | `[-0.25, 0.25]` | V: no, A: no |
| Trapezoid Fillet R2 | Trial | link4 | `313.803253 ± 1.210` (10, `310`) | `355.565774 ± 8.447` (100, `400`) | **`[-2.25, 2.25]`** | **V: yes, A: yes** |

## 3. The table (`chamfer_flare` and independent 630-row comparison)

- Trial `chamfer_flare` test binary (`item3-chamfer-flare.out`): exit 0, **7 passed, 0 failed** in 14.53s (6 original tests + `loft::pair_and_trio_cut_the_whole_run_on_both_routes`).
- Independent full 630-row comparison on base vs trial (`tables/item3-grid-base.tsv`, `tables/item3-grid-trial.tsv`, analyzed by `probes/analyze_dy.py`):

| Block | Tree | N | Exact | Tri right V/A (≤0.0005) | Tri outside doubt V/A | Refused |
|---|---|---:|---:|---:|---:|---:|
| Grid | Base (`c4a52fbb`) | 522 | 255 | 0 / 0 | 157 / 128 | 19 |
| Grid | Trial (`89bcaf78`) | 522 | **274** | **54 / 56** | **1 / 0** | **18** |
| Stress (cyl) | Base & Trial | 108 | 21 | 0 / 0 | 58 / 3 | 0 |

- Every count matches the engineer's report to the unit. On the 522-row grid: **73 volumes and 75 skins newly right** (≤ 0.0005), **0 regressions** (`exact_lost = 0`, `new_refused = 0`, `inside_v_lost = 0`, `inside_a_lost = 0`). The sole remaining grid triangle miss is `F-cyl--10-s4` (`9387.573 ± 464.665` for `8870.441`), unchanged from base.
- **40-row independent sample** (`tables/item3-sample40.tsv`, spanning straight and flared sides `0°` to `80°` and negative flares, plain and Hole, Chamfer and Fillet, sizes at and above edge length, mini, cut, support, draft, shell, arcHole): **40/40 inside doubt on trial** vs 22/40 on base.
- **Three exact exceptions (`exact_misses.tsv`):** Identical to every digit on both base and trial, all within half of their `0.001` written step:
  - `C-none-L10-a45-b45-h12-s8`: `9109.333333236 ± 7.43e-11` vs hand `9109.333333333` (written `9109.333`, offset `-9.7e-8`).
  - `C-none-L12-a0-b-15-h12-s4`: `3423.010547431 ± 4.05e-11` vs hand `3423.010547426` (written `3423.011`, offset `+5.1e-9`).
  - `F-cyl-5-s8` (area): `5957.351640495 ± 5.96e-6` vs hand `5957.351796715` (written `5957.352`, offset `-1.56e-4`).

## 4. Saved files (N-725 b)

Tables: `tables/item4-saved-trial.tsv`, `tables/item4-saved-base.tsv`.

| Case | Mode | Base raw V (`mesh_v`) | Trial raw V (`mesh_v`) | Trial shown V ± err | Properties writes | Base / Trial bottom max x | Whole-run hand V |
|---|---|---:|---:|---:|---|---:|---:|
| 3-sec k=1 Pair | normal / mesh | `10875.444` | `10871.615` | `10871.639 ± 35.076` | `about 10900` | `8.000` → **`7.000`** | `10871.676` |
| 3-sec k=1 Trio | normal / mesh | `10091.047` | `10087.217` | `10086.430 ± 35.886` | `about 10100` | `8.000` → **`7.000`** | `10086.281` |
| 3-sec k=2 Pair | normal / mesh | `87003.553` | `86972.918` | `86973.110 ± 280.608` | `about 87000` | `16.000` → **`14.000`** | `86973.406` |
| 3-sec k=2 Trio | normal / mesh | `80728.373` | `80697.738` | `80691.321 ± 287.212` | `about 81000` | `16.000` → **`14.000`** | `80690.250` |
| BQ saved Pair (id 6) | normal | `10870.790` | `10870.790` | `10871.666 ± 24.601` | `about 10900` | `7.000` → `7.000` | `10871.676` |
| BQ saved Pair (id 6) | mesh_only | `10875.444` | `10871.615` | `10871.631 ± 35.068` | `about 10900` | `8.000` → **`7.000`** | `10871.676` |
| BQ saved Trio (id 7) | normal | `10124.971` | `10124.971` | `10124.699 ± 25.023` | `about 10100` | `7.000` → `7.000` | `10124.649` |
| BQ saved Trio (id 7) | mesh_only | `10129.326` | `10125.497` | `10124.725 ± 35.857` | `about 10100` | `8.000` → **`7.000`** | `10124.649` |

Nothing fails and nothing moves silently to a wrong place. On the trial, all six cases cut the whole tangent run (`bottom_max_x = 7k`) on both ordinary opening and forced triangles, matching the whole-run hand volume and area well inside their stated doubts.

## 5. Where the two Chamfer laws meet (`width.tsv` on `ready22u` with `chamferweld2`)

Table: `tables/item5-width24.tsv`. All 24 width-equality rows (`h = s ∈ {2, 4, 4.001, 4.1, 6, 8}`, plain and Hole, Chamfer and Fillet) were compared on base (`c4a52fbb`, which holds `chamferweld2`) and trial (`89bcaf78`):

- **8 exact rows (h = s ∈ {2, 4}):** All 8 match independent hand figures inside their stated doubts at step `0.001` on trial:
  - `C-none-h2-s2`: `1113.333333 ± 4.02e-11` (written `1113.333`, hand `1113.333333`) — identical on base and trial.
  - `C-none-h4-s4`: `2202.666667 ± 4.55e-11` (written `2202.667`, hand `2202.666667`) — identical on base and trial.
  - `C-hole-h2-s2`: `1088.200592 ± 4.14e-7` (written `1088.201`, hand `1088.200592`) — identical on base and trial.
  - `C-hole-h4-s4`: **base refused** (`The triangle model could not verify the 4 mm chamfer.`) → **trial exact** `2152.401184 ± 4.20e-7` (written `2152.401`, hand `2152.401184`, area `1493.583535 ± 1.49e-6`, written `1493.584`, hand `1493.583535`), carrying the `chamferweld` charge cleanly.
  - All 4 Fillet rows (`F-none/hole-h2/h4`): exact, matching hand within doubt, identical on base and trial (`1117.516`, `2226.997`, `1092.383`, `2176.731`).
- **16 refusals at 4.001, 4.1, 6, 8 mm:** Identical route and verbatim sentence on base and trial.
- In addition, `flared_hole_h4_chamfer_s3.99996` (inside the weld band, in `tables/item6-guard-trial.tsv`) moved from wrong `link2` (`2173.423 ± 17.245`, outside doubt for `2152.402`) on base to **exact** `2152.402144 ± 0.060571` (written `2152`, carrying the `chamferweld2` charge) on trial.

## 6. The exact guard (`exact/span.rs`)

**Independent derivation of the cross-section formulas:** For two planar faces meeting at a convex edge with outward-normal turn `θ ∈ (0, π)` (interior dihedral angle `α = π − θ`):
- Chamfer of size `s` along each face removes a triangle of sides `s, s` with included angle `α`: area `½ s² sin α = ½ s² sin θ`, setback `w = s`.
- Fillet of radius `r` has tangent setback `w = r / tan(α/2) = r tan(θ/2)`, quadrilateral area `r w = r² tan(θ/2)`, circular sector area `½ r² θ`, removed area `r² (tan(θ/2) − θ/2)`.
Both match `crates/engine/src/exact/span.rs` lines 41–46 exactly.

**Adversarial testing (59 composite app-command bodies):** Tables `tables/item6-guard-trial.tsv`, `tables/item6-guard-base.tsv`. Tested:
- Over-width chamfers on flared Hole plate (`h=4`, `s = 3.99996..6`) and narrow ledge (`w=2`, `s = 1.5..4`): all `s > width` refused with exact width sentences; all `s ≤ width` exact to `0.000000 mm³`.
- Split 2 mm center finger on a 100 mm notched plate (`split_finger2`, `s = 2..8`, Chamfer and Fillet) where `span::allowance` computes the full 100 mm span: all 8 exact to `0.000000 mm³`.
- Cylinder cut flat (`x ∈ {-10, 0, 5, 10}`, `s ∈ {4, 8}`, Chamfer and Fillet): identical to base; no wrong exact build.
- Hole intersecting/touching/beside the bevel (`y ∈ {2, 3, 4, 4.5, 5, 6}`, `r = 2`, `s = 4`): all refused cleanly.
- Narrowing-then-widening neck (`neck_narrow`, `s = 1.5..4`): `1.5..2.5` exact; `s = 4` link2 (`5492.958 ± 47.047` vs hand `5493.870`, inside doubt).
- Acute/obtuse dihedrals (`15°, 30°, 60°, 120°, 150°`, Chamfer 2 and Fillet 2): all built exact to `0.000000 mm³` (`dihedral_30_F2` newly exact on trial where base's `r²·L` guard refused `116.306 mm³ > 48 mm³`).
- Slot `1.5 mm` behind edge and boss `2 mm` behind edge on flared plate: exact at `s = width`, refused with width message above width.

No app-command body was found where a wrong exact cut passed the guard.

## 7. Take-outs (N-103)

Each take-out was made alone on the trial, verified red with its panic line, restored (`git status --short` empty), and verified green:

1. **Reach** (`crates/engine/src/finish.rs:754–755` disabled) under `chamfer_flare -- four_point_trapezoid`:
   - Out: exit `101` (`item7-reach-out.out`) — `crates/model/tests/chamfer_flare/main.rs:41:14: the four-point trapezoid must build: BuildError { message: "The exact kernel reports that the 2 mm chamfer cannot end at (-0.250, 0.000, 3.000), where the selected edge ends.", ... }`
   - Restored: exit `0`, 1 passed (`item7-reach-in.out`).
2. **Rail check** (`crates/engine/src/finish.rs:517–519` disabled) under `solid-engine --lib -- losing_any_one_of_four_rail_ends_rejects_a_closed_cut`:
   - Out: exit `101` (`item7-check-out.out`) — `crates/engine/src/finish/rails.rs:341:13: accepted a short rail at Vec3d { x: -2.25, y: 2.0, z: 3.0 }`
   - Restored: exit `0`, 1 passed (`item7-check-in.out`).
3. **Envelope's replacement** (`crates/engine/src/exact/recipe.rs:881–882` reverted to `size * size * chain.info.length`) under `chamfer_flare -- named_plate_with_hole_first`:
   - Out: exit `101` (`item7-envelope-out.out`) — `crates/model/tests/chamfer_flare/main.rs:22:5: named plate took triangles at 6534.671729431147 mm³`
   - Restored: exit `0`, 1 passed (`item7-envelope-in.out`).
4. **Base engine (`c4a52fbb`) under the app's whole-run tests** (`mass_properties::about::review_bq_saved_files` and `mass_properties::about::interpolated_lofts_and_exact_twins`):
   - Out (count before = 0): exit `101` (`item7-baseengine-out.out`), 0 passed / 2 failed:
     - `app/src/mass_properties/../../../crates/model/tests/chamfer_flare/whole_run.rs:270:5: BPair: bottom reaches x = 8, expected 7`
     - `app/src/mass_properties/../../../crates/model/tests/chamfer_flare/whole_run.rs:270:5: F1Pair: bottom reaches x = 8, expected 7`
   - Restored (count before = 0): exit `0`, 2 passed / 0 failed in 29.17s (`item7-baseengine-in.out`).

## 8. One step to the side

Tables: `tables/item8-side-trial.tsv`, `tables/item8-side-base.tsv` (35 cases). Every case is right by hand within doubt or cleanly refused in words:
- **Ends on a cylinder:** flat-cut cylinder (`C4` link4 `24819.089 ± 320.189` for `24804.225`, `F4` exact `24934.166`) and cylindrical end notches (`C2` exact `3587.030`, `F2` exact `3598.658`) — all right within doubt.
- **Ends on a Hole's rim:** `C1.5` exact `5748.304` (hand `5748.304`), `F1.5` link4 `5751.630 ± 2.646` (hand `5751.551`) — both right within doubt.
- **Ends on a Fillet's face:** box vertical-fillet run (`C2` exact `3850.711`, `F2` exact `3913.283`) and vertical edge ending on bottom fillet (`C1` exact `3968.523`, `F1` exact `3976.653`) — all exact.
- **Chain of three edges (flared plate):** `C2` link2 `6507.265 ± 64.740` (hand `6508.177`, inside doubt; base was `6509.932` with uncut outer slivers); `F2` link4 `6563.310 ± 46.701` (hand `6543.076`, inside doubt).
- **Mirror and Pattern of the plate:** after (`keep=false` `6531.870`, `keep=true` `13063.740`, `pattern×3` `19595.611`) and before (`mirror` `13101.074`, `pattern×3` `19670.277`) — all 5 **exact** to hand on trial (all 5 were link2 on base, 4 of them outside doubt).
- **1 km and 100 km from origin:**
  - 1 km: `plate_placed_after_1km`, `plate_placed_before_1km`, `plate_sketch_1km` all **exact** `6531.870` (all failed doubt on base); `mini_placed_before_1km` link2 `311.333 ± 3.667` (failed doubt on base at `314.000 ± 1.000`).
  - 100 km: `plate_*_100km` all link2 `6530.958 ± 41.048` (hand `6531.870`, inside doubt; all failed doubt on base at `6552.291 ± 19.714`); `mini_placed_before_100km` link2 `311.333 ± 3.667` (failed doubt on base).
- **Size 0.01 and whole face:** `plate_s0.01_C/F` and `mini_s0.01_C/F` all build inside doubt (`mini_s0.01_C` `314.999975 ± 2.53e-5`, `mini_s0.01_F` `314.999989 ± 1.09e-5`); `box10_wholeface_s10_C/F` exact (`500.000`, `785.398`); flared `plate_wholeface_h12_s12_C/F` and `mini_wholeface_h3_s3_C/F` cleanly refused in words (same as base).

## 9. Nothing else moves

- **Every tracked `.solid` part's roots (`tables/item9-roots-base.tsv` vs `tables/item9-roots-trial.tsv`):** **894 tracked roots** built on both base (`c4a52fbb`) and trial (`89bcaf78`): **0 differences** in route, written volume, volume doubt, written area, area doubt, or sentence.
- **`tools/gate/volumes.sh` (`item9-volumes.out`):** exit 0 — `volumes: 39 bodies compared, 0 not compared, all as recorded` (271.0 s CPU, wall 1m 25s).
- **Model regression suites on trial:**
  - `every_tracked_part_round_trips` (`item9-model-try.out`): exit 0, 1 passed in 21.00s.
  - `chamfer_runs` (19 passed, 45.89s), `chamfer_weld` (2 passed, 87.97s), `chamferend` (2 passed, 78.73s), `shell_documents` (30 passed, 420.51s) (`item9-model-4suites.out`): exit 0, **53 passed, 0 failed**.

## 10. Hidden window (named plate on base and trial)

Script: `probes/item10_window.py`; logs/JSON under `win/` (`item10-base.json`, `item10-trial-reopen.json`, `item10-trial-reopen.out`, `item10-base.out`). Private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under `win/`, saved copies named `named-plate-trial.solid.unchecked` and `named-plate-base.solid.unchecked`.

- **Trial (`89bcaf78`):**
  - Window 1 (`pid=25095`, ended via `solid-remote 25095 quit`, reply `{"ok":1}`):
    - Initial `Chamfer 1`: `22 x 30 x 12 mm, volume 6531.87 mm3` | `Mass 6.532 g` | `area 2332.389 mm2, centre (0, 17.104, 5.972)` (exact, no approximation banner).
    - Delete `Chamfer 1` (`Hole 1`): `volume 6569.204 mm3` | `Mass 6.569 g` | `area 2353.075 mm2, centre (0, 17.016, 6)`.
    - Undo (`Chamfer 1`): `volume 6531.87 mm3` | `Mass 6.532 g` | `area 2332.389 mm2, centre (0, 17.104, 5.972)`.
    - Redo (`Hole 1`): `volume 6569.204 mm3`.
    - Undo (`Chamfer 1`): `volume 6531.87 mm3`.
    - Save: `Saved .../win/named-plate-trial.solid.unchecked`.
  - Window 2 reopen (`pid=32043`, ended via `solid-remote 32043 quit`, `rc=0`, reply `{"ok":1}`):
    - Reopened `Chamfer 1`: `22 x 30 x 12 mm, volume 6531.87 mm3` | `Mass 6.532 g` | `area 2332.389 mm2, centre (0, 17.104, 5.972)`.
- **Base (`c4a52fbb`):**
  - Window 1 (`pid=32066`, ended via `solid-remote 32066 quit`, `rc=0`, reply `{"ok":1}`):
    - Initial, after Undo, after second Undo (`Chamfer 1`): `about 22 x 30 x 12 mm, about 6600 mm3` | `Mass about 6.6 g` | `about 2400 mm2, centre (0, 17, 6) (approximate)` | `approximate: The exact body was not taken (the exact finish could not be verified. Try a smaller size), so the Chamfer is cut at its size in triangles on the exact body before it.`
    - Delete / Redo (`Hole 1`): `volume 6569.204 mm3` exact.
    - Save: `Saved .../win/named-plate-base.solid.unchecked`.
  - Window 2 reopen (`pid=32157`, ended via `solid-remote 32157 quit`, `rc=0`, reply `{"ok":1}`): identical approximate `about 6600 mm3` readout.

Confirmed with `pgrep -f "named-plate-"`: no window running.

## 11. Changelog audit (`CHANGELOG.md` on the trial)

- **New passage (`CHANGELOG.md` lines 423–452):** Every claim and every figure matches our measurements to 0.001 mm³:
  - Named plate: `6531.870 mm³` exact (real window strips the trailing zero to display `volume 6531.87 mm3` at step `0.001`), previously `about 6600`. Verified.
  - Trapezoid `(-0.25,0), (0.25,0), (10.25,10), (-10.25,10)` extruded 3 mm, Size 2 Chamfer: `311.333 mm³` before rounding, previously `314`. Verified (`311.333333` vs `314.000000`).
  - "Some cuts at full face width still fail. A Fillet on a cylinder cut flat can still miss its stated allowance." Verified (16 width refusals; 59 cylinder Fillet volume misses).
  - Three-section Loft table (`10875.444 → 10871.615`, `10091.047 → 10087.217`, `87003.553 → 86972.918`, `80728.373 → 80697.738`; Properties `about 10900 / 10100 / 87000 / 81000`; bottom edge moves in by 1 mm). Every figure verified (`tables/item4-saved-trial.tsv` & `item4-saved-base.tsv`).
  - Two-section saved example: normal open stays `10870.790` / `10124.971`; forced triangles `10875.444 → 10871.615` and `10129.326 → 10125.497`. Verified.
  - Updated `chamferabout1` bullet (line 548): "on a tangent chain outside the Loft cases above it can still leave a corner sharp." Verified.
- **Left stale / contradictory:** Lines 491–496 under `**Still open**` still say a three-section Loft leaves the bottom edge sharp; should be updated or deleted on merge.

## 12. Cost (CPU per Chamfer and Fillet step)

Tables: `tables/item12-cost-base.tsv`, `tables/item12-cost-trial.tsv`, `tables/item12-compare.tsv`. Twenty grid parts (10 Chamfers, 10 Fillets), stock pre-built on each fresh `MeshEngine`, 5 builds per part on 1 thread (`RUST_TEST_THREADS=1`), process CPU time via `getrusage(RUSAGE_SELF)`:

- Total of 20 medians: base `502.01 ms`, trial `484.65 ms` (**`0.965×`**).
- Individual ratios range from `0.86×` (`F-support-L2-a0-b45-h12-s4`, `11.93 ms → 10.31 ms`) to `1.13×` (`F-none-L2-a60-b60-h12-s4`, `7.80 ms → 8.79 ms`).
- Named plate (`C-hole-L2-a45-b45-h12-s4`, `link2 → exact`): `36.05 ms → 40.18 ms` (`1.11×`); `C-cut` (`link2 → exact`): `13.72 ms → 12.86 ms` (`0.94×`); `C-pattern` (`link2 → exact`): `14.59 ms → 13.73 ms` (`0.94×`); `C-mini`: `6.86 ms → 6.42 ms` (`0.94×`).

---

## Run log

All dates are 2026-12-23 PST. Cargo runs used `--release --offline` with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4` (or `RUST_TEST_THREADS=1` where the probe itself spawned 4 workers or timed 1-thread CPU).

| Start (PST) | App count before | Run | Exit | Counts | Seconds (wall / test) |
|---|---:|---|---:|---|---|
| 01:43:15 | — | Trial build `solid` + `solid-remote-client` | 0 | 2 bins | 110s |
| 01:46:10 | 0 (01:45:40) | Trial app 2 named tests (`item1-two-tests.out`) | 0 | 2 passed / 0 failed | 91s / 34.61s |
| 01:48:24 | 0 (01:47:59) | Trial app `mass_properties::` (`item1-mass-properties.out`) | 0 | 47 passed / 0 failed | 1060s / 1059.36s |
| 02:06:49 | 0 (02:06:26) | Trial app 25 source guards (`item1-source-guards.out`) | 0 | 140 passed / 0 failed | 433s / 431.59s |
| 02:15:00 | — | Trial `chamfer_flare` (`item3-chamfer-flare.out`) | 0 | 7 passed / 0 failed | 17s / 14.53s |
| 02:20:54 | — | Trial probes items 2, 4, 6, 8 (`probe-trial-234568.out`) | 101* | 4 passed / 1 failed (521 vs 522 assert) | 12s / 8.43s |
| 02:23:55 | — | Trial probes items 3+5, 4, 6, 12 (`probe-trial-34612.out`) | 0 | 4 passed / 0 failed (630 rows + 16 + 59 + 100 builds) | 20s / 16.95s |
| 02:24:53 | — | Trial probe item 9 (`probe-trial-9.out`) | 0 | 1 passed (894 roots) | 592s / 591.26s |
| 02:35:20 | — | Base probes items 2, 3+5, 4, 6, 8, 12 (`probe-base-23456812.out`) | 0 | 6 passed / 0 failed | 51s / 20.43s |
| 02:36:43 | — | Base probe item 9 (`probe-base-9.out`) | 0 | 1 passed (894 roots) | 605s / 604.93s |
| 02:47:56 | — | Trial `every_tracked_part_round_trips` (`item9-model-try.out`) | 0 | 1 passed / 0 failed | 28s / 21.00s |
| 02:48:50 | — | Trial `chamfer_runs`, `chamfer_weld`, `chamferend`, `shell_documents` (`item9-model-4suites.out`) | 0 | 53 passed / 0 failed | 633s / 633.10s |
| 03:00:07 | — | Trial `tools/gate/volumes.sh` (`item9-volumes.out`) | 0 | 39 compared / 0 skipped | 85s (271.0s CPU) |
| 03:02:06 | — | Trial hidden window first session (`pid=25095`, quit via `solid-remote quit`) | 0 | Undo/Redo/Save verified | — |
| 03:09:44 | — | Trial reopen (`pid=32043`) + Base window & reopen (`pid=32066`, `32157`) (`item10-trial-reopen.out`, `item10-base.out`) | 0 | all quit via `solid-remote quit` | 6s |
| 03:10:51 | — | Take-out 1 reach out / restore (`item7-reach-out.out`, `item7-reach-in.out`) | 101 / 0 | 0/1 → 1/0 | 12s |
| 03:11:55 | — | Take-out 2 rail check out / restore (`item7-check-out.out`, `item7-check-in.out`) | 101 / 0 | 0/1 → 1/0 | 29s |
| 03:13:02 | — | Take-out 3 envelope out / restore (`item7-envelope-out.out`, `item7-envelope-in.out`) | 101 / 0 | 0/1 → 1/0 | 10s |
| 03:14:05 | 0 (03:13:32) | Take-out 4 base engine out (`item7-baseengine-out.out`) | 101 | 0 passed / 2 failed | 44s / 0.51s |
| 03:15:40 | 0 (03:15:03) | Take-out 4 base engine restored (`item7-baseengine-in.out`) | 0 | 2 passed / 0 failed | 71s / 29.17s |

## Probes not run

- Whole `solid-engine` crate suite: explicitly left to the devhub node's run per the brief ("The engine's whole crate is left to the node's run"); the targeted `finish::rails::losing_any_one_of_four_rail_ends_rejects_a_closed_cut` engine test was run in item 7.

## Repository cleanliness and running processes

- Trial worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/frameM`): detached at `89bcaf78`, `git status --short` is empty.
- Base worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/runE`): detached at `c4a52fbb`, `git status --short` is empty.
- Nothing of mine is still running.
