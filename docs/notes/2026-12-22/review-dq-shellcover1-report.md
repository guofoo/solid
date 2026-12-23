# Review DQ: `shellcover1` (`2a7ca175`) against its base `f2009a8f`. The reviewer's report (a fresh agy reviewer, 2026-12-22 15:55 to 18:13)

Saved by the architect from the reviewer's folder, as written. Its probes, tables and logs are in `review-dq-shellcover1-evidence/`.

---

Not clean

# Review DQ — `shellcover1` (`2a7ca175` vs base `f2009a8f`)

Reviewer worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyC` (detached at `2a7ca175`)
Base worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB` (detached at `f2009a8f`)
Evidence folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dq`

## Findings

### Finding 1 — `app` test `mass_properties::about::wall_sweep` fails on the branch (unclosed wall misreported as covered pick)
- **Recipe**: 3-section rectangular Loft on `Plane::Xz` (`y=0`: `16 × 8 mm`, `y=20`: `23 × 11.5 mm`, `y=40`: `30 × 15 mm`; 26-triangle truncated rectangular pyramid, `40 mm` tall), shelled with `MeshEngine::mesh_only()` at `wall = 1.1 mm`, opening on the `30 × 15 mm` top face (`point = [3, 40, 2]`, `normal = [0, 1, 0]`) — `wall1/11` in `app/src/mass_properties/about.rs:883-912`.
- **Figure by hand** (`flat_shell(1.1, 1.0)`): the `30 × 15 mm` top opening is wide open (`~27.8 × 12.8 mm` mouth, well above `2 × 1.1 = 2.2 mm`); exact shell volume is `V_hand = 2952.106667 mm³`, area `5466.835 mm²`, centre `(0, 21.507, 0)`. On the 26-triangle mesh route, `t = 1.1 mm` (and `1.6 mm`, scaled by `k`) produces a non-closed triangle mesh (`!closed(&mesh)`).
- **Base (`f2009a8f`)**: `cargo test --release --offline -p solid --bin solid -- mass_properties::about::wall_sweep` **PASSES** (`1 passed; 0 failed` in `2.89 s`; `run-base-wallsweep.log`). `wall1/11`, `wall1/16`, `wall2/11`, `wall2/16` are all refused with `"The shell walls do not close. Change the thickness or choose another opening."` from `shell::check_volume`.
- **Branch (`2a7ca175`)**: `cargo test --release --offline -p solid --bin solid -- mass_properties:: export::` **FAILS** (`EXIT=101`, `71 passed; 1 failed`; `run-app-mp-export.log`):
  - `REFUSED wall1/11 A picked face is still covered. Try a thinner wall or choose another opening.`
  - `thread 'mass_properties::about::wall_sweep' panicked at app/src/mass_properties/about.rs:901:21: A picked face is still covered. Try a thinner wall or choose another opening.`
- **Root cause**: In `crates/engine/src/mesh_engine.rs:1226-1227`, the branch runs `crate::shell::aperture::check(&input, &mesh, &openings, stop)?;` **before** `crate::shell::check_volume(&input, &mesh)?;` (which checks `if !closed(shell)`). Because `closed(shell)` is not checked before `aperture::check`, an unclosed/broken triangle Shell mesh is misdiagnosed as `FeatureRefusal::ShellCovered` (`"A picked face is still covered..."`) instead of `"The shell walls do not close. Change the thickness or choose another opening."` (a wrong refusal cause and a red test in `app`, which the engineer could not run). Checking `closed(shell)` before `aperture::check` (and volume removal after `aperture::check`) fixes the ordering without weakening Law 2.

### Faults shared identically with the base tree (not findings against this branch)
- `cyl` stock (`r=14, h=24, chamfer=2.0, wall=2.0`, wall equal to chamfer size) fails `"The shell walls do not close. Change the thickness or choose another opening."` on the triangle route on both trees (`0`, `1e6`, `1e7`, `1e8`, `−1e8`). On base alone at `±1e8` on `Z`, `1e8` coordinate rounding accidentally produced a coarse triangle body (`writtenV = 5000 ± 1000`, `writtenA = 0 ± 10000`); the branch moves the stock to its own frame where it behaves consistently with the origin.
- Flat-faced fallback stocks (`beveled_L`, `chamf_top_L`, `box_hole_rotZ`) are refused at `3e9` and `8e9` mm on both trees.

---

## 1. Nothing that the base builds right is lost

### 1a. The 15 unsupported curved multi-opening rows and the 12 newly refused flat-stock cells
Probed in `review_dq_probe.rs` (`item1a_15_unsupported_and_12_newly_refused`; logs `probe-branch.log`, `probe-base-all.log`, `compare-probes.txt`):
- **15 unsupported curved multi-opening rows** (`hole_both` at `1e7`, `turn_both` at `1e7`, `post_both` at `0` and `1e7`, `small_both` at `1e7`, `t ∈ {0.5, 1, 2, 8}`): all 15 are refused identically on **both** base and branch with `"This curved multi-opening shell needs the exact kernel."`. Nothing lost.
- **12 newly refused rows in `shell_flat`** (`lip` cells `2176`, `2177` at scale `0.1`, `t=1.0, c=1.2, n∈{1,2}`; `draft` cells `3525, 3533, 3535, 3537, 3539, 3541, 3543, 3545, 3547, 3549` at scale `0.1, n=2`; each run under both `mesh_only` and `normal` = 24 paired runs):
  - **Base**: all 12 cells (all 24 runs) built **covered** Shells (`p0:false(0/291)` on `lip`, `V = 131.061229` and `119.061229`; `p1:false(0/291)` on all 10 `draft` cells, `V = 69.391376` to `129.880004`).
  - **Branch**: all 12 cells (all 24 runs) are refused with `"A picked face is still covered. Try a thinner wall or choose another opening."`.
- **12 newly refused rows in `shell_documents`** (inspected against engineer's `shell_documents-changed.tsv` and `cover.rs`): all 12 are the corresponding covered-pick rows (`lip` / `L side` covered transitions) where base built sealed/covered bodies. Nothing the base built right was lost.

### 1b. Own 164-row corpus (`MeshEngine::build_within`, 120 s CPU on both trees)
Shapes: `box`, `L`, `T`, `step` (stepped block), `plate_boss` (plate with boss), `post`, `loft`; finishes: `plain`, `chamfer`, `fillet`; 1, 2, and 3 picked faces; walls from `0.05 mm` up to just under half the thinnest section; places `0`, `1e3` (1 m), `1e7` (10 km), `1e10` (10,000 km). Every built mesh checked by an independent ray-grid probe (`check_pick_open`) on the engine's published `face_triangles()`. Full tables in `probe-branch.log`, `probe-base-all.log`, `compare-probes.txt`.

Summary across 164 branch rows (160 paired on base; 4 `loft ... 1e10` rows cut on base after >2–3 min CPU each while finishing in <1 s on branch):
- **Regressions (base built open → branch refused)**: **0**
- **Covered Shells built on branch**: **0**
- **Covered Shells built on base and fixed on branch**: **1**
  - `R064` (`T`, `fillet`, `top`, `t=0.5`, `1e7`): base built **covered** (`tri`, `V=2062.328793`, `top:false(0/202)`); branch builds **open** (`tri`, `V=1737.437224`, `top:true(166/202)` vs exact control `1736.935285`).
- **Base refusals / timeouts / distortions recovered on branch**:
  - `R132` (`post`, `chamfer`, `bot`, `t=0.5`, `1e7`): base refused (`The shell walls do not close`); branch builds open `tri` (`AtSize`, `V=1679.637653`, `bot:true(273/295)` vs exact `1682.45`).
  - `R133` (`post`, `chamfer`, `bot`, `t=2`, `1e7`): base refused; branch builds open `tri` (`AtSize`, `V=6232.705896`, `bot:true(223/295)` vs exact `6241.61`).
  - `R138` (`post`, `fillet`, `bot`, `t=1`, `1e7`): base refused; branch builds open `tri` (`V=3415.486002`, `bot:true(247/295)` vs exact `3289.02`, step `1000`).
  - `R126`, `R127` (`post`, `plain`, `bot`, `t=0.05/10`, `1e10`): base distorted (`V=414.52` step `10000` vs `176.24`; `V=18849.97` step `100000` vs `19634.95`); branch accurate (`V=176.02` step `1`, `V=19626.19` step `1000`).
  - `R162` (`loft`, `chamfer`, `bot`, `t=2`, `1e7`): base `V=6000.35` step `10000` (111 mm³ off exact `5889.43`); branch `AtSize` `V=5889.51` step `100`.
  - `R149`, `R150`, `R163`, `R164` (`loft` plain/chamfer at `1e10`): branch builds all 4 open and right in <1 s each; on base `R149` (>3m10s wall) and `R163` (>2m08s CPU) hung in the far-out mesh Boolean and were cut.

## 2. Law 2 from both sides

Four own stocks (`probe-branch.log`, `probe-base-2346.log`, `supp-branch.log`, `supp-base.log`):
1. **`pocket_rim4`** (40×40×20 box with 32×32×10 top pocket; 4 mm top rim picked → threshold `t = 2.0 mm`):
   - Under (`t = 1.0, 1.8, 1.95`): branch builds `exact`, open (`72/128` grid at `1.0`; slit ray `hits=[18.2, 20.0]` at `1.8` and `[18.05, 20.0]` at `1.95`), volumes `7040.000000`, `12600.576000`, `13638.339000` matching hand to `0.000000`.
   - Over (`t = 2.05, 2.5, 3.0`): **branch refuses** with `"A picked face is still covered. Try a thinner wall or choose another opening."`. **Base built covered sealed Shells** (`tri`, `V=14156.021`, `15635.000`, `17136.000`, `open=false 0/128`).
2. **`pocket_floor4`** (40×40×20 box with side pocket leaving 4 mm floor picked → threshold `t = 2.0 mm`):
   - Under (`t = 1.0, 1.8, 1.95`): branch builds `exact`, open (`66/113` at `1.0`; slit ray `hits=[38.2, 40.0]` at `1.8`, `[38.05, 40.0]` at `1.95`), volumes `6508.000000`, `11373.408000`, `12253.039500` matching hand to `0.000000`.
   - Over (`t = 2.05, 2.5, 3.0`): **branch refuses** with exact Law 2 sentence. **Base built covered sealed Shells** (`tri`, `V=12684.121`, `13885.000`, `15096.000`, `open=false 0/113`).
3. **`thin_lip4`** (40×30×14 body with 4 mm protruding lip picked on its end → threshold `t = 2.0 mm`):
   - Under (`t = 1.0, 1.8, 1.95`): branch builds `exact`, open (`137/291`, `15/291`, `15/291`), volumes `4472.000000`, `7645.248000`, `8201.329500` matching hand to `0.000000`.
   - Over (`t = 2.05, 2.2, 3.0`): **branch refuses** with exact Law 2 sentence. **Base built covered sealed Shells** (`tri`, `V=8534.121`, `8976.384`, `11136.000`, `open=false 0/291`).
4. **`narrow_boss6`** (40×30×14 base with 6×20×8 boss picked on top → threshold `t = 3.0 mm`):
   - Under (`t = 1.0, 2.5, 2.9`): branch builds `exact`, open (`123/291`, `9/291`, `1/291`), volumes `4032.000000`, `8902.500000`, `9971.476000` matching hand to `0.000000`.
   - Over (`t = 3.1, 3.5`): **branch refuses** with exact Law 2 sentence. **Base built covered sealed Shells** (`tri`, `V=10471.128`, `11411.000`, `open=false 0/291`).

## 3. Law 1 far out

20 own triangle Shells + 4 round-trip Move Shells (`supp_item3_20_far_triangle_shells_and_roundtrip` in `probe_supp.rs`; logs `supp-branch.log`, `supp-base.log`):
- Stock: `40 × 30 × 20` box with bottom-edge Fillet `r = 3 mm`, wall `t = 2 mm`, open top (`z = +10`). Hand figures: `V_hand = 7099.637152 mm³`, `A_hand = 7377.920337 mm²`.
- Places: `1e6`, `1e7`, `1e8`, `−1e8` mm on `X`, `Y`, `Z`, `(+1,+1,+1)` diagonal, and `(−1,+1,−1)` diagonal (20 rows), plus 4 round-trip Move rows (`+at` → triangle Shell → `−at` at `1e6 X`, `1e7 Y`, `1e8 diagPPP`, `−1e8 Z`).
- **Branch**: **24 / 24 built open** (`hits = [18.0, 20.0]`), every written `V = 7000 ± 1000` (`inV = true`) and every written `A = 7000 ± 1000` (`inA = true`).
- **Base**: **19 / 24 passed, 5 / 24 failed**:
  - `filbox_diagPPP_1e8`, `filbox_diagNPN_1e8`, `filbox_diagPPP_-1e8`, `roundtrip_1e8Diag`: **refused** (`"The shell walls do not close. Change the thickness or choose another opening."`).
  - `filbox_diagNPN_-1e8`: **built covered and outside its step**: `writtenV = 9000 ± 1000` (vs `7099.64`), `writtenA = 9000 ± 1000` (vs `7377.92`), `open = false`, `hits = [-1.49e-8, 2.0, 18.0, 20.0]`.

## 4. The limit that moved

- **Probed flat-faced fallback stocks at `1e9`, `3e9`, `8e9` mm** (`item4_planar_fallback_limit`, `supp_item4_z_displaced_fallback`; logs `probe-branch.log`, `probe-base-2346.log`, `supp-branch.log`, `supp-base.log`):
  1. `beveled_L_prism_fb` (non-convex, non-rectilinear extruded L with 45° bevel, `t=2`, hand `V=6200.0`, on `+X` at `1e9, 3e9, 8e9`): `1e9` builds open `tri` on both trees (`branch 6200.000000`, `base 6200.000006`, step `0.01`, `129/192`); `3e9` and `8e9` are **refused on both trees** with `"The shell did not leave the requested walls and cavity. Try another thickness."`.
  2. `chamf_top_L_layers_fb` (L with top-edge chamfer `2 mm`, `t=2`, on `+X` at `1e9, 3e9, 8e9`): `1e9` **branch builds open** (`normal` `tri` `AtSize` `V=6236.921789`, `129/193`) while **base refuses**; `3e9` and `8e9` are **refused on both trees** (branch: `"The shell did not leave the requested walls and cavity. Try another thickness."`; base: `"The body could not be hollowed with 2 mm walls. Try a thinner wall."` at `3e9`, `"The shell did not leave the requested walls and cavity. Try another thickness."` at `8e9`).
  3. `beveled_L_Z` and `box_hole_rotZ` (rotated 15° around Z, displaced along `+Z` at `1e9, 3e9, 8e9`): `1e9` builds open `tri` on both trees (`6200.000000` and `8680.000000`, `hits=[18.0, 20.0]`); `3e9` and `8e9` are **refused on both trees** (branch: `"The shell did not leave the requested walls and cavity. Try another thickness."`; base: `"The body could not be hollowed with 2 mm walls. Try a thinner wall."` on `beveled_L_Z 3e9`, `"The shell did not leave the requested walls and cavity. Try another thickness."` on the rest).
- **Result**: Nothing the base tree (`f2009a8f`) built right at `1e9`, `3e9`, or `8e9` mm is refused by the branch.
- **App reachability (from source)**:
  - Typed sketch coordinates are capped at `±100_000_000` mm (`±1e8` mm) in `crates/engine/src/sketch.rs:16-19` (`"Sketch coordinates must be finite and within ±100000000 mm."`), so a typed sketch coordinate cannot reach `2.25e9` mm.
  - `Position (mm)` (`app/src/fields.rs:348`, `Field::Position(i)` → `read_value` in `app/src/field_number.rs:66` → `Document::set_position` in `crates/model/src/document.rs:1566`) accepts any finite `f64`, so a Move / Position edit in the app CAN reach `1e9`, `3e9`, `8e9` mm.

## 5. The merge (`2a7eb2c3`)

Inspected `git show 2a7eb2c3`, `git diff 2135230e 2a7eb2c3`, `git diff f2009a8f 2a7eb2c3`, and confirmed `digits.rs`, `finish_spread.rs`, `shell/mitres.rs`, `app/`, and `vendor/` have zero diff against `f2009a8f`:
- **`crates/engine/src/exact.rs`**: Both sides whole (batch's `moved_through` doc comment referencing `Mesh::volume_error` N-657 + branch's `BrepOp::Shell` landing entry). `digits.rs` (tiny centre rounding) and `finish_spread.rs` (`4ε × reach × area` / `rounding(reach, span)`) preserved verbatim from `f2009a8f`.
- **`crates/engine/src/mesh_engine.rs`**: Both sides whole (stock-frame translation, `count_moves` both ways including cache hits, `aperture::check`, `stock_rounding` threaded from `check_resolution` into `exact_shell`).
- **`crates/engine/src/shell/direct/mod.rs`**: Both sides whole (unified onto `crate::finish_spread::rounding(reach, bounds.size().length())`, `PLANE_TOLERANCE = 2e-6`, `build` returning `Result<Option<TriMesh>, BuildError>` with `covered` → `aperture::covered()`, `reference` passing `&mut false`, `resolved(rounding, t)` checking `t > 1e2 * rounding`).
- **`crates/engine/src/shell.rs`**: Both sides whole (`check_resolution` returning `Ok(rounding)`, `exact_shell` checking `stock_rounding > direct::PLANE_TOLERANCE`).
- Nothing of either side is gone.

## 6. The tests that were changed to fit

### 6a. `shell_far.rs`
- Independent hand check for post `r=12, h=20, chamfer=1.5, wall=2, open bottom`:
  - `V_hand = 3314.982917698` (`3314.982918 mm³`), `A_hand = 3462.309257645` (`3462.309258 mm²`).
- Direct builds of 4 moved rows (`supp_item6a_exact_shell_far_posts`, `supp-branch.log` vs `supp-base.log`):
  - `Chamfer2_1e7`: **branch** `tri`, `V=3310.105026 ± 252.075935`, `A=3461.579249 ± 482.175094`, `open=true([18.0, 20.0])`, reason `AtSize(UNPROVED)` (matches `shell_far.rs`). **Base** built **covered and wrong**: `V=3939.52 ± 249.07` (625 mm³ off), `A=3960.78`, `open=false([-0.0, 2.0, 18.0, 20.0])`.
  - `Chamfer2_5e7`: **branch** `tri`, `V=3310.107959 ± 252.320429`, `A=3461.794908 ± 558.962121`, `open=true([18.0, 20.0])`, reason `AtSize(UNVERIFIED_SHAPE)` (matches `shell_far.rs`). **Base** refused (`The shell walls do not close`).
  - `Chamfer2V_3.5e7`: **branch** `tri`, `V=3310.104706 ± 252.078224`, `A=3461.579249 ± 550.539461`, `open=true([18.0, 20.0])`, reason `AtSize(NOT_VERIFIED)` (matches `shell_far.rs`). **Base** built plain triangles (`A err = 897.86`).
  - `Chamfer2V_neg1e8`: **branch** `tri`, `V=3310.111147 ± 252.448072`, `A=3461.913440 ± 596.237190`, `open=true([18.0, 20.0])`, reason `AtSize(UNVERIFIED_SHAPE)` (matches `shell_far.rs`). **Base** refused (`The shell walls do not close`).

### 6b. `shell_flat/places/exact_volume.rs`
- The test was **not loosened**: line 63 still checks exact formula equality `(reading.error - allowance).abs() <= 1e-12 * allowance` and `step == shown_step(allowance)`.
- Note on provenance: `BrepOp::Shell` in `exact.rs::moved_through` adds one landing (`0.5 * ε * norm(end) * area`) for the exact kernel's offset corners computed at the body's world coordinates (added in stage 2 before `exactdoubt1` stage 4's `4ε × reach × area` merged in). Strictly speaking, Law 1's stock-frame translation only runs on the triangle route, not the exact route; counting the exact offset's landing is conservative (never puts a figure outside its doubt) and propagates into `Exact::triangles_moved` for downstream triangle cuts.
- Three of the 54 rows built directly (`supp_item6b_three_landing_rows`, `supp-branch.log` vs `supp-base.log`):
  - `[15000, 18000, 9000]` `t=0.05` `mask=51`: hand `13500000`, raw `13499999.999926`, written `13500000`, base `err=0.004316585` (`step 0.01`) → branch `err=0.005068984` (`step 0.1`).
  - `[30000, 30000, 30000]` `t=0.05` `mask=51`: hand `90000000`, raw `89999999.999509`, written `90000000`, base `err=0.047961795` (`step 0.1`) → branch `err=0.058345828` (`step 1`).
  - `[70000, 84000, 42000]` `t=0.05` `mask=51`: hand `294000000`, raw `294000000.006417`, written `294000000`, base `err=0.438689921` (`step 1`) → branch `err=0.515155404` (`step 10`).

### 6c. Moved L readable volume
- Hand verification of `8000 × 6000 × 4000` L, `t = 0.057`, placed at `[12345.678, -2345.6, 777.7]`, open top:
  - `V_hand = 32_000_000 * 0.057 + (28_000 * 0.057 - 4 * 0.057^2) * (4000 - 0.057) = 8207857.044740773` → **`8207857.044741 mm³`** (confirmed).
  - `A_hand = 287996580.025992 mm²`; `err` moves from `0.004738` (step `0.01` → `8207857.04`) to `0.005295` (step `0.1` → `8207857.0`). Both within their step of the hand figure.

## 7. The take-outs

Each applied alone on `agyC` (`2a7ca175`), verified red with panic line, restored with `git checkout --`, and verified green:

1. **Take-out A — Stock frame out** (`crates/engine/src/mesh_engine.rs`: `let origin = [0.; 3];`):
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-engine --test shell_far`
   - Red run (start `Tue Dec 22 16:43:29 PST 2026`, exit `101`, `0 passed; 1 failed`, `74.74 s`, `takeout-a-red.log`):
     `thread 'far_shells_keep_their_route_and_their_figures' (337826541) panicked at crates/engine/tests/shell_far.rs:261:5:`
     `16 of 54 far rows wrong:`
     `Chamfer2 at 1e7: refused, "A picked face is still covered. Try a thinner wall or choose another opening."`
   - Restored & re-run (start `Tue Dec 22 16:44:53 PST 2026`, exit `0`, `1 passed; 0 failed`, `46.08 s`, `takeout-a-green.log`).

