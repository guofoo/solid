# Review DE of `shellwalls1` round 4 (`fc361e7e`, trial `7085d662`): the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at 04:06, verbatim (a fresh agy reviewer, 03:03 to 04:02). Its "`main`" is
`a74094ab`, the `main` the trial was cut on, before round 3 of `shellwalls1` merged at 03:23. The
four saved documents of findings 1 and 2, its outputs for items 4 to 6 and its probes are in
`review-de-shellwalls1-evidence/`.

---

Not clean

Review DE: `shellwalls1` round 4 (`fc361e7e`) on trial `7085d662` (`main` at `a74094ab`). Started `Tue Dec 22 03:04:38 PST 2026`, ended `Tue Dec 22 03:59:27 PST 2026` (both from `date`).

Why it is not clean: four findings — two real saved documents write figures outside their stated step (up to 176 steps off) on both `MeshEngine::new()` and `MeshEngine::mesh_only()` because round 4 removed Pattern and Boolean-frame counting; an app source guard (`tests::seam::every_bounded_writer_has_a_digit_table`) fails on the trial; and large exact parts moved within 100 m of the origin (such as an 8×6×4 m L-shell moved 12.3 m, or a 4 m cube moved 100 mm) become coarser than on `main`. Everything in Review CW's findings 1 and 2 (G3, G1, and the moved-and-joined document) and the cells route's 12 km L repair hold.

## Findings, most serious first

**1. Removed `Solid::Pattern` counting lets a real document write a volume 176 steps outside its step (`7677.776` at step `0.001` for hand `7677.6`), on both `MeshEngine::new()` and `MeshEngine::mesh_only()`.**
- Document: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/out/pat_roundtrip_45848969577.solid.unchecked` (also `pat_roundtrip_10000000000.solid.unchecked`).
- Construction (zero `Solid::Placed`, zero `Solid::Mirror`): a 200 × 240 × 120 mm Box at the origin, shelled `0.05` mm with both Y ends open (hand volume `7677.6` mm³); `Linear Pattern` along X (`spacing = p`, `count = 2`); `Cut` with a 400 mm Box at the origin (removes the seed, leaving only the copy at `p`); whole-body `Linear Pattern` along X (`spacing = -p`, `count = 2`) bringing the copy back to the origin; `Intersect` with a 400 mm Box at the origin (keeps only the round-tripped copy at the origin, `200 × 240 × 120` mm).
- Cause: round 4 removed `FinishSpread::moved` from `Solid::Pattern` (`crates/engine/src/mesh_engine.rs:1084-1104`) on the assumption that a Pattern's union always spans its copies. Cutting the seed and bringing the copy back to the origin collapses the final bounding box to the origin, where `Mesh::standing()` sees `reach = 120` mm (`Ve = 1.0329e-4`, `step = 0.001`), while the copy's vertices were rounded at `p`.
- Measurements (identical on `new` and `mesh`, `exact = false`, `step = 0.001`, hand `7677.6`):
  - `p = 1e9`: raw `7677.597256`, written `7677.597` (**3 steps off**)
  - `p = 3e9`: raw `7677.610977`, written `7677.611` (**11 steps off**)
  - `p = 1e10`: raw `7677.556091`, written `7677.556` (**44 steps off**)
  - `p = 4.5848969577067345e10`: raw `7677.775635`, written `7677.776` (**176 steps off**)

**2. Removed Boolean-frame counting lets a real document write a volume 12 steps outside its step (`7677.48` at step `0.01`, and `7677.602` at step `0.001`, for hand `7677.6`), on both `MeshEngine::new()` and `MeshEngine::mesh_only()`.**
- Documents: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/out/bool_roundtrip_10000000000.solid.unchecked` and `bool_roundtrip_335000000.solid.unchecked`.
- Construction: a `0.2 × 0.2 × 0.2` mm Box (`cube`) placed at `[p, p, p]`; a `200 × 240 × 120` mm Box at the origin shelled `0.05` mm with both Y ends open (hand `7677.6` mm³); `Combine(Union, &[cube, shell])` with `cube` as stock; then `Combine(Cut, &[union, eraser])` with a `20 × 20 × 20` mm Box at `[p, p, p]` (or `4 × 4 × 4` mm at `3.35e8`) deleting `cube` and leaving only `shell` at the origin (`200 × 240 × 120` mm).
- Cause: `boolean_in_stock_frame` (`crates/engine/src/mesh_engine.rs:1121`) translates `shell` by `-origin` (`≈ -p`) into `cube`'s frame and back by `+origin`, rounding all `307,168` mm² of `shell`'s vertices at `-p` without recording `shell`'s move in `picks.spread`. Only `cube` and `eraser` (tiny areas) were passed to `Solid::Placed`. After the Cut removes `cube`, `Mesh::standing()` sees only the origin.
- Measurements (identical on `new` and `mesh`, `exact = false`, hand `7677.6`):
  - `p = 3.35e8` (4 mm eraser): raw `7677.601830`, `Ve = 1.096e-4`, written `7677.602` at `step = 0.001` (**2 steps off**)
  - `p = 3e9` (20 mm eraser): raw `7677.629279`, `Ve = 1.488e-3`, written `7677.63` at `step = 0.01` (**3 steps off**)
  - `p = 1e10` (20 mm eraser): raw `7677.482886`, `Ve = 4.719e-3`, written `7677.48` at `step = 0.01` (**12 steps off**)

