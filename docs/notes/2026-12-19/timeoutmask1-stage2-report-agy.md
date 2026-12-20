# timeoutmask1 stage 2 (N-475): the agy engineer's report

Handed back on 2026-12-19 at 02:19; saved here at once. Kept as it came.

---

# timeoutmask1, stage 2: repair report (decision N-475)

- **Start / end (`date`):** `Sat Dec 19 00:07:09 PST 2026` / `Sat Dec 19 02:19:18 PST 2026`
- **Branch / HEAD:** `timeoutmask1` at `bd36f4fe` (branched from `main` at `7be43e80`)
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
- **Tables beside this report:** `stage2_sweep.tsv`, `stage2_sweep_engine.tsv`, `stage2_sweep_heavy.tsv`, `recheck_shard1.tsv`–`recheck_shard4.tsv`, `still_timeout_after_a.tsv`
- **Logs beside this report:** `sweep_engine.log`, `sweep_heavy.log`, `recheck_sweep.log`, `recheck_sweep234.log`, `takeout1.log`, `takeout1_int.log`, `takeout2.log`, `takeout3.log`, `run1_engine.log`, `run2_model.log`, `run3_app.log`, `run4_volumes.log`, `run5_build.log`, `run5_demos.log`

---

## 1. Sweep summary (gate check before commit, plus full re-sweep)

### 1a. Initial sweep (`stage2_sweep.tsv`: 27 recipes × 41 allowance values × 2 allowances = 2,214 cells)

Every recipe from Stage 1's `finding1.tsv` (16 recipes) plus 11 longer multi-checkpoint recipes (Shell on filleted box, Fillet of many edges, Pattern of Holes, exact Loft, exact Sweep, two round Booleans, drafted frustum Shell, exact Cylinder-Cylinder Boolean, and the three heaviest parts of `volumes_cpu.tsv`: `cover-6x4.solid`, `knob2.solid`, `knob-hole-timeout.solid`) was swept across 41 values from `0` to `1.10×` the recipe's own CPU at both `first` and `last` allowances:

- **Totals (`stage2_sweep.tsv`):** `truth = 1074`, `timeout = 1140`, **`other = 0`** (171 cells hit `exp=true` and returned `truth` instead of a masked timeout).
- **Kept exact body reused at `0 ms` (`VERIFY_KEPT`):** `chamfer_varying_angle_tee_r6` returned `Ok(exact, vol=17378.107464)` at `allow=0.000ms`, `spent=0.006ms`, `exp=true`, `to=false`, `pre=Ready(exact=true,vol=17378.107)`.
- **Three timeout-preservation tests pass unchanged:** `a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers`, `elapsed_time_and_cpu_exhaustion_give_distinct_final_answers`, and `a_retired_exact_worker_keeps_a_verified_named_preview` all passed without modification (also verified in Run 1 on final head `bd36f4fe`).