2. **Take-out B — Aperture check out** (`crates/engine/src/mesh_engine.rs`, `crates/engine/src/exact/recipe.rs`, `crates/engine/src/shell/direct/mod.rs`):
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-engine --test shell_flat -- table::flat_stocks_by_wall_bevel_and_openings`
   - Red run (start `Tue Dec 22 16:48:37 PST 2026`, exit `101`, `0 passed; 1 failed`, `takeout-b-red.log`):
     `thread 'table::flat_stocks_by_wall_bevel_and_openings' (337878688) panicked at crates/engine/tests/shell_flat/table.rs:101:49:`
     `cell 2176 lip scale=0.1 wall=1 c=1.2 open=1 built a covered opening`
   - Restored & re-run (start `Tue Dec 22 16:48:41 PST 2026`, exit `0`, `1 passed; 0 failed`, `3.05 s`, `takeout-b-green.log`).

3. **Take-out C — Count of the move out** (`crates/engine/src/mesh_engine.rs`: both `count_moves` calls on stock-frame trip removed):
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-model --test shell_documents -- cover::stock_and_shell_each_pay_for_the_trip_even_on_reuse`
   - Red run (start `Tue Dec 22 16:49:26 PST 2026`, exit `101`, `0 passed; 1 failed`, `takeout-c-red.log`):
     `thread 'cover::stock_and_shell_each_pay_for_the_trip_even_on_reuse' (337891392) panicked at crates/model/tests/shell_documents/cover.rs:458:9:`
     `3 Bounded { value: 531.517063577899, error: 0.0003244729017942932 }`
   - Restored & re-run (start `Tue Dec 22 16:49:37 PST 2026`, exit `0`, `1 passed; 0 failed`, `0.00 s`, `takeout-c-green.log`).