**3. App source guard `tests::seam::every_bounded_writer_has_a_digit_table` fails on the trial.**
- Running the required app source guards (`common-rules.md`, since `app/` changed) gave **53 passed, 1 failed**.
- Panic at `app/src/tests/seam.rs:428:5`: `app/src/mass_properties/about/walls.rs a_shell_placed_far_and_turned_is_written_within_its_step_where_it_stands .shown(` appears twice in `sites` and is not in `expected`. Because `app/src/mass_properties/about/walls.rs` is included via `#[cfg(test)] mod walls;` without a path matching `test_source(file)` or an inner `#[cfg(test)]` block, the source guard scans it as production code (the earlier test in `walls.rs` avoided `.shown(` by reading formatted text through `read(...)`).

**4. Large exact bodies moved within 100 m of the origin are coarser on the trial than on `main`.**
- Small ordinary parts (80–240 mm) have **0** coarser figures within 100 m (see item 5). However, `moved_through` (`crates/engine/src/exact.rs:767`) adds `(√3/2·ε·reach + 4·ε·size) · area` to `volume_error` on any nonzero `Place`, and `4·ε·size·area` scales as `L³` independently of distance.
- Measured on both `main` (`a74094ab`) and trial (`7085d662`):
  - 8 × 6 × 4 m L-shell (`g = 100`, wall `0.057`, open `+z`) moved to `[12345.678, -2345.6, 777.7]` (**12.3 m** from origin, `MeshEngine::new()`, `exact = true`, hand `8207857.044724`): `main` writes **`8207857.04`** (step `0.01`, `Ve = 1.28e-3`, right); trial writes **`8207857.0`** (step `0.1`, `Ve = 5.62e-3`).
  - Plain `4000 × 4000 × 4000` mm exact Box moved just **100 mm** (`[100, 0, 0]`): `Ve = 3.2e-4` (step `0.001`) on `main` vs `1.27e-3` (step `0.01`) on trial; plain `2000 × 2000 × 2000` mm exact Box moved **100 m** (`[1e5, 0, 0]`): `Ve = 4.0e-5` (step `0.001`) on `main` vs `1.08e-3` (step `0.01`) on trial.

---

## Item 1: Replaying Review CW's two findings

Replayed Review CW's exact case lists (`g3.txt`, `g1.txt`) and combine document against Review CW's exact rational hand figures (`hand.py`, `analyze.py`), plus a check that no written centre coordinate has `shown_step < ulp(|centre|)`. Outputs in `out/g3.out`, `out/g3.an`, `out/g1.out`, `out/g1.an`, `out/combine.out`.

| Replay | Rows | Built OK | Refused | Bad | Coordinates finer than doubles |
|---|---:|---:|---:|---:|---:|
| Review CW G3 (`g3.txt`, edge of refusal) | 1152 | 924 | 228 | **0** | **0** |
| Review CW G1 (`g1.txt`, `in` + `after`) | 3584 | 3400 | 184 | **0** | **0** |

Combine document (200 × 240 × 120 Box, wall 0.05, both Y ends open, moved to `p` on every axis, unioned with a 1 mm Box 2 mm beside it at `[p + 10g + 2, p, p]`, both `new` and `mesh`, `exact = false`):

| Scale `g` | Place `p` | Hand V (mm³) | Trial written V (step) | Miss (steps) | Centre step |
|---:|---:|---:|---|---:|---:|
| 10 | `-334664010.61363024` | `7678.6` | `7678.6` (`0.1`) | 0.00 | `0.01` |
| 10 | `-334664010.6` | `7678.6` | `7678.6` (`0.1`) | 0.00 | `0.01` |
| 10 | `458489695.77067345` | `7678.6` | `7679` (`1`) | 0.40 | `0.01` |
| 10 | `33000000` | `7678.6` | `7678.6` (`0.01`) | 0.00 | `0.001` |
| 10 | `10000000` | `7678.6` | `7678.6` (`0.01`) | 0.00 | `0.001` |
| 1000 | `45848969577.067345` | `76799761` | `77000000` (`1000000`) | 0.20 | `100` |

Every row of G3, G1, and the combine document is now refused or inside its step (previously 55 rows bad in G3, 116 rows bad in G1 `after`, and `7678.602` at step `0.001` on the combine document).

## Item 2: Take-outs and the `shown_centre` floor

Each repair was taken out alone (verified `git status --short` empty before and restored immediately after; full logs in `out/takeout_*.log`).

