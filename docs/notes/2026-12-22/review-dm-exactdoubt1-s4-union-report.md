# Review DM: `exactdoubt1` stage 4 with `centretiny1` on the batch, a short second read of its two merges: the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at its end (a fresh reviewer, 12:05 to 12:40), verbatim from its `report.md`. First line "Clean". The trial `2a079e64` against the batch `3f06e538`. Its tables, probe program, scoring script, take-out logs, window scripts, window dumps and the three parts (under `.solid.unchecked` names) are in `review-dm-exactdoubt1-s4-union-evidence/` beside this note. The brief it answers is `review-dm-exactdoubt1-s4-union-brief.md` (decision N-691).

---

Clean

Review DM (short second read): trial `2a079e64` (`reviewQ`, `meet22` batch `3f06e538` with `exactdoubt1` stage 4 + `centretiny1` `13e18960`) against `before` `3f06e538` (`reviewQm`).
Reviewed 2026-12-22 (`12:05` to `12:40` PST). All probe sources, logs, TSV tables, saved `.solid` files, and window JSON dumps are under `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm/`.

## Findings

None. No loss of work and no wrong part or figure was found on the trial (`2a079e64`). Every moved test assertion is justified and verified by independent arithmetic, all six engine/model take-outs plus the app take-out went red and returned green once restored, all 36 independent Item 3 rows fit their 50-digit analytic references with zero triangle-body drift between `before` and `trial`, all 317 app module and source-guard tests passed, and all six hidden windows matched expectations.

---

## 1. The tests the merges moved

Reviewed `git diff 3f06e538 2a079e64 -- app crates` (9 files: `+484 / -73`), and each test assertion differing from `before` (`3f06e538`):

### `crates/engine/tests/shell_flat/places.rs` and `crates/engine/tests/shell_flat/places/exact_volume.rs`
- **Diff from `before`**: `places.rs` adds `mod exact_volume;`; no existing assertion in `places.rs` is altered or removed. `places/exact_volume.rs` is entirely new (357 lines, 1,284 exact volumes and 3,852 centre coordinate checks).
- **Is any assertion weaker than `before`?** **No** — all 1,284 volume checks and 3,852 centre checks are net additions. Relative to the first stage 4 read (`881d6c4a`), commit `71ee0347` replaced the translated move term `sqrt(3)/2 * (|translation| + reach) + 4 * diagonal` with `0.5 * ||end||_2` (round 5 N-666), which is strictly tighter and checked to `1e-12` relative tolerance on every flat-stock row (`distance_ok`), alongside `step == shown_step(allowance)`, `|(written - volume)| <= step`, and `|(reading.value - volume)| <= reading.error`.
- **Minor observation (carried from `881d6c4a`, not a regression vs `before`)**: in `exact_volume.rs::coordinate()`, values with `|v| < SMALLEST_LENGTH` return `("0", 1.)`, giving a last unit of `1.` for written `"0"`. On rows whose true centre is `0` this only passes when `"0"` is actually written, and non-zero targets are checked against their own decimals; it weakens nothing from `before`.

### `crates/engine/tests/crossing_bores.rs`
- **Diff from `before`**:
  1. `build()` changes `Duration::from_secs(hang)` (900 s) to `Duration::from_secs(120)`, matching the 120 s CPU rule in `AGENTS.md`. Not an assertion weakening.
  2. `flat_stock_keeps_its_three_decimals` is renamed to `flat_stock_is_written_to_the_step_at_its_reach` and replaces `assert_eq!(shown_step(mesh.volume_error().unwrap()), 1e-3, "{size:?}")` with `assert_eq!(shown_step(mesh.volume_error().unwrap()), step, "{size:?}")`, where `step = shown_step(4. * f64::EPSILON * (x.max(y).max(z) / 2.) * area)`.
