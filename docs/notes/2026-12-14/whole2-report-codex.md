# whole2: the whole suite on `main` at `b37324f5` (Codex tester, gpt-6.3-astra, session 01a273c1), 2026-12-14 07:11 to 11:59

Saved by the architect from the tester's last message and its report file, unchanged.

## Last message

**One repeatable failure, introduced by `barfit3` (`3cdcc787`).** All 39 volumes matched and all 34 demos passed.

Each cell shows `whole1` → `whole2`.

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Release build | 1 → 1 | 0 → 0 | 0 → 0 | 24 → 24 |
| Engine | 459 → 459 | 0 → 0 | 0 → 0 | 393 → 356 |
| Model | 877 → 883 | 0 → 0 | 4 → 4 | 4,304 → 4,493 |
| App | 1,345 → 1,353 | **0 → 1** | 4 → 4 | 8,198 → 8,467 |
| Viewport, worker, remote client | 141 → 141 | 0 → 0 | 0 → 0 | 5 → 5 |
| Facade | — → 38 | — → 0 | — → 10 | — → 2,365 |
| Volumes | 39 → 39 | 0 → 0 | 0 → 0 | 188 → 238 |
| Demos | 34 → 34 | 0 → 0 | 0 → 0 | 955 → 1,105 |

**Cargo totals:** 2,874 passed, 1 failed, 18 ignored.

### Failure

`tests::seam::the_window_asks_the_engine_for_pick_meaning`

```text
panicked at app/src/tests/seam.rs:339:5:
use an engine or document pick query:
app/src/refresh.rs:93: .ends
```

The isolated rerun at `b37324f5` failed identically.

- `093a40e0` — areawait1 — passed
- `ed05925c` — chamferend1 — passed
- `ed40ec97` — relzero1 — passed
- `fa8f2ccb` — barfit2 — passed
- `3cdcc787` — **barfit3 — failed identically**

Investigation stopped at merge attribution.

The unused `field` warning from `whole1` remains at `app/src/refresh/tests/field_numbers.rs:63:23`.

### What did not run

No requested check was skipped. Cargo ignored the same eight model and app tests as before, plus ten facade tests. All 18 are named in the report.

The worktree is clean and restored to `b37324f5`. No Solid processes from this worktree remain. No repairs, source edits or commits.

[Report2.md and all dated logs](</private/tmp/claude-501/s/283008210176/scratchpad/codex/whole1/report2.md>)

## Report

# Whole suite on `b37324f5` · 14 December 2026

**One repeatable app test failure first appears at the `barfit3` merge, `3cdcc787`.** All 39 volumes matched and all 34 demos passed.

Each cell shows [whole1](report.md) (`735e5d9c`) → whole2 (`b37324f5`). The facade was added for whole2. The build row counts one command.

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| [Release build](w2-01-build.log) | 1 → 1 | 0 → 0 | 0 → 0 | 24 → 24 |
| [Engine](w2-02-engine.log) | 459 → 459 | 0 → 0 | 0 → 0 | 393 → 356 |
| [Model](w2-03-model.log) | 877 → 883 | 0 → 0 | 4 → 4 | 4,304 → 4,493 |
| [App](w2-04-app.log) | 1,345 → 1,353 | **0 → 1** | 4 → 4 | 8,198 → 8,467 |
| [Viewport, worker, remote client](w2-05-other.log) | 141 → 141 | 0 → 0 | 0 → 0 | 5 → 5 |
| [Facade](w2-06-facade.log) | — → 38 | — → 0 | — → 10 | — → 2,365 |
| [Body volumes](w2-07-volumes.log) | 39 → 39 | 0 → 0 | 0 → 0 | 188 → 238 |
| [Demos](w2-08-demos.log) | 34 → 34 | 0 → 0 | 0 → 0 | 955 → 1,105 |

Cargo reported **2,874 passed, 1 failed, 18 ignored**. Across the same packages as whole1, passes rose from 2,822 to 2,836. Six new model tests and nine new app tests passed. One app test that passed in whole1 failed here. The facade contributed another 38 passes and 10 ignored tests. Only the app command exited nonzero (101).

## Failure

```text
thread 'tests::seam::the_window_asks_the_engine_for_pick_meaning' (202549553) panicked at app/src/tests/seam.rs:339:5:
use an engine or document pick query:
app/src/refresh.rs:93: .ends
```

The [isolated rerun](w2-retry-b37324f5.log) at `b37324f5` failed again with the same assertion. I ran only this test in detached checkouts at the [five first-parent merges](w2-merges.log). It passed at [areawait1](w2-merge-093a40e0.log) (`093a40e0`), [chamferend1](w2-merge-ed05925c.log) (`ed05925c`), [relzero1](w2-merge-ed40ec97.log) (`ed40ec97`) and [barfit2](w2-merge-fa8f2ccb.log) (`fa8f2ccb`). It failed with the same lines at [barfit3](w2-merge-3cdcc787.log) (`3cdcc787`). I stopped at merge attribution.

The app test build again warned about unused variable `field` at `app/src/refresh/tests/field_numbers.rs:63:23`.

## What did not run

No requested run, volume comparison or demo was skipped. Cargo filtered out zero tests in the full runs. It ignored the same eight model and app tests as whole1, plus ten facade tests. The remote client reported zero tests.

### model

- `tests/command_time.rs` — `measure_the_designers_new_features`
- `tests/command_time.rs` — `measure_the_knobs_reversed_hole_to_next`
- `tests/exact_time.rs` — `where_the_time_goes`
- `tests/imported_step.rs` — `five_thousand_mapped_gauges`

### app

- `src/main.rs` — `combine::time_row_selection_and_one_box_edit`
- `src/main.rs` — `parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section`
- `tests/sketch_latency.rs` — `time_sketch_dimension_and_drag`
- `tests/sketch_parity.rs` — `demo_sketches_agree_with_the_reference_solver`

### facade

- `tests/kernel_close_faces.rs` — `a_cut_on_a_slant_close_to_a_face_holds_its_closed_form`
- `tests/kernel_faults.rs` — `a_corner_seam_between_two_rounds_lies_on_both_within_the_kernels_tolerance`
- `tests/kernel_faults.rs` — `a_cut_whose_floor_lies_a_hair_past_the_far_face_ends_at_that_face`
- `tests/kernel_faults.rs` — `a_cylinder_drilled_across_holds_its_closed_form`
- `tests/kernel_faults.rs` — `a_fillet_gets_one_answer_wherever_the_part_stands`
- `tests/kernel_faults.rs` — `a_frustum_cut_along_its_axis_holds_its_closed_form`
- `tests/kernel_faults.rs` — `the_crossed_bore_misses_alike_in_every_direction`
- `tests/kernel_fitted_edges.rs` — `one_step_to_the_side`
- `tests/kernel_fitted_edges.rs` — `record_the_volumes`
- `tests/kernel_tangent_end.rs` — `a_fillet_ending_where_the_side_is_a_hair_off_the_boss_builds`

## Verification

The detached checkout was at the requested `b37324f5`. At startup, `main` was two documentation commits ahead at `2ff45769`. The eight runs went serially from 07:11:50 to 11:56:03 PST, release and offline, with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`. Seconds use `date +%s` readings. The table excludes the isolated rerun and merge checks.

[Final checks](w2-verification.log) confirmed all demo names matched, the worktree was clean and back at `b37324f5`, and no Solid process from it remained. All commands finished. No source edits, repairs or commits.