| Recipe | Allowance | `truth` | `timeout` | `other` |
| --- | --- | ---: | ---: | ---: |
| `chamfer_varying_angle_tee_r1.5` | first | 8 | 33 | 0 |
| `chamfer_varying_angle_tee_r1.5` | last | 4 | 37 | 0 |
| `chamfer_varying_angle_tee_r6` | first | 1 | 40 | 0 |
| `chamfer_varying_angle_tee_r6` | last | 1 | 40 | 0 |
| `chamfer_width_box_25mm` | first | 29 | 12 | 0 |
| `chamfer_width_box_25mm` | last | 31 | 10 | 0 |
| `loft_circle_to_rect` | first | 40 | 1 | 0 |
| `loft_circle_to_rect` | last | 40 | 1 | 0 |
| `shell_blind_pocket_3mm` | first | 37 | 4 | 0 |
| `shell_blind_pocket_3mm` | last | 37 | 4 | 0 |
| `fillet_too_large_cyl_r10` | first | 5 | 36 | 0 |
| `fillet_too_large_cyl_r10` | last | 7 | 34 | 0 |
| `finish_108_edges` | first | 0 | 41 | 0 |
| `finish_108_edges` | last | 0 | 41 | 0 |
| `shell_non_outermost_ledge` | first | 7 | 34 | 0 |
| `shell_non_outermost_ledge` | last | 8 | 33 | 0 |
| `shell_beyond_cavity_tagged` | first | 40 | 1 | 0 |
| `shell_beyond_cavity_tagged` | last | 40 | 1 | 0 |
| `hole_counterbore_inverted` | first | 40 | 1 | 0 |
| `hole_counterbore_inverted` | last | 40 | 1 | 0 |
| `sketch_zero_thickness_wall` | first | 40 | 1 | 0 |
| `sketch_zero_thickness_wall` | last | 39 | 2 | 0 |
| `box_zero_width` | first | 40 | 1 | 0 |
| `box_zero_width` | last | 40 | 1 | 0 |
| `sketch_two_points` | first | 40 | 1 | 0 |
| `sketch_two_points` | last | 40 | 1 | 0 |
| `sphere_negative_radius` | first | 40 | 1 | 0 |
| `sphere_negative_radius` | last | 40 | 1 | 0 |
| `torus_50_15` | first | 32 | 9 | 0 |
| `torus_50_15` | last | 33 | 8 | 0 |
| `repeated_named_hole` | first | 41 | 0 | 0 |
| `repeated_named_hole` | last | 2 | 39 | 0 |
| `long_shell_filleted_box` | first | 8 | 33 | 0 |
| `long_shell_filleted_box` | last | 8 | 33 | 0 |
| `long_fillet_many_edges` | first | 14 | 27 | 0 |
| `long_fillet_many_edges` | last | 18 | 23 | 0 |
| `long_pattern_of_holes` | first | 41 | 0 | 0 |
| `long_pattern_of_holes` | last | 4 | 37 | 0 |
| `long_loft_exact` | first | 11 | 30 | 0 |
| `long_loft_exact` | last | 11 | 30 | 0 |
| `long_sweep_exact` | first | 4 | 37 | 0 |
| `long_sweep_exact` | last | 4 | 37 | 0 |
| `long_boolean_two_round` | first | 40 | 1 | 0 |
| `long_boolean_two_round` | last | 40 | 1 | 0 |
| `long_drafted_frustum_shell` | first | 9 | 32 | 0 |
| `long_drafted_frustum_shell` | last | 7 | 34 | 0 |
| `long_boolean_two_cylinders` | first | 5 | 36 | 0 |
| `long_boolean_two_cylinders` | last | 5 | 36 | 0 |
| `tools/gate/parts/cover-6x4.solid` | first | 1 | 40 | 0 |
| `tools/gate/parts/cover-6x4.solid` | last | 1 | 40 | 0 |
| `tools/gate/parts/knob2.solid` | first | 0 | 41 | 0 |
| `tools/gate/parts/knob2.solid` | last | 1 | 40 | 0 |
| `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` | first | 0 | 41 | 0 |
| `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` | last | 0 | 41 | 0 |
| **Total** | **all** | **1074** | **1140** | **0** |

### 1b. Full re-sweep after `attempt_exact(..., stop)` fix (`recheck_shard1..4.tsv`: 27 recipes × 41 values via `build_within` = 1,107 cells)

While writing the Stage 2 tests, `exact_until` (`mesh_engine.rs:168`) was found to pass `&bounded_stop` (which checks `stop() || deadline.expired()`) as the second argument to `attempt_exact`. Because `attempt_exact` calls `check_cancelled(stop)?` on every non-`FeatureRefusal` `Err(failure)`, any expired `Unsupported` refusal (e.g. Loft, Shell, `fillet_too_large_cyl_r10`, `finish_108_edges`, `shell_non_outermost_ledge`) or late input error (`hole_off_body`) was still being overwritten into `Err(Cancelled)` -> `Refinement::TimedOut`. Changing line 168 to pass user `stop` (while `exact.build` still receives `&bounded_stop`) eliminated that leak; a full 27-recipe × 41-value re-sweep via `build_within` confirmed **`other = 0`** across all 1,107 cells (and raised `finish_108_edges` from `0/41` to `32/9`, `fillet_too_large_cyl_r10` from `5/36` to `33/8`, and `shell_non_outermost_ledge` from `7/34` to `32/9`):