## 8. Runs and windows

### Runs (all with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time)
1. **Branch `solid-engine` whole crate** (`cargo test --release --offline -p solid-engine`):
   - Start: `Tue Dec 22 16:50:28 PST 2026` — End: `Tue Dec 22 17:19:06 PST 2026` (`1718 s` wall; `1636.35 s` across 57 binaries)
   - Exit: `0` — **`555 passed; 0 failed; 0 ignored`** (`run-engine.log`).
2. **Branch `solid-model` `shell_documents`**:
   - Start: `Tue Dec 22 17:19:35 PST 2026` — End: `Tue Dec 22 17:26:00 PST 2026` (`385 s` wall; `384.92 s` test)
   - Exit: `0` — **`29 passed; 0 failed; 0 ignored`** (`run-model-shelldocs.log`).
3. **Branch `solid-model` `shell_walls`**:
   - Start: `Tue Dec 22 17:26:00 PST 2026` — End: `Tue Dec 22 17:26:03 PST 2026` (`3 s` wall; `0.15 s` test)
   - Exit: `0` — **`3 passed; 0 failed; 0 ignored`** (`run-model-shellwalls.log`).
4. **Branch `solid-model` `chamfer_runs`**:
   - Start: `Tue Dec 22 17:26:03 PST 2026` — End: `Tue Dec 22 17:26:47 PST 2026` (`44 s` wall; `41.94 s` test)
   - Exit: `0` — **`19 passed; 0 failed; 0 ignored`** (`run-model-chamfer.log`).
