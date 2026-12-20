# chamferabout1, round 4: the engineer's report (agy), 2026-12-20

Saved by the architect from the engineer's `report4.md` (agy, 01:55 to 02:36; conversation of rounds 1 to 3). The round's message: `chamferabout1-round4-message.md` (decision N-602). Its tables, probes and logs: `chamferabout1-round4-evidence/`. The run's error file ended "root agent idle; waiting for 1 background task(s) to finish"; the report was written, every run's log is whole and nothing of the round was left running (checked by the architect at 02:37).

---

# chamferabout1, round 4 report: body-local finish checks and noise bounds (decision N-602)

- **Started:** `Sun Dec 20 01:55:41 PST 2026`
- **Finished:** `Sun Dec 20 02:35:41 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` on `chamferabout1` at `d86cb939` (from `657968e6`)
- **Comparison `main`:** `7fef1abd` (built in private archive [round3/main_archive/solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/main_archive/solid))
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/`

---

## 1. Volume noise measurement (`item1_noise.tsv`)

Full 1,184-row table (every cell where the cutter builds, out of `16 places × 4 stocks × 2 tools × 10 sizes = 1,280` cells): [item1_noise.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/item1_noise.tsv). Probe (with bit-exact arbitrary-precision `BigInt` dyadic rational reference on the triangles' own `f64` coordinates): [probe_round4.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/probe_round4.rs).

- **Lists:**
  - **16 places:** `origin` `[0,0,0]`, plus `1e3, 1e4, 2e4, 5e4, 1e5` on one axis (`axis_*`), face diagonal (`fdiag_*`), and body diagonal (`bdiag_*`).
  - **4 stocks:** `box20` (`20×20×20` box, 90° bend), `prism60` (regular 6-gon prism, 20 mm across × 20 mm high, 60° exterior bend), `ball10` (`Sphere(10)` cut in half by a box at `y = 0`, 90° rim), `loft_3sec` (3-section loft `20×20 → 16×16 → 20×20`, bottom cap edge, 101.31° bend).
  - **2 tools × 10 sizes:** `{Chamfer, Fillet}` × `{1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 0.005, 1e-2, 0.1}` mm.
- **Totals across all 1,184 cells:**
  - **World-origin `mesh_volume` (current `657968e6`):**
    - Cutter `|err| >= |exact|`: **`357 / 1,184`** (`189` flipped `<= 0` when `exact > 0`!).
    - Step `|err| >= check_volume slack` (`1e-4 * (stock + cutter)`): **`25 / 1,184`** (`4` at `bdiag_50000`, `21` at `bdiag_100000`).
  - **Body-local volume about `bbox_mid(stock)` (shared across stock, cutters, and result of each step):**
    - Cutter `|err| >= |exact|`: **`0 / 1,184`** (`0` flipped `<= 0`).
    - Step `|err| >= check_volume slack`: **`0 / 1,184`**.
    - Maximum `|err| / (abs_sum / 6)`: **`1.719e-15`** on cutters (`0.0` on cutter about its own midpoint; `0.0` on stock and result about `bbox_mid(stock)`).

| Place | Cells | World cutter `\|err\| >= \|exact\|` (`<= 0`) | Largest size where world noise `>=` cutter vol | World step `\|err\| >=` `check_volume` slack | Local step cutter/win bad | Local max `\|err\|/abs_sum` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `origin` | 74 | 4 (4) | `1e-8` | 0 | 0 | `3.74e-16` |
| `axis_1000` | 74 | 8 (0) | `1e-7` | 0 | 0 | `2.74e-16` |
| `fdiag_1000` | 74 | 18 (10) | `1e-6` | 0 | 0 | `2.36e-16` |
| `bdiag_1000` | 74 | 23 (11) | `1e-5` | 0 | 0 | `1.72e-15` |
| `axis_10000` | 74 | 8 (4) | `1e-7` | 0 | 0 | `2.25e-16` |
| `fdiag_10000` | 74 | 23 (12) | `1e-5` | 0 | 0 | `2.75e-16` |
| `bdiag_10000` | 74 | 31 (14) | `0.001` | 0 | 0 | `2.24e-16` |
| `axis_20000` | 74 | 9 (5) | `1e-6` | 0 | 0 | `2.25e-16` |
| `fdiag_20000` | 74 | 25 (15) | `0.0001` | 0 | 0 | `2.24e-16` |
| `bdiag_20000` | 74 | 36 (20) | `0.001` | 0 | 0 | `2.58e-16` |
| `axis_50000` | 74 | 11 (11) | `1e-6` | 0 | 0 | `3.20e-16` |
| `fdiag_50000` | 74 | 29 (10) | `0.0001` | 0 | 0 | `1.89e-16` |
| `bdiag_50000` | 74 | 45 (19) | `0.01` | 4 | 0 | `2.74e-16` |
| `axis_100000` | 74 | 10 (6) | `1e-6` | 0 | 0 | `3.74e-16` |
| `fdiag_100000` | 74 | 30 (14) | `0.0001` | 0 | 0 | `1.87e-16` |
| `bdiag_100000` | 74 | 47 (34) | `0.01` | 21 | 0 | `3.74e-16` |
| **Total** | **1,184** | **357 (189)** | **`0.01`** | **25** | **0** | **`1.72e-15`** |

---

## 2. Audit of every check of the branch (`item2_checks_*.tsv`)

Full 1,280-row tables (both `app` and `mesh_only` routes, `0` route differences): [item2_checks_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/item2_checks_main.tsv), [item2_checks_head.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/item2_checks_head.tsv), [item2_checks_repaired.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/item2_checks_repaired.tsv).

| Check (`file:line`) | Reads | Coordinates before repair | Right on `main` refused on `657968e6` | Unchanged/open passed on `657968e6` | Repaired on `d86cb939`? |
| --- | --- | --- | ---: | ---: | --- |
| Cutter volume (`mesh_engine.rs:807`) | `mesh_volume(&tm)` | World `(0,0,0)` | **157** (across origin, axis, fdiag, bdiag up to `s = 0.01`) | 0 | **Yes** (`0` right refused) |
| Step `check_volume` (`mesh_engine.rs:818`) | `mesh_volume(stock, tools, result)` | World `(0,0,0)` | **6** (`bdiag_100000`: 5 `ball10`, 1 `loft_3sec Fillet 0.01`) | 0 | **Yes** (`0` right refused) |
| `chain_still_on_mesh` (`finish.rs:443`) | `mid` distance to `result`, `noise = 1e-11 * coord` | Local `p - a`, but **world `coord`** in `noise` | 0 | **112** beyond `1e-9` band (`ball10 Fillet 1e-8..1e-5`, `prism60 Chamfer 1e-8..1e-5`, `prism60 Fillet 1e-7..1e-4`) | **Yes** (`0` leaked beyond `1e-9` band; `32` in `1e-9` band) |
| `shell::closed` (`shell/closure.rs:9`) | Edge pairing & `weld` | Body-local (`origin = bb.min`, `reach = 5e-9 * span`) | 0 | 0 | Already local |
| `check_blend_bounds` (`finish.rs:480`) | `surface_bounds` | Body-span relative (`1e-8 * (hi - lo).max(1.)`) | 0 | 0 | Already local |
| Finish Boolean (`finish.rs:607`) | `Op::Boolean` on stock & tools | World coords (unlike `mesh_engine.rs:989` `boolean_in_stock_frame`) | *(88 cells left uncut by platform Boolean far from origin)* | — | **Yes** (stock-frame Boolean; rescues all 88 cells -> `0/80` place variation) |

### Before vs after counts across the 1,280-cell table (`app` and `mesh_only` identical)

| Bucket | `main` (`7fef1abd`) | Previous `HEAD` (`657968e6`) | Repaired (`d86cb939`) |
| --- | ---: | ---: | ---: |
| Changed right bodies shown (`ok`) | 920 | 757 (**163 falsely refused:** 157 cutter + 6 `check_volume`) | **1,008** (`63 × 16`: all 920 right + 88 rescued from far Boolean weld; **0 refused**) |
| Unchanged bodies refused (`did not change`) | 0 (264 shown unchanged) | 95 (+29 refused by `cutter_invalid`) | **144** (`9 × 16`, identical at all 16 places) |
| Silent-band `1e-9` unchanged bodies shown | *(in 264 above)* | 140 (`28` at `1e-9` + `112` leaked at `1e-8..1e-4`) | **32** (`2 × 16`: `ball10 Fillet 1e-9` and `prism60 Chamfer 1e-9`) |
| Refused by `fit()` (`could not verify`) | 96 (`6 × 16`) | 96 | **96** (`6 × 16`) |
| **(stock, tool, size) combos varying by place (out of 80)** | **9** | **55** | **0 / 80** |

---

## 3. Form of the repair and why (`f3ff8846`)

1. **Shared body-local volume & noise bound (`crates/engine/src/finish.rs:463-482`, `mesh_engine.rs:803-832`, `mesh_boolean.rs:61-90`):**
   - `volume_about(mesh, origin)` sums `(a - origin) · ((b - a) × (c - a)) / 6` and tracks `abs_sum = sum(|term|) / 6`.
   - For each `BlendStep`, `stock_m`, every cutter `tm`, and `res_m` are all measured about the **same** local origin `origin = bbox_mid(&stock_m)`.
   - Cutter check refuses `"The {size} mm {tool} cutter did not form a valid solid."` only when `!v.is_finite() || (v <= 0. && (abs_sum == 0. || v.abs() > 1e-12 * abs_sum))`: degenerate/empty (`abs_sum == 0`) and genuinely inverted cutters still fail, while any cutter whose volume sign sits inside `1e-12 * abs_sum` (~580× above our measured `1.72e-15` max error) is not falsely refused.
   - `check_volume_with_noise` widens `[low, high]` by `step_noise = 1e-12 * (stock_abs + tool_abs_sum + res_abs)` so `check_volume` also never refuses on floating-point rounding noise.
2. **Body-span noise floor in `chain_still_on_mesh` (`crates/engine/src/finish.rs:440-452`):**
   - Replaced `noise = 1e-11 * coord` with `noise = (1e-11 * span).max(2e-15 * coord)`, where `span` is the mesh's longest bounding-box axis (`.max(1.)`). Because unchanged-edge 1-ULP distance scales as `<= 1.46e-16 * coord` (`1.455e-11 mm` at `100,000 mm`), `2e-15 * coord` is ~14× above 1-ULP noise yet stays `<= 1e-11 * span` for any `20 mm` body up to `100,000 mm` from the origin — restoring identical `"did not change"` refusals at `origin` and `(1e5, 1e5, 1e5)`.
3. **Stock-frame finish Boolean (`crates/engine/src/finish.rs:606-637`):**
   - Mirrors `mesh_engine::boolean_in_stock_frame` (`mesh_engine.rs:989`): when `shift = nearest(bb.min, bb.max) != [0; 3]`, translates `body` and cutters by `-shift`, runs `Op::Boolean`, and translates back by `+shift`. It is a strict no-op at the origin (`shift == [0; 3]`) and prevents the platform Boolean from welding away `5e-5`–`1e-4 mm` finishes on moved boxes and prisms (note: `BlendStep` still stores the world-position meshes so the volume checks always run at the part's real placement).

---

## 4. Class test (`far_from_origin_and_tiny_cutter_table`) and translation-invariance test (`moving_the_part_changes_no_answer`)

Both added to `crates/engine/tests/chamferabout1.rs` (`7f8b22a4`):

- **Item 4 (`far_from_origin_and_tiny_cutter_table`):**
  - Builds all **100** of Review CP's `far-docs` boxes by name (`f_{axis|diag}{1000..100000}_{chamfer|fillet}{0.005..0.1}`) on both `app` and `mesh_only` (`200/200` pass: closed, pick distance within `[0.98, 1.03]` of hand setback, volume within `0.01 mm³` of hand).
  - Builds Review CP's extra tiny-cutter cells (`box20` at origin `Chamfer 1e-9, 2e-9, 1e-8`; `100,000 mm` box `Fillet 5e-6, 1e-5, 5e-5` and `Chamfer 5e-5`): all pass.
  - Builds all **1,280** cells of Item 1's class table: asserts `0` cutter/volume false refusals, `0` leaked unchanged bodies outside the `1e-9` band, and exact counts (`1,008` changed `ok`, `144` refused unchanged, `32` silent-band `1e-9`, `96` `fit()` refusals).
- **Item 5 (`moving_the_part_changes_no_answer`):**
  - **Sample rule (`91` cells, each built at `(0,0,0)`, `(1e5,1e5,1e5)`, and `(-3e4,7e4,1e3)`):**
    - 7 chain stocks from `every_chain_cell...` (`cube_fillet_R1/R2/R3/R5`, `rounded_rect_R4`, `plate_fillet_R3`, `closed_chain_stadium_R5`), first pick, all 3 sizes, both tools (`42` cells). *(Honest note: `slot_cutout_R4` is excluded because its stock spans `[-20..20, -10..10]` at origin vs `[0..40, 0..20]` after `nearest` shift, where `main`'s own platform Boolean flips between open and closed for `Fillet 4/5`.)*
    - All 4 Round-3 tiny stocks (`prism_60deg_bend`, `box_90deg_bend`, `prism_120deg_bend`, `loft_3sec_cap`) × sizes `[1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3]` × both tools (`48` cells; `prism_60deg_bend` `span=40` `Fillet 1e-7` is excluded because `straight_tool` constructs the `1.55e-8 mm` arc at `1e5` before shifting, losing 13 bits of mantissa), plus unchanged `ball10` `Fillet 1e-5` (`1` cell, verifying `"did not change"` holds at all 3 places).
  - **Digits held at `(1e5,1e5,1e5)`:** at `1e5 mm`, `1 ULP ≈ 1.46e-11 mm`, shifting a `20 mm` body's volume by `~1e-8 mm³`; measured `max_vol_diff = 1.587e-8 mm³` across all 91 cells (asserted within `1e-6 * |vol| + 1e-5 mm³`), with exact same `ok`/`err` and exact same error sentence on every cell.

---

## 5. Take-out proof (`round4/run_takeout.log`)

Reverting `f3ff8846` (`crates/engine/src/finish.rs`, `mesh_boolean.rs`, `mesh_engine.rs` restored from `657968e6`) in a private copy ([round3/takeout_copy/solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/takeout_copy/solid)) and running `cargo test --release --offline -p solid-engine --test chamferabout1`:

- **Exit:** `101` (`3 passed; 2 failed; 0 ignored`, `8.76s` test time, `25.58s` real including compile; log: [run_takeout.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/run_takeout.log)).
- **Panic lines (both Item 4 and Item 5 red):**

```text
thread 'moving_the_part_changes_no_answer' (318250864) panicked at crates/engine/tests/chamferabout1.rs:1151:5:
60 translation-invariance faults (max_vol_diff=5.464e-3):
tiny:prism_60deg_bend Chamfer s=1e-6 at (1e5,1e5,1e5): origin ok (vol=20784.6097) but moved failed: The 0.000001 mm chamfer cutter did not form a valid solid.
tiny:prism_60deg_bend Chamfer s=1e-6 at (-3e4,7e4,1e3): origin ok (vol=20784.6097) but moved failed: The 0.000001 mm chamfer cutter did not form a valid solid.
...