| Recipe | `truth` | `timeout` | `other` |
| --- | ---: | ---: | ---: |
| `chamfer_width_box_25mm` | 39 | 2 | 0 |
| `loft_circle_to_rect` | 40 | 1 | 0 |
| `shell_blind_pocket_3mm` | 37 | 4 | 0 |
| `fillet_too_large_cyl_r10` | 33 | 8 | 0 |
| `finish_108_edges` | 32 | 9 | 0 |
| `shell_non_outermost_ledge` | 32 | 9 | 0 |
| `shell_beyond_cavity_tagged` | 40 | 1 | 0 |
| `hole_counterbore_inverted` | 40 | 1 | 0 |
| `sketch_zero_thickness_wall` | 40 | 1 | 0 |
| `box_zero_width` | 40 | 1 | 0 |
| `sketch_two_points` | 40 | 1 | 0 |
| `sphere_negative_radius` | 40 | 1 | 0 |
| `torus_50_15` | 39 | 2 | 0 |
| `repeated_named_hole` | 34 | 7 | 0 |
| `long_loft_exact` | 40 | 1 | 0 |
| `chamfer_varying_angle_tee_r1.5` | 31 | 10 | 0 |
| `chamfer_varying_angle_tee_r6` | 37 | 4 | 0 |
| `long_shell_filleted_box` | 0 | 41 | 0 |
| `long_fillet_many_edges` | 24 | 17 | 0 |
| `long_pattern_of_holes` | 0 | 41 | 0 |
| `long_sweep_exact` | 40 | 1 | 0 |
| `long_boolean_two_round` | 40 | 1 | 0 |
| `long_drafted_frustum_shell` | 39 | 2 | 0 |
| `long_boolean_two_cylinders` | 0 | 41 | 0 |
| `tools/gate/parts/cover-6x4.solid` | 0 | 41 | 0 |
| `tools/gate/parts/knob2.solid` | 0 | 41 | 0 |
| `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` | 0 | 41 | 0 |
| **Total** | **777** | **330** | **0** |

---

## 2. Commits on `timeoutmask1`

Five commits on `timeoutmask1` above `7be43e80`; zero changes under `vendor/` or `app/` (no app test asserted masked timeout words). Production changes stay strictly in `crates/engine/src/mesh_engine.rs` (`exact_until` lines 168–191, `build_named` lines 358–389, `build_cancellable` line 556, and `stopped_for_time` at lines 597–606, clear of the `aboutdigits1`/`copysay1` ranges 782–910 and 1015):

1. `57abec4d` — `engine: keep late exact answers and preserve cancellation (timeoutmask1, N-475)`
   - `crates/engine/src/mesh_engine.rs` (+35 / -6): adds `stopped_for_time`, gates `exact_until` timeout/retirement and `testtime` classification on `expired && stopped_for_time(&result)`, replaces `timed_out |= deadline.expired()` in `build_named` with `resolve_timed_out`, and adds `!matches!(e.kind, BuildErrorKind::Cancelled)` guards at `build_named` (`:377`, `:384`) and `build_cancellable` (`:556`).
2. `d5ee3eb8` — `engine: pass user stop to attempt_exact so late refusals and input errors stay unmasked (timeoutmask1, N-475)`
   - `crates/engine/src/mesh_engine.rs` (+1 / -1): passes user `stop` (not `&bounded_stop`) as the second argument to `attempt_exact` on line 168.
3. `9e741c87` — `engine: add timeoutmask1 tests for late bodies, refusals, work counts, and cancellation (N-475)`
   - `crates/engine/src/mesh_engine.rs` (+336, appended at end of `mod tests`)
   - `crates/engine/tests/timeoutmask.rs` (+139)
4. `7d9e5163` — `engine: tighten fresh-torus exact-only CPU window in timeoutmask test`
   - `crates/engine/tests/timeoutmask.rs` (+10 / -6): subtracts `mesh_only()` preview CPU so `fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu` fails on content when T(a) is taken out.