5. **Branch `solid-model` `every_tracked_part_round_trips`**:
   - Start: `Tue Dec 22 17:26:47 PST 2026` — End: `Tue Dec 22 17:29:11 PST 2026` (`144 s` wall; `21.81 s` test)
   - Exit: `0` — **`1 passed; 0 failed; 0 ignored`** (`run-model-tracked.log`).
6. **Branch `tools/gate/volumes.sh`**:
   - Start: `Tue Dec 22 17:29:11 PST 2026` — End: `Tue Dec 22 17:31:53 PST 2026` (`162 s` wall; `289.3 s` CPU)
   - Exit: `0` — all tracked parts matched `tools/gate/volumes.txt` (`run-volumes.log`).
7. **Branch `app` `mass_properties::` and `export::`** (app test binary count before start: `1`):
   - Start: `Tue Dec 22 17:32:47 PST 2026` — End: `Tue Dec 22 17:46:47 PST 2026` (`840 s` wall; `784.55 s` test)
   - Exit: **`101`** — **`71 passed; 1 failed; 0 ignored`** (`mass_properties::about::wall_sweep` FAILED; `run-app-mp-export.log`, **Finding 1**).
8. **Branch `app` 25 source-guard filters** (`notes/app-source-guards.txt`; app test binary count before start: `1`):
   - Start: `Tue Dec 22 17:48:05 PST 2026` — End: `Tue Dec 22 17:56:13 PST 2026` (`488 s` wall; `487.85 s` test)
   - Exit: `0` — **`138 passed; 0 failed; 0 ignored`** (`run-app-guards.log`).