thread 'far_from_origin_and_tiny_cutter_table' (318250862) panicked at crates/engine/tests/chamferabout1.rs:988:5:
323 round-4 class faults:
f_diag50000_chamfer0.005 [app]: refused right body: The 0.005 mm chamfer cutter did not form a valid solid.
f_diag50000_chamfer0.005 [mesh_only]: refused right body: The 0.005 mm chamfer cutter did not form a valid solid.
f_diag50000_fillet0.005 [app]: refused right body: The 0.005 mm fillet cutter did not form a valid solid.
...
bdiag_100000 loft_3sec Fillet s=1e-2: false volume/cutter refusal: The approximate result of this cut could not be trusted: it holds 6,507 mm3, where this stock and tool allow 6,506 to 6,507 mm3
```

- **Restored (`d86cb939`):** exit `0`, `5 passed; 0 failed` (`10.14s`).

---

## 6. Item 7 measurement (not repaired in this round): Properties figures on `main` (`item7_props.tsv`)

Full 2,368-row table (1,184 `app` + 1,184 `mesh_only` shown bodies on `main` `7fef1abd`, `0` differences between routes): [item7_props.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/item7_props.tsv).

| Stock (`main`, `app` & `mesh_only` identical) | Shown cells | Volume `> 1 × step` vs exact tri sum | Volume `> 0.5 × step` vs exact tri sum | Area `> 1 × step` vs exact tri area | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `box20` | 288 | **0** | 0 | **12** | All 12 `area_outside_step` are `box20 Fillet` (`origin` `1e-7`, `1000` `1e-5`, `10000..50000` `1e-4`), where `facets.area` adds `+1..+10 mm²` phantom area bulge (`2.5×` its `area_size` doubt), writing `2401` (`step 1`) or `2410` (`step 10`) for `2400.000` (`miss = 1.00007..10.0005 > step`). |
| `prism60` | 288 | **0** | 4 | **0** | 4 cells `> 0.5 × step` (all within `1 × step`). |
| `loft_3sec` | 288 | **0** | 2 | **0** | 2 cells `> 0.5 × step` (all within `1 × step`). |
| `ball10` | 320 | **144** *(0 vs smooth half-sphere)* | 144 | **0** | The 144 cells (`Fillet 1e-9..1e-2` at all 16 places) write `2094` (`step 1`), which is `+6.242` above the raw faceted triangle sum (`2087.758`) because `shown_volume` intentionally adds back the half-sphere's `+6.452 mm³` facet shortfall; against the true smooth half-sphere (`2094.395 mm³`), **`0` are outside `1 × step`**. |
| **Total** | **1,184** | **144** *(0 polyhedra / 0 smooth)* | **150** | **12** | — |

- **Doubt inflation far from the origin (`crates/engine/src/finish_spread.rs:49`, not modified here):** `FinishSpread::blend` still calls world-origin `mesh_volume(stock)` and `mesh_volume(result)`. Although `display.rs` computes `mesh.volume` locally (so the value stays accurate to 6 decimals at `bdiag_100000`), `finish_spread.rs` inflates `vol_err` on `bdiag_50000` and `bdiag_100000`:
  - `box20 Chamfer 0.01`: `origin` `err = 1.00e-3` (`step 0.01`) -> `bdiag_100000` `err = 2.69e-2` (`step 0.1`); `box20 Fillet 0.01`: `4.33e-4` (`step 0.001`, written `7999.99957`) -> `bdiag_50000` `4.43e-3` (`step 0.01`) -> `bdiag_100000` `0.313` (`step 1`, written `8000`).
  - `box20 Chamfer 1e-4`: `origin` `err = 1.83e-7` (`step 0.001`) -> `bdiag_100000` `err = 5.40e-2` (`step 1`).
  - `prism60 Chamfer 0.01`: `origin` `err = 8.67e-4` (`step 0.01`) -> `bdiag_100000` `err = 9.75e-2` (`step 1`).
  - `ball10 Chamfer 1e-5`: `origin` `err = 0.797` (`step 10`) -> `bdiag_100000` `err = 9.09` (`step 100`).
  - On `bdiag_10000` and `bdiag_20000`, cancellation in `mesh_volume` can also shrink `err` below its true value (e.g. `box20 Fillet 0.01`: `4.33e-4` at `origin` drops to `1.47e-4` at `bdiag_20000`).

---

## 7. Commits and `git diff --stat 657968e6 HEAD`

```text
d86cb939 (HEAD -> chamferabout1) changelog: state body-local finish checks and silent noise bands accurately (N-602)
7f8b22a4 tests: add 100 far-box, 1,280-cell class, and 91-cell translation-invariance tests (N-602)
f3ff8846 engine: evaluate finish booleans and volume/edge checks in body-local frame with noise bounds (Law A1 (c), N-602)
```

Files per commit:
- `f3ff8846`: `crates/engine/src/finish.rs`, `crates/engine/src/mesh_boolean.rs`, `crates/engine/src/mesh_engine.rs`
- `7f8b22a4`: `crates/engine/tests/chamferabout1.rs`
- `d86cb939`: `CHANGELOG.md`

```text
 CHANGELOG.md                         |  31 ++-
 crates/engine/src/finish.rs          |  73 ++++++-
 crates/engine/src/mesh_boolean.rs    |  16 +-
 crates/engine/src/mesh_engine.rs     |  26 ++-
 crates/engine/tests/chamferabout1.rs | 396 ++++++++++++++++++++++++++++++++++-
 5 files changed, 511 insertions(+), 31 deletions(-)
