# capclock1: the agy engineer's hand-back (2026-12-18, 17:02)

The engineer's report (`report.md` in its folder), kept as it came; the CPU table is `capclock1-cpu-by-test.tsv` beside this note. Head `024854ea` on `capclock1`, tests only.

---

# capclock1 report

Date: Fri Dec 18 17:02:02 PST 2026
Branch: `capclock1` (commit `024854ea` on `main` `df78d684`)
Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
CPU table: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/capclock1/cpu-by-test.tsv`

## Summary

1. **First measurement (`FIRST_ALLOWANCE = Duration::ZERO`, uncommitted):** 148 of 467 `solid-engine` tests failed across 24 of 45 targets (`319 passed; 148 failed; 0 ignored`), sorting into 117 tests in list (A), 3 in list (B), and 28 fitting neither (3 non-`build_within` tests, 3 `DisplayWorker` wake-order tests, 22 input-validation / mesh-and-exact refusal tests). Two production-code findings in `crates/engine/src/mesh_engine.rs` were recorded and left untouched per decision N-444.
2. **CPU measurement (`cpu-by-test.tsv`, 120 tests: all 117 of list A + the 3 `DisplayWorker` wake-order tests):** measured via `WorkTime::spent()` (coordinator + kernel worker CPU, the same clock as `testtime::Attempt`, never wall clock) in an uncommitted probe. **10 tests** exceeded 1.0 s of CPU (including `extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop` at **4.159 s**), **14 tests** were between 0.25 s and 1.0 s, **96 tests** were below 0.25 s, and all 3 `DisplayWorker` wake-order tests were well under 1.0 s (`0.075 s`, `0.007 s`, `0.000 s`).
3. **Repair & verification:** Repaired all **10 tests > 1.0 s** across 6 files using `build_within(.., LAST_ALLOWANCE)` in `src/` and `build_within(.., hang())` in `tests/` (zero production code changes, zero assertions weakened, zero expected figures changed). Every one of the 10 tests failed under `FIRST_ALLOWANCE = Duration::ZERO` before the repair and passed under `FIRST_ALLOWANCE = Duration::ZERO` after it. With `FIRST_ALLOWANCE` restored to `main` (5 s), the whole `solid-engine` crate passed (`467 passed; 0 failed; 0 ignored` across 45 targets).

## First measurement and production-code findings (kept from stop hand-back)

With `FIRST_ALLOWANCE = Duration::ZERO` in `crates/engine/src/mesh_engine.rs:16`, 148 tests failed (`319 passed; 148 failed; 0 ignored`):
- **List (A) — 117 tests** asserting an exact body, exact-only figure/name/refusal, or exact-kernel approximation reason from a first-allowance build (all 117 are included in `cpu-by-test.tsv`).
- **List (B) — 3 tests** about the allowance itself (untouched):
  - `crates/engine/src/display_worker.rs:478` (panic `crates/engine/src/display_worker.rs:501`) — `display_worker::retry_tests::a_build_past_its_first_allowance_says_so_once_and_ends_exact`: Asserts that inside `first_allowance` (`FIRST_ALLOWANCE`) a `DisplayWorker` build emits 0 `still_building` notices (`quiet == 0`, got `1`).
  - `crates/engine/src/mesh_engine.rs:1070` (panic `crates/engine/src/mesh_engine.rs:1083`) — `mesh_engine::tests::a_retry_waits_for_the_retired_workers_cpu_slot_then_returns_exact`: Calls `engine.refine_for(&solid, preview, FIRST_ALLOWANCE * 2, ...)` — zero when `FIRST_ALLOWANCE == Duration::ZERO`.
  - `crates/engine/src/mesh_engine.rs:1028` (panic `crates/engine/src/mesh_engine.rs:1038`) — `mesh_engine::tests::elapsed_time_and_cpu_exhaustion_give_distinct_final_answers`: Directly tests `expired_reason(FIRST_ALLOWANCE / 2, FIRST_ALLOWANCE) == Approximation::Watchdog` — at zero, `0 < 0` is false so it returns `TimedOut`.
- **Neither (A) nor (B) — 28 tests** (untouched per decision N-444):
  - 3 non-`build_within` tests: `crates/engine/src/worker.rs:254` (`worker::tests::builds_in_the_background_and_wakes`), `crates/engine/tests/sketch.rs:512` (`sketch_refusals_start_with_a_capital_letter`), `crates/engine/tests/finish.rs:757` (`superseded_graph_construction_stops_inside_a_cached_boolean`).
  - 3 `DisplayWorker` wake-order tests: `crates/engine/tests/exact.rs:634` (`opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview`), `crates/engine/tests/exact.rs:647` (`a_drag_can_pause_without_starting_exact_work_and_a_crossing_hole_never_reports_a_preview_error`), `crates/engine/tests/exact.rs:687` (`an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final`).
  - 22 input-validation / mesh-and-exact refusal tests: 8 in `crates/engine/src/tests.rs` (lines 409, 505, 516, 602, 638, 676, 822, 914), 7 in `crates/engine/tests/sketch.rs` (lines 192, 257, 407, 424, 473, 485, 491), 5 in `crates/engine/tests/finish.rs` (lines 201, 342, 573, 773, 782), 1 in `crates/engine/tests/names.rs` (line 425), 1 in `crates/engine/tests/hole_profiles.rs` (line 169).

### Production-code findings in `crates/engine/src/mesh_engine.rs` (untouched; queued separately)

- **`crates/engine/src/mesh_engine.rs:535` (cancellation overwritten when `stop` answers once):** `Err(_) if matches!(refinement, Refinement::TimedOut) && !stop() => Err(timeout_error(deadline.timeout()))` does not check `matches!(e.kind, crate::BuildErrorKind::Cancelled)` (unlike `build_named` at `mesh_engine.rs:357`), so when `build_preview` returns `Err(BuildError::cancelled())` on an edge-triggered `stop` closure (`polls == limit`), line 535 calls `stop()` again and overwrites `Cancelled` with `TimedOut`.
- **`crates/engine/src/mesh_engine.rs:183`, `427`, `535` (refusal after allowance reported as timeout):** `exact_until` (`mesh_engine.rs:183`) checks `deadline.expired()` unconditionally after `exact.build` returns; when the allowance has elapsed (always true at `Duration::ZERO`), even an `Err(FeatureRefusal)` or `Refinement::Unsupported` becomes `Refinement::TimedOut`, and `build_cancellable` (`mesh_engine.rs:535`) / `timed_out` (`mesh_engine.rs:427`) overwrite `build_preview`'s validation error with `"Exact geometry timed out."`.

## CPU measurement (`cpu-by-test.tsv`)

Full 120-row table written to `/private/tmp/claude-501/s/283008210176/scratchpad/agy/capclock1/cpu-by-test.tsv` (`test`, `exact_builds`, `largest_cpu_s`, sorted descending by `largest_cpu_s`).
Measured with an uncommitted probe reading `deadline.clock.spent()` (`WorkTime::spent()`, coordinator + kernel worker CPU) around every `exact_until` call (and at the end of `build_named`, recording `max(attempt, named)` so shared named budgets are not underestimated); the four `DisplayWorker` tests (`exact.rs:634, 647, 687` and `names.rs:214`) were additionally run individually so their `solid-refine` thread attempts were attributed unambiguously.

### Repaired: tests > 1.0 s of CPU (10 tests, including `cap.rs:112`)

| Test | Location | Exact builds | Largest CPU (s) | Repair |
| --- | --- | ---: | ---: | --- |
| `a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals` | `crates/engine/tests/exact.rs:488` | 3 | 4.220 | `build_within(.., hang())` |
| `extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop` | `crates/engine/src/extrusion_end/cap.rs:112` | 2 | 4.159 | `build_within(.., LAST_ALLOWANCE)` |
| `steep_draft_keeps_its_normal_offset` | `crates/engine/tests/shell_offset.rs:80` | 2 | 3.401 | `build_within(.., hang())` |
| `the_same_frustum_as_a_primitive_has_the_same_offset_volume` | `crates/engine/tests/shell_offset.rs:90` | 1 | 3.398 | `build_within(.., hang())` |
| `cylinder_picks_belong_to_two_rims_two_caps_and_one_wall` | `crates/engine/tests/exact.rs:178` | 2 | 1.852 | `build_within(.., hang())` |
| `placing_a_tagged_round_body_keeps_its_exact_surface_and_owner` | `crates/engine/tests/names.rs:391` | 4 | 1.846 | `build_within(.., hang())` |
| `the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces` | `crates/engine/tests/exact.rs:34` | 10 | 1.762 | `build_within(.., hang())` |
| `round_shell_keeps_outer_and_inner_face_owners_after_placement` | `crates/engine/tests/shell_round.rs:50` | 2 | 1.713 | `build_within(.., hang())` |
| `a_picked_small_cap_never_seals_the_cavity` | `crates/engine/tests/shell_offset.rs:85` | 2 | 1.131 | `build_within(.., hang())` |
| `ordinary_rows_bolt_circles_and_perforated_plates_finish_exactly` | `crates/engine/tests/exact_limits.rs:73` | 25 | 1.073 | `build_within(.., hang())` |

### Listed without repairing: tests between 0.25 s and 1.0 s of CPU (14 tests)

| Test | Location | Exact builds | Largest CPU (s) |
| --- | --- | ---: | ---: |
| `hole_tools_fit_beside_the_base_contour_up_to_the_exact_limit` | `crates/engine/tests/exact.rs:963` | 4 | 0.897 |
| `a_fillet_shell_and_a_boss_root_report_the_faces_they_can_identify` | `crates/engine/tests/enclosure.rs:442` | 4 | 0.811 |
| `a_drilled_block_a_boss_and_a_revolved_cup_are_exact` | `crates/engine/tests/enclosure.rs:247` | 3 | 0.774 |
| `a_gusset_conforms_to_a_drafted_circular_extrusion` | `crates/engine/tests/rib.rs:373` | 1 | 0.620 |
| `complete_enclosure_keeps_its_exact_volume_after_every_feature` | `crates/engine/tests/enclosure.rs:164` | 7 | 0.504 |
| `a_boss_root_fillet_or_chamfer_stays_above_the_bottom_of_the_plate` | `crates/engine/tests/finish.rs:38` | 5 | 0.450 |
| `shrinking_a_round_to_a_sharp_corner_cannot_create_a_negative_radius` | `crates/engine/tests/enclosure.rs:502` | 8 | 0.445 |
| `drafting_a_circle_gives_the_frustum_between_the_two_exact_radii` | `crates/engine/tests/exact.rs:540` | 12 | 0.406 |
| `intersecting_drilling_reflecting_and_repeating_keep_their_measures_and_frames` | `crates/engine/tests/exact.rs:204` | 6 | 0.404 |
| `blind_and_through_remove_the_shaft_plus_only_the_recess_and_name_each_surface` | `crates/engine/tests/hole_profiles.rs:24` | 6 | 0.403 |
| `exact_history_depth_and_pattern_count_include_their_last_supported_value` | `crates/engine/tests/exact.rs:989` | 6 | 0.371 |
| `each_exact_generator_exposes_only_identifiable_faces_to_a_finishing_command` | `crates/engine/tests/names.rs:487` | 14 | 0.336 |
| `a_hole_on_the_disc_accepts_each_edit_on_the_ring_and_refuses_the_hub_and_air` | `crates/engine/tests/flange_hole.rs:21` | 1 | 0.304 |
| `vertical_fillets_make_the_same_exact_enclosure` | `crates/engine/tests/enclosure.rs:109` | 2 | 0.259 |

### The three `DisplayWorker` wake-order tests (all under 1.0 s — left untouched)

| Test | Location | Exact builds | Largest CPU (s) |
| --- | --- | ---: | ---: |
| `a_drag_can_pause_without_starting_exact_work_and_a_crossing_hole_never_reports_a_preview_error` | `crates/engine/tests/exact.rs:647` | 1 | 0.075 |
| `opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview` | `crates/engine/tests/exact.rs:634` | 1 | 0.007 |
| `an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final` | `crates/engine/tests/exact.rs:687` | 1 | 0.000 |

All 96 remaining tests in `cpu-by-test.tsv` (including the 3 wake-order tests above) had `largest_cpu_s < 0.25 s`.

## What I changed (by file)

No production code changed. Six test files updated (10 tests total; no assertion weakened, no expected figure changed):

- `crates/engine/src/extrusion_end/cap.rs`: in `a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop`, replaced both `engine.build(..)` calls with `engine.build_within(.., LAST_ALLOWANCE)` (imported `crate::mesh_engine::LAST_ALLOWANCE`, dropped unused `Engine` import).
- `crates/engine/tests/exact.rs`: added `fn hang() -> Duration` (same form as `crates/engine/tests/fitted_edges.rs:17`); switched `build(..)` to `build_within(.., hang())` in `the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces`, `cylinder_picks_belong_to_two_rims_two_caps_and_one_wall` (both builds), and `a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals`.
- `crates/engine/tests/shell_offset.rs`: added `fn hang() -> Duration`; switched `build(..)` to `build_within(.., hang())` in `check_draft` (used by `steep_draft_keeps_its_normal_offset` and `a_picked_small_cap_never_seals_the_cavity`) and `the_same_frustum_as_a_primitive_has_the_same_offset_volume`.
- `crates/engine/tests/names.rs`: added `fn hang() -> Duration`; switched `build(..)` to `build_within(.., hang())` in `placing_a_tagged_round_body_keeps_its_exact_surface_and_owner`.
- `crates/engine/tests/shell_round.rs`: added `fn hang() -> Duration`; switched `build(..)` to `build_within(.., hang())` in `round_shell_keeps_outer_and_inner_face_owners_after_placement`.
- `crates/engine/tests/exact_limits.rs`: added `fn hang() -> Duration`; switched `build(..)` to `build_within(.., hang())` in `ordinary_rows_bolt_circles_and_perforated_plates_finish_exactly`.

## Runs

All cargo runs used `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`.

| Command | Condition | Start / End (`date`) | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | Uncommitted `FIRST_ALLOWANCE = Duration::ZERO`, before repair | `Fri Dec 18 16:09:02 PST 2026` / `Fri Dec 18 16:18:39 PST 2026` | 101 | 319 | 148 | 0 | 484.35 s summed across 45 targets (548 s wall incl. 32.00 s compile) |
| `SOLID_CAPCLOCK_PROBE=... cargo test --release --offline -p solid-engine --no-fail-fast` | Uncommitted `WorkTime::spent()` probe, `FIRST_ALLOWANCE = 5 s` | `Fri Dec 18 16:39:03 PST 2026` / `Fri Dec 18 16:47:52 PST 2026` | 0 | 467 | 0 | 0 | 478.10 s summed across 45 targets (518 s wall incl. 18.43 s compile) |
| 4 individual `DisplayWorker` tests (`--test exact` x3, `--test names` x1) with `SOLID_CAPCLOCK_PROBE` | Uncommitted `WorkTime::spent()` probe, `FIRST_ALLOWANCE = 5 s` | `Fri Dec 18 16:47:52 PST 2026` / `Fri Dec 18 16:47:55 PST 2026` | 0 | 4 | 0 | 0 | 0.52 s + 0.66 s + 0.24 s + 1.10 s |
| 10 repaired tests across 6 targets (`--lib`, `--test exact`, `--test shell_offset`, `--test names`, `--test shell_round`, `--test exact_limits`) | Uncommitted `FIRST_ALLOWANCE = Duration::ZERO`, after repair | `Fri Dec 18 16:50:49 PST 2026` / `Fri Dec 18 16:52:00 PST 2026` | 0 | 10 | 0 | 0 | 6.16 s + 7.61 s + 15.26 s + 5.64 s + 4.95 s + 6.46 s (71 s wall incl. compile) |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | Final repaired tree (`FIRST_ALLOWANCE = 5 s` as on `main`) | `Fri Dec 18 16:52:17 PST 2026` / `Fri Dec 18 17:00:37 PST 2026` | 0 | 467 | 0 | 0 | 415.47 s summed across 45 targets (458 s wall incl. 19.73 s compile) |

### Proof under zero allowance (the 10 repaired tests: failed before, passed after)

Before repair (from the whole-crate zero-allowance run, all 10 in the 148 failures):
- `src/lib.rs`: `extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop` FAILED (`cap.rs:149: assertion failed: input.exact && wrong.exact`)
- `tests/exact.rs`: `the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces` FAILED (`exact.rs:131`), `cylinder_picks_belong_to_two_rims_two_caps_and_one_wall` FAILED (`exact.rs:180`), `a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals` FAILED (`exact.rs:514`)
- `tests/shell_offset.rs`: `steep_draft_keeps_its_normal_offset` FAILED (`shell_offset.rs:40`), `a_picked_small_cap_never_seals_the_cavity` FAILED (`shell_offset.rs:67`), `the_same_frustum_as_a_primitive_has_the_same_offset_volume` FAILED (`shell_offset.rs:102`)
- `tests/names.rs`: `placing_a_tagged_round_body_keeps_its_exact_surface_and_owner` FAILED (`names.rs:415`)
- `tests/shell_round.rs`: `round_shell_keeps_outer_and_inner_face_owners_after_placement` FAILED (`shell_round.rs:71`)
- `tests/exact_limits.rs`: `ordinary_rows_bolt_circles_and_perforated_plates_finish_exactly` FAILED (`exact_limits.rs:87`)

After repair (with uncommitted `FIRST_ALLOWANCE = Duration::ZERO`, own summary lines):
- `--lib`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 147 filtered out; finished in 6.16s`
- `--test exact`: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 7.61s`
- `--test shell_offset`: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 15.26s`
- `--test names`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 5.64s`
- `--test shell_round`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 4.95s`
- `--test exact_limits`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 6.46s`

## What I did not run

- Did not run the `solid` binary, demos, volumes, `solid-model`, `solid-viewport`, or `app` tests.

## Git state

`git status --short`:
```
(empty)
```

`git log --oneline main..capclock1`:
```
024854ea (HEAD -> capclock1) Give exact-body engine tests over 1 s CPU the final allowance (capclock1)
```