9. **Base `app` `mass_properties::about::wall_sweep`** (app test binary count before start: `1`):
   - Start: `Tue Dec 22 18:09:34 PST 2026` — End: `Tue Dec 22 18:10:21 PST 2026` (`47 s` wall; `2.89 s` test)
   - Exit: `0` — **`1 passed; 0 failed; 0 ignored`** (`run-base-wallsweep.log`, proving Finding 1 is branch-introduced).
10. **App builds** (`cargo build --release --offline -p solid -p solid-remote-client`):
    - Branch (`agyC`): start `Tue Dec 22 17:57:02 PST 2026`, end `17:57:18 PST`, exit `0`, `15.87 s` (`build-branch-app.log`).
    - Base (`trialB`): start `Tue Dec 22 17:57:53 PST 2026`, end `17:58:12 PST`, exit `0`, `18.00 s` (`build-base-app.log`).

### Hidden windows (all started with `MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, `--remote`, explicit `.solid.unchecked` path, and stopped via `solid-remote <pid> quit`)

1. **Window 1A — Pocket box (40×40×20 with 32×32×10 top pocket, 4 mm rim, `pocket.solid.unchecked`), clicking top rim (`576 mm²`) and pressing `Shell` (default wall `2.0 mm`, which covers the 4 mm rim)**:
   - **Branch** (`pid=55136`, quit via `solid-remote 55136 quit` → `rc=0`, `{"ok":1}`, process exited `0`):
     - Refuses creation immediately with `"A picked face is still covered. Try a thinner wall or choose another opening."`. No `Shell 1` row created; `Cut 1` stays intact (`Selected: 1 face, 576 mm2 in all`).
   - **Base** (`pid=55247`, quit via `solid-remote 55247 quit` → `rc=0`, `{"ok":1}`, process exited `0`):
     - Creates `Shell 1` with no error, silently building a covered Shell: at `t=2.0 mm`, Properties shows `about 40 x 20 x 40 mm, about 13984 mm3`, `Mass about 13.984 g`, `about 11136 mm2, centre (0, 9.119, 0) (approximate)`; after setting `Thickness = 2.5`, Properties shows `about 40 x 20 x 40 mm, about 15635 mm3`, `Mass about 15.635 g`, `about 10830 mm2, centre (0, 8.684, 0) (approximate)`.
