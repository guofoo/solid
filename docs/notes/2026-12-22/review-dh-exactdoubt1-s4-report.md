# Review DH: stage 4 of `exactdoubt1` (`02adaa7d`) with `centretiny1` (`881d6c4a`) on the trial `687e9a31` against `b73d5d58`. The reviewer's report (agy), 2026-12-22

Saved by the architect at 06:51, verbatim from its `report.md` (a fresh agy reviewer, 04:42 to 06:49,
7,656 s; its last message is the same text). Its probes and tables stay in the session's folder
`agy/review-dh/`. The brief is `review-dh-exactdoubt1-s4-brief.md`.

---

Not clean

No loss of work and no wrong part or number were found across any probe, test, or hidden window (0/177 exact volume misses, 0 shares over 1, 0 area moves, 0 centre misses on the trial; 151/151 app module tests pass; all hidden windows match the law). The verdict is **Not clean** solely on **Finding 1** below, which triggers the brief's explicit item-4 finding rule ("A body up to 1 m, within its own diagonal of the origin, that writes fewer digits on the trial than on the before is a finding"). Separately, one app source guard (`tests::seam::every_bounded_writer_has_a_digit_table`) fails on the trial, but that failure comes from round 4 of `shellwalls1` (`fc361e7e`, already on `b73d5d58`, N-666 finding 3) and not from `02adaa7d` or `881d6c4a`.

## Findings

### Finding 1 (Item 4 — cost on a body up to 1 m within its own diagonal)