5. `bd36f4fe` — `changelog: document timeoutmask1 repair and remaining T(b) cases (N-475)`
   - `CHANGELOG.md` (+20): adds user-facing entry under `## v0.34.6 (in work, untagged)` and notes T(b) remaining open (2 of 6 cases).

Total branch diff (`git diff --stat 7be43e80..HEAD`): 3 files changed, 535 insertions(+), 7 deletions(-).

---

## 3. Permanent tests and take-out proofs

### Tests added

- **`crates/engine/src/mesh_engine.rs` (`mod tests`):**
  1. `mesh_engine::tests::late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances`:
     - Table across both allowances (`FIRST_ALLOWANCE` / `Approximation::TimedOut` and `LAST_ALLOWANCE` / `Approximation::Stuck`) for `torus_50_15` (`222066.099 mm³`) and `repeated_named_hole` (`23434.513 mm³`, asserting kept-body reuse work `WorkTime::spent() < base_cpu / 10`, N-078 compliant, no wall-clock assertions).
     - Fresh 32-step CPU scan asserting `budget.expired() == true` + exact truth on 5 recipes: `torus_50_15` (exact body + volume), `chamfer_width_box_25mm` (`FeatureRefusal::FinishWidth` exact sentence), `hole_counterbore_inverted` (`FeatureRefusal::RecessDiameter` exact sentence), `loft_circle_to_rect` (`Unsupported` reason containing `"round and a straight-sided"`), and `hole_off_body` (input error containing `"no longer meets"`, `!gave_up_for_time()`).
  2. `mesh_engine::tests::superseded_graph_construction_stays_cancelled_after_exact_timeout`:
     - Exercises the edge-triggered `polls.get() == limit` stop from `crates/engine/tests/finish.rs:757` on both the unnamed cached boolean (`build_cancellable:556`) and a named body (`build_named:378`) after an exact timeout, asserting `BuildErrorKind::Cancelled`, `!gave_up_for_time()`, and zero extra `stop` polls.
- **`crates/engine/tests/timeoutmask.rs`** (separate integration binary with `COST_LOCK` mutex around process-global `exact_cost`):
  3. `kept_torus_reused_at_zero_allowance_keeps_exact_body_and_spends_no_kernel_work`
  4. `fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu`
  5. `late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door`

### Take-out proofs (each part reverted cleanly, tested, then restored)

1. **Take-out 1 — revert T(a) in `exact_until` and `build_named` (`takeout1.log`, `takeout1_int.log`):**
   - `mesh_engine::tests::late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` (**0 passed; 1 failed**):
     ```
     thread 'mesh_engine::tests::late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances' (300008748) panicked at crates/engine/src/mesh_engine.rs:1212:17:
     torus at first allowance discarded finished exact body
     ```
   - `timeoutmask` integration tests (**0 passed; 3 failed**):
     ```
     thread 'fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu' (300030691) panicked at crates/engine/tests/timeoutmask.rs:96:5:
     expected fresh torus to keep its exact body when finishing past its allowance (exact_base=17.378ms, base=ExactCost { booleans: 0, volume_integrals: 0, faces_integrated: 0, cpu: 38.78ms })
     ```
     ```
     thread 'kept_torus_reused_at_zero_allowance_keeps_exact_body_and_spends_no_kernel_work' (300030692) panicked at crates/engine/tests/timeoutmask.rs:39:5:
     kept torus returning after zero allowance was discarded: Some("the exact build timed out")
     ```
     ```
     thread 'late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door' (300030693) panicked at crates/engine/tests/timeoutmask.rs:139:5:
     expected the 25 mm chamfer refusal to return its own words after spending past its allowance
     ```
2. **Take-out 2 — revert `attempt_exact` second argument on line 168 back to `&bounded_stop` (`takeout2.log`):**
   - `mesh_engine::tests::late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` (**0 passed; 1 failed**):
     ```
     thread 'mesh_engine::tests::late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances' (300093906) panicked at crates/engine/src/mesh_engine.rs:1411:13:
     loft_circle_to_rect: never observed a late truth after budget expired (base_cpu=62.834µs)
     ```