2. **Window 1B — Pocket box with 6 mm rim (`pocket6.solid.unchecked`, 40×40×20 with 28×28×10 top pocket, `V_stock = 24160 mm³`), shelled open at `t=2.0 mm` (`13120 mm³`) then edited to `Thickness = 3.5 mm` (covers 6 mm rim)**:
   - **Branch** (`pid=56077`, quit via `solid-remote 56077 quit` → `rc=0`, `{"ok":1}`, process exited `0`):
     - At `t=2.0`: `Created Shell 1`, Properties `40 x 20 x 40 mm, volume 13120 mm3`, `Mass 13.12 g`, `area 13696 mm2, centre (0, 8.98, 0)`.
     - At `t=3.5`: status `"Thickness 3.5 mm. Shell 1 failed. A picked face is still covered. Try a thinner wall or choose another opening"`, row state **`Shell 1 (failed)`**, Properties displays `"A picked face is still covered. Try a thinner wall or choose another opening."` (no bogus covered volume; `Cut 1` stays intact).
   - **Base** (`pid=56116`, quit via `solid-remote 56116 quit` → `rc=0`, `{"ok":1}`, process exited `0`):
     - At `t=2.0`: identical `13120 mm3`.
     - At `t=3.5`: row state stays normal `Shell 1` (no failure), silently building a covered Shell with Properties `about 40 x 20 x 40 mm, about 20893 mm3`, `Mass about 20.893 g`, `about 10094 mm2, centre (0, 8.906, 0) (approximate)`.
