# chamferabout1, round 3 (`657968e6`): the engineer's report (agy, 00:01 to 00:34), 2026-12-20

Saved by the architect from the engineer's `report3.md`. Its tables, probes and logs are in `chamferabout1-round3-evidence/`; the links below point into the engineer's session folder, which a reboot clears.

---

# chamferabout1, round 3 report: review CP's tiny-size finding (decision N-585)

- **Started:** `Sun Dec 20 00:01:30 PST 2026`
- **Finished:** `Sun Dec 20 00:34:21 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` on `chamferabout1` at `657968e6` (from `6df5f7f8`)
- **Comparison `main`:** `7fef1abd` (built in private archive [round3/main_archive/solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/main_archive/solid))
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/`

---

## 1. Tiny-size table before and after (`round3_tiny_*.tsv`)

Full tables: [round3_tiny_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/round3_tiny_main.tsv), [round3_tiny_head.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/round3_tiny_head.tsv), [round3_tiny_repaired.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/round3_tiny_repaired.tsv). Probe: [probe_round3.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/probe_round3.rs).

Generated from lists: sizes `1e-7, 1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3 mm` × `{Chamfer, Fillet}` × 5 stocks (`prism_60deg_bend`: 6-sided prism, 60° exterior bend; `box_90deg_bend`: 20 mm cube, 90° bend; `prism_120deg_bend`: 3-sided prism, 120° bend; `loft_3sec_cap`: bottom cap edge of 3-section loft `20→16→20`, 101.31° bend; `loft_3sec_side`: tapered side edge of 3-section loft `20→16→12`, 87.80° bend), built on both `MeshEngine::new()` (`app`) and `MeshEngine::mesh_only()` (`mesh_only`) (`70` cells × `2` routes = `140` rows; `0` status differences between `app` and `mesh_only` because all sizes are below `CHORD = 0.05 mm`).

### Counts (70 cells per route; `app` and `mesh_only` identical)

| Category | `main` (`7fef1abd`) | Previous `HEAD` (`6df5f7f8`) | Repaired (`657968e6`) |
| --- | ---: | ---: | ---: |
| Right on `main` (closed, `mid_dist ≈ hand_expected`) | 69 | 36 ok / **33 falsely refused** | **69 ok / 0 refused** |
| Unchanged on `main` (`loft_3sec_side Fillet 1e-7`, `mid_dist = 0`) | 1 (shown unchanged) | 1 refused (`did not change`) | **1 refused (`did not change`)** |
| 252-cell `chamferabout1` chain table (`mesh_only`) | — | 54+78 right, 72+37 refused, 11 closed over | **54+78 right, 72+37 refused, 11 closed over (unchanged)** |
| 456-cell bent-sweep + side-step noise table (`mesh_only`) | 80 unchanged/barely-changed shown | 80 refused (`did not change`) | **80 refused (`did not change`, 0 diffs vs `6df5f7f8`)** |

### Per-cell table (`app` route; every `ok` cell is closed `nm = 0`; `mesh_only` identical)

| Stock (bend) | Tool | Size (mm) | Hand setback (mm) | `main` (`mid_dist`, ratio) | `6df5f7f8` | `657968e6` (`mid_dist`) |
| --- | --- | ---: | ---: | --- | --- | --- |
| `prism_60deg_bend` (60.0°) | Chamfer | `1e-7` | `5.000e-8` | ok (`5.000e-8`, 1.000) | err (`did not change`) | **ok (`5.000e-8`)** |
| `prism_60deg_bend` (60.0°) | Chamfer | `1e-6` | `5.000e-7` | ok (`5.000e-7`, 1.000) | err (`did not change`) | **ok (`5.000e-7`)** |
| `prism_60deg_bend` (60.0°) | Chamfer | `1e-5` | `5.000e-6` | ok (`5.000e-6`, 1.000) | err (`did not change`) | **ok (`5.000e-6`)** |
| `prism_60deg_bend` (60.0°) | Chamfer | `2e-5` | `1.000e-5` | ok (`1.000e-5`, 1.000) | err (`did not change`) | **ok (`1.000e-5`)** |
| `prism_60deg_bend` (60.0°) | Chamfer | `5e-5..1e-3` | `2.500e-5..5.000e-4` | ok (ratio 1.000, 3 cells) | ok (3 cells) | **ok (3 cells)** |
| `prism_60deg_bend` (60.0°) | Fillet | `1e-7` | `1.547e-8` | ok (`2.517e-8`, 1.627) | err (`did not change`) | **ok (`2.517e-8`)** |
| `prism_60deg_bend` (60.0°) | Fillet | `1e-6` | `1.547e-7` | ok (`1.555e-7`, 1.005) | err (`did not change`) | **ok (`1.555e-7`)** |
| `prism_60deg_bend` (60.0°) | Fillet | `1e-5` | `1.547e-6` | ok (`1.555e-6`, 1.005) | err (`did not change`) | **ok (`1.555e-6`)** |
| `prism_60deg_bend` (60.0°) | Fillet | `2e-5` | `3.094e-6` | ok (`3.110e-6`, 1.005) | err (`did not change`) | **ok (`3.110e-6`)** |
| `prism_60deg_bend` (60.0°) | Fillet | `5e-5` | `7.735e-6` | ok (`7.776e-6`, 1.005) | err (`did not change`) | **ok (`7.776e-6`)** |
| `prism_60deg_bend` (60.0°) | Fillet | `1e-4..1e-3` | `1.547e-5..1.547e-4` | ok (ratio 1.005, 2 cells) | ok (2 cells) | **ok (2 cells)** |
| `box_90deg_bend` (90.0°) | Chamfer | `1e-7` | `7.071e-8` | ok (`7.071e-8`, 1.000) | err (`did not change`) | **ok (`7.071e-8`)** |
| `box_90deg_bend` (90.0°) | Chamfer | `1e-6` | `7.071e-7` | ok (`7.071e-7`, 1.000) | err (`did not change`) | **ok (`7.071e-7`)** |
| `box_90deg_bend` (90.0°) | Chamfer | `1e-5` | `7.071e-6` | ok (`7.071e-6`, 1.000) | err (`did not change`) | **ok (`7.071e-6`)** |
| `box_90deg_bend` (90.0°) | Chamfer | `2e-5..1e-3` | `1.414e-5..7.071e-4` | ok (ratio 1.000, 4 cells) | ok (4 cells) | **ok (4 cells)** |
| `box_90deg_bend` (90.0°) | Fillet | `1e-7` | `4.142e-8` | ok (`4.011e-8`, 0.968) | err (`did not change`) | **ok (`4.011e-8`)** |
| `box_90deg_bend` (90.0°) | Fillet | `1e-6` | `4.142e-7` | ok (`4.151e-7`, 1.002) | err (`did not change`) | **ok (`4.151e-7`)** |
| `box_90deg_bend` (90.0°) | Fillet | `1e-5` | `4.142e-6` | ok (`4.151e-6`, 1.002) | err (`did not change`) | **ok (`4.151e-6`)** |
| `box_90deg_bend` (90.0°) | Fillet | `2e-5` | `8.284e-6` | ok (`8.301e-6`, 1.002) | err (`did not change`) | **ok (`8.301e-6`)** |
| `box_90deg_bend` (90.0°) | Fillet | `5e-5..1e-3` | `2.071e-5..4.142e-4` | ok (ratio 1.000..1.002, 3 cells) | ok (3 cells) | **ok (3 cells)** |
| `prism_120deg_bend` (120.0°) | Chamfer | `1e-7` | `8.660e-8` | ok (`8.660e-8`, 1.000) | err (`did not change`) | **ok (`8.660e-8`)** |
| `prism_120deg_bend` (120.0°) | Chamfer | `1e-6` | `8.660e-7` | ok (`8.660e-7`, 1.000) | err (`did not change`) | **ok (`8.660e-7`)** |
| `prism_120deg_bend` (120.0°) | Chamfer | `1e-5` | `8.660e-6` | ok (`8.660e-6`, 1.000) | err (`did not change`) | **ok (`8.660e-6`)** |
| `prism_120deg_bend` (120.0°) | Chamfer | `2e-5..1e-3` | `1.732e-5..8.660e-4` | ok (ratio 1.000, 4 cells) | ok (4 cells) | **ok (4 cells)** |
| `prism_120deg_bend` (120.0°) | Fillet | `1e-7` | `1.000e-7` | ok (`1.002e-7`, 1.002) | err (`did not change`) | **ok (`1.002e-7`)** |
| `prism_120deg_bend` (120.0°) | Fillet | `1e-6` | `1.000e-6` | ok (`1.001e-6`, 1.001) | err (`did not change`) | **ok (`1.001e-6`)** |
| `prism_120deg_bend` (120.0°) | Fillet | `1e-5..1e-3` | `1.000e-5..1.000e-3` | ok (ratio 1.001, 5 cells) | ok (5 cells) | **ok (5 cells)** |
| `loft_3sec_cap` (101.31°) | Chamfer | `1e-7..1e-5` | `7.733e-8..7.733e-6` | ok (ratio 1.000, 3 cells) | err (3 cells) | **ok (3 cells)** |
| `loft_3sec_cap` (101.31°) | Chamfer | `2e-5..1e-3` | `1.547e-5..7.733e-4` | ok (ratio 1.000, 4 cells) | ok (4 cells) | **ok (4 cells)** |
| `loft_3sec_cap` (101.31°) | Fillet | `1e-7..1e-5` | `5.773e-8..5.773e-6` | ok (ratio 1.002..1.026, 3 cells) | err (3 cells) | **ok (3 cells)** |
| `loft_3sec_cap` (101.31°) | Fillet | `2e-5..1e-3` | `1.155e-5..5.773e-4` | ok (ratio 1.002, 4 cells) | ok (4 cells) | **ok (4 cells)** |
| `loft_3sec_side` (87.80°) | Chamfer | `1e-7..1e-5` | `6.934e-8..6.934e-6` | ok (ratio 0.982..1.004, 3 cells) | err (3 cells) | **ok (3 cells)** |
| `loft_3sec_side` (87.80°) | Chamfer | `2e-5..1e-3` | `1.387e-5..6.934e-4` | ok (ratio 1.000, 4 cells) | ok (4 cells) | **ok (4 cells)** |
| `loft_3sec_side` (87.80°) | Fillet | `1e-7` | `3.878e-8` | ok (`0.000`, **unchanged**) | err (`did not change`) | **err (`did not change`)** |
| `loft_3sec_side` (87.80°) | Fillet | `1e-6..2e-5` | `3.878e-7..7.756e-6` | ok (ratio 1.000, 3 cells) | err (3 cells) | **ok (3 cells)** |
| `loft_3sec_side` (87.80°) | Fillet | `5e-5..1e-3` | `1.939e-5..3.878e-4` | ok (ratio 1.000, 3 cells) | ok (3 cells) | **ok (3 cells)** |

---

## 2. Unchanged-edge noise measured (`round3_noise_*.tsv` and `probe_large_noise.rs`)

Full tables: [round3_noise_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/round3_noise_main.tsv), [round3_noise_head.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/round3_noise_head.tsv), [round3_noise_repaired.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/round3_noise_repaired.tsv). Scale probe: [probe_large_noise.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/probe_large_noise.rs).

Measuring exact `f64` distances from the picked chain's 16 interior sample midpoints (snapped from `source_positions`) to `main`'s result triangles across 8 bent Sweeps (`Fillet 0.01`, `Fillet 0.05`, `Chamfer 0.01`) and 5 side-step stocks (`456` cells total):

- **Unchanged closed edges (`46` cells at `coord ≈ 20..40 mm`):**
  - `min_sample_dist`: min `0.0`, median `0.0`, p95 `0.0`, max `0.0` mm.
  - `max_sample_dist`: max **`3.553e-15 mm`** (`~8.9e-17 * coord`, within 1 ULP of `f64`).
- **Unchanged open edges (`3` cells):** `min_sample_dist = 0.0`, `max_sample_dist = 8.882e-16 mm`.
- **Large-scale unchanged bent Sweeps (`Fillet 0.01`, `scale = 1..2500`, `coord ≈ 40..100,000 mm`):**
  - `scale = 1` (`coord ≈ 40`): `n = 4`, `max_min_d = 0.0`, `max_sample_d = 3.553e-15` (`8.88e-17 * coord`)
  - `scale = 10` (`coord ≈ 400`): `n = 4`, `max_min_d = 0.0`, `max_sample_d = 5.684e-14` (`1.42e-16 * coord`)
  - `scale = 100` (`coord ≈ 4,000`): `n = 4`, `max_min_d = 0.0`, `max_sample_d = 4.547e-13` (`1.14e-16 * coord`)
  - `scale = 1000` (`coord ≈ 40,000`): `n = 4`, `max_min_d = 0.0`, `max_sample_d = 3.638e-12` (`9.10e-17 * coord`)
  - `scale = 2500` (`coord ≈ 100,000`): `n = 2`, `max_min_d = 0.0`, `max_sample_d = 7.276e-12` (`7.28e-17 * coord`)
- **Barely-changed bent-sweep Fillets (`34` cells at `Fillet 0.05`):** `dv = 1.59e-5..5.57e-5 mm³` (< 0.1% of true volume removed), `min_sample_dist = 7.105e-4..7.107e-4 mm` = `3.43%` of `expected = 2.071e-2 mm` (below `0.05 * expected = 1.036e-3 mm`). All 34 remain refused with `"did not change"`.

---

## 3. Form of the threshold and why (`crates/engine/src/finish.rs:433-448`)

In `chain_still_on_mesh` and nowhere else:

```rust
let coord = mid[0].abs().max(mid[1].abs()).max(mid[2].abs()).max(1.);
let noise = 1e-11 * coord;
let thresh = (0.05 * expected).min(1e-2);
if thresh <= noise {
    continue;
}
if mesh_distance_below(mesh, mid, thresh) {
    return true;
}
```

- **Why:**
  - `thresh = (0.05 * expected).min(1e-2)` is strictly less than `expected` at every size (never clamped up above `expected`) and retains the `5%` margin that catches both `0.0 mm` unchanged edges and the `3.43%`-setback barely-changed bent-sweep Fillets (`0.05`).
  - `noise = 1e-11 * coord` sits ~70,000× above the measured `<= 1.42e-16 * coord` floating-point noise on unchanged edges across all scales (`40..100,000 mm`), while still leaving room below `0.05 * expected` for every cell down to `1e-7 mm` on `20 mm` stocks (even `prism_60deg_bend` Fillet `1e-7`, where `thresh = 7.735e-10 > noise = 2.0e-10`, and `loft_3sec_side` Fillet `1e-7`, where `thresh = 1.939e-9 > noise = 9.0e-11`, so the genuinely unchanged edge is still caught).
  - Where `thresh <= noise` (i.e. `expected <= 2e-10 * coord`), there is no room for a threshold that is both above `noise` and at most `5%` of `expected`, so the sample is skipped (`continue`) and the row is shown as `main` shows it (N-511).
- **Sizes where the check does not refuse (`0.05 * expected <= 1e-11 * coord`):**
  - On a `20 mm` body (`coord = 20`, `noise = 2.0e-10 mm`):
    - 90° bend: Chamfer `<= 5.66e-9 mm`, Fillet `<= 9.66e-9 mm` (note: on `main`, `fit()` already refuses Box 20 Fillet at `<= 1e-8 mm`; Chamfer builds right down to `1e-12 mm` and is no longer falsely refused).
    - 60° bend: Chamfer `<= 8.00e-9 mm`, Fillet `<= 2.59e-8 mm`.
    - 120° bend: Chamfer `<= 4.62e-9 mm`, Fillet `<= 4.00e-9 mm`.
  - On a `100,000 mm` body (`coord = 1e5`, `noise = 1.0e-6 mm`): 90° Chamfer `<= 2.83e-5 mm`, 90° Fillet `<= 4.83e-5 mm`.

---

## 4. Take-out proof (`round3/run_takeout.log`)

Reverting `50b12de0` (restoring `let thresh = (0.05 * expected).clamp(1e-5, 1e-2);`) in a private copy ([round3/takeout_copy/solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/takeout_copy/solid)) and running `cargo test --release --offline -p solid-engine --test chamferabout1`:

- **Exit:** `101` (`2 passed; 1 failed; 0 ignored`, `0.81s` test time, `169.72s` real including compile; log: [run_takeout.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/run_takeout.log)).
- **Panic lines:**

```text
thread 'tiny_finishes_build_to_hand_setback_and_unchanged_edges_still_fail' (316945552) panicked at crates/engine/tests/chamferabout1.rs:714:5:
66 tiny-size faults:
prism_60deg_bend Chamfer s=1e-7 [app]: refused right body: The 0.0000001 mm chamfer did not change one of the selected edges.
prism_60deg_bend Chamfer s=1e-7 [mesh_only]: refused right body: The 0.0000001 mm chamfer did not change one of the selected edges.
prism_60deg_bend Chamfer s=1e-6 [app]: refused right body: The 0.000001 mm chamfer did not change one of the selected edges.
prism_60deg_bend Chamfer s=1e-6 [mesh_only]: refused right body: The 0.000001 mm chamfer did not change one of the selected edges.
prism_60deg_bend Chamfer s=1e-5 [app]: refused right body: The 0.00001 mm chamfer did not change one of the selected edges.
prism_60deg_bend Chamfer s=1e-5 [mesh_only]: refused right body: The 0.00001 mm chamfer did not change one of the selected edges.
prism_60deg_bend Chamfer s=2e-5 [app]: refused right body: The 0.00002 mm chamfer did not change one of the selected edges.
...
```

- **Restored (`657968e6`):** exit `0`, `3 passed; 0 failed` (`0.75s`).

---

## 5. Smallest Fillet / Chamfer sizes across tracked parts, demos, and tests

- **Tracked `.solid` files (`git ls-files '*.solid'`, 1,345 files, 558 finish rows):** **`0` under `0.001 mm`**.
  - Overall smallest: **`0.5 mm`** (`docs/notes/2026-12-06/by-hand-11/parts/confuse.solid`, `hinge*.solid`, `shaft*.solid`, etc., 16 rows).
  - Smallest under `crates/model/`: **`1.0 mm`** (`crates/model/tests/copywords/chamfer.solid`, 116 finish rows total).
  - Smallest under `demos/`: **`5.0 mm`** (`demos/fixtures/history-plate.solid`, 4 finish rows total; `demos/*.sh` smallest `1.0 mm`).
  - Under `crates/engine/`: `0` `.solid` files.
- **Rust test sources in `crates/model/` (`src/` and `tests/`):** **`0` under `0.001 mm`** (smallest: `0.5 mm` `set_fillet` in `crates/model/tests/refgone.rs:902`, `0.999 mm` in `crates/model/tests/lever_fillet/widths.rs:286`, `1.0 mm` in `command_picks.rs:40` and `finish.rs:71-72`). Accordingly, **0 model test binaries** hold a finish under `0.001 mm`.
- **Rust test sources in `crates/engine/tests/` (excluding our new `chamferabout1.rs` tiny-size test):** **`0` under `0.001 mm`** (smallest: `0.001 mm` Chamfer in `crates/engine/tests/finish.rs:757`, `0.04 mm` Fillet in `crates/engine/tests/names.rs:112`, `0.1 mm` Chamfer in `crates/engine/tests/common/facet_cases.rs:129`).

---

## 6. Commits and `git diff --stat 6df5f7f8 HEAD`

```text
657968e6 (HEAD -> chamferabout1) changelog: fix window figure, cylinder radius wording, and tiny-setback scope (N-585)
df03d821 tests: add tiny-size setback table and bent-sweep unchanged checks to chamferabout1 (N-585)
50b12de0 engine: scale chain_still_on_mesh threshold below setback and above coordinate noise (N-585)
```

Files per commit:
- `50b12de0`: `crates/engine/src/finish.rs`
- `df03d821`: `crates/engine/tests/chamferabout1.rs`
- `657968e6`: `CHANGELOG.md`

```text
 CHANGELOG.md                         |  16 ++--
 crates/engine/src/finish.rs          |  12 ++-
 crates/engine/tests/chamferabout1.rs | 177 ++++++++++++++++++++++++++++++++++-
 3 files changed, 196 insertions(+), 9 deletions(-)
```

### `git status --short`

```text
(empty)
```

---

## 7. Runs on final head `657968e6` (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline)

| Run | Exit | Passed | Failed | Ignored | Real (s) | Log |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-engine` (49 binaries) | `0` | 491 | 0 | 0 | 396.34 | [run_engine.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/run_engine.log) |
| `cargo test --release --offline -p solid -- finish::` | `0` | 116 | 0 | 0 | 256.05 | [run_app_finish.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/run_app_finish.log) |
| Seven app source guards (`seam`, `clocks`, `temp_places`, `sources`, `new_features`, `window`, `demo_lines`) | `0` | 44 | 0 | 0 | 100.61 | [run_app_guards.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/run_app_guards.log) |
| `tools/gate/volumes.sh` (39 bodies compared, 0 not compared, all as recorded) | `0` | 39 | 0 | 0 | 161.49 | [run_volumes.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/run_volumes.log) |

---

## 8. Probes not run

- `solid-model` whole test crate (omitted as instructed by the brief; `0` model test binaries contain a finish under `0.001 mm`).
- App whole test crate, demo scripts (`tools/gate/demos.sh`), and GUI windows (not requested for this round).
