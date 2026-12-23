# Review DW of `chamferweld2`, the second read (round 4, `6f50c75b`, on the batch `ready22z`: trial `82204271` against `125aaa39`): the report (agy), 2026-12-23

Saved by the architect from the reviewer's `report2.md`, word for word (review DW's agy reviewer, resumed in its own conversation; 2026-12-23 06:55 to 07:56). Its probes, tables, logs and window readings are beside this file in `review-dw-chamferweld2-second-read-evidence/`. Decision N-751 is the reading.

---

Not clean

# Review DW, Second Read: `chamferweld2` Round 4 (`6f50c75b`) on `ready22z` (`82204271`)

- **Trial worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` at `822042717` (`ready22z` + `chamferweld2` round 4)
- **Base worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/chamferM` at `125aaa394` (`ready22z`)
- **Review folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw` (`report2.md`, `r2/`, `tables/r2-*.tsv`)
- **Verdict:** **Not clean** — round 4 fixes all three first-read findings (zero misses across the 11 regression rows after correcting the single-upright probe frame, 0/97 on item 3, 0/100 on item 4, 0/66 on item 5 joins, 188/204 on item 4 side cases including two-axis turns, non-zero offset mirrors, circular patterns, mixed unions, and 20 m / 200 m / 2 km separated copies), and all 213 tested app tests pass. However, two findings remain on the merged trial `82204271`:
  1. When a later `Cut` or second `Chamfer` follows Z-separated welded copies (dropping the carried integral back to the whole-skin charge), the linear whole-skin centre bound (`2 * (weld.volume + distance * area) * diag / V`) misses the quadratic `S * D^2 / (8 * V)` centre drift by 11x at 20 m, 110x at 200 m, and 1,102x at 2 km (12 V-notch rows where `chamferweld2` detects the weld and writes a centre outside its doubt, plus 4 whole-side upright rows shared with base). Decision N-733 rule 3 explicitly required checking the whole-skin centre bound against these motions and deriving the missing term.
  2. The branch's new test `trim::fitted_trim_and_weld_add` (`crates/model/tests/chamfer_weld/trim.rs:112`) is **red on the unmodified merged trial `82204271`** (`assertion failed: mesh.exact`), because `ready22z`'s `chamferflare2` routes the `-4.5e-5` and `-3e-5` cross-bore boss-and-V-notch builds to `about` (identically on base and trial). That baseline failure also masks Take-out 4 (`out-max.diff`).

---

## Findings

### Finding 1: Whole-skin centre bound is linear in separation and misses quadratic `S * D^2 / (8 * V)` centre drift after a `Cut` or second `Chamfer` follows Z-separated welded copies

- **Code:** `vendor/csg_brep_model/src/engine.rs:961` (`_ => weld.local = None`) drops the carried `Reference` on any later `Cut` or `Chamfer`, leaving `mesh.fitted.weld_centre = 0` and falling back to the whole-skin centre bound in `crates/engine/src/digits.rs:333-334` (`2 * (base_volume_error + weld_volume) * size / V`, linear in `D`). On two welded shells separated by `D` along Z with an open bevel strip of area `S` facing Z, the kernel's non-watertight `0.5 * z^2 * n_z` first-moment error grows as `S * D^2 / (8 * V)` (quadratic in `D`).
- **Smallest document (`r2/probes/r2_item4_side.rs`, `local_after_Z_20m_cut`):**
  - Sketch on `Plane::Xy`: V-notch polygon `(0,0)-(30,0)-(30,6)-(15,2)-(0,6)`, extruded `20 mm` along `+Z`.
  - `Chamfer` on edge `(0,0,0)-(30,0,0)` with `Size = 1.999955 mm` (`distance = 4.5e-5 mm`, weld detected by `chamferweld2`).
  - `Linear Pattern` of 2 copies along `Z`, spacing `20000 mm` (`whole_body = true`).
  - `Cut` a `2 x 2 x 2 mm` box at `[0..2, 0..2, 18..20]` (or a second `Chamfer` of `1.0 mm` on `(0,0,20)-(30,0,20)`).
- **Figure by hand (`local_after_Z_20m_cut`):** `V = 4672.005399939250 mm^3`, `A = 3323.641544804905 mm^2`, `C = (15.0239726..., 2.2036679..., 10010.223828...) mm` (exact polygon integral for two welded copies minus the `2 x 2 x 2` corner cut).
- **What both trees write (built and reopened bit-identical):**

| Case (`r2-*-item4-side.tsv`) | Route | Hand `V` / `A` | Trial (`82204271`) `V`, `A`, `dc` vs doubt | Base (`125aaa39`) `V`, `A`, `dc` vs doubt |
| --- | --- | --- | --- | --- |
| `local_after_Z_20m_cut` (built & reopen) | `exact` | `4672.0054` / `3323.6415` | `V`: `4671.9919 +/- 0.153` (OK); `A`: `3323.6402 +/- 0.138` (OK); **`C`: miss `14.448 mm` > doubt `1.312 mm` (11.0x)** | `V` miss (`+/- 6.65e-8`), `A` miss (`+/- 3.33e-6`), `C` miss `14.448 > 5.70e-7` (notch weld unseen on base) |
| `local_after_Z_200m_cut` (built & reopen) | `exact` | `4672.0054` / `3323.6415` | `V` OK, `A` OK; **`C`: miss `1,444.78 mm` > doubt `13.108 mm` (110.2x)** | V/A/C all miss (notch weld unseen) |
| `local_after_Z_2km_cut` (built & reopen) | `exact` | `4672.0054` / `3323.6415` | `V` OK, `A` OK; **`C`: miss `144,478.0 mm` > doubt `131.07 mm` (1,102.3x)** | V/A/C all miss (notch weld unseen) |
| `local_after_Z_20m_chamfer2` (built & reopen) | `exact` | `4665.0054` / `3305.0680` | `V`: `4664.9919 +/- 0.153` (OK); `A`: `3305.0666 +/- 0.135` (OK); **`C`: miss `14.470 mm` > doubt `1.314 mm` (11.0x)** | V/A/C all miss (notch weld unseen) |
| `local_after_Z_200m_chamfer2` (built & reopen) | `exact` | `4665.0054` / `3305.0680` | `V` OK, `A` OK; **`C`: miss `1,446.95 mm` > doubt `13.128 mm` (110.2x)** | V/A/C all miss (notch weld unseen) |
| `local_after_Z_2km_chamfer2` (built & reopen) | `exact` | `4665.0054` / `3305.0680` | `V` OK, `A` OK; **`C`: miss `144,694.8 mm` > doubt `131.27 mm` (1,102.2x)** | V/A/C all miss (notch weld unseen) |

- Note: The same linear whole-skin centre bound also fails identically on base and trial for whole-side welds (`upright_rotY90_after_Z_{20m,200m}_cut`, listed apart below). On the 12 V-notch rows above, `chamferweld2` is what detects the weld, drops the carried integral at the later `Cut`/`Chamfer`, and writes a centre outside its doubt, and Decision N-733 rule 3 specifically required checking the whole-skin centre bound against these motions.

### Finding 2: New test `trim::fitted_trim_and_weld_add` is red on the merged trial `82204271` (and masks Take-out 4)

- **Code:** `crates/model/tests/chamfer_weld/trim.rs:112` asserts `assert!(mesh.exact)` for all seven gaps `[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5]` on the V-notch + half-round boss + crossing cylinder stock.
- **Smallest document:** `crates/model/tests/chamfer_weld/trim.rs`, first loop iteration `gap = -4.5e-5` (`s = 1.999955`).
- **What both trees show:** Because `ready22z` (`125aaa39`) includes `chamferflare2`, the crossing-cylinder boss stock at `gap = -4.5e-5` and `-3e-5` now routes to `about` (`mesh.exact == false`) identically on both base `125aaa39` and trial `82204271` (verified independently in `tables/r2-{base,trial}-regressions.tsv` for `F3_whole_side_fitted_-45nm` and `-30nm`: both `about`, `V = 6480.623 +/- 41.41`, covering hand `6480.804`).
- **Failure on unmodified trial `82204271`:**
  - `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-model --test chamfer_weld -- trim::fitted_trim_and_weld_add`
  - `thread 'trim::fitted_trim_and_weld_add' panicked at crates/model/tests/chamfer_weld/trim.rs:112:17: assertion failed: mesh.exact`
- **Impact on Take-out 4:** Because the test aborts at `gap = -4.5e-5` before reaching any `dV`/`dA` check on the `exact` gaps (`-1e-5..+4.5e-5`), applying `r4/out-max.diff` produces the exact same line-112 panic as the unmodified tree, leaving the sum-of-doubts rule unguarded by a passing-then-failing test on `82204271`.

---

## Listed Apart (Pre-existing / Same on Base `125aaa39`, Not Findings Against `chamferweld2`)

1. **Lost copy at 20 m X-separation (`Item 6`):** All four documents (`Plane::Yz`, V-notch, `rotate Z 37 deg`, `20,000 mm` along `X`, Linear Pattern or Union, `skin = false/true`) lose the near copy **identically on base `125aaa39` and trial `82204271`** (`verts = 37` for `skin = false`, `verts = 572` for `skin = true`; raw `V = 2340.0027 mm^3` vs hand `4680.0054 mm^3`, raw `C_x = 20006.850 mm` vs hand `10006.850 mm`).
   - **Plain statement on Properties:** Base silently shows `"19.584 x 15.625 x 30 mm, volume 2340.003 mm3"`, `"Mass 2.34 g"`, `"area 1661.82 mm2, centre (20006.85, 7.923, -15)"`. Trial shows **`"19.584 x 15.625 x 30 mm, volume unavailable"`** (with Mass, area, and centre omitted) because the carried integral expects `4680.005 mm^3` and the `2340.003 mm^3` mismatch sets `v_step = 10000 > V`. On trial, no figure is written that a person would read as the whole part.
2. **Whole-side weld linear whole-skin centre bound (`upright_rotY90_after_Z_{20m,200m}_cut`):** Two copies of round 1's upright rotated `90 deg` about `Y` (so the `1.5 mm` welded strip faces `-Z`), spaced `20 m` or `200 m` along `Z`, followed by a `2 x 2 x 2` Cut, fail **identically on base `125aaa39` and trial `82204271`**: `V = 72741.966 +/- 0.235` (OK vs hand `72742.006`), `A = 23133.685 +/- 0.141` (OK vs hand `23133.689`), **`C` misses `2.749 mm > 0.1293 mm` (21.3x) at `20 m` and `274.94 mm > 1.292 mm` (212.8x) at `200 m`**.
3. **First-read single-upright probe frame mismatch (`Item 3`):** `F1_whole_side_RotateXz90_single` flags `cok = false` identically on both trees in the unchanged first-read probe because the probe compared root-local `C = (9.131158, 100.0, -4.825315)` against world-frame hand `(9.131158, 4.825315, 100.0)`. Confirmed in the hidden window: Properties applies the root's world matrix and writes `(9.131, 4.825, 100)`.

---

## Items 1 to 10

### Item 1: App modules on trial `82204271`

Pre-check `ps` counts read in their own steps before each run: `1` before `mass_properties::` + `export::`, `0` before the 25 source-guard filters (`notes/app-source-guards.txt`). Both runs are **100% green**:

- `mass_properties::` + `export::`: **`73 passed; 0 failed; 0 ignored; 0 measured; 1642 filtered out`** (`734.60 s` test time, exit `0`; `r2/logs/item1-mp-export.log`).
- 25 filters of `notes/app-source-guards.txt`: **`140 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out`** (`371.63 s` test time, exit `0`; `r2/logs/item1-guards.log`).

### Item 2: First-read findings re-run with unchanged probes

Byte-unchanged first-read probes (`probes/dw_regressions_vs_base.rs`, `probes/dw_item2_3.rs::item3_condition_edges`, `probes/dw_item4_5.rs::item4_follow`) run on both trees (`tables/r2-{trial,base}-{regressions,item3,item4}.tsv`):

| Probe | Total rows | Routes (identical on both trees) | Base (`125aaa39`) misses | Trial (`82204271`) misses | First-read finding status |
| --- | ---: | --- | ---: | ---: | --- |
| `dw_regressions_and_changelog` | 11 | `9 exact, 2 about` | 2 (`F1_whole_side_RotateXz90_single` [probe frame], `F1_whole_side_LinearZ2000`) | 1 (`F1_whole_side_RotateXz90_single` [probe frame only]; `F1_whole_side_RotateXz90_Union`, `F1_whole_side_LinearZ2000`, and all 6 `F3_whole_side_fitted_*` pass) | **Gone** (Finding 1 & Finding 3 fixed; see Item 3 for single upright) |
| `item3_condition_edges` | 97 | `64 exact, 30 about, 3 refused` | 57 | **0** | **Gone** (all 6 `curved_inside_fitted_trim` rows pass) |
| `item4_follow` | 100 | `92 exact, 2 about, 6 refused` | 82 | **0** | **Gone** (Finding 1 & Finding 2 fixed; `MirrorKeepClear`, `MirrorKeepTouch`, `Union_2_apart`, `LinearPat_apart`, `Scale_2`, etc. all pass) |

Zero rows are right on base and wrong on trial, and zero genuine figures lie outside their doubt across all 208 rows. Note on `F3_whole_side_fitted_-45nm` and `-30nm`: both are `about` identically on base and trial (`V = 6480.623 +/- 41.41`, covering hand `6480.804`), while `ctrl`, `+10nm`, `+30nm`, `+45nm` are `exact` and hold on both.

### Item 3: The single turned upright

- **Is the engineer right?** **Yes.** The first-read probe queried `MeshEngine::build_within` on `d.tagged_solid_of(ch)`, which is in the root's local frame (`[9.13115776, 100.0, -4.82531467]`), and compared it against the world-frame hand figure after `rotate = [90, 0, 0]` (`[9.13115776, 4.82531467, 100.0]`). Applying `R_x(90 deg)` to the local centre maps `(x, y, z) -> (x, -z, y) = (9.13115776, 4.82531467, 100.0)`, agreeing with the hand figure to `~1e-14 mm`.
- **Hand figure in world frame:** `V = 36375.003000 mm^3`, `A = 11566.844693 mm^2`, `C = (9.13115776, 4.82531467, 100.0) mm`.
- **Hidden window Properties (`r2/windows/{trial,base}/single_upright.json`, selecting `"Chamfer 1"`):**
  - **Trial (`82204271`, PID `9851`, quit exit `0`):**
    - `20 x 200 x 10 mm, volume 36375.003 mm3`
    - `Mass 36.375 g`
    - `area 11566.84 mm2, centre (9.131, 4.825, 100)`
  - **Base (`125aaa39`, PID `10716`, quit exit `0`):**
    - `20 x 200 x 10 mm, volume 36375 mm3`
    - `Mass 36.375 g`
    - `area 11567 mm2, centre (9.13, 4.83, 100)`

### Item 4: One step to the side of the engineer's lists

Probe `r2/probes/r2_item4_side.rs` built and reopened `102` cases (`204` rows) on both trees (`r2/tables/r2-{trial,base}-item4-side.tsv`), covering both a local-charge stock (V-notch `s = 1.999955`) and a whole-skin stock (V-notch with a circular hole in the side face, plus rotated whole-side upright for `after_Z_*_cut`):
- Two-axis turns (`XY 30/45`, `XZ 37/53`, `YZ 25/60`, single & union), `37 deg` turn + move along another axis (`X`, `Y`, `Z`), non-zero offset Mirrors (`x = -5`, `y = 20`, `z = 35`, `keep = false/true`), Pattern of Mirror & Mirror of Pattern, Circular Patterns of 3 and 5 copies (apart and meeting at the centre), Union of welded + unwelded body (apart and touching), copies `20 m`, `200 m`, and `2 km` apart along `X`, `Y`, and `Z`, Undo/Redo of Chamfer Size from inside to outside the band and back (`12` rows, built & reopen), and `Cut` or second `Chamfer` after separated copies.
- **Counts:**
  - Routes: **`102 exact, 102 about`** identically on base and trial; `0 / 102` reopen mismatches (`reopen_same = true` on all 102 pairs).
  - **Base (`125aaa39`):** **`92 / 204` misses**.
  - **Trial (`82204271`):** **`16 / 204` misses** (`188 / 204` pass — **0 misses** on all two-axis turns, 37 deg + move, offset mirrors, pattern/mirror compositions, 3- and 5-copy circular patterns, mixed welded+unwelded unions, 20 m / 200 m / 2 km separated copies along X/Y/Z before a later cut, and all 12 Undo/Redo/reopen rows).
  - All `16` trial misses are the `Cut` / second `Chamfer` after Z-separated copies documented in **Finding 1** (`12` V-notch rows: `local_after_Z_{20m,200m,2km}_{cut,chamfer2}`, built & reopen) and **Listed Apart #2** (`4` whole-side upright rows: `upright_rotY90_after_Z_{20m,200m}_cut`, built & reopen, identical on base).

### Item 5: The join

1. **End-to-end join probe (`r2/probes/r2_item5_6_8.rs::item5_join`, `r2/tables/r2-{trial,base}-item5-join.tsv`):** `66` rows covering `ArcDip` (rail meeting an arc on the other body) at `1x`, `100x`, and `1,000x` scale with `gap in {-1e-5, -4.5e-5, +1e-5}` and touching-face offset `dz in {0, +/-1e-5, +/-1e-4, +/-1e-5*k}` (a little apart and a little overlapped), plus `15 deg` oblique touching joins at `1x`, `100x`, `1,000x`.
   - Routes: **`26 exact, 40 about`** identically on both trees.
   - **Trial (`82204271`):** **`0 / 66` misses** (every exact and about row holds V, A, and C against hand).
   - **Base (`125aaa39`):** **`5 / 66` misses** (`arcdip_k1_g-1.0e-5_dz+0.0e0` misses area `3175.556167 +/- 3.176e-6` vs hand `3175.556017`; `oblique15_join_k{1,100}_g{-4.5e-5,-3.0e-5}` miss V and C).
2. **Skipped edge-end inspection (`r2/probes/r2_item5_skip_probe.rs`, `r2/tables/r2-trial-item5-skipped.tsv`):** Direct inspection of `separation` (`shift > edge.tolerance + body.tolerance`) across `42` B-rep joins on trial:
   - **`30` edge ends skipped** across `14` of the `42` joins.
   - **Largest skipped distance:** **`776.208735 mm`** on `arcdip_k100_g-1.0e-5_dz+0.0e0` (`3 / 58` ends skipped, `body_tol = 1e-5`, `edge_tol = 1e-5`; `7.762087 mm` at `k = 1`, `3 / 58` ends — collapsed/merged arc trims from the boolean where the remaining `9.999999e-6 mm` shift was still kept and charged, so `arcdip_k1` and `arcdip_k100` hold). Other skipped ends: `1.739e-4 mm` (`oblique15_k{1,100,1000}_g-4.5e-5`, already captured at the Chamfer step via `corners: Some`) and `1.000e-4 mm` (`arcdip_k1000_g*_dz-1.0e-4`, where the exact mesh fails validation and routes to `about`). No figure fell outside its doubt.

### Item 6: The copy that is lost

Probe `r2/probes/r2_item5_6_8.rs::item6_lost_copy` (`r2/tables/r2-{trial,base}-item6-lost.tsv`) on all 4 of the engineer's documents (`Yz_V_skin{false,true}_rotZ37_20m_{pattern,union}`):
- **Same on base?** **Yes, bit-identical raw geometry on both trees:** `verts = 37` (`skin = false`) and `verts = 572` (`skin = true`); raw `V = 2340.002700` vs hand `4680.005400` (`2324.294737` vs `4648.589473` with hole); raw `C_x = 20006.850 mm` vs hand `10006.850 mm`.
- **Engine doubts across all 4 documents:**
  - Base (`125aaa39`): `exact`, `v_err = 2.18e-7..3.16e-7` (`v_step = 0.001`), `a_err = 1.77e-6..2.62e-6` (`a_step = 0.001`), `c_err = 7.28e-9..1.06e-8` — all 4 miss V, A, and C.
  - Trial (`82204271`): `exact`, `v_err = 2324.45..2340.00` (`v_step = 10000`), `a_err = 1661.82..1723.47` (`a_step = 10000`), `c_err = 10000.0` (`c_step = 100000`) — all 4 flag huge discrepancy against the carried 2-copy integral.
- **Hidden window Properties (`r2/windows/{trial,base}/lost_copy.json`, `Yz_V_skinfalse_rotZ37_20m_pattern`, selecting `"Linear Pattern 1"`):**
  - **Base (`125aaa39`, PID `10756`, quit exit `0`):**
    - `19.584 x 15.625 x 30 mm, volume 2340.003 mm3`
    - `Mass 2.34 g`
    - `area 1661.82 mm2, centre (20006.85, 7.923, -15)`
  - **Trial (`82204271`, PID `9904`, quit exit `0`):**
    - `19.584 x 15.625 x 30 mm, volume unavailable` (no Mass, no area, no centre)
- **Plain verdict:** On trial, no figure is written that a person would read as the whole part; the carried integral catches the missing copy and forces `"volume unavailable"`.

### Item 7: Take-outs (each applied alone on `82204271`, restored clean after each)

| # | Take-out & diff | Test run | Result | Panic line | Restored green? |
| --- | --- | --- | --- | --- | --- |
| 1 | Mirror box test removed (`r2/probes/r2-takeout-mirror.diff`) | `makepad-csg-brep-model --lib engine::weld_motion` | **RED** (exit 101, `0.06 s`) | `thread 'engine::weld_motion::touching_copies_do_not_add_their_skins' panicked at vendor/csg_brep_model/src/engine/weld_motion.rs:83:5: incorrect integral sum (mirror, apart) [(true, false)]` | **Yes** (`3 passed; 0 failed`, `0.06 s`) |
| 2 | Union box test removed (`r2/probes/r2-takeout-union.diff`) | `makepad-csg-brep-model --lib engine::weld_motion` | **RED** (exit 101, `0.06 s`) | `thread 'engine::weld_motion::touching_copies_do_not_add_their_skins' panicked at vendor/csg_brep_model/src/engine/weld_motion.rs:83:5: incorrect integral sum (mirror, apart) [(false, false)]` | **Yes** (`3 passed; 0 failed`, `0.06 s`) |
| 3 | Carried figure back to old local charge (`r4/out-carried.diff`) | `solid-model --test chamfer_weld -- motion::turn_a_root_into_an_operand` | **RED** (exit 101, `0.16 s`) | `thread 'motion::turn_a_root_into_an_operand' panicked at crates/model/tests/chamfer_weld/motion.rs:212:9: 4 of 4 outside, first Some("turn Upright built hand Figures { v: 72750.00599998, a: 23133.68938618059, c: [34.131157764667115, 4.825314669619871, 100.0] } got Bounded { value: 72749.99799998, error: 1.3794357139391681e-8 } ...` | **Yes** (`1 passed`, `208.26 s` with #5) |
| 4 | Sum of doubts back to `.max()` (`r4/out-max.diff`) | `solid-model --test chamfer_weld -- trim::fitted_trim_and_weld_add` | **MASKED** (exit 101, `1.68 s`; **baseline also RED**, exit 101, `1.61 s`) | `thread 'trim::fitted_trim_and_weld_add' panicked at crates/model/tests/chamfer_weld/trim.rs:112:17: assertion failed: mesh.exact` (identical on clean `82204271` — **Finding 2**; no other test in `chamfer_weld` exercises a crossing cylinder with a welded straight chamfer) | **No** (red on clean `82204271`) |
| 5 | Join's measure (`joined`) removed (`r2/probes/r2-takeout-join.diff`) | `solid-model --test chamfer_weld -- motion::tangencies::tangent_motions` | **RED** (exit 101, `182.56 s`) | `thread 'motion::tangencies::tangent_motions' panicked at crates/model/tests/chamfer_weld/motion.rs:212:9: 2 of 108 outside, first Some("ArcDip union false built hand Figures { v: 3834.9418061503593, a: 3175.556017486286, c: [15.0, 1.8963698904132886, 20.2920485516176] } got Bounded { value: 3834.941806155775, error: 7.020522776733144e-7 } Bounded { value: 3175.5561674863993, error: 3.1755787650744284e-6 } ...` | **Yes** (`2 passed; 0 failed`, `208.26 s`) |
| 6 | Final-integral comparison removed for centre alone (`r2/probes/r2-takeout-centre.diff`) | `solid-model --test chamfer_weld -- motion::turn_a_root_into_an_operand` | **RED** (exit 101, `0.16 s`) | `thread 'motion::turn_a_root_into_an_operand' panicked at crates/model/tests/chamfer_weld/motion.rs:212:9: 4 of 4 outside, first Some("turn Upright built hand Figures { v: 72750.00599998, a: 23133.68938618059, c: [34.131157764667115, 4.825314669619871, 100.0] } got Bounded { value: 72749.99799998, error: 0.008000013781435038 } Bounded { value: 23133.685306180592, error: 0.004103137594895477 } [34.13115671608879, 4.825314723721279, 100.0] +/- 0.00000000008036118683650124, exact true")` | **Yes** (`2 passed; 0 failed`, `208.26 s`) |

- **Uncaught / masked take-outs:** Take-out 4 (`out-max.diff`) is masked by `trim::fitted_trim_and_weld_add` failing on `assert!(mesh.exact)` on clean `82204271`. Take-outs 1, 2, 3, 5, and 6 are all caught and restore green.

### Item 8: Nothing else moves, and the price

Probe `r2/probes/r2_item5_6_8.rs::item8_ordinary_50_and_tracked` run on both trees (`r2/tables/r2-{trial,base}-item8-{ordinary,tracked}.tsv`):
- **Tracked parts with a Chamfer (`237` unique roots from `parts3.tsv`):** **`237 / 237` bit-identical** on base and trial — `0` route changes, `0` raw diffs, `0` coarser steps, `0` finer steps.
- **50 ordinary Chamfers (boxes, steps, cylinders, shells, patterns, mirrors, touching joins, multi-edge, chains):** **`0` route changes, `0` raw diffs, `0` coarser steps, `0` finer steps.** `44 / 50` rows are bit-identical; the `6` rows with tiny doubt diffs (`ord_ch_then_pat_0..3`, `ord_cyl_ch_then_pat_0..1`) differ only in rounding noise (e.g. `v_err: 8.791e-11 -> 8.882e-11`, `a_err: 3.694e-6 -> 3.780e-6`) with **zero written step changes**. Cause: `separated_union` (`vendor/csg_brep_model/src/engine.rs:817,970`) checks `b.chamfered || b.chamfer_weld.distance > 0.`, so it carries the kernel's pre-union integral even when an ordinary Chamfer has `distance == 0`.
- **Is any figure a person reads coarser by more than one digit?**
  - On our `50` ordinary Chamfers and `237` tracked roots: **No** (`0` coarser fields).
  - On the engineer's `r4/coarser.tsv` (`20` rows, all `rail` V steps — `0.001 -> 0.01` or `0.01 -> 0.1`): **No** (`0 / 20` coarser by more than one digit).
  - On welded notch rows that were *broken* on base (where base failed to detect the weld at all, writing `step = 0.001` around a wrong value, and trial widens the step to `0.1` or `1.0` to cover the actual error — e.g. `item3`, `item4`, `item4_side`, `item5_join`), the step widens by 2+ digits precisely because base missed the weld; on rows that already held on base, no figure is coarser by more than one digit.

### Item 9: In the window (two turned uprights joined, `72750.006 mm^3` by hand)

Hidden windows on `r2/windows/two_uprights_union.solid.unchecked`, selecting `"Union 1"` (`r2/windows/{trial,base}/two_uprights_union.{json,ui.txt}`):

- **Tree (word for word, identical on both trees):**
  - `Part 1`
    - `Extrude 1`
      - `Sketch 1`
    - `Chamfer 1`
    - `Union 1` `(notice)`
      - `Extrude 2`
        - `Sketch 2`
      - `Chamfer 2`
- **Status bar (word for word, identical on both trees):**
  - `Selected Union 1. Union 1: The bodies do not touch`
- **Properties lines (word for word):**
  - **Trial (`82204271`, PID `9890`, quit exit `0`):**
    - `The bodies do not touch.`
    - `Union of 2 bodies`
    - `70 x 10 x 200 mm, volume 72750 mm3`
    - `Mass 72.75 g`
    - `area 23133.69 mm2, centre (34.131, 4.825, 100)`
    - `Union 1's density. First body: Chamfer 1`
  - **Base (`125aaa39`, PID `10742`, quit exit `0`):**
    - `The bodies do not touch.`
    - `Union of 2 bodies`
    - `70 x 10 x 200 mm, volume 72750 mm3`
    - `Mass 72.75 g`
    - `area 23134 mm2, centre (34.13, 4.83, 100)`
    - `Union 1's density. First body: Chamfer 1`

(Hand figures: `V = 72750.006 mm^3`, `A = 23133.689 mm^2`, `C = (34.131158, 4.825315, 100.0) mm`. Trial's `volume 72750 mm3` is `72749.998` rounded to step `0.1`, `area 23133.69 mm2` and `centre (34.131, 4.825, 100)` are 1–2 digits finer than base and all match hand.)

### Item 10: Code read (`crates/engine/src/{exact.rs,digits.rs,mesh_engine.rs}`)

- **Are each of the three charges its own distance?** **Yes.** In `crates/engine/src/exact.rs:533-544`, `dv = (volume - p.volume).abs() + p.volume_rounding`, `da = (area - p.area).abs().max(p.face_bound) + p.area_rounding`, and `dc = (0..3).map(|i| centre[i] - p.moment[i] / p.volume).fold(0., f64::hypot)` plus `2. * span * p.volume_rounding / p.volume`. `crates/engine/src/digits.rs` adds `weld_volume` to `base_volume_error()` for volume, adds `da` to `fitted.area`, and adds `weld_centre` to the centre error without routing `weld_volume` back through the diagonal term.
- **Anything fitted to rows?** **No.** Every bound is algebraic/geometric (or direct difference against the carried integral).
- **Any threshold moved?** **No.** Exact-acceptance and fallback thresholds in `exact.rs` and `mesh_engine.rs` are untouched. `mesh_engine.rs` adds only the 7-line `chamfer_as_before` area allowance (`change * (4 * length + (size + hi) * runs.len())`).
- **Any tracing left?** **No** (`eprintln!`, `println!`, `dbg!` absent from product diff).
- **Two observations from the code read:**
  1. As confirmed by Finding 1, when `weld.local` is dropped (`engine.rs:961`), `digits.rs:333-334` still bounds centre drift linearly in `diag` rather than adding the quadratic separation term required for separated welded shells.
  2. In `vendor/csg_brep_model/src/engine.rs:817,970`, `separated_union` checks `b.chamfered || b.chamfer_weld.distance > 0.`, which triggers carried-integral comparison even on unwelded ordinary Chamfers (`distance == 0`) followed by a separated pattern/union (causing the harmless `~1e-11..1e-7` doubt differences on 6 of the 50 ordinary Chamfers in Item 8).

---

## Runs

All cargo runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 --release --offline`, one at a time, in the foreground.

| Start (`date`) | Tree | Command / target | Exit | Counts | Seconds |
| --- | --- | --- | ---: | --- | ---: |
| `Wed Dec 23 06:56:16 PST 2026` | trial | `solid` tests: `mass_properties::` + `export::` (`ps` count `1`) | 0 | `73 passed; 0 failed` | `734.60 s` test (`872 s` wall) |
| `Wed Dec 23 07:11:26 PST 2026` | trial | `solid` tests: 25 filters of `app-source-guards.txt` (`ps` count `0`) | 0 | `140 passed; 0 failed` | `371.63 s` test (`372 s` wall) |
| `Wed Dec 23 07:18:17 PST 2026` | trial | Item 2 probes (`dw_item2_3`, `dw_item4_5`, `dw_regressions_vs_base`) | 0 | `3 passed; 0 failed` (`208` rows) | `34.62 s` test (`37 s` wall) |
| `Wed Dec 23 07:20:39 PST 2026` | trial | `r2_item5_6_8` (`item5_join`, `item6_lost_copy`; `item8` fixed after) | 101 | `2 passed; 1 failed` (`parts3.tsv` parser) | `28.35 s` test |
| `Wed Dec 23 07:23:07 PST 2026` | trial | `r2_item4_side` (`204` rows) | 0 | `1 passed; 0 failed` | `13.54 s` test |
| `Wed Dec 23 07:24:22 PST 2026` | trial | `r2_item5_skip_probe` (`42` B-rep joins) | 0 | `1 passed; 0 failed` | `2.60 s` test |
| `Wed Dec 23 07:25:14 PST 2026` | trial | `r2_item5_6_8::item8_ordinary_50_and_tracked` (`50 + 237` rows) | 0 | `1 passed; 0 failed` | `259.76 s` test |
| `Wed Dec 23 07:29:36 PST 2026` | base | Item 2 probes (`208` rows) | 0 | `3 passed; 0 failed` | `29.28 s` test (`48 s` wall) |
| `Wed Dec 23 07:30:24 PST 2026` | base | `r2_item4_side` (`204` rows) | 0 | `1 passed; 0 failed` | `10.50 s` test |
| `Wed Dec 23 07:30:36 PST 2026` | base | `r2_item5_6_8` (`item5`, `item6`, `item8`: `66 + 4 + 50 + 237` rows) | 0 | `3 passed; 0 failed` | `209.78 s` test |
| `Wed Dec 23 07:36:50 PST 2026` | trial | Take-out 1 (`r2-takeout-mirror.diff`): `engine::weld_motion` | 101 | `2 passed; 1 failed` | `0.06 s` test (`5 s` wall) |
| `Wed Dec 23 07:38:20 PST 2026` | trial | Take-out 2 (`r2-takeout-union.diff`): `engine::weld_motion` | 101 | `2 passed; 1 failed` | `0.06 s` test (`3 s` wall) |
| `Wed Dec 23 07:38:43 PST 2026` | trial | Take-out 3 (`r4/out-carried.diff`): `motion::turn_a_root_into_an_operand` | 101 | `0 passed; 1 failed` | `0.16 s` test (`15 s` wall) |
| `Wed Dec 23 07:39:27 PST 2026` | trial | Take-out 4 (`r4/out-max.diff`): `trim::fitted_trim_and_weld_add` | 101 | `0 passed; 1 failed` (masked) | `1.68 s` test (`16 s` wall) |
| `Wed Dec 23 07:40:02 PST 2026` | trial | Baseline check (clean trial): `trim::fitted_trim_and_weld_add` | 101 | `0 passed; 1 failed` (**Finding 2**) | `1.61 s` test (`6 s` wall) |
| `Wed Dec 23 07:40:57 PST 2026` | trial | Take-out 5 (`r2-takeout-join.diff`): `motion::tangencies::tangent_motions` | 101 | `0 passed; 1 failed` | `182.56 s` test (`186 s` wall) |
| `Wed Dec 23 07:44:26 PST 2026` | trial | Take-out 6 (`r2-takeout-centre.diff`): `motion::turn_a_root_into_an_operand` | 101 | `0 passed; 1 failed` | `0.16 s` test (`6 s` wall) |
| `Wed Dec 23 07:45:01 PST 2026` | trial | Restored green: `engine::weld_motion` + `turn_a_root_into_an_operand` + `tangent_motions` | 0 | `3 passed` + `2 passed; 0 failed` | `0.06 s` + `208.26 s` (`215 s` wall) |
| `Wed Dec 23 07:49:18 PST 2026` | trial | `cargo build --release --offline -p solid -p solid-remote-client` | 0 | build ok | `11.56 s` |
| `Wed Dec 23 07:50:10 PST 2026` | trial | 3 hidden windows (`single_upright`, `two_uprights_union`, `lost_copy`) | 0 | 3 windows ok | `3 s` wall |
| `Wed Dec 23 07:50:44 PST 2026` | base | `cargo build --release --offline -p solid -p solid-remote-client` | 0 | build ok | `13.61 s` |
| `Wed Dec 23 07:51:27 PST 2026` | base | 3 hidden windows (`single_upright`, `two_uprights_union`, `lost_copy`) | 0 | 3 windows ok | `2 s` wall |

## Windows

All six hidden windows were started with `MAKEPAD_HIDE_WINDOWS=1 --remote <file.solid.unchecked>` and private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, and every one was ended cleanly with `solid-remote <pid> quit` (`{"ok":1}`, process exit `0`):

- Trial `single_upright`: PID `9851`, `quit_rc=0`, `process_exit=0`
- Trial `two_uprights_union`: PID `9890`, `quit_rc=0`, `process_exit=0`
- Trial `lost_copy`: PID `9904`, `quit_rc=0`, `process_exit=0`
- Base `single_upright`: PID `10716`, `quit_rc=0`, `process_exit=0`
- Base `two_uprights_union`: PID `10742`, `quit_rc=0`, `process_exit=0`
- Base `lost_copy`: PID `10756`, `quit_rc=0`, `process_exit=0`

## What Was Not Run

- The remaining 7 long tests of `solid-model --test chamfer_weld` (`contact::along_the_rail`, `motion::intersections::intersections`, `motion::mixed_union`, `motion::moves_and_copies`, `motion::tangencies::rim_turns`, `motion::tangencies::tangent_turns`, `the_last_strip`), the whole `solid-model` crate, the whole `solid-engine` crate, and `demos/`: not owed in this review (they run on the node); targeted `chamfer_weld` tests were run for every take-out and restoration.
- Hidden-window Properties inspection of the other 3 lost-copy variants (`skin=false/union`, `skin=true/pattern`, `skin=true/union`): only `Yz_V_skinfalse_rotZ37_20m_pattern` was opened in a hidden window, because `r2-*-item6-lost.tsv` confirmed identical `v_step = 10000` (`> V`) on all 4 variants on trial and `v_step = 0.001` on all 4 on base.
- Take-out 4 (`out-max.diff`) could not be isolated as green-then-red because `trim::fitted_trim_and_weld_add` is already red at `trim.rs:112` on unmodified `82204271` (Finding 2).

## Worktrees and Processes

- `agyD` (trial): detached at `822042717`, `git status --short` is empty (clean).
- `chamferM` (base): detached at `125aaa394`, `git status --short` is empty (clean).
- Processes: `ps -Ao pid,command` confirms zero `solid`, `cargo`, or probe processes started by this review are still running.