3. **Window 2 — Part sketched `1e7 mm` out (`post1e7.solid.unchecked`, `r=12, h=20` circle sketched at `[1e7, 0]` on `Plane::Xz`, `Chamfer 1.5` on top rim), bottom face clicked and shelled (`wall = 2.0 mm`, triangle route)**:
   - **Branch** (`pid=55159`, quit via `solid-remote 55159 quit` → `rc=0`, `{"ok":1}`, process exited `0`):
     - `Created Shell 1`, Properties: `about 24 x 20 x 24 mm, about 3000 mm3`, `Mass about 3 g`, `about 3000 mm2, centre unavailable (approximate)`, reason `approximate: The exact body was not taken (the exact kernel could not verify a normal offset of 2 mm on every shell face (one is on its offset at its middle and not proven over the whole face)), so the Chamfer is cut at its size in triangles on the exact body before it.` (within step `1000` of hand `3314.98 mm³` and `3462.31 mm²`).
   - **Base** (`pid=55288`, quit via `solid-remote 55288 quit` → `rc=0`, `{"ok":1}`, process exited `0`):
     - On `Plane::Xz` (`+Y` axis), base also showed `about 3000 mm3` / `about 3000 mm2` with the same `AtSize` reason (whereas on `Plane::Xy` `+Z` axis `Chamfer2_1e7`, as verified in Item 6a, base builds a covered `3939.52 mm³` shell while branch builds open `3310.11 mm³`).