- **Is it weaker?**
  - **Yes on the step ceiling for 5 of the 6 plates**, by design of stage 4 (rulings N-673 a, N-677 c, where `EXACT_ROUNDING * summed()` is replaced by `4ε × reach × area`):
    - `[39.1234, 12.0023, 2.4321]`: `reach = 19.5617`, `area = 1,187.827198`, `err = 2.064e-11` → step `0.001` (unchanged).
    - `[8765.4321, 0.3211, 7532.1854]`: `reach = 4,382.71605`, `area = 132,056,185.706581`, `err = 5.140e-4` → step `0.01` (was `0.001`).
    - `[23456.7891, 0.3211, 14567.8912]`: `reach = 11,728.39455`, `area = 683,456,322.469981`, `err = 7.120e-3` → step `0.1` (was `0.001`).
    - `[34567.8987, 0.3211, 30432.1689]`: `reach = 17,283.94935`, `area = 2,103,994,006.556393`, `err = 3.230e-2` → step `0.1` (was `0.001`).
    - `[35000.0003, 0.3211, 30000.0007]`: `reach = 17,500.00015`, `area = 2,100,041,810.000643`, `err = 3.264e-2` → step `0.1` (was `0.001`).
    - `[0.3211, 34567.8987, 30432.1689]`: same as fourth → step `0.1` (was `0.001`).
  - **Not weaker as a pin on the law**: it remains an exact equality `assert_eq!` (rejecting both finer steps if reach or factor 4 is dropped, and coarser steps if an extra charge creeps in), and `holds()` still asserts `off <= error`, `|(rounded - truth)| <= step`, and `step <= (100 * shown_step(off)).max(1e-3)`.

### `crates/model/tests/shell_documents/moves.rs`
- **Diff from `before`**:
  - `bodies_put_elsewhere_are_written_within_their_step_where_they_land` (400 rows) is untouched.
  - `a_moved_exact_body_pays_for_its_move_and_not_for_its_size`:
    - Tightens `step > before` (one-sided `step <= before`) to exact equality `step != expected`.
    - Row by row:
      - **4 m Box moved 100 mm**: `<= 0.01` → `== 0.001` (**stronger**: removing `EXACT_ROUNDING * summed()` lowers the error from `~6.4e-4` to `2.014e-4`, gaining one decimal).
      - **2 m Box moved 100 m**: `<= 0.001` → `== 0.01` (**weaker ceiling by 1 digit** per `4ε × reach × area`, now equality-pinned).
      - **8 × 6 × 4 m L shelled 0.057 moved 12.3 m**: `<= 0.01` → `== 0.01` (**stronger** via equality; hand reference fixed from `8207857.044724` to `8207857.044740772`, a `+1.6772e-5 mm³` correction).
      - **32 Boxes 3 m apart (Pattern)**: `<= 0.001` → `== 0.01` (**weaker step ceiling by 1 digit** per `4ε × reach × area`), **plus a new direct error equality check** `|(v.error - allowance)| <= 1e-12 * allowance` (**stronger** against summing sibling paths, which step `0.01` alone would hide).