3. **Take-out 3 — revert T(c) `BuildErrorKind::Cancelled` guards at `build_named:377,384` and `build_cancellable:556` (`takeout3.log`):**
   - `mesh_engine::tests::superseded_graph_construction_stays_cancelled_after_exact_timeout` (**0 passed; 1 failed**):
     ```
     thread 'mesh_engine::tests::superseded_graph_construction_stays_cancelled_after_exact_timeout' (300120969) panicked at crates/engine/src/mesh_engine.rs:1442:13:
     unnamed limit=5: expected Cancelled, got Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.
     ```

---

## 4. The command at the door (hidden window vs engine proof)

A late post-checkpoint refusal could **not** be reproduced deterministically in a hidden private window on an unmodified release build without a slow machine:
- `MeshEngine::for_command()` runs with `FIRST_ALLOWANCE = 5 s` and `exact.reuse_kept = true`.
- On an already-built part, `kept::find` reuses the stock in `~0.005 ms`, and modifier refusals (`FinishWidth` on a 25 mm Chamfer at `~3.9 ms`; `RecessDiameter` at `~1.3 ms`) finish three orders of magnitude under 5 s.
- On an unkept stock exceeding 5 s CPU (e.g. `cover-6x4.solid` at `~8.8 s` or `knob2.solid` at `~16–20 s`), the kernel hits a cooperative stop checkpoint inside the stock build at 5 s and stops early for time (`Refinement::TimedOut`, T(b)), before reaching the modifier's validation. Hitting a late *completed* refusal on an unmodified 5 s binary requires the stock's last checkpoint to land inside the 2–4 ms validation window immediately before `5.000 s` of thread CPU (< 0.1% window, core-frequency dependent).

**Verified at the engine's answer and app door (`step5_notes.md`):**
- `app/src/finish.rs:635` checks `Err(err) if err.gave_up_for_time() && !pending.repair => None` (inserts the modifier row under N-088) vs `Err(err) => return Some(err.message)` (refuses command, inserts no row). `app/src/patterns.rs:1019` uses the same `BuildError::gave_up_for_time` gate for radial Hole patterns.
- Before T(a), a late 25 mm Chamfer refusal (`FinishWidth`) was replaced by `BuildError::out_of_time()` (`gave_up_for_time() == true`), causing `finish.rs:635` to insert a broken Chamfer row.
- After T(a), `late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door` (`crates/engine/tests/timeoutmask.rs`) and `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` verify that when the 25 mm Chamfer refusal completes after its allowance, the engine returns `Err(InvalidFeature(FinishWidth))` with `"The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."` and `err.gave_up_for_time() == false`, so `finish.rs:635` refuses the command and creates no row.

---

## 5. Runs on final head `bd36f4fe`

All runs executed sequentially on final head `bd36f4fe` with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline:

| Run | Command | Exit | Passed | Failed | Ignored | Real (s) | CPU user / sys (s) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 (`solid-engine`) | `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 473 (46 suites) | 0 | 0 | 379.64 | 608.50 / 38.60 |
| 2 (`solid-model` 4 suites) | `cargo test --release --offline -p solid-model --test volumes --test named_files --test legacy_hole_open --test history` | 0 | 33 (13+4+5+11) | 0 | 0 | 396.46 | 312.35 / 6.35 |
| 3 (`solid` targeted + 7 source guards) | `cargo test --release --offline -p solid -- finish:: patterns:: tree_menu:: deferred_input:: tests::new_features:: tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines::` | 0 | 231 | 0 | 0 | 501.92 | 1510.82 / 93.15 |
| 4 (`volumes.sh`) | `sh tools/gate/volumes.sh` | 0 | 39 bodies compared | 0 | 0 | 273.90 | 225.53 / 1.87 (227.3 s reported) |
| 5 prep (release bins) | `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 0.71 | 0.03 / 0.07 |
| 5 (`demos.sh`) | `sh tools/gate/demos.sh` | 0 | 34 demos (`demos: 34 passed, 0 did not`) | 0 | 0 | 1408.88 | 733.99 / 106.91 |