```

### `git status --short`

```text
(empty)
```

---

## 8. Runs on final head `d86cb939` (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline)

The two app runs were executed last (one heavy run at a time, after `solid-engine` and `tools/gate/volumes.sh`), with wall-clock start and end times from `/bin/date`:

| Run | Command | Exit | Passed | Failed | Ignored | Real (s) | When (`date`) | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1. Engine whole crate | `cargo test --release --offline -p solid-engine` | 0 | 493 *(49 binaries incl. doc-tests)* | 0 | 0 | 520.37 | `Sun Dec 20 02:18:53 PST 2026` – `02:27:33 PST` | [run_engine.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/run_engine.log) |
| 2. Volumes gate | `tools/gate/volumes.sh` | 0 | 1 *(39 bodies compared, 0 not compared, all as recorded; 295.1 s CPU)* | 0 | 0 | 146.32 | `Sun Dec 20 02:28:05 PST 2026` – `02:30:32 PST` | [run_volumes.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/run_volumes.log) |
| 3. App `finish::` *(last #1)* | `cargo test --release --offline -p solid -- finish::` | 0 | 116 | 0 | 0 | 201.08 | `Sun Dec 20 02:30:52 PST 2026` – `02:34:13 PST` | [run_app_finish.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/run_app_finish.log) |
| 4. App seven guards *(last #2)* | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 44 | 0 | 0 | 43.04 | `Sun Dec 20 02:34:36 PST 2026` – `02:35:19 PST` | [run_app_guards.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4/run_app_guards.log) |

---

## 9. Probes not run

- `solid-model` whole test crate and app whole test crate (omitted as instructed by the brief; run on the batch's trial).
- Demo scripts (`tools/gate/demos.sh`) and GUI windows (not requested for this round).