### Independent hand arithmetic for `moves.rs`
1. **8 × 6 × 4 m L shelled at `t = 0.057`, open at top (+Z)**:
   - Profile (`g = 100`, `x = 4000`, `y = 3000`, `h = 2000`, `c = 2000`): `(-4000,-3000), (4000,-3000), (4000,-1000), (0,-1000), (0,3000), (-4000,3000)`, extruded over `z ∈ [-2000, 2000]` (height `4000`).
   - Splitting outer L at `y = -1000`: lower rectangle `8000 × 2000 = 16,000,000 mm²` + upper rectangle `4000 × 4000 = 16,000,000 mm²` → `A_out = 32,000,000 mm²`; outer perimeter `P_out = 8000 + 2000 + 4000 + 4000 + 4000 + 6000 = 28,000 mm`.
   - Offsetting every wall inward by `t = 57/1000`: lower cavity rectangle `(8000 - 2t) × (2000 - 2t)` + upper cavity rectangle `(4000 - 2t) × 4000` → `A_cav = 32,000,000 - 28,000t + 4t²`.
   - Wall-ring area: `A_out - A_cav = 28,000t - 4t² = 1,595.987004 mm²` (five 90° outer corners overlap by `-5t²`, one 270° inner corner adds `+t²`, net `-4t²`).
   - Exact volume (floor of thickness `t` + walls of height `4000 - t`):
     - `V = 32,000,000·(57/1000) + (28,000·(57/1000) - 4·(57/1000)²)·(4000 - 57/1000)`
     - `= 1,824,000 + 1,595.987004 × 3,999.943`
     - `= 2,051,964,261,185,193 / 250,000,000 = 8,207,857.044740772 mm³` (exact rational; `f64` gives `8207857.044740773`, vs the old constant `8207857.044724`, low by `1.6772e-5 mm³`).
   - Surface area and allowance at `at = [12345.678, -2345.6, 777.7]`:
     - `Area = 2·32,000,000 + 28,000·4000 + (28,000 - 8t)(4000 - t) = 287,996,580.025992 mm²`.
     - Outer bounds: `x ∈ [8345.678, 16345.678]`, `y ∈ [-5345.6, 654.4]`, `z ∈ [-1222.3, 2777.7]`; `reach = 16,345.678 mm`; landing corner norm `||(16345.678, 5345.6, 2777.7)||_2 = 17,420.454814 mm`.
     - Reach term `4ε × 16345.678 × Area = 4.181099e-3 mm³` + move term `0.5ε × 17420.454814 × Area = 5.570024e-4 mm³` = `4.738102e-3 mm³` → `2 × err = 9.476e-3 ≤ 0.01` → `shown_step = 0.01`. Matches `moves.rs`.
2. **32 Boxes 3 m apart (`Solid::Pattern`, `[200, 240, 120]`, linear step `[3000, 0, 0]`, count 32)**:
   - Volume: `32 × (200 × 240 × 120) = 32 × 5,760,000 = 184,320,000 mm³`.
   - Area: `32 × 2 × (200·240 + 240·120 + 120·200) = 32 × 201,600 = 6,451,200 mm²`.
   - Furthest copy (`k = 31`, centred at `x = 93,000`): X span `[92900, 93100]`, so `reach = 93,100 mm`; single-axis X translation charges `0.5ε × 93,100`.
   - Combined allowance: `(4 + 0.5)ε × 93,100 × 6,451,200 = 5.334459e-4 + 6.668074e-5 = 6.001267e-4 mm³` → `2 × err = 1.200e-3 > 1e-3` → `shown_step = 0.01`. Matches `moves.rs`'s explicit `1e-12` allowance pin.
3. *(Also verified)* **4 m Box moved 100 mm** (`reach = 2100`, `area = 96,000,000`, `4.5ε × reach × area = 2.014389e-4` → step `0.001`) and **2 m Box moved 100 m** (`reach = 101,000`, `area = 24,000,000`, `4.5ε × reach × area = 2.422063e-3` → step `0.01`).

---

## 2. The six take-outs

Each of the engineer's six take-outs was applied alone on `reviewQ` (`2a079e64`) via `git apply`, run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline`, confirmed red, restored with `git checkout --`, confirmed clean (`git status --short` empty), and re-run green. Logs are under `takeouts/`.