- Earlier window debugging attempts (`pid=48137`, `pid=50215`, `pid=51897`, `pid=54051`, `pid=54832`) all exited cleanly via `solid-remote <pid> quit` (`rc=0`, `{"ok":1}`, process returncode `0`).

## Probes not run and why
- **Item 1b cut rows**:
  - `fillet` shapes at `1e10` mm (`box`, `L`, `T`, `step`, `plate_boss`, `post`) and `post chamfer` at `1e10` mm: cut after exceeding the per-row multi-minute CPU cap (the exact kernel hit its 120 s CPU cap on `box fillet 1e10` and `post chamfer 1e10` burned >4 min CPU in the triangle fallback); all of those shapes were still tested at `0`, `1e3`, and `1e7` mm, and all 7 shape families were tested at `1e10` mm.
  - On the **base** tree only, 4 `loft ... 1e10` rows (`R149`, `R150`, `R163`, `R164`) were cut after `R149` (>3m10s wall) and `R163` (>2m08s CPU) hung in base's far-out mesh Boolean (all 4 finished open and right in <1 s each on the branch).
- **Not owed per brief**: kernel crate (`vendor/csg_brep`), facade crate (`vendor/csg_brep_model`), whole `solid-model` crate, and `tools/gate/demos.sh`.

## Worktree cleanliness and running processes
- `git rev-parse --short HEAD` / `git status --short` on `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`:
  - `2a7ca175`
  - (empty — clean)
- `git rev-parse --short HEAD` / `git status --short` on `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`:
  - `f2009a8f`
  - (empty — clean)
- Running processes: confirmed via `ps` that nothing started by this review (no `solid`, no `solid-remote`, no `cargo`, no test binaries in `agyC` or `trialB`) is still running.