| # | Repair taken out | Test run | Exit | Result / panic line |
|---|---|---|---:|---|
| 1 | Size read in doubles (`digits.rs:261`, `bounds()` reverted to `f32` `min`/`max`) | `shell_flat -- places::shells_at_the_edge_of_the_refusal_on_the_mesh_route_scale_1` (matched `scale_1`, `scale_1e3`, `scale_1e5`) | 101 | **RED** (1 passed, 2 failed). `panicked at crates/engine/tests/shell_flat/places.rs:488:5`: `11 rows: six open 3 wall 0.05 scale 1 ratio 0.98 place [574438727833.2274, 574438727833.2274, 574438727833.2274] after true: centre X written 574438727824.082 vs 574438727824.0847 step 0.001 (raw 574438727824.0817, error 0.00012755102037536657)` |
| 2 | Exact route's term (`exact.rs:386`, `mesh.fitted.standing = 0.`) | `shell_documents moves::bodies_put_elsewhere_are_written_within_their_step_where_they_land` | 101 | **RED** (16 of 400 rows). `panicked at crates/model/tests/shell_documents/moves.rs:141:5`: `Shell 0.05 open 3 scale 10 placed out and mirrored back at 45848969577.067345 (exact): volume written 6238.888 vs 6238.8 step 0.001 (raw 6238.8878173828125, error 0.00000011513761112182617)` |
| 3a | Mirror counting alone (`mesh_engine.rs:1081`, Mirror's `picks.spread.moved` removed) | `shell_documents moves::...` | 101 | **RED** (19 of 400 rows). `panicked at crates/model/tests/shell_documents/moves.rs:141:5`: `Shell 0.05 open 2 scale 10 mirrored out and back at 45848969577.067345 (exact): volume written 7677.776 vs 7677.599999999999 step 0.001 (raw 7677.775634765625, error 0.00010299484982069473)` |
| 3b | Placed + Mirror counting (`finish_spread.rs:80`, early return in `FinishSpread::moved`) | `shell_documents moves::...` | 101 | **RED** (38 of 400 rows). `panicked at crates/model/tests/shell_documents/moves.rs:141:5`: `Shell 0.05 open 2 scale 10 placed out and mirrored back at 45848969577.067345 (exact): volume written 7677.776 vs 7677.599999999999 step 0.001 (raw 7677.775634765625, error 0.00010299484982069473)` |
| 4a | Count at final place alone (`digits.rs:280`, mesh `standing() -> 0.`) | `shell_documents moves::...` | 0 | **GREEN** (overlapped by `FinishSpread::moved` and `placement_spread`, as engineer noted) |
| 4b | Count at final place alone (`digits.rs:280`, mesh `standing() -> 0.`) | `shell_flat places::flat_shells_at_every_scale_and_place_are_written_within_their_step` | 0 | **GREEN** (overlapped by `placement_spread`) |
| 4c | Final place + `FinishSpread::moved` together (keeping `placement_spread`) | `shell_documents moves::...` | 101 | **RED** (66 of 400 rows). `panicked at crates/model/tests/shell_documents/moves.rs:141:5`: `Shell 0.05 open 2 scale 10 moved and joined at -334664010.61363024 (exact): volume written 7678.602 vs 7678.599999999999 step 0.001 (raw 7678.60182991523, error 0.00010335923180734246)` |
| 4d | All mesh `rounding_at` -> `0.` | `shell_documents moves::...` | 101 | **RED** (82 of 400 rows). Same first failing row (`7678.602` vs `7678.6` step `0.001`) |
| 5 | Join's noise (`mesh_engine.rs:1192`, `1e-12 * abs_sum` -> `0.`) | `shell_documents moves::...` | 101 | **RED** (4 of 400 rows). `panicked at crates/model/tests/shell_documents/moves.rs:141:5`: `Shell 0.05 open 2 scale 10 patterned at 5500000000000 (exact): refused, The approximate result of this join could not be trusted: it holds 15,360 mm3, where this stock and tool allow 7,678 to 15,359 mm3` |
| 6 | Cells route's `occupied()` allowance (`cells.rs:23`, `slack = 0.`) | `shell_flat places::flat_shells_at_every_scale_and_place_are_written_within_their_step` | 101 | **RED** (35 rows). `panicked at crates/engine/tests/shell_flat/places.rs:424:5`: `L open 1 wall 0.057 scale 100 place [12345.678, -2345.6, 777.7]: volume written 8207840 vs 8207857.044740772 step 10 (raw 8207844.048774384, error 3.1115057703067674)` |
| 7 | App `world_centre` rounding (`app/src/mass_properties.rs:93`, `+ f64::EPSILON * ...` removed) | `solid -- a_shell_placed_far_and_turned_is_written_within_its_step_where_it_stands` (`app_test_count=0`) | 101 | **RED**. `panicked at app/src/mass_properties/about/walls.rs:561:5`: `placed 10000000000000 turned 0 forced false: centre X written 9999999999976.943 vs 9999999999976.943 step 0.001, doubles 0.001953125 apart` |
| 8 | `shown_centre` `.max(apart)` floor alone (`digits.rs:419`) | Custom engine row (`Solid::Extrude` square `2^21 × 2^21` at `x = 2^43`, height `100`, `MeshEngine::new()`) | 101 | **RED** (green with floor). `panicked at crates/engine/tests/zz_floor_tmp.rs:15:5`: `centre X written to 0.001 where doubles are 0.001953125 apart (Ce=0.000000059316416048874695)` |

**Is the floor in `shown_centre` (`digits.rs:418-419`: `error.max(rise).max(self.standing()).max(apart)`) dead code?**
- **`.max(self.standing())` is redundant** on every valid closed solid with `V > 0`: by orthogonal projection, `A ≥ 2V / min(dx, dy, dz)` and `size ≥ √3 · min(dx, dy, dz)`, so `A · size / V ≥ 2√3`, which implies `error = 2 · volume.error · size / V ≥ 4√3 · self.standing() ≈ 6.93 · self.standing() ≥ 6 · apart` whenever `self.standing() > 0` (i.e., every mesh body and every exact body with `Place`/`Mirror`).
- **`.max(apart)` is NOT dead code on the engine API:** a `Solid::Extrude` whose profile is a `2^21 × 2^21` mm square centred at `x = 2^43` (`8,796,093,022,208` mm), extruded `100` mm (`both = true`), passes `exact/recipe.rs` (which checks `supported_length` only on `height`) and passes `exact::acceptance` (because `2^43 ± 2^20` are exact `f32` values). It builds with `exact = true` and `fitted.standing = 0` (`Ve = 4.398`, `2·Ve·size/V = 5.93e-8`). With `.max(apart)`, `Ce = 0.001953125` (`step = 0.01 ≥ ulp(2^43)`); taking out `.max(apart)` alone turns our row red (`step = 0.001 < 0.001953125`). (Note: a `Document` limits sketches to `±1e8` mm, so a document cannot reach this without `Place`/`Mirror` or `set_position`, where `world_centre` applies.)

## Item 3: The cells-route fault (12 km L and side steps)

- First, note on `main` (`a74094ab`): `main` does not yet contain `shellwalls1` or `cells.rs`, so on `main` the L at `[12345.678, -2345.6, 777.7]` (`g = 1, 10, 100`, wall `0.057`, open `+z`) built through the older route and did not lose the 456 mm² strip (`out/near_main_full.out`). The strip loss was present in round 3 (`1806f58e`, reproduced by take-out #6 above: `L open 1 wall 0.057 scale 100` at `[12345.678, -2345.6, 777.7]`: volume `8207840` vs hand `8207857.044724`, area `287996120` vs `287996580.026`, losing 456 mm²).
- Note also the coordinate magnitude: `[12345.678, -2345.6, 777.7]` mm is 12.3 m (not 12 km), and on `MeshEngine::new()` at `g = 100` it builds as `exact = true` (which exposed finding 4 above).
- On the trial (`7085d662`), independent build + side-step sweep (`out/cells.out`, 1716 rows):
  - Stocks: `L` (80×60×40, arm 20), `L_sq` (40×40×40, arm 20 — exact square sides), `T` (80×60×40, stem 20), `U` (80×60×40, 20×20 notch), `Block` (20×24×12).
  - Scales `g ∈ {1, 10, 100}`, walls `t ∈ {0.050, 0.052, 0.055, 0.057, 0.059, 0.060}`, openings `n ∈ {1, 2}`.
  - Places: origin, `[12345.678, -2345.6, 777.7]`, `[-12345.678, 2345.6, -777.7]`, `[31415.926535, -27182.81828, 14142.13562]`, `[1234567.89, -987654.321, 555555.555]`, `[123456789.123, -87654321.456, 33333333.789]`, `[13.719, -7.311, 2.917]`, `[100000.123, 100000.456, 100000.789]`.
  - Both `mesh` and `new` engines on `12km`, `pi_km`, `1e6_nonmult`; `mesh` on all 8 places.
  - Result: **1716 / 1716 OK, 0 refused, 0 bad** against independent exact rational hand figures (`V`, `A`, `Cx`, `Cy`, `Cz`).

## Item 4: Code that was removed (Pattern and Boolean-frame counting)

Full probe outputs in `out/removed.out` (204 rows) plus follow-up probes `zz_de_quick.rs` and `zz_de_pat_attack.rs`.

| Construction tested (`g = 10`, `200×240×120` Shell `t = 0.05`, open 2 or 3, both `new` and `mesh`) | Distances `p` | Result vs hand figure |
|---|---|---|
| Linear Pattern of 2 copies (`pat_lin_2`) | `3.35e8`, `4.585e10`, `5.5e12` | OK (union box spans `p`, `FACET_ROUNDING·A·size` covers it) |
| Linear Pattern -> Cut away seed at origin (`pat_cut_seed`) | `3.35e8`, `4.585e10`, `5.5e12` | OK (`Mesh::standing()` at `p` covers remaining far copy) |
| Circular Pattern (`90°` and `30°` about `[p/2, 0, 0]`) -> Cut seed (`pat_circ*_cut_seed`) | `3.35e8`, `4.585e10`, `5.5e12` | OK (`Mesh::standing()` at landing spot covered actual miss) |
| Feature Pattern (Cut) with seed suppressed (`pat_feat_suppressed`) | `3.35e8`, `4.585e10`, `5.5e12` | OK (passes base through unchanged) |
| **Linear Pattern `+p` -> Cut seed -> whole-body Linear Pattern `-p` -> Intersect at origin** | `1e9`, `3e9`, `1e10`, `4.585e10` | **FAILS (Finding 1)**: writes `7677.597` (`1e9`, 3 steps), `7677.611` (`3e9`, 11 steps), `7677.556` (`1e10`, 44 steps), **`7677.776` (`4.585e10`, 176 steps)** at step `0.001` for hand `7677.6` |
| Combine Union of two bodies far apart (`union_far_cube_first`, `union_far_shell_first`) | `3.35e8`, `4.585e10`, `5.5e12` | OK while both bodies remain (union box spans `p`) |
| **Combine Union(`cube` at `[p,p,p]`, `shell` at 0) -> Cut(`eraser` at `[p,p,p]`)** | `3.35e8`, `3e9`, `1e10` | **FAILS (Finding 2)**: writes **`7677.602` at step `0.001`** (`3.35e8`, 2 steps), `7677.63` at step `0.01` (`3e9`, 3 steps), **`7677.48` at step `0.01`** (`1e10`, 12 steps) for hand `7677.6` |
| Cut with tool far from stock (`cut_far_tool`), stock far with origin tool (`cut_far_stock_origin_tool`), both far (`cut_far_both`) | `3.35e8`, `4.585e10`, `5.5e12` | OK |
| Mirror of a Pattern (`mirror0_of_pat`, `mirror_half_of_pat`, `mirror_keep_of_pat`, `pat_cut_seed_mirror_back`, `mirror0_of_circ_pat`) | `3.35e8`, `4.585e10`, `5.5e12` | OK (Mirror calls `FinishSpread::moved` when `offset != 0`, and `mirror0` keeps union span `p`) |

## Item 5: Cost near the origin (`main` `a74094ab` vs trial `7085d662`)

Measured five ordinary parts (`Box` 200×240×120, `Draft` 80×60×40 10°, `Fillet` 80×60×40 R2, `Shell005` 200×240×120 wall 0.05 open ±Y, `Shell1` 200×240×120 wall 1.0 open ±Y) at `0`, `100 mm`, `1 m`, `10 m`, `100 m`, `200 m`, `500 m`, `1 km`, `2 km`, `3 km`, `5 km`, `10 km`, `30 km`, `100 km`, both sketched there and moved there (`Solid::Placed`), on both `new` and `mesh` (`out/near_main_full.out` vs `out/near_trial_full.out`).

- **Within 100 m (`≤ 1e5` mm) on these five ordinary parts:** **0** figures are coarser on the trial than on `main` (all identical in step for volume, area, and centre).
- **Within 100 m on larger exact moved parts (Finding 4):** an 8×6×4 m L-shell moved 12.3 m drops from `8207857.04` (step `0.01`) on `main` to `8207857.0` (step `0.1`) on the trial; a 4 m exact Box moved 100 mm drops from step `0.001` to `0.01`; a 2 m exact Box moved 100 m drops from step `0.001` to `0.01`.
- **Beyond 100 m (distance at which each digit drops on the five ordinary parts, hand figures `Box`: `5760000`, `Draft`: `155155.872407`, `Fillet`: `191965.663706`, `Shell005`: `7677.6`, `Shell1`: `152640`):**

| Part | Mode / route | `0..1 km` (`main` -> trial) | `5 km` | `10 km` | `30 km` | `100 km` |
|---|---|---|---|---|---|---|
| `Box` (200×240×120) | sketched (`new`, `mesh`) | `0.001` -> `0.001` | `0.001` -> `0.001` | `0.001` -> `0.001` | — | — |
| `Box` (200×240×120) | moved (`new` exact≤30 km, `mesh`) | `0.001` -> `0.001` | `0.001` -> `0.001` | **V `0.001 -> 0.01`** | V `0.001 -> 0.01` | **V `0.001 -> 0.1`** |
| `Draft` (80×60×40 10°) | sketched (`new`, `mesh`) | `0.001` -> `0.001` | `0.001` -> `0.001` | `0.001` -> `0.001` | — | — |
| `Draft` (80×60×40 10°) | moved (`new`, `mesh`) | `0.001` -> `0.001` | `0.001` -> `0.001` | `0.001` -> `0.001` | `0.001` -> `0.001` | **V `0.001 -> 0.01`** (`155155.872 -> 155155.87`) |
| `Fillet` (80×60×40 R2) | sketched & moved (`new`, `mesh`) | identical through `100 km` | identical | identical | identical | identical |
| `Shell005` (t=0.05) | sketched (`new`, `mesh`) | `0.001` -> `0.001` | **V `0.001 -> 0.01`** | V `0.001 -> 0.01` | — | — |
| `Shell005` (t=0.05) | moved (`new`, `mesh`) | `0.001` -> `0.001` | **V `0.001 -> 0.01`** | V `0.001 -> 0.01` | V `0.001 -> 0.01` | **V `0.001 -> 0.1`, A `0.001 -> 0.01`, C `0.001 -> 0.01`** |
| `Shell1` (t=1.0) | sketched (`new` exact) | `0.001` -> `0.001` | `0.001` -> `0.001` | `0.001` -> `0.001` | — | — |
| `Shell1` (t=1.0) | sketched (`mesh`) & moved (`new`, `mesh`) | `0.001` -> `0.001` | **V `0.001 -> 0.01`** | V `0.001 -> 0.01` | V `0.001 -> 0.01` | **V `0.001 -> 0.1`, A `0.001 -> 0.01`** |

## Item 6: Other readers of the `f32` box and hidden-window Pattern UI

- **Audit of `Mesh::min`/`max` readers:** besides the engineer's 10 places, `app/src/finish.rs:184`, `app/src/finish.rs:722-725`, `app/src/patterns.rs:135-137` (`WorldPattern::Circular` `on_axis`, using the same `min`/`max` from line 125), `crates/engine/src/display.rs:148`, and four viewport files (`scene.rs:38`, `section.rs:91-92`, `parts/edges.rs:277`, `picking.rs:228`) also read `mesh.min`/`max`. None of those extra sites writes a measurement figure; `app/src/patterns.rs:125` and `crates/engine/src/repeat.rs:111` remain the unrepaired spacing-proposal sites.
- **Hidden windows** (each launched with `MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, `--remote` on a scratch copy, read with `ui json=1`, screenshots in `win/*_{proposal,accepted}.png`, ended via `solid-remote <pid> quit` and confirmed exited; full log in `out/item6_windows.txt`):

| Document (Box mirrored to `x`) | Expected spacing `ceil(W+10)` | Proposed spacing (status bar & Spacing field) | Built result after accepting (Properties) | Builds what it says? |
|---|---:|---:|---|---|
| `pat_1e7_20` (20×24×12 at `1e7`, pid 49411) | `30` mm | `30` mm | `80 x 24 x 12 mm, volume 17280 mm3`, `area 6048 mm2, centre (10000030, 0, 0)` (exact) | Yes (`f32` ulp = 1 mm; 9,999,990 and 10,000,010 are exact in `f32`) |
| `pat_1e7_thin` (0.4×24×12 at `1e7`, pid 49421) | `11` mm | **`10` mm** (`width_f32 = 0`) | `about 20.4 x 24 x 12 mm, about 345.6 mm3`, `about 1814.4 mm2, centre (10000010, 0, 0)` | Builds 3 copies 10 mm apart (gap 9.6 mm instead of 10.6 mm) |
| `pat_1e8_20` (20×24×12 at `1e8`, pid 49436) | `30` mm | **`26` mm** (`width_f32 = 16`, ulp = 8 mm) | `about 72 x 24 x 12 mm, about 17280 mm3`, `about 6048 mm2, centre (100000026, 0, 0)` | Builds 3 copies 26 mm apart (gap 6 mm instead of 10 mm) |
| `pat_1e8_thin` (4×24×12 at `1e8`, pid 49456) | `14` mm | **`10` mm** (`width_f32 = 0`) | `about 24 x 24 x 12 mm, about 3456 mm3`, `about 2592 mm2, centre (100000010, 0, 0)` | Builds 3 copies 10 mm apart (gap 6 mm instead of 10 mm) |
| `pat_5e8_20` (20×24×12 at `5e8`, pid 49492) | `30` mm | **`10` mm** (`width_f32 = 0`, ulp = 32 mm) | `about 40 x 24 x 12 mm, about 11520 mm3`, `about 3456 mm2, centre (500000010, 0, 0)` | Builds one fused overlapping bar (spacing 10 mm < body width 20 mm) |

## Item 7: The app (`mass_properties::`, source guards, and `oblique_support_planes`)

- `mass_properties::` whole: **40 passed, 0 failed, 0 ignored**, 623.77s (`app_test_count=0`).
- App source guards (`tests::seam::` etc.): **53 passed, 1 failed** (`tests::seam::every_bounded_writer_has_a_digit_table`, Finding 3 above), 30.06s (`app_test_count=0`).
- **`oblique_support_planes` (`app/src/mass_properties/about/digits.rs:362-423`):** tests a chamfered loft prism (`x+y ∈ [3, 10]`, `z ∈ [0, 20]`, approximate, `shown_step(centre.error) == 10`) turned to `0, 30, 45, 90, -45°` about each axis and placed at `x ∈ {0, 1000, -12}`: coordinates whose rotated support-plane span is `≤ 10` must display `—`, and the rest must round to step `10`. The second version of `BodyMeasures::world_centre` (`app/src/mass_properties.rs:88-99`) **holds what the test is for**: `self.centre.1` already bounds the rotation-invariant distance `‖c_true - c_mesh‖` (since `2·V.error·size/V` bounds `|u·ΔM|/V` along every unit direction `u`), so not scaling `self.centre.1` by the turn is mathematically sound; adding `f64::EPSILON * (point[i].abs() + 4. * reach)` bounds only the matrix-multiply and translation rounding (negligible near the origin, and `≥ ulp(point[i])` far out, including round-trips back from far out via `4. * reach`).

## Item 8: Changelog wording (`CHANGELOG.md`)

Sentences in `CHANGELOG.md` that round 4 (and round 3+4) makes false, incomplete, or out of date:

1. **Line 46–47 (`Shell on flat faces`):** `"This also works after a move or a mirror."`
   - **True now:** Holds for a moved/mirrored stock, a Shell moved by `Placed` or `Mirror` (including out-and-back and moved-and-joined), and a single Pattern; **false** past the distance refusal edge (e.g., 0.05 mm wall past ~5.6e11 mm, now refused) and **false** for round-trips via Pattern (`pat_roundtrip`) or Boolean-in-stock-frame (`bool_roundtrip`, Findings 1 and 2).
2. **Line 49–50 (`Shell on flat faces`):** `"Properties still rounds approximate measurements, sometimes to a large step."`
   - **True now:** Placement rounding now coarsens not only approximate Shells, but **every approximate body** and **every moved/mirrored/patterned exact body** (e.g., a moved 200×240×120 mm exact Box drops from `0.001` to `0.01` at 10 km; a 200×240×120 mm Shell drops at 5 km; large moved exact parts drop even within 100 m — Finding 4).
3. **Line 76–78 (`Shell on flat faces`, `shellsay1`):** `"Some Shell refusals suggest a thinner wall even where that cannot help, such as when no face is left to form a wall (shellsay1, decision N-493)."`
   - **True now:** The far-from-origin refusal (`t <= 400·ε·(reach + size)`) also emits `"The body could not be hollowed with {t} mm walls. Try a thinner wall."`, where a thinner wall makes the distance limit worse. Neither the far limit nor this advice is mentioned.
4. **Line 94–95 (`Measurements on approximate bodies`):** `"Shell accepts walls from 0.05 to 100000 mm."`
   - **True now:** Far from the origin (`reach + size >= t / (400·ε)`), Shell refuses walls inside `0.05..=100000` mm because doubles at that distance cannot resolve the wall to a hundredth of itself.
5. **Line 206–210 (`Still open`, `spreadplace1`):** `"Far from the origin, Properties can write the volume of a Fillet or Chamfer built of triangles with fewer digits than the body would bear. The figure shown is true to the digits written. No part within 100 m of the origin is known on which a person sees the difference (spreadplace1)."`
   - **True now:** Applies to **every** moved/far body (approximate or exact, plain Boxes, Drafts, and Shells, not just Fillets/Chamfers); and on large moved exact parts (8×6×4 m L-shell at 12.3 m, 4 m Box moved 100 mm, 2 m Box moved 100 m), a digit is lost within 100 m of the origin.

---

## Runs

All cargo runs with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time, in the foreground.

| Run | Start (`date`) | App count | Exit | Passed / Failed / Ignored | Seconds |
|---|---|---:|---:|---|---:|
| Model `shell_documents` + `shell_walls` | Tue Dec 22 03:06:15 PST 2026 | — | 0 | 11 + 3 / 0 / 0 | 57.75 + 0.14 (wall 77) |
| Engine `shell_flat` | Tue Dec 22 03:08:14 PST 2026 | — | 0 | 14 / 0 / 0 | 675.20 |
| App `mass_properties::` | Tue Dec 22 03:20:00 PST 2026 | 0 | 0 | 40 / 0 / 0 | 623.77 |
| App source guards (`tests::seam::` etc.) | Tue Dec 22 03:31:46 PST 2026 | 0 | **101** | 53 / **1** / 0 | 30.06 |
| Probe: G3 (`1152` rows) + combine (`12` rows) | Tue Dec 22 03:32:47 PST 2026 | — | 0 | 2 / 0 / 0 | 28.57 + 0.11 |
| Probe: G1 + floor + cells + removed + near | Tue Dec 22 03:33:46 PST 2026 | — | 0 | 5 / 0 / 0 | 14.53 + 0.64 + 18.44 + 63.55 + 2.82 |
| Probe: pow2 floor + bool roundtrip (`zz_de_quick`) | Tue Dec 22 03:37:xx PST 2026 | — | 0 | 1 / 0 / 0 | 0.12 |
| Take-out 1 (`1_size_f32`) | Tue Dec 22 03:38:24 PST 2026 | — | 101 | 1 / 2 / 0 | 25.5 (test 21.82) |
| Take-out 2 (`2_exact_standing`) | Tue Dec 22 03:38:50 PST 2026 | — | 101 | 0 / 1 / 0 | 65.4 (test 61.22) |
| Take-out 3a (`3a_mirror_alone`) | Tue Dec 22 03:39:56 PST 2026 | — | 101 | 0 / 1 / 0 | 68.3 (test 63.62) |
| Take-out 4a (`4a_final_place_alone_moves`) | Tue Dec 22 03:41:06 PST 2026 | — | 0 | 1 / 0 / 0 | 68.2 (test 63.55) |
| Take-out 4b (`4b_final_place_alone_places`) | Tue Dec 22 03:42:15 PST 2026 | — | 0 | 1 / 0 / 0 | 27.7 (test 2.68) |
| Take-out 4d (`4c_all_mesh_rounding`) | Tue Dec 22 03:42:43 PST 2026 | — | 101 | 0 / 1 / 0 | 76.5 (test 73.78) |
| Take-out 5 (`5_join_noise`) | Tue Dec 22 03:44:07 PST 2026 | — | 101 | 0 / 1 / 0 | 69.9 (test 67.32) |
| Take-out 6 (`6_cells_occupied`) | Tue Dec 22 03:45:17 PST 2026 | — | 101 | 0 / 1 / 0 | 8.5 (test 2.91) |
| Take-out 7 (`7_app_world_centre`) | Tue Dec 22 03:45:26 PST 2026 | 0 | 101 | 0 / 1 / 0 | 17.5 (test 0.12) |
| Take-out 3b (`3b_placed_and_mirror`) | Tue Dec 22 03:46:27 PST 2026 | — | 101 | 0 / 1 / 0 | 76.4 (test 71.15) |
| Take-out 4c (`4d_final_place_plus_moved`) | Tue Dec 22 03:47:44 PST 2026 | — | 101 | 0 / 1 / 0 | 76.5 (test 73.09) |
| Take-out 8 (`floor_alone_row`, green + red) | Tue Dec 22 03:49:xx PST 2026 | — | 0 / 101 | 1/0 then 0/1 | <10 |
| Probe: Pattern round-trip (`zz_de_pat_attack`) | Tue Dec 22 03:51:xx PST 2026 | — | 0 | 1 / 0 / 0 | 0.47 |
| Probe: Item 5 + 12 km L on trial | Tue Dec 22 03:52:52 PST 2026 | — | 0 | 1 / 0 / 0 | 4.9 (test 3.30) |
| Probe: Item 5 + 12 km L on `main` (`a74094ab`) | Tue Dec 22 03:52:57 PST 2026 | — | 0 | 1 / 0 / 0 | 22.9 (test 3.16) |
| Build release `solid` + `solid-remote-client` | Tue Dec 22 03:53:59 PST 2026 | — | 0 | build | 23.50 |
| Probe: Item 6 doc gen + large boxes within 100 m | Tue Dec 22 03:55:xx PST 2026 | — | 0 | 1 / 0 / 0 | 0.02 |
| Hidden windows (Item 6, 5 docs × 2 passes) | Tue Dec 22 03:57:28 & 03:58:04 PST 2026 | — | 0 | 5 windows each, all exited via `quit` | 5 + 5 |

## Probes I did not run

- Whole `solid-engine`, `solid-model`, and `solid` crates; `tools/gate/demos.sh`; `tools/gate/volumes.sh` (not owed; run on another machine).
- Review CW's G2, G4, G5, G6 sweeps (the brief asked for G3, G1, and the combine document).
- Linear Pattern along a picked straight edge (`repeat.rs:111`) in a hidden window (tested world Linear Pattern in `app/src/patterns.rs:125` in hidden windows; `repeat.rs:111` reads the same `f32` `mesh.min`/`max` diagonal).
- Separate take-outs of the area/size sub-terms of `Fitted::standing` or `Mesh::standing` (tested `Fitted::standing` and `Mesh::standing` as units).
- Rotated placements in the cells-route sweep (`cells.rs` handles axis-aligned rectilinear stocks only).
- `Box 4000` at `100 mm` and `Box 2000` at `100 m` were run directly on the trial and compared against `main`'s closed-form `EXACT_ROUNDING * summed` (while the 12.3 m `g = 100` L-shell was run directly on both `main` and trial).

## Tree and process state

- `git status --short`: empty (`git diff HEAD` is 0 bytes).
- Nothing of mine is still running (`pgrep -fl "reviewRm|review-de|target/release/solid"` returned nothing; all hidden windows were closed via `solid-remote <pid> quit` and confirmed exited).
- Evidence, logs, probes, saved `.solid.unchecked` documents, and window screenshots are in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/` (`out/`, `win/`, `probe/`, `py/`).