| # | Take-out | Red start (PST) / exit / sec | Red counts | Panic line | Restored green start / exit / sec / counts |
|---|---|---|---|---|---|
| 1 | Exact reach removed (`digits.rs`: `distance = self.fitted.standing`) | `12:10:39` / `101` / `3s` | `0 passed; 1 failed` (`crossing_bores`) | `crates/engine/tests/crossing_bores.rs:87:9: assertion \`left == right\` failed: [8765.4321, 0.3211, 7532.1854] left: 0.001 right: 0.01` | `12:10:42` / `0` / `2s` / `1 passed; 0 failed` |
| 2 | Factor 4 → 1 (`digits.rs`: `f64::EPSILON * reach + self.fitted.standing`) | `12:10:44` / `101` / `3s` | `0 passed; 1 failed` (`crossing_bores`) | `crates/engine/tests/crossing_bores.rs:87:9: assertion \`left == right\` failed: [8765.4321, 0.3211, 7532.1854] left: 0.001 right: 0.01` | `12:10:47` / `0` / `3s` / `1 passed; 0 failed` |
| 3 | Tiny-coordinate repair reverted (`digits.rs`: `rounded_within` & `Bounded::readable`) | `12:10:50` / `101` / `12s` | `1 passed; 2 failed` (`solid-engine --lib digits::tests`) | `crates/engine/src/digits.rs:493:17: assertion \`left == right\` failed: -0.00049 ± 0.0002 left: 13781030712424406104 right: 0` *(and `digits.rs:508:9`: `left: Some(0.00049) right: Some(0.0005)`)* | `12:11:02` / `0` / `2s` / `3 passed; 0 failed` |
| 4 | Exact standing removed from volume (`digits.rs`: `distance = rounding(reach, 0.)`) | `12:11:04` / `101` / `6s` | `0 passed; 1 failed` (`shell_documents`) | `crates/model/tests/shell_documents/moves.rs:191:5: 32 Boxes 3 m apart: error 0.0005334459274308756 expected 0.000600126668359735 at step 0.01` | `12:11:10` / `0` / `3s` / `1 passed; 0 failed` |
| 5 | Link 2 stock count removed (`mesh_engine.rs:1472`) | `12:11:13` / `101` / `6s` | `0 passed; 1 failed` (`chamfer_runs`) | `crates/model/tests/chamfer_runs.rs:1005:5: 1 of 2 rows: AtSize size 1.8: took Some(AtSize) and Some(AtSize); the mirrored stock's doubt is 4.274625098332763e-11 over the other's, where its mirrors add 3.837101146721689e-6` | `12:11:19` / `0` / `5s` / `1 passed; 0 failed` |
| 6 | Link 3 stock count removed (`mesh_engine.rs:1495`) | `12:11:24` / `101` / `6s` | `0 passed; 1 failed` (`chamfer_runs`) | `crates/model/tests/chamfer_runs.rs:1005:5: 1 of 2 rows: AsBefore size 1.98: took Some(AsBefore) and Some(AsBefore); the mirrored stock's doubt is -1.7298194165960012e-7 over the other's, where its mirrors add 3.830910963793487e-6` | `12:11:30` / `0` / `5s` / `1 passed; 0 failed` |

All six take-outs failed cleanly on their own tests and passed cleanly once restored. Also verified `exact_volume_at_the_body_coordinates` on the clean restored trial (`12:12:11 PST`, exit `0`, `24s`, `1 passed; 0 failed`).

---

## 3. One step to the side: where the law meets the chain