---

## 6. What is still called a timeout after T(a) (`still_timeout_after_a.tsv`)

6 cases in total: **4 genuine timeouts** and **2 masked cases left open under T(b)** (where the exact attempt genuinely stopped at a checkpoint or deferred on `retired_wait` before reaching validation; documented in `CHANGELOG.md`):

| Case | Caller in `mesh_engine.rs` (`bd36f4fe`) | When it happens | `exact_until` outcome | Engine answer | True or masked |
| --- | --- | --- | --- | --- | --- |
| `1_exact_stopped_early_valid_exact_only_preview_err` | `:369, :379, :385, :448, :556` | Exact attempt stopped at checkpoint (or deferred by `retired_wait`) on valid exact-only geometry whose triangle preview fails (e.g. crossing-outline notch, `named_preview` `"Checking the named edge."`, `HoleToNext`, `ExtrudeUntil`, `OnFace`, `DeferredRepeat`) | `Refinement::TimedOut` | `Err(BuildError::out_of_time()) / Err(Stuck) / Err(Watchdog)` | **TRUE** |
| `2_exact_stopped_early_refusal_preview_err` | `:369, :379, :385, :448, :556` | Exact attempt stopped at checkpoint (or deferred by `retired_wait`) BEFORE reaching validation on a recipe that both routes refuse (e.g. 22 refusal tests, `FinishWidth`, `RecessDiameter`, Box width 0, 2-point sketch, negative sphere radius) | `Refinement::TimedOut` | `Err(BuildError::out_of_time()) / Err(Stuck) / Err(Watchdog)` | **MASKED (T(b) open)** |
| `3_exact_stopped_early_exact_refused_preview_ok` | `:346/:395, :448, :549` | Exact attempt stopped at checkpoint (or deferred by `retired_wait`) BEFORE reaching an exact-only refusal whose triangle preview succeeds (e.g. Loft circle-to-rect, Shell blind pocket 3 mm, drafted Shell, touching holes) | `Refinement::TimedOut` | `Ok(settled preview, TimedOut/Stuck/Watchdog)` | **MASKED until final pass (T(b) open)** |
| `4_exact_stopped_early_valid_exact_preview_ok` | `:346/:395, :448, :549` | Exact attempt genuinely stopped at checkpoint (or deferred by `retired_wait`) on a valid exact body whose triangle preview succeeds | `Refinement::TimedOut` | `Ok(settled preview, TimedOut/Stuck/Watchdog)` | **TRUE** |
| `5_bindings_prepare_stopped_for_time` | `:346, :356-360, :385` | `bindings.prepare` (pick resolution, `MaterialVolume`, `Seat`, `DrillLines`) ran out of time before resolving picks | `Refinement::TimedOut` or `resolve_timed_out` | `verified_preview` settled as timeout, or `Err(timeout_error)` | **TRUE** |
| `6_wall_watchdog_expiry` | `:84-94, :97-101, :186` | Kernel worker could not acquire CPU and hit `wall_limit` (`3*allowance` or `SOLID_TEST_HANG_SECONDS`) while stopped at checkpoint | `Refinement::TimedOut (Watchdog)` | `Approximation::Watchdog / Err(Watchdog)` | **TRUE** |

---

## 7. What was not run

- Whole `solid-model` crate beyond `--test volumes --test named_files --test legacy_hole_open --test history` (left for the architect on the merged tree, per brief).
- Whole `solid` app crate beyond the targeted modules and all 7 source guards (`finish::`, `patterns::`, `tree_menu::`, `deferred_input::`, `tests::new_features::`, `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::window::`, `tests::demo_lines::`; left for the architect on the merged tree, per brief).
- Hidden-window trigger of a > 5 s post-checkpoint refusal on an unmodified release binary (explained in Section 4).

---

## 8. Worktree status and timestamps

- **`git status --short`:** *(empty)*
- **Stage 2 start (`date`):** `Sat Dec 19 00:07:09 PST 2026`
- **Stage 2 end (`date`):** `Sat Dec 19 02:19:18 PST 2026`