Two real exact single-Extrude bodies of size `1000 × 1000 × 1000 mm` (1 m, diagonal `1732.05 mm`), standing within their own diagonal of the origin, drop from three decimals (`step = 0.001`) on `before` (`b73d5d58`) to two decimals (`step = 0.01`) on `trial` (`687e9a31`), because `4ε × reach × area` exceeds `0.0005 mm³` when dense vertical fin faces give ~`5–7 × 10⁸ mm²` of surface area (whereas `before`'s `summed()` weighted only faces with `|n_z| > 0` and kept `step = 0.001`). Under factor 2 (`2ε × reach × area`), both would stay at `step = 0.001`.

- **Recipe 1 (`near1m_comb_k350_corner`)**: Single `Solid::Extrude` on `Plane::Xz` (`height = 1000`, `both = true`) of a 350-tooth comb polygon (`1000 × 1000 mm`, base `10 mm`, tooth pitch `1000/699 mm`, `1402` flat faces, `area = 6.960 × 10⁸ mm²`), centred in XZ at `[500, 0]` so `x ∈ [0, 1000], y ∈ [-500, 500], z ∈ [-500, 500]`, `reach = 1000.0 mm <= diag 1732.05 mm`.
  - Exact reference (`Fraction` shoelace on stored vertices): `505708154.5064378569 mm³`
  - Before (`b73d5d58`): `505708154.506 mm³` (`vol_err = 9.950e-6`, `step = 0.001`, raw miss `0.000000000`)
  - Trial (`687e9a31`): `505708154.51 mm³` (`vol_err = 6.182e-4`, `step = 0.01`)
- **Recipe 2 (`near1m_comb_k250_diag`)**: Same single `Solid::Extrude` on `Plane::Xz` with 250 teeth (`1002` flat faces, `area = 4.980 × 10⁸ mm²`), centred at `[1000, 0]` so `x ∈ [500, 1500]`, `reach = 1500.0 mm <= diag 1732.05 mm`.
  - Exact reference (`Fraction` shoelace on stored vertices): `505991983.9679356726 mm³`
  - Before (`b73d5d58`): `505991983.968 mm³` (`vol_err = 9.950e-6`, `step = 0.001`)
  - Trial (`687e9a31`): `505991983.97 mm³` (`vol_err = 6.635e-4`, `step = 0.01`)

All ordinary 6–10 face bodies up to 1 m within their diagonal keep all three decimals (`step = 0.001`).

### Pre-existing failure on the base (not this branch's)

- `tests::seam::every_bounded_writer_has_a_digit_table` fails on `trial` (`687e9a31`) because `app/src/mass_properties/about/walls.rs` (`a_shell_placed_far_and_turned_is_written_within_its_step_where_it_stands`, added in round 4 `fc361e7e`) calls `.shown(`. That is round 4's N-666 finding 3, already present on `b73d5d58`.

---

## 1. The law as built is the law as ruled

Diff `b73d5d58..687e9a31` touches seven code files: `crates/engine/src/digits.rs`, `crates/engine/src/finish_spread.rs`, `crates/engine/src/shell/direct/mod.rs`, `crates/engine/tests/crossing_bores.rs`, `crates/engine/tests/shell_flat/places.rs`, `crates/engine/tests/shell_flat/places/exact_volume.rs` (new), and `app/src/fields/tests.rs`. Nothing under `vendor/` or `app/src/fields.rs` changed.

- **Stage 4 (`02adaa7d`, against N-657 and `exactdoubt1-stage4-message.md`)**:
  - `crates/engine/src/finish_spread.rs` defines `pub(crate) fn rounding(reach: f64, span: f64) -> f64 { 4. * f64::EPSILON * (reach + span) }` beside `rounding_at`, makes `reach_and_size` `pub(crate)`, and documents both callers, the measured least factor of 1.83 spacings, and the 30.01% worst share (3.3× margin).
  - `crates/engine/src/digits.rs` removes `EXACT_ROUNDING` and `Mesh::summed()`. `Mesh::volume_error` computes `(reach, size) = finish_spread::reach_and_size(lo, hi)` from `self.bounds()` (double-precision `exact_bounds.unwrap_or(facet_bounds)`), sets `distance = finish_spread::rounding(reach, 0.) + self.fitted.standing`, and returns `EXACT_VOLUME_ERROR * self.integrated_area() * size + self.fitted.volume + distance * self.area.abs()`. `area_error`, `centre_error`, and `shown_centre` are untouched.
- **Shell refusal edge (`resolved`)**:
  - Before (`b73d5d58`, `crates/engine/src/shell/direct/mod.rs:61-74`): `rounding(stock)` computed `reach = [bounds.min, bounds.max].iter().flat_map(|p| [p.x, p.y, p.z]).fold(0., |a: f64, c| a.max(c.abs()))` and returned `4. * f64::EPSILON * (reach + bounds.size().length())`; `resolved` checked `t > 1e2 * rounding(stock)`.
  - Trial (`687e9a31`, `crates/engine/src/shell/direct/mod.rs:60-67`): `resolved` computes the exact same `reach` from `stock.bounding_box()` and checks `t > 1e2 * crate::finish_spread::rounding(reach, bounds.size().length())`, where `rounding(reach, span)` evaluates `4. * f64::EPSILON * (reach + span)`. Every floating-point operand and operation order is identical, so `resolved` answers bit-for-bit identically on both trees.
- **`centretiny1` (`881d6c4a`, against N-665 and `centretiny1-message.md`)**:
  - `crates/engine/src/digits.rs`: `rounded_within(value, error)` keeps `(value / step).round() * step` for `step > 1e-3`, rounds values with `value.abs() < 0.0005 && step > 0.` to `step.max(1e-6)` using an integer scale `(1. / step.max(1e-6)).round()` so decimal values like `0.00049` do not drift by 1 ULP, leaves zero-doubt values untouched, and normalizes `-0.0` to `0.0`.
  - `Bounded::readable(self, axis_span)`: keeps `doubt_step(self.error) < span` for `Some(span)` and rejects non-finite errors/values; for `None` (positive measures), checks `self.value >= 0.0005 && value >= 0.0005` so rounding `0.00049 ± 0.00003` up to `0.0005` cannot promote an unavailable length/area/volume into a readable one.

---

## 2. The take-outs

Each take-out was applied alone on `trialA` (`687e9a31`), run red, then restored (`git status --short` empty) and re-run green.

1. **Reach term removed** (`digits.rs:308`: `let distance = self.fitted.standing;`):
   - **Red**: both `crossing_bores::flat_stock_is_written_to_the_step_at_its_reach` and `shell_flat::places::exact_volume::exact_volume_at_the_body_coordinates` failed.
     - Plate panic line (`crates/engine/tests/crossing_bores.rs:87:9`): `assertion `left == right` failed: [8765.4321, 0.3211, 7532.1854]` (`left: 0.001`, `right: 0.01`).
     - Table panic line (`crates/engine/tests/shell_flat/places/exact_volume.rs:257:5`): `239 of 3852 written centre coordinates failed` (note: on `687e9a31` the `centretiny1` centre assertion precedes the volume assertion at line 264, so removing the reach term empties the centre doubt on unmoved flat bodies and trips 239 of 3,852 coordinates first, whereas on `02adaa7d` alone it panicked with `858 of 860 exact volumes failed`).
   - **Restored & green**: both passed (`1 passed` + `1 passed`).

2. **Factor 4 made 1** (`finish_spread.rs:25`: `1. * f64::EPSILON * (reach + span)`):
   - **Red**: both tests failed.
     - Plate panic line (`crates/engine/tests/crossing_bores.rs:87:9`): `assertion `left == right` failed: [8765.4321, 0.3211, 7532.1854]` (`left: 0.001`, `right: 0.01`).
     - Table panic line (`crates/engine/tests/shell_flat/places/exact_volume.rs:264:5`): `1282 of 1284 exact volumes failed`.
   - **Does the table actually hold factor > 1 (not just the hardcoded formula)?** Parsed all 1,282 failing lines from `takeout2_factor1.log`:
     - **1 row genuinely failed the raw error check (`|raw - ref| > reading.error`)**: `[99999.0, 99999.0, 999.99] wall 0.05 mask 57` (`|9999797.506356249 - 9999797.501025002| = 0.00533125 > err = 0.00444098`, share `120.05%` — matching the engineer's `1.83` ULP factor since `f64::EPSILON * 49999.5` is `1.525 × ulp(49999.5)`, and `1.83 / 1.525 = 1.20`).
     - **0 rows failed the written-step check (`|written - ref| <= step`)** and **0 centre coordinates failed**.
     - The remaining failures were pinned by the test's own `4. * reach` formula: 659 failed `step == shown_step(allowance)` and 623 failed only `distance_ok` at the `0.001` floor (the 2 passing rows are `pierced plate` and `tube`, where `curved_area > 0` skips `distance_ok` and `1e-11 * curved_area * diagonal` dominates the step).
     - Thus the table holds factor > 1 on raw error (1 row) and pins factor 4 via its explicit allowance/step check, while written-volume error alone stays green at factor 1.
   - **Restored & green**: both passed (`1 passed` + `1 passed`).

3. **Round 4's term (`fitted.standing`) removed** (`digits.rs:308`: `let distance = crate::finish_spread::rounding(reach, 0.);`):
   - **Red**:
     - Across all 15 tests of `solid-engine --test shell_flat`: 14 passed, 1 failed — `places::exact_volume::exact_volume_at_the_body_coordinates` panicked at `crates/engine/tests/shell_flat/places/exact_volume.rs:264:5`: `104 of 1284 exact volumes failed` (all 104 translated rows failed `distance_ok` alone; 0 raw, written, or step misses).
     - Across `solid-model --test shell_documents -- moves`: `moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land` panicked at `crates/model/tests/shell_documents/moves.rs:141:5`: `30 of 400 rows:` (first row: `Shell 0.05 open 2 scale 10 placed out and mirrored back at 45848969577.067345 (exact): volume written 7677.776 vs 7677.599999999999 step 0.001` — genuine written volume and centre misses on exact bodies moved far out and mirrored back).
   - **Restored & green**: both `exact_volume_at_the_body_coordinates` and `shell_documents::moves` passed.

4. **Centre's repair removed** (`digits.rs` `rounded_within` and `Bounded::readable` restored to `02adaa7d`):
   - **Red**: 2 of 3 `digits::tests` unit tests and `exact_volume_at_the_body_coordinates` failed.
     - Unit panic 1 (`crates/engine/src/digits.rs:491:17`): `assertion `left == right` failed: -0.00049 ± 0.0002` (`left: 13781030712424406104`, `right: 0`).
     - Unit panic 2 (`crates/engine/src/digits.rs:506:9`): `assertion `left == right` failed` (`left: Some(0.00049)`, `right: Some(0.0005)`).
     - Table panic (`crates/engine/tests/shell_flat/places/exact_volume.rs:257:5`): `129 of 3852 written centre coordinates failed` (exact match to the engineer's count).
   - **Restored & green**: `digits::tests` 3/3 passed and `exact_volume_at_the_body_coordinates` passed.
   - *(App test take-out is in Item 6 below.)*

---

## 3. One step to the side

Built a standalone 4-thread probe (`probe2.rs` in the review folder, linked directly against `libsolid_engine.rlib` of `runR1` and `trialA`, every build via `MeshEngine::build_within(..., 120s)`) with **179 rows** across all requested families, plus an initial `probe.rs` run (201 rows on `trialA`) that also explored single-polygon 4,094–4,098-face combs, 1,024-hole grids, 90°-arc sweeps, and 1 mm bodies at 10–100 km.

**References**: computed independently in Python (`score_probe2.py`) using exact rational arithmetic (`fractions.Fraction` closed forms and exact rational shoelace integrals over the exact stored `f64` polygon vertices) for all flat/polygonal/frame/plate/turned/mirrored bodies, and 60-digit `decimal.Decimal` (with 60-digit π) for all curved bodies (holes, revolves, fillets, cylinders, circular lofts).

Of the 179 rows in `probe2`, **177 built exact on both trees** and 2 (`holes_16x16_big_far1m` and `pat32_126gon_far1m`) fell to triangles on the f32 triangle check on both trees.

### Summary on both trees (177 exact rows)

| Tree | Written volume misses (`\|written - ref\| > step`) | Raw volume misses (`share > 1`) | Centre misses (`\|written - ref\| > last_unit`) | Largest volume share |
|---|---:|---:|---:|---:|
| Before (`b73d5d58`) | 30 | 43 | 7 | >10,000× |
| Trial (`687e9a31`) | **0** | **0** | **0** | **17.11%** |

**Largest share on trial**: **17.11%** on `smallest_frame_5200_origin` (5.2 m hollow square frame, wall 0.05 mm, centred at origin: raw miss `8.547e-5` of allowance `4.995e-4 mm³`, written `5407948` for exact `5407948`, step `0.001`). No share exceeded 1.

### Results by side-step family (Trial `687e9a31`)

- **Many faces (up to 4,096+ exact faces, near & far)** — 22 exact rows (0 misses):
  - `pat32_126gon_near` / `far100k` / `thin_far100k` (**4,096 exact faces**): max share **0.34%** (`pat32_126gon_far100k`, `401957.222`, step `0.001`); `thin_far100k` (`h = 0.05`): `0.00%`, `1256116.32 -> 1256116.3` (step `0.01 -> 0.1`).
  - `pat32_comb31_near` / `far100k` / `far1m` / `thin_far100k` / `thin_far1m` (**4,032 exact faces**): max share **0.06%** (`pat32_comb31_far1m`, `592000`, step `0.001 -> 0.01`).
  - `near700mm_pat32_comb40_corner` (**5,184 exact faces**): `0.01%`, step `0.01`, `159890632.91` for `159890632.9114`.
  - `comb_k50_near` (202f), `comb_k250_near` / `far100k` / `far1m` (1,002f): max share **0.64%**.
  - `holes_8x8_near` / `far100k` (70f), `holes_16x16_near` / `far10k` / `big_far100k` (262f): max share **3.15%** (`holes_8x8_near`).
  - High-cancellation 32-copy patterns: `pat32_frame50m_t005` (320f, share **0.11%**) and `pat32_slab99999_mask57` (32 copies of the engineer's worst slab, 256f, share **4.62%**, step `10 -> 100`, `319993520 -> 319993500` for `319993520.033`).
- **Curved bodies far out** — 27 exact rows (0 misses):
  - `Revolve` (`360°`, `90°`, `270°` placed at `1e4`–`1e6` mm) and `RevolveAbout` (sketched at `1e4`–`1e6` mm, no Place): all exact, max share `< 1%`.
  - `Fillet` (sketched at `1e4`, `1e5`; placed at `1e5`, `1e6`; `1000 × 1000 × 1` filleted plate at `1e5`): all exact, 0 misses (`fillet_sketched_1e6` is approximate on both trees via triangle check).
  - `Hole` (through at `1e4`, `1e5`, `1e6`; blind at `1e5`): all exact, 0 misses.
  - `Sweep` (straight-line path at `0`, `1e5`, `1e6`): all exact, 0 misses (90°-arc sweeps are approximate on both trees: "this sweep needs a straight path for an exact build").
  - `Loft` (square frustum at `0`, `1e5`, `1e6`; circular frustum at `0`, `1e5`): all exact, 0 misses (`loft_circ_1e6` approximate on both trees).
- **Bodies turned and mirrored** — 17 exact rows (0 misses):
  - Non-90° `Placed` (`[17°, 29°, 43°]` and `[37.5°, -23.25°, 61.125°]`) on box, thin shell (1 m, wall 0.1 mm), and cylinder out to `1e6` mm; `Mirror` alone (`keep = false/true` out to `1e6` mm); `Mirror(Placed)` and `Placed(Mirror)` combined; and out-and-back (`place_then_mirror_back_1e6`, `place_then_mirror_back_1e7`, `shell_turn_1e6_mirror_back`): all 17 exact, 0 volume or centre misses.
- **Band edges** — 10 exact rows (0 misses):
  - `1000 × 1000 × 1000 mm` cube sketched at `0.999×` and `1.001×` of the `0.001/0.01` (`reach = 93,731.17` vs `93,918.82`) and `0.01/0.1` (`reach = 937,311.67` vs `939,188.17`) jumps: step flips cleanly `0.001 -> 0.01` (`err 4.995e-4` vs `5.005e-4`) and `0.01 -> 0.1` (`err 4.995e-3` vs `5.005e-3`).
  - Centred square plate `L × L × 1 mm` at `0.999×` and `1.001×` of `0.001/0.01` (`L = 8249` vs `8265`), `0.01/0.1` (`L = 17771` vs `17807`), `0.1/1` (`L = 38287` vs `38364`): every transition flips cleanly on the exact boundary.
- **Small bodies far out** — 5 exact rows at `1 km` (`10⁶ mm`, 0 misses):
  - `1 mm` cube sketched (`small_cube1_sketched_1km`), `1 mm` cube placed (`small_cube1_placed_1km`), `1 × 1 × 0.1 mm` plate sketched, `1 mm` cylinder placed, `1 mm` shell wall `0.05 mm` placed: all exact at `1 km`, step `0.001`, 0 misses, max share `< 0.01%`. (At `10 km` and `100 km`, and turned at `1 km`, 1 mm bodies fall to triangles on both trees via the f32 surface check.)

---

## 4. The cost

- **Bodies up to 1 m within their own diagonal of the origin**:
  - **Finding 1** (detailed above): two high-surface-area 1 m × 1 m × 1 m single-Extrude combs (`near1m_comb_k350_corner`, `reach = 1000 <= diag 1732.1`, and `near1m_comb_k250_diag`, `reach = 1500 <= diag 1732.1`) drop from `step = 0.001` on `before` to `step = 0.01` on `trial` (`505708154.506 -> 505708154.51` and `505991983.968 -> 505991983.97`).
  - All 7 ordinary 6–10 face bodies up to 1 m (`near1m_cube_*`, `near1m_plate_*`, `near1m_frame_*`, at origin, corner, and `0.98×` diagonal) and `near1m_comb_k200_origin` keep `step = 0.001` identically on both trees.
- **Smallest near body that loses a digit** (engineer's: 8 m):
  - High-surface-area finned Extrude: **1.0 m** (`near1m_comb_k350_corner`, `1000 × 1000 × 1000 mm`, corner at origin, `reach = 1000 mm`).
  - Simple 10-face hollow square frame (wall `0.05 mm`, open ±Z so `n_z = 0` on walls):
    - Within diagonal (`shift = w`, `reach = 1.5 w <= 1.732 w`): **3.7 m** (`smallest_frame_3700_diag`, `step 0.001 -> 0.01`; `3.6 m` stays `0.001`).
    - Corner at origin (`reach = w`): **4.13 m** (`smallest_frame_4130_corner`, `step 0.001 -> 0.01`; `4.128 m` stays `0.001`).
    - Centred at origin (`reach = w/2`): **5.205 m** (`smallest_frame_5205_origin`, `step 0.001 -> 0.01`; `5.200 m` stays `0.001`).
  - Simple 6-face flat plate (`L × L × 1 mm` in XY):
    - Corner at origin: **6.56 m** (`smallest_plate_6560_corner`, `step 0.001 -> 0.01`; `6.55 m` stays `0.001`).
    - Centred at origin: **8.26 m** (`smallest_plate_8260_origin`, `step 0.001 -> 0.01`; `8.255 m` stays `0.001`).
- **Three parts a person might draw** (volume and area as the window writes them):

| Part | Before (`b73d5d58`) volume (step) | Trial (`687e9a31`) volume (step) | Area (both) |
|---|---|---|---|
| Plate 2 m × 1 m × 10 mm (centred) | `20000000` (`0.001`) | `20000000` (`0.001`) | `4060000` |
| Plate 2 m × 1 m × 1 mm (centred) | `2000000` (`0.001`) | `2000000` (`0.001`) | `4006000` |
| Beam 5 m × 100 × 100 mm (centred) | `50000000` (`0.001`) | `50000000` (`0.001`) | `2020000` |
| Beam 5 m × 200 × 200 mm (centred) | `200000000` (`0.001`) | `200000000` (`0.001`) | `4080000` |
| Frame 20 m × 20 m × 1 m, wall 100 mm | `7960000000` (`0.001`) | `7960000000` (`0.01`) | `175120000` |
| Frame 20 m × 20 m × 20 m, wall 100 mm | `159200000000` (`0.01`) | `159200000000` (`0.1`) | `3199920000` |
| Frame 20 m × 20 m × 20 m, wall 1 mm | `1599920000.001` (`0.001`, wrong) | `1599920000` (`0.1`, right) | `3199999990` |
| Frame 20 m × 20 m × 20 m, wall 0.05 mm | `79999799.999` (`0.001`, wrong) | `79999800` (`0.1`, right) | `3200000000` |

---

## 5. The centre and the area

- **Area**: **0 moves** across all 177 exact rows (`raw_area`, `area_err`, and written `area_text` are identical on `before` and `trial`).
- **Centre across all 177 exact rows (531 coordinates)**: `before` had **7 centre misses** (on `tiny_frame50m_t005`, e.g., `0.000202` for `0.0002`, `0.000403` for `0.0004`, `-0.000002` for `0`, `-0.000497` for `-0.0005`); `trial` had **0 centre misses**.
- **Small non-zero true centre coordinates** (`±0.0002`, `±0.0004`, `±0.00049`, `±0.0005`, `±0.0006` via sketch offset on X, across 60 real exact bodies: 100 mm cube at `y = 0`, `1e6`, `1e7`; 50 m frame wall `0.25` and `0.05` at `y = 0`; 10 m frame wall `0.1` at `y = 1e6`):
  - Every single one of the 180 coordinates on `trial` is within 1 unit of its last written decimal of the exact reference:
    - `cube100` (`y = 0, 1e6, 1e7`; `cdx = 9.2e-13` to `1.9e-7`): writes exact `±0.0002`, `±0.0004`, `±0.00049`, `±0.001` (for `±0.0005` and `±0.0006`). Note one boundary shift: for `-0.0005`, the kernel returns `-4.9999999998376e-4` (1.6e-14 shy of `-0.0005`), so `before` wrote `"-0.0005"` while `trial` rounds to `1e-6` (`-0.0005`) and writes `"-0.001"`, matching `"+0.0005"` (`"0.001"` on both).
    - `frame50m_t025` (`cdx = 3.08e-5`, `doubt_step = 0.0001`): writes `±0.0002`, `±0.0004`, **`±0.001`** (for `±0.00049`!), `±0.001` (for `±0.0005` and `±0.0006`) — all within 1 unit of last written decimal.
    - `frame50m_t005` (`cdx = 1.54e-4`, `doubt_step = 0.001`): writes `0` for `±0.0002`, `±0.0004`, `±0.00049`, and `-0.0005` (raw `-0.00049721`), `0.001` for `+0.0005` (raw `+0.00050159`), and `±0.001` for `±0.0006` — all within 1 unit of last written decimal (fixing all 7 `before` misses).
    - `far_frame10m` at `y = 1e6` (`cdx = 6.18e-4`, `doubt_step = 0.01`): writes `0` for all ten offsets — all within 1 unit (`1`).
- **`0.00049` with a doubt of `0.00003`**:
  - Direct check (`Bounded { value: 0.00049, error: 0.00003 }`) and real body (`tiny_frame50m_t025_p0_00049`, `raw = +0.00048997 ± 3.08e-5`): `doubt_step(0.00003) = 0.0001`, so `rounded_within` rounds `0.00049` to `0.0005`. Then `show_number(0.0005)` sees `below_half_thousandth(0.0005)` is false and formats with `{:.3}` to **`"0.001"`** (and `"-0.001"` for `-0.00049`).
  - **Is it true?** Yes under the window's "within one unit of its last written decimal" rule: the last written decimal is `0.001`, and `|0.001 - 0.00049| = 0.00051 <= 0.001` (even at the far end `0.00046`, `0.00054 <= 0.001`; even for `0.00045 ± 0.00003`, `0.00058 <= 0.001`). It does double-round across the `0.0005` three-decimal cutoff (`0.00049 -> 0.0005 -> 0.001`, an offset of `0.00051` despite the `0.00003` doubt — the same coarse jump `0.0005` itself already makes under the three-decimal writer). For positive measures (`axis_span = None`), `Bounded::readable` still returns `None` (`UNAVAILABLE`).

---

## 6. The app

- **Modules (`fields::`, `measurement::`, `export::`, `mass_properties::`)**: **151 passed; 0 failed** on `trialA`, including the engineer's new `fields::tests::tiny_centre_coordinates_are_written_to_their_doubt`.
- **Take-out of centre repair under `fields::tests::tiny_centre_coordinates_are_written_to_their_doubt`**:
  - **Red**: panicked at `app/src/fields/tests.rs:9:5`: `assertion `left == right` failed` (`left: Some("-0.000002")`, `right: Some("0")`).
  - **Restored & green**: `1 passed; 0 failed`.
- **25 source guard filters (`notes/app-source-guards.txt`)**: **135 passed; 1 failed** — the sole failure is `tests::seam::every_bounded_writer_has_a_digit_table` (`app/src/tests/seam.rs:428:5`) on round 4's `app/src/mass_properties/about/walls.rs` (known N-666 finding 3, already on `b73d5d58`, not introduced by `02adaa7d` or `881d6c4a`).
- **Four required guards verified unchanged and passing**:
  - `app/src/measurement/tests.rs:772` (`first_measure_pick_does_not_report_zero_length`) — stands as-is, passed.
  - `app/src/mass_properties/about/digits.rs:345` (`tiny_edge_and_total`) — stands as-is, passed.
  - `app/src/mass_properties.rs:748` (`the_volume_the_window_writes_is_true_to_its_last_digit`) — stands as-is, passed.
  - `crates/engine/tests/crossing_bores.rs:49` (`bores_crossing_square_are_within_their_bound`) — stands as-is, passed.
- **Hidden windows on both trees** (all started hidden with `MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, read whole via `ui json=1`, stopped via `solid-remote <pid> quit`, confirmed gone):

| Part | Tree | Size & Volume readout | Area & Centre readout |
|---|---|---|---|
| Ordinary (`123.456 × 78.912 × 45.678 mm` box at origin) | Before | `123.456 x 78.912 x 45.678 mm, volume 445002.379 mm3` | `area 37971.851 mm2, centre (0, 0, 0)` |
| Ordinary (`123.456 × 78.912 × 45.678 mm` box at origin) | Trial | `123.456 x 78.912 x 45.678 mm, volume 445002.379 mm3` | `area 37971.851 mm2, centre (0, 0, 0)` |
| Plate ≥ 20 m (`34567.8987 × 0.3211 × 30432.1689 mm` at origin) | Before | `34567.899 x 0.321 x 30432.169 mm, volume 337789535.907 mm3` | `area 2103994010 mm2, centre (0, 0, 0)` |
| Plate ≥ 20 m (`34567.8987 × 0.3211 × 30432.1689 mm` at origin) | Trial | `34567.899 x 0.321 x 30432.169 mm, volume 337789535.9 mm3` | `area 2103994010 mm2, centre (0, 0, 0)` |
| Far 50 m cube open ±Z (`wall 0.05 mm`, standing at `Z = 100 m`) | Before | `50000 x 50000 x 50000 mm, volume 499999499.975 mm3` | `area 20000000000 mm2, centre (0, -0.000002, 100000)` |
| Far 50 m cube open ±Z (`wall 0.05 mm`, standing at `Z = 100 m`) | Trial | `50000 x 50000 x 50000 mm, volume 499999500 mm3` | `area 20000000000 mm2, centre (0, 0, 100000)` |
| Far 50 m cube open ±X, ±Y (`wall 0.05 mm`, standing at `Z = 100 m`) | Before / Trial | `50000 x 50000 x 50000 mm, volume 250000000 mm3` (both) | `area 10000020000 mm2, centre (0, 0, 100000)` (both) |

---

## 7. Figures elsewhere

Collected all 43 unique old written figures that changed between `before` and `trial` across our side rows and hidden windows (32 distinctive volume/noise figures + 11 generic small tolerances such as `0.001`, `0.000001`, `0.0002`, `0.0004`, `-0.0005`) and ran `git grep --threads=4 -n -F -f review_terms.txt -- app/ demos/ crates/ tools/ README.md CHANGELOG.md` (461 total lines; saved in `review_hits.txt`).

Filtering to the 32 distinctive figures yielded **3 hits** across the whole repository:
- `CHANGELOG.md:3967` (`337789535.907`): historical changelog entry (same as engineer's `hits4.tsv` line 3864).
- `app/src/fields/tests.rs:7` (`-0.000002`): the new `centretiny1` unit test itself.
- `crates/model/tests/chamferend/cells.txt:17` (`-0.000002`): an unrelated recorded fillet delta (already in `hits4.tsv`).

No stale test assertion, demo pin, or README figure exists anywhere in the repository.

---

## 8. The changelog

Exact bodies now count coordinate rounding at the largest coordinate of their bounding box in their volume and centre precision, so large or distant parts no longer show false trailing decimals while ordinary parts keep all three decimals (for example, a 50 m thin-walled open cube standing 100 m out now reads `499999500 mm³` and centre `(0, 0, 100000)` instead of `499999499.975 mm³` and `(0, -0.000002, 100000)`). Centre coordinates below 0.0005 mm are also rounded to what their uncertainty supports rather than written to six decimals, so a zero coordinate is written `0` instead of tiny floating-point noise.

---

## Runs

All cargo commands ran serially in the foreground with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`. Every app test run was preceded by its own `ps` count check (each returned `1`). Counts are `passed / failed / ignored`.

| Start (2026-12-22 PST) | Run | Exit | Seconds | Result |
|---|---|---:|---:|---|
| 04:46:07 | `cargo test -p solid-engine --lib digits::tests` (trial) | 0 | 21 | `3 / 0 / 0` |
| 04:46:58 | `crossing_bores` + `exact_volume_at_the_body_coordinates` (trial baseline) | 0 | 48 | `2 / 0 / 0`, `1 / 0 / 0` (1,284 rows) |
| 04:48:44 | Take-out 1 (reach removed): `crossing_bores` + `exact_volume` | 101 | 38 | `0 / 1 / 0`, `0 / 1 / 0` (239/3,852 coords) |
| 04:50:02 | Restore 1: `crossing_bores` + `exact_volume` | 0 | 38 | `1 / 0 / 0`, `1 / 0 / 0` |
| 04:51:18 | Take-out 2 (factor 4 → 1): `crossing_bores` + `exact_volume` | 101 | 40 | `0 / 1 / 0`, `0 / 1 / 0` (1,282/1,284 rows; 1 raw miss) |
| 04:52:34 | Restore 2: `crossing_bores` + `exact_volume` | 0 | 37 | `1 / 0 / 0`, `1 / 0 / 0` |
| 04:53:42 | Take-out 3 (`fitted.standing` removed): `solid-engine --test shell_flat` | 101 | 1104 | `14 / 1 / 0` (`exact_volume`, 104/1,284 rows) |
| 05:13:10 | Take-out 3 (`fitted.standing` removed): `solid-model --test shell_documents -- moves` | 101 | 175 | `0 / 1 / 0` (30/400 rows) |
| 05:16:47 | Restore 3: `exact_volume` | 0 | 48 | `1 / 0 / 0` |
| 05:17:35 | Restore 3: `shell_documents -- moves` | 0 | 122 | `1 / 0 / 0` |
| 05:20:01 | Take-out 4 (centre repair removed): `digits::tests` + `exact_volume` | 101 | 36 | `1 / 2 / 0`, `0 / 1 / 0` (129/3,852 coords) |
| 05:21:03 | Restore 4: `digits::tests` + `exact_volume` | 0 | 44 | `3 / 0 / 0`, `1 / 0 / 0` |
| 05:23:58 | `cargo build -p solid-engine` (trial) | 0 | 1 | built `libsolid_engine.rlib` |
| 05:24:22 | `cargo build -p solid-engine` (before `runR1`) | 0 | 23 | built `libsolid_engine.rlib` |
| 05:28:39 | `probe_trial` (201 rows + direct `Bounded` checks, 4 threads) | 0 | 958 | 164 exact, 37 approx (12 timed out at 120 s CPU) |
| 05:48:25 | `probe2_trial` (179 rows, 4 threads) | 0 | 152 | 177 exact, 2 approx, 0 err |
| 05:50:57 | `probe2_before` (179 rows, 4 threads) | 0 | 170 | 177 exact, 2 approx, 0 err |
| 05:56:44 | App modules (`fields:: measurement:: export:: mass_properties::`) | 0 | 946 | `151 / 0 / 0` |
| 06:13:15 | App 25 source guards (`notes/app-source-guards.txt`) | 101 | 397 | `135 / 1 / 0` (pre-existing round 4 `walls.rs` guard) |
| 06:20:35 | Take-out 4 on app (`fields::tests::tiny_centre_coordinates_are_written_to_their_doubt`) | 101 | 12 | `0 / 1 / 0` |
| 06:21:36 | Restore 4 on app (`fields::tests::tiny_centre_coordinates_are_written_to_their_doubt`) | 0 | 9 | `1 / 0 / 0` |
| 06:22:19 | `cargo build -p solid` (trial) | 0 | 9 | built release `solid` |
| 06:22:54 | `cargo build -p solid` (before `runR1`) | 0 | 19 | built release `solid` |
| 06:38:31 | Hidden windows (`ordinary`, `plate20m`, `far_cube` × both trees) | 0 | 373 | 6 windows, all quit cleanly |
| 06:45:37 | Hidden windows (`far_cube_openz` × both trees) | 0 | 1 | 2 windows, all quit cleanly |
| 06:46:04 | `git grep` for 43 changed figures across repo | 0 | 1 | 461 lines (3 distinctive hits) |

## Probes not run

- Whole test suites of `solid-engine`, `solid-model`, `vendor/csg_brep`, `vendor/csg_brep_model`, `tools/gate/demos.sh`, and `tools/gate/volumes.sh` (not owed; run on another machine).
- Single-polygon 4,094–4,098-face combs and 1,024-hole (`32 × 32`) / 4,096-hole (`64 × 64`) `Solid::Holes` grids did not complete exact builds within the 120 s CPU budget (`probe_trial` timed out on all 12); the 4,096-face exact regime was covered instead by 32-copy `Solid::Pattern` builds of 4,032, 4,096, and 5,184 exact faces.
- Curved Sweep along a 90° arc and 1 mm bodies at 10–100 km (or turned at 1 km) fell to triangles on both trees, so exact volume scoring does not apply to them.
- Both worktrees (`trialA` at `687e9a31`, `runR1` at `b73d5d58`) have empty `git status --short` and no background processes remain.

