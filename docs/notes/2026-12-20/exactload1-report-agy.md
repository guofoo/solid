# exactload1 Report

- **Branch / commits:** `exactload1` (`c44435c2`, `c239a249`) on today's `main` (`e8fd753f`); Stage 1 base table taken on `eed3b512`, delta table taken after fast-forward `git merge main` to `e8fd753f`.
- **Start (`date`):** `Sat Dec 19 19:27:44 PST 2026` (stopped by architect at `20:57` under machine load 28; resumed `Sun Dec 20 09:11:51 PST 2026`).
- **End (`date`):** `Sun Dec 20 12:45:42 PST 2026`.
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/loadX` (`git status --short` empty).
- **Evidence folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1/` (`progress.md`, `exact_profiles_replay.tsv`, `class_tests.tsv`, `class_binaries.tsv`, `table.tsv`, `table_binaries.tsv`, `runs_live.tsv`, `plain_reruns.tsv`, `item4_final_answers.tsv`, `stage2_bg5.tsv`, `stage2_runs.tsv`, `takeout_exact_profiles.log`, `model_whole_crate.log`, scripts).

---

## Stage 1 — Measurement and Ruling

### 1. How the allowance is decided (files and lines on `e8fd753f`)

- **First allowance:** `FIRST_ALLOWANCE = Duration::from_secs(5)` at [crates/engine/src/mesh_engine.rs:16](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/engine/src/mesh_engine.rs#L16), stored as `MeshEngine::first_allowance` (`mesh_engine.rs:57`, initialized at `mesh_engine.rs:563`).
  - Used by `MeshEngine::build` -> `MeshEngine::build_cancellable` (`mesh_engine.rs:590-612`):
    - When `solid.needs_pick_resolution()` (`mesh_engine.rs:595-608`), `build_named` runs with `self.first_allowance` (5 s); only if it gives up for time AND `solid` contains a `Hole | Holes | SketchHoles | RadialHole` node (`mesh_engine.rs:603-606`) does it retry with `LAST_ALLOWANCE`. Other named builds (e.g., `Chamfer 1` on `pillow-v1.solid`, `sketch_plane_query` on `hub.solid`) stop at `FIRST_ALLOWANCE`.
    - When `!solid.needs_pick_resolution()` (`mesh_engine.rs:612`), `BuildBudget::new(FIRST_ALLOWANCE)` is used directly.
  - Also used by `MeshEngine::refine` (`mesh_engine.rs:501`), as the notice threshold in `exact_until` (`mesh_engine.rs:209-214`) to fire `long_build` once `spent() >= first_allowance`, and for standalone kernel calls (such as STEP) in [vendor/csg_brep_model/src/engine.rs:363-370](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/vendor/csg_brep_model/src/engine.rs#L363-L370) (5 s CPU when `SOLID_TEST_HANG_SECONDS` is set, else 5 s wall clock).
- **Final allowance (display worker):** `LAST_ALLOWANCE = Duration::from_secs(120)` at [crates/engine/src/mesh_engine.rs:19](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/engine/src/mesh_engine.rs#L19).
  - Passed by `DisplayWorker`'s `exact_loop` -> `refine_body` ([crates/engine/src/display_worker.rs:451-467](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/engine/src/display_worker.rs#L451-L467)) -> `engine.refine_for(solid, preview, crate::mesh_engine::LAST_ALLOWANCE, cancelled)` (`mesh_engine.rs:504-505`).
  - Callers needing an explicit CPU allowance can also call `MeshEngine::build_within(&mut self, solid, allowance)` (`mesh_engine.rs:491`).
- **Unit and enforcement:**
  - **Primary unit: CPU seconds** in [vendor/csg_brep_model/src/work_time.rs:20-55](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/vendor/csg_brep_model/src/work_time.rs#L20-L55) (`WorkTime`), summing coordinator thread CPU (`makepad_hal::clock::thread_cpu_ns() - host_start`) and kernel worker thread CPU accumulated into `worker_ns` at worker checkpoints (`work_time.rs:44-46, 63-81`, called from `vendor/csg_brep_model/src/engine.rs:553-563, 750, 819, 893, 1073`).
  - **Secondary bound: wall-clock watchdog** (`wall_limit` at `work_time.rs:26, 31, 38`): `allowance * 3` by default (15 s for `FIRST_ALLOWANCE`, 360 s for `LAST_ALLOWANCE`), overridden by `SOLID_TEST_HANG_SECONDS` (`900` s from [tools/gate/hang-seconds](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/tools/gate/hang-seconds), exported by [tools/gate/cargo-runner.sh:6-7](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/tools/gate/cargo-runner.sh#L6-L7) via [.cargo/config.toml:1-2](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/.cargo/config.toml#L1-L2)).
  - **Reason strings** (`mesh_engine.rs:146-150`, [crates/engine/src/approximation.rs:6-8, 48-50](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/engine/src/approximation.rs#L6-L8)): `spent < allowance` -> `Approximation::Watchdog`; `spent >= allowance && allowance == LAST_ALLOWANCE` -> `Approximation::Stuck`; `spent >= allowance && allowance != LAST_ALLOWANCE` -> `Approximation::TimedOut` (`"the exact build timed out"` or `BuildError::out_of_time()` `"Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again."`).

---

### 2. Replay of `exact_profiles` (5× plain, 5× background priority on `eed3b512`)

Run on `2026-12-19` (`19:33–19:48`, `--test-threads=4`, `SOLID_TEST_HANG_SECONDS=900`, `/usr/bin/time -l`, full table in `exact_profiles_replay.tsv`). Note: taken on a loaded machine (five-minute load 17–31); a "plain" run there is not a calm-machine run.

| Mode & Run | Exit | Passed / Failed | Process CPU (user + sys) | Real (s) | Failed tests and reasons |
| --- | ---: | --- | ---: | ---: | --- |
| plain #1 | 0 | 9 / 0 | 168.09 s (167.59 + 0.50) | 83.32 | — |
| plain #2 | 0 | 9 / 0 | 158.41 s (158.02 + 0.39) | 77.97 | — |
| plain #3 | 0 | 9 / 0 | 164.95 s (164.55 + 0.40) | 86.10 | — |
| plain #4 | 101 | 8 / 1 | 166.45 s (166.00 + 0.45) | 83.92 | `the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them`: `exact_profiles.rs:24:5: v1: about 191560.57837421552 (Some("the exact build timed out"))` |
| plain #5 | 0 | 9 / 0 | 161.19 s (160.82 + 0.37) | 79.75 | — |
| bg #1 | 101 | 7 / 2 | 151.79 s (150.76 + 1.03) | 90.18 | `the_testers_resized_pillow_blocks...`: `v1: about 191560.578... (Some("the exact build timed out"))`; `the_pillow_block_base_resized...`: `exact_profiles.rs:97:33: base 100 off centre: about 181450.05399732792` |
| bg #2 | 101 | 6 / 3 | 122.30 s (121.50 + 0.80) | 59.62 | `the_testers_resized_pillow_blocks...` (`v1`, timed out); `the_pillow_block_base_resized...` (`exact_profiles.rs:97:33: base 110 centred: about 185597.18532389976`); `the_pillow_block_boss_raised...` (`exact_profiles.rs:24:5: 160: about 215560.57837421552 (Some("the exact build timed out"))`) |
| bg #3 | 101 | 5 / 4 | 103.11 s (102.33 + 0.78) | 56.05 | Same 3 as bg #2 + `turned_profiles_that_touch_the_axis_are_exact_even_a_hair_off_it` (`exact_profiles.rs:240:5: a ball 0 180: about 2087.757978973482 (Some("the exact build timed out"))`) |
| bg #4 | 101 | 6 / 3 | 115.20 s (113.89 + 1.31) | 124.63 | Same 3 as bg #2 |
| bg #5 | 101 | 6 / 3 | 116.22 s (114.89 + 1.33) | 103.18 | Same 3 as bg #2 |

---

### 3. The class, method notes, `table.tsv` counts, red rows, and plain-alone reruns

- **Method notes:**
  1. Binaries 1–20 on `eed3b512` (`copywords` through `part_references`, `table.tsv` rows tagged `eed3b512(2026-12-19)`) were run between `19:54` and `20:57` on 2026-12-19 with the machine's five-minute load between 17 and 31 and up to nine other workers' runs going. A "plain" run in those rows is not a run on a calm machine.
  2. **Starvation finding about `taskpolicy -b` under high load:** when stopped at `20:57` (five-minute load 28), `solid-model/patterns` at background priority had been running for 5 minutes at 2.6% of a core — on a machine that loaded, a background-priority process is starved rather than merely slowed on efficiency cores. On 2026-12-20 at calm load (five-minute load 6–13), `solid-model/patterns` finished at background priority in 28.66 s CPU (vs 23.05 s plain), and E-core slowdown across the remaining binaries was consistently 1.5×–3.5× CPU seconds.
  3. All runs on 2026-12-20 ran inside `( ulimit -t 3600; ... )`, with `sysctl -n vm.loadavg` recorded before every run and live row tracking in `runs_live.tsv`.
- **Counts (`scan_class.py`, `table.tsv`, `table_binaries.tsv`):**
  - **Base tree `eed3b512`:** **56 binaries** (`36` in `solid-model`, `20` in `solid-engine`), **605 test rows** in `table.tsv` (`197` static class tests asserting `.exact` / non-timeout from `MeshEngine::build`).
    - Plain: `605 ok`, `0 FAILED`.
    - Background priority: `602 ok`, **`3 FAILED`** (all 3 in `solid-model/exact_profiles`; `0` failures in all 20 `solid-engine` binaries and all other 35 `solid-model` binaries).
  - **Delta after fast-forward `git merge main` (`eed3b512..e8fd753f`):** 23 new/changed test targets inspected; **13 binaries** in the class (`6` in `solid-model`: `copywords`, `imported_step`, `loftnames`, `projection_history`, `round_part_dimensions`, `sweep_measures`; `7` in `solid-engine`: `copy_names`, `curved_wall_volumes`, `edge_members`, `exact`, `finish`, `hole_profiles`, `repeat_seed`), **135 test rows** (`41` static class tests).
    - Plain: `135 ok`, `0 FAILED`.
    - Background priority: `133 ok`, **`2 FAILED`** (both in `solid-model/round_part_dimensions`, where `hub.solid` crossed the 5 s first allowance on E-cores; `0` failures in `solid-engine`).

- **All red rows in `table.tsv` (5 rows across 2 binaries, all in `solid-model`):**

| Binary | Test | Tree | Plain | Bg | Plain CPU (s) | Bg CPU (s) | Load (1/5/15) | Reason |
| --- | --- | --- | --- | --- | ---: | ---: | --- | --- |
| `solid-model/exact_profiles` | `the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` | `eed3b512(2026-12-19)` | ok | FAILED | 183.36 | 118.04 | load5 17–31 | `exact_profiles.rs:24:5: v1: about 191560.57837421552 (Some("the exact build timed out"))` |
| `solid-model/exact_profiles` | `the_pillow_block_boss_raised_from_45_to_80_stays_exact_and_survives_undo_and_redo` | `eed3b512(2026-12-19)` | ok | FAILED | 183.36 | 118.04 | load5 17–31 | `exact_profiles.rs:24:5: 160: about 215560.57837421552 (Some("the exact build timed out"))` |
| `solid-model/exact_profiles` | `the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact` | `eed3b512(2026-12-19)` | ok | FAILED | 183.36 | 118.04 | load5 17–31 | `exact_profiles.rs:97:33: base 110 centred: about 185597.18532389976` (line 97 omits reason; probe verified `Refused(TimedOut)` at 5.255 s CPU) |
| `solid-model/round_part_dimensions` | `an_older_version_cannot_read_the_new_relation` | `e8fd753f` | ok | FAILED | 7.89 | 14.61 | plain 6.13 / bg 6.13 (L5) | `round_part_dimensions.rs:11:60: BuildError { message: "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.", kind: Refused(TimedOut) }` |
| `solid-model/round_part_dimensions` | `the_hub_keyway_holds_its_nearest_side_clearance_through_resize_save_and_undo` | `e8fd753f` | ok | FAILED | 7.89 | 14.61 | plain 6.13 / bg 6.13 (L5) | `round_part_dimensions.rs:11:60: BuildError { message: "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.", kind: Refused(TimedOut) }` |

- **Plain-alone reruns of every differing test (plus replay bg #3's `turned_profiles`, `plain_reruns.tsv`):**

| Binary | Test | Tree | Result | CPU (s) | Real (s) | Load (1 / 5 / 15) |
| --- | --- | --- | --- | ---: | ---: | --- |
| `solid-model/exact_profiles` | `the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` | `eed3b512` | ok | 6.80 | 6.86 | 7.53 / 7.17 / 7.99 |
| `solid-model/exact_profiles` | `the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact` | `eed3b512` | ok | 56.67 | 56.68 | 7.65 / 7.20 / 8.00 |
| `solid-model/exact_profiles` | `the_pillow_block_boss_raised_from_45_to_80_stays_exact_and_survives_undo_and_redo` | `eed3b512` | ok | 18.33 | 18.34 | 6.99 / 7.06 / 7.89 |
| `solid-model/exact_profiles` | `turned_profiles_that_touch_the_axis_are_exact_even_a_hair_off_it` | `eed3b512` | ok | 17.44 | 17.45 | 6.62 / 6.98 / 7.84 |
| `solid-model/round_part_dimensions` | `the_hub_keyway_holds_its_nearest_side_clearance_through_resize_save_and_undo` | `e8fd753f` | ok | 3.61 | 3.61 | 3.50 / 7.81 / 8.17 |
| `solid-model/round_part_dimensions` | `an_older_version_cannot_read_the_new_relation` | `e8fd753f` | ok | 1.98 | 1.99 | 3.50 / 7.81 / 8.17 |

---

### 4. Final answers through `DisplayWorker` for every red body (`probe_item4.rs`, `item4_final_answers.tsv`)

Measured with `DisplayWorker` (120 s CPU allowance, `hang-seconds` wait, `exact_cost`) both plainly (load5 `7.19`) and at background priority (load5 `6.65`). All 10 bodies ended **exact**:

| Test | Body | Exact (plain / bg) | Volume (mm³) | Plain CPU (s) | Bg CPU (s) | Bg past-5s notice (`retries`) |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| `exact_profiles::testers_resized` | `pillow-v1 Chamfer 1` | exact / exact | 191555.397846 | 2.857 | 10.209 | 1 |
| `exact_profiles::testers_resized` | `pillow-160 Chamfer 1` | exact / exact | 215555.397846 | 2.749 | 10.382 | 1 |
| `exact_profiles::testers_resized` | `pillow-h60 Chamfer 1` | exact / exact | 222167.666255 | 0.958 | 3.219 | 0 |
| `exact_profiles::base_resized` | `base 110 centred Chamfer 1` | exact / exact | 185592.405262 | 3.605 | 11.016 | 1 |
| `exact_profiles::base_resized` | `base 100 off centre Chamfer 1` | exact / exact | 181445.596912 | 3.880 | 10.882 | 1 |
| `exact_profiles::boss_raised` | `base 160 centred Chamfer 1` | exact / exact | 215555.397846 | 3.722 | 10.264 | 1 |
| `exact_profiles::turned_profiles` | `a ball 0 180` | exact / exact | 2094.395102 | 2.739 | 7.625 | 1 |
| `round_part_dimensions::hub_keyway` | `hub resized sketch_plane_query(5)` | exact / exact (`39` edges) | 136511.597302 | 3.096 | 7.427 | 1 |
| `round_part_dimensions::hub_keyway` | `hub resized tagged_solid_of(7)` | exact / exact | 135625.969374 | 3.368 | 9.323 | 1 |
| `round_part_dimensions::older_version` | `hub original sketch_plane_query(5)` | exact / exact (`39` edges) | 127675.867964 | 2.412 | 7.436 | 1 |

Every single failing body takes 2.4–3.9 s CPU on P-cores and 7.4–11.0 s CPU on E-cores — crossing the 5 s `FIRST_ALLOWANCE` on E-cores while finishing well inside the 120 s `LAST_ALLOWANCE`.

---

### 5. Tests that mean the first answer or count CPU (left alone)

No test in `crates/model/tests` or `crates/engine/tests` asserts that a body must be exact within `FIRST_ALLOWANCE` (5 s). All tests that measure CPU or counts, or explicitly test short allowances, already use `build_within` or `DisplayWorker` and were left untouched:

| File | Test(s) | What it checks / margin |
| --- | --- | --- |
| `crates/model/tests/exact_time.rs` | `patterns_of_cuts_and_bosses_and_their_neighbours_are_exact_and_count_their_work` (+ `#[ignore] where_the_time_goes`) | `exact_cost` + `build_within(..., 120s)`; asserts `cost.volume_integrals <= 200` (not a clock). |
| `crates/model/tests/command_time.rs` | `measure_the_designers_new_features`, `measure_the_knobs_reversed_hole_to_next` (both `#[ignore]`) | `exact_cost` measurement probes comparing `for_command().build` vs `build_within(..., 120s)`. |
| `crates/model/tests/many_holes.rs` | `forty_blind_and_a_hundred_through_holes_stay_exact` | `exact_cost` + `DisplayWorker` final answer (prints CPU and kernel counts; 120 s allowance). |
| `crates/engine/tests/exact_time.rs` | `plates_of_holes_and_pockets_are_exact_and_integrate_each_body_a_bounded_number_of_times` | `exact_cost` + `build_within(..., 120s)`; asserts `cost.faces_integrated <= {700, 3800, 1900, 700}` (~1.5× measured). |
| `crates/engine/tests/digits.rs` | `exact_bodies_keep_their_volume_to_the_bound` | `exact_cost` + `build_within(..., 120s)`; prints CPU/counts alongside volume bounds. |
| `crates/engine/tests/timeoutmask.rs` | 4 tests (`kept_torus_reused_at_zero_allowance...`, `fresh_torus_across_allowances...`, `chamfer_refusal_across_allowances...`, `named_chamfer_refusal_across_allowances...`) | `exact_cost` + `build_within` across `Duration::ZERO`, `1ms`, `5ms`, `hang()`; asserts zero kernel counts on reuse and exact-or-timeout across allowances. |

**Ruling:** Every red at background priority across all 56 base binaries and 13 delta binaries is `Approximation::TimedOut` from `FIRST_ALLOWANCE` (5 s CPU) running out, every body is exact on `DisplayWorker`'s final answer, no test asserts on elapsed time, and the repair is test-only. **Proceeded to Stage 2 on `e8fd753f`.**

---

## Stage 2 — Repair (tests only, on `e8fd753f`)

### Commits and diff file list

1. `c44435c2` — `tests: add DisplayWorker final-answer helper for model tests`
   - [crates/model/tests/support/display_final.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/model/tests/support/display_final.rs) (`+94` lines): `FinalSession` (reusing one `DisplayWorker`, monotonic revisions, `build` and `build_batch`) and `final_solid`. Waits on the `mpsc` wake channel up to `tools/gate/hang-seconds`, checks `take_failure()`, drains `poll_retry()`, and panics naming the pending bodies if the hang limit expires. No sleep, no literal deadline, no retry loop.
2. `c239a249` — `tests: use DisplayWorker final answer in exact_profiles, round_part_dimensions, and named_files`
   - [crates/model/tests/exact_profiles.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/model/tests/exact_profiles.rs) (`+53/-34`)
   - [crates/model/tests/round_part_dimensions.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/model/tests/round_part_dimensions.rs) (`+41/-33`)
   - [crates/model/tests/named_files.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/loadX/crates/model/tests/named_files.rs) (`+30/-23`; removes the `for _ in 0..2` rebuild loop)

Zero product source changes; zero expected figures changed; no changelog entry; no `crates/engine/tests` changes needed.

### Take-out on `exact_profiles`

Reverted `crates/model/tests/exact_profiles.rs` alone to `e8fd753f` (`MeshEngine::build`), built release, and ran at background priority (`ulimit -t 3600`, `--test-threads=4`, calm load `1.90 / 3.55 / 4.28`):
- **Result:** exit `101`, `5 passed; 4 failed; 0 ignored` (`32.53 s` real, `81.04 s` CPU).
- **Panic lines (`takeout_exact_profiles.log`):**
  - `thread 'the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact' (324990922) panicked at crates/model/tests/exact_profiles.rs:24:5: v1: about 191560.57837421552 (Some("the exact build timed out"))`
  - `thread 'the_pillow_block_boss_raised_from_45_to_80_stays_exact_and_survives_undo_and_redo' (324990923) panicked at crates/model/tests/exact_profiles.rs:24:5: v1: about 191560.57837421552 (Some("the exact build timed out"))`
  - `thread 'the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them' (324991467) panicked at crates/model/tests/exact_profiles.rs:23:78: v1: BuildError { message: "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.", ..., kind: Refused(TimedOut), ... }`
  - `thread 'turned_profiles_that_touch_the_axis_are_exact_even_a_hair_off_it' (324991471) panicked at crates/model/tests/exact_profiles.rs:240:5: a ball 0 360: about 4175.515957947023 (Some("the exact build timed out"))`
- Restored with `git checkout HEAD -- crates/model/tests/exact_profiles.rs`; `git status --short` verified empty.

### Stage 2 verification runs (release, offline, 4 threads, `ulimit -t 3600`, one at a time)

| Run | Exit | Passed | Failed | Ignored | Real (s) | CPU (s) | Load5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `solid-model/exact_profiles` bg #1–#5 (`stage2_bg5.tsv`) | 0 (5/5) | 9 (each) | 0 | 0 | 197.74–235.38 | 374.57–407.11 | 3.20–4.81 |
| `solid-model/round_part_dimensions` bg #1–#5 (`stage2_bg5.tsv`) | 0 (5/5) | 6 (each) | 0 | 0 | 13.52–17.81 | 18.11–26.81 | 4.20–4.48 |
| `solid-model/named_files` bg #1–#5 (`stage2_bg5.tsv`) | 0 (5/5) | 4 (each) | 0 | 0 | 94.35–118.54 | 70.98–90.96 | 3.84–5.70 |
| Take-out `exact_profiles` bg (`e8fd753f` file) | 101 | 5 | 4 | 0 | 32.53 | 81.04 | 3.55 |
| `cargo test --release --offline -p solid-model --no-fail-fast` (109 targets, `stage2_runs.tsv`) | 0 | 969 | 0 | 4 | 4532.90 | 6289.25 | 3.66 |

---

## What I did not run

- **The app's test binary (`-p solid`, including the seven guards `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::`, `tests::demo_lines::`):** explicitly excluded by the architect's 2026-12-20 header instruction #3 ("No run of the app's own test binary (`-p solid`) is yours in this task"). Verified by code inspection that our 4 test files contain no literal clock waits (`clocks.rs`), no `/tmp`/`temp_dir()`/`TMPDIR` (`temp_places.rs`), and no edits outside `crates/model/tests/`.
- **`solid-engine` whole crate in Stage 2:** not owed because no `solid-engine` binary was red in Stage 1 (0/20 on `eed3b512`, 0/7 on `e8fd753f`) and no file under `crates/engine/` was touched.
- **The 4 `#[ignore]` tests in `solid-model`:** left ignored in the standard `--no-fail-fast` run.
- **App launch, demo scripts, and `tools/gate/volumes.sh`:** not owed for a test-only repair (and forbidden by the brief's "No window is opened and the app is not started").