Built our own stock (distinct from the engineer's 44 rows on `LOFT` `16×8 → 30×15`, `h=40`, `R=2`, sizes `1.8`/`1.98`): a leaning/flared loft `DM_LOFT` (`w0=20, d0=10` at `y=0` to `w1=36, d1=18` centred at `x1=4, y=40`) with `Fillet::Bottom` (`R = 2.5`), probed at `120 s` CPU via `MeshEngine::new().build_within` on both `before` (`3f06e538`) and `trial` (`2a079e64`) across four bodies and nine placements (`home`, standing at `1e6` and `1e7`, built at `1e6`/`1e7` and brought back by `Place` and by `Mirror`, and built at home then sent out to `1e7` and brought back by `Place` and by `Mirror` — 36 rows per tree):

- **Exact Stock** (no Chamfer): built **exact** on all 9 placements on both trees.
- **Link 2 (`AtSize`, `size = 1.6`)**: built via Link 2 on all 9 placements on both trees.
- **Link 3 (`AsBefore`, `size = 2.45`)**: built via Link 3 on all 9 placements on both trees.
- **Plain route (`Link4_Plain`, `size = 2.6`)**: built via Link 4 (plain triangle route under `MeshEngine::new()`) on all 9 placements on both trees.

**50-digit analytic references** (`score_item3.py`, Python `Decimal` at 50 digits):
- Exact Loft volume: `V_loft = 40/6 × (200 + 4·392 + 648) = 16,106.666666666666666666666666667 mm³`.
- Closed-form bottom-fillet removal integral (`R = 2.5`, `bz = 0.1`): `V_fillet = 21.387970219764322082971872553 mm³` (cross-checked against 800-interval Simpson quadrature, diff `-7.40e-12`).
- **Stock reference**: `16,085.278696446902344583694794 mm³`.
- **Link 2 (`1.6`) reference** (`V_stock - V_run(1.6)`, 800-interval 50-digit Simpson): `16,021.436167635659 mm³` (`removed = 63.842528811243 mm³`).
- **Link 3 (`2.45`) reference** (`V_stock - V_run(2.45)`): `15,936.828821352836 mm³` (`removed = 148.449875094067 mm³`).
- **Plain (`2.6`) reference** (`V_stock - V_edge(2.6)` with `-Z` wall end plane): `16,059.960058221026 mm³` (`removed = 25.318638225876 mm³`; square-end `25.049892048506 mm³`).

| Body | Placement | Link | 50-digit Ref (mm³) | Before written (step) | Trial written (step) | `err_trial - err_before` | Trial `|miss|/err` | In step? | Tri diff? |
|---|---|---|---:|---:|---:|---:|---:|---|---|
| Stock | `home` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.07156` | Yes | exact |
| Stock | `out_1e6` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `+3.755e-06` | `0.07055` | Yes | exact |
| Stock | `out_1e7` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `+3.755e-05` | `0.04348` | Yes | exact |
| Stock | `back_place_1e6` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.07280` | Yes | exact |
| Stock | `back_mirror_1e6` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.07239` | Yes | exact |
| Stock | `back_place_1e7` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.05687` | Yes | exact |
| Stock | `back_mirror_1e7` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.05431` | Yes | exact |
| Stock | `outback_place_1e7` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.06973` | Yes | exact |
| Stock | `outback_mirror_1e7` | Exact | `16085.278696` | `16085.279` (`0.001`) | `16085.279` (`0.001`) | `-1.524e-11` | `0.06026` | Yes | exact |
| Link2_1.6 | all 9 placements | Link2_AtSize | `16021.436168` | `16000` (`1000`) | `16000` (`1000`) | `0` (all 9) | `0.000602–0.000605` | Yes (9/9) | same (9/9) |
| Link3_2.45 | all 9 placements | Link3_AsBefore | `15936.828821` | `16000` (`1000`) | `16000` (`1000`) | `0` (all 9) | `0.084299` (all 9) | Yes (9/9) | same (9/9) |
| Plain_2.6 | all 9 placements | Link4_Plain | `16059.960058` | `16100` (`100`) | `16100` (`100`) | `0` (all 9) | `0.010268` (all 9) | Yes (9/9) | same (9/9) |

**Checks:**
- **Zero triangle bodies differed between `before` and `trial`** across all 27 Chamfer rows (raw volume, stated error, written volume, step, area, and centre were bit-for-bit identical between `before` and `trial`). Stage 4's `4ε × reach × area` term enters triangle Chamfer bodies not at all.
- **Exact stock picks up `4ε × reach × area` cleanly**: at `out_1e6` (`+3.755e-6 mm³`) and `out_1e7` (`+3.755e-5 mm³`), matching `4ε × p × 4227.6818 = 3.75493e-6 / 3.75493e-5 mm³`, and at home / brought back (`reach = 40`), the move's standing charge (`0.5ε p A` for `Place`, `1.0ε p A` for `back_mirror`, `2.5ε p A` for `outback_mirror`) enters once and identically on both trees.
- **Zero rows with `share > 1`** (max share across all 36 rows is `0.0843` on Link 3, `0.0728` on exact Stock, `0.0103` on Plain, `0.000605` on Link 2); **zero rows outside step**.
- Full TSVs: `item3_before.tsv`, `item3_trial.tsv`.

---

## 4. The app

Before each app test run, the active app-test process count was read in a call of its own (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`); both readings were `1` (≤ 1).

1. **Module suite + 25 source guards (`run_app_tests.sh`, `app_tests.log`)**:
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- mass_properties:: export:: fields:: measurement:: refresh::tests::approx1::` plus all 25 filters from `notes/app-source-guards.txt`.
   - Start: `Tue Dec 22 12:18:52 PST 2026`; End: `12:35:59 PST`; Exit: `0`; Elapsed: `1027s` (`993.87s` test run).
   - Counts: **317 passed, 0 failed, 0 ignored** (`1375` filtered out). Every one of the 25 source-guard filters matched and passed (`zero-hit guards: []`), along with `mass_properties::` (46), `export::` (26), `fields::` (51), `measurement::` (28), and `refresh::tests::approx1::` (31).
2. **Take-out of the centre's repair under `app/src/fields/tests.rs`** (`fields::tests::tiny_centre_coordinates_are_written_to_their_doubt`, applying `centre7.patch` to `crates/engine/src/digits.rs`):
   - **Red**: started `Tue Dec 22 12:36:43 PST 2026`, exit `101`, `10s`, `0 passed; 1 failed; 0 ignored` (`1691` filtered out).
     - Panic line: `app/src/fields/tests.rs:9:5: assertion \`left == right\` failed: left: Some("-0.000002") right: Some("0")`.
   - **Restored & green** (`git checkout -- crates/engine/src/digits.rs`, `git status --short` empty): started `Tue Dec 22 12:36:53 PST 2026`, exit `0`, `7s`, `1 passed; 0 failed; 0 ignored`.

---

## 5. Hidden windows on both trees

Fresh release `solid` binaries were built on both `reviewQ` (`2a079e64`) and `reviewQm` (`3f06e538`). Three `.solid` parts were generated in `parts/` (`make_win_parts.rs`) and opened on both trees via `MAKEPAD_HIDE_WINDOWS=1` with private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, read whole via `solid-remote <pid> ui json=1`, and stopped solely with `solid-remote <pid> quit` (`win_item5.log`, JSON dumps in `win_logs/`):

| Part | Hand reference | `before` (`3f06e538`) Properties | `trial` (`2a079e64`) Properties | Match? |
|---|---|---|---|---|
| **Ordinary** (`ordinary.solid`: `240.5 × 160.25 × 80.75 mm` Box at origin, `"Box 1"`) | `V = 3,112,115.09375 mm³`; `A = 141,801.375 mm²`; `C = (0, 0, 0)` | `240.5 x 160.25 x 80.75 mm, volume 3112115.094 mm3` / `Mass 3.112 kg` / `area 141801.375 mm2, centre (0, 0, 0)` | `240.5 x 160.25 x 80.75 mm, volume 3112115.094 mm3` / `Mass 3.112 kg` / `area 141801.375 mm2, centre (0, 0, 0)` | **Same to the character** |
| **Plate ≥ 20 m** (`plate28m.solid`: `28000.4 × 0.5 × 24000.6 mm` Box at origin, `"Box 1"`) | `V = 336,013,200.12 mm³`; `A = 1,344,104,801.48 mm²` (`EXACT_AREA_ERROR=1e-9` → step `10` → `1344104800`); `C = (0, 0, 0)`; stage 4 `err_V = 4ε × 14000.2 × A = 0.016714 mm³` → step `0.1` | `28000.4 x 0.5 x 24000.6 mm, volume 336013200.12 mm3` / `Mass 336.013 kg` / `area 1344104800 mm2, centre (0, 0, 0)` | `28000.4 x 0.5 x 24000.6 mm, volume 336013200.1 mm3` / `Mass 336.013 kg` / `area 1344104800 mm2, centre (0, 0, 0)` | **Matches law** (`|336013200.1 - 336013200.12| = 0.02 ≤ 0.1`; area, mass & centre unchanged) |
| **Link 2 Chamfer, `1e7` out & back** (`chamfer_link2_1e7_back.solid`: `DM_LOFT` + `Fillet 2.5` + `Chamfer 1.6` at `1e7`, Mirrored back in `X = 5e6`, `"Mirror 1"`) | `V = 16,021.436 mm³` (50-digit); `A ≈ 4,182.7 mm²`; `C ≈ (-2.0, 24.4, 0)` | `about 36 x 40 x 18 mm, about 16000 mm3` / `Mass about 16 g` / `about 4000 mm2, centre (-2, 24, 0) (approximate)` / `approximate: The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.` | `about 36 x 40 x 18 mm, about 16000 mm3` / `Mass about 16 g` / `about 4000 mm2, centre (-2, 24, 0) (approximate)` / `approximate: The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.` | **Same to the character** |

**Window lifecycle log (all 6 ended cleanly via `solid-remote <pid> quit`, zero signals):**
- `before_ordinary`: start `12:38:53 PST`, pid `99133`, ended via `solid-remote 99133 quit` (`{"ok":1}`), exit `0`, `1.6s`.
- `before_plate28m`: start `12:38:54 PST`, pid `99151`, ended via `solid-remote 99151 quit` (`{"ok":1}`), exit `0`, `0.4s`.
- `before_chamfer_link2_1e7_back`: start `12:38:55 PST`, pid `99157`, ended via `solid-remote 99157 quit` (`{"ok":1}`), exit `0`, `0.6s`.
- `trial_ordinary`: start `12:38:55 PST`, pid `99164`, ended via `solid-remote 99164 quit` (`{"ok":1}`), exit `0`, `1.4s`.
- `trial_plate28m`: start `12:38:57 PST`, pid `99179`, ended via `solid-remote 99179 quit` (`{"ok":1}`), exit `0`, `0.4s`.
- `trial_chamfer_link2_1e7_back`: start `12:38:57 PST`, pid `99185`, ended via `solid-remote 99185 quit` (`{"ok":1}`), exit `0`, `0.6s`.

---

## 6. The changelog

Exact mass properties now count double-precision rounding at a body's furthest coordinate and round sub-half-thousandth centre coordinates to what their stated error permits, so very large or distant exact parts drop unbacked trailing digits while ordinary parts and approximate triangle bodies are unchanged. For example, a 28,000.4 × 0.5 × 24,000.6 mm plate at the origin now writes `volume 336013200.1 mm3` (step `0.1`) instead of `volume 336013200.12 mm3` (step `0.001`), and an uncertain `-0.000002 ± 0.00009 mm` centre coordinate writes `0` instead of `-0.000002`.

---

## Runs log

All cargo runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, serial in the foreground.

| Start (PST) | Run | Exit | Seconds | Counts / result |
|---|---|---:|---:|---|
| `12:09:29` | `crossing_bores -- flat_stock_is_written` (baseline, `reviewQ`) | `0` | `12s` | `1 passed; 0 failed; 0 ignored` (`1` filtered out) |
| `12:10:39` | Take-out 1 (`1_reach` red) | `101` | `3s` | `0 passed; 1 failed; 0 ignored` |
| `12:10:42` | Take-out 1 (`1_reach` restored green) | `0` | `2s` | `1 passed; 0 failed; 0 ignored` |
| `12:10:44` | Take-out 2 (`2_factor1` red) | `101` | `3s` | `0 passed; 1 failed; 0 ignored` |
| `12:10:47` | Take-out 2 (`2_factor1` restored green) | `0` | `3s` | `1 passed; 0 failed; 0 ignored` |
| `12:10:50` | Take-out 3 (`3_centre` red) | `101` | `12s` | `1 passed; 2 failed; 0 ignored` |
| `12:11:02` | Take-out 3 (`3_centre` restored green) | `0` | `2s` | `3 passed; 0 failed; 0 ignored` |
| `12:11:04` | Take-out 4 (`4_standing` red) | `101` | `6s` | `0 passed; 1 failed; 0 ignored` |
| `12:11:10` | Take-out 4 (`4_standing` restored green) | `0` | `3s` | `1 passed; 0 failed; 0 ignored` |
| `12:11:13` | Take-out 5 (`5_link2` red) | `101` | `6s` | `0 passed; 1 failed; 0 ignored` |
| `12:11:19` | Take-out 5 (`5_link2` restored green) | `0` | `5s` | `1 passed; 0 failed; 0 ignored` |
| `12:11:24` | Take-out 6 (`6_link3` red) | `101` | `6s` | `0 passed; 1 failed; 0 ignored` |
| `12:11:30` | Take-out 6 (`6_link3` restored green) | `0` | `5s` | `1 passed; 0 failed; 0 ignored` |
| `12:12:11` | `shell_flat -- exact_volume_at_the_body_coordinates` (`reviewQ`) | `0` | `24s` | `1 passed; 0 failed; 0 ignored` (`14` filtered out) |
| `12:14:20` | `cargo build --release --offline -p solid-model` (`reviewQm`) | `0` | `21s` | Built `solid-model` + `solid-engine` at `3f06e538` |
| `12:16:33` | Item 3 probe (`probe_item3_before`, `reviewQm`) | `0` | `3s` | `36` rows |
| `12:16:36` | Item 3 probe (`probe_item3_trial`, `reviewQ`) | `0` | `3s` | `36` rows (`0` tri diffs, `0` share > 1, `0` out of step) |
| `12:18:52` | App modules + 25 source guards (`run_app_tests.sh`, `reviewQ`; `ps` count `1`) | `0` | `1027s` | `317 passed; 0 failed; 0 ignored` (`1375` filtered out) |
| `12:36:43` | App centre take-out (`app_centre` red, `reviewQ`; `ps` count `1`) | `101` | `10s` | `0 passed; 1 failed; 0 ignored` |
| `12:36:53` | App centre take-out (`app_centre` restored green, `reviewQ`) | `0` | `7s` | `1 passed; 0 failed; 0 ignored` |
| `12:37:28` | `cargo build --release --offline -p solid` (`reviewQ`) | `0` | `10s` | Built release `solid` at `2a079e64` |
| `12:38:04` | `cargo build --release --offline -p solid` (`reviewQm`) | `0` | `12s` | Built release `solid` at `3f06e538` |
| `12:38:51` | `make_win_parts` (`reviewQ` rlibs) | `0` | `1s` | Saved 3 `.solid` files |
| `12:38:52` | `run_win_item5.py` (6 hidden windows across both trees) | `0` | `6s` | 6/6 settled and ended cleanly via `solid-remote quit` |

## Probes not run

- Whole `solid-engine`, `solid-model`, and kernel suites, `tools/gate/volumes.sh`, and `tools/gate/demos.sh`: explicitly not owed by the brief (run on another machine).
- Separate `MeshEngine::mesh_only()` plain-route sweep in Item 3: `Plain_2.6` already exercised Link 4 (the plain triangle route) directly through `MeshEngine::new()` on all 9 placements and confirmed bit-for-bit identity between `before` and `trial`.
- A fourth hidden window for a distant shelled cube's tiny centre coordinate: Item 5 asked for three specific parts; the tiny-coordinate path in the app was directly exercised and take-out-verified in Item 4 (`app/src/fields/tests.rs`), and 3,852 centre coordinates were checked in `exact_volume_at_the_body_coordinates`.

## Tree status and running processes

- `git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ` (`2a079e64`): *(empty)*
- `git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm` (`3f06e538`): *(empty)*
- Running processes: confirmed via `ps -Ao pid,command` that none of the six hidden-window PIDs (`99133`, `99151`, `99157`, `99164`, `99179`, `99185`) and no command, probe, or background task started by this review is still running.
