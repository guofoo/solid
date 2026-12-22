# Review DA of `workerfinal1` (`c0f5acbe` against `15d2d747`): the reviewer's report (agy, Gemini Neon), 2026-12-20

Written by the reviewer on 2026-12-20 (18:02 to 18:40), verbatim. Saved by the architect on
2026-12-22 at 02:15; the session stood idle between.

---

Clean

## Review DA · `workerfinal1` · `c0f5acbe` against `15d2d747`

No findings that make the branch not clean. No loss of work, no wrong part or number, no change to any word a person reads, and all 39 `mass_properties::` tests and all 136 tests across the 25 app source-guard filters pass on `c0f5acbe`.

### Non-blocking observations (pre-existing / outside scope)

- **B-rep worker failures under `vendor/csg_brep_model` still map to `Approximation::General`.** In `vendor/csg_brep_model/src/guard.rs:54-56,132,136`, `BrepError::Internal` (kernel panic or stack limit) maps to `DiagnosticKind::General`, and in `vendor/csg_brep_model/src/engine.rs:351,393,420`, a B-rep worker that fails to spawn or exits returns `DiagnosticKind::General` (`"the B-rep worker is gone"`). In `crates/engine/src/exact.rs:116-118` and `approximation.rs:97-101`, `DiagnosticKind::General` becomes `Approximation::General`, for which `exact_build_failure()` returns `None`. `vendor/` is read-only for this branch, so this is pre-existing and outside `workerfinal1`'s scope; it cannot be triggered by ordinary app commands.
- **Stopped worker with no preview leaves `BuildError::exact_failure` unset.** In `crates/engine/src/display_worker.rs:95`, `on_exit` builds `Err(crate::BuildError::new(message.clone()))` when `preview` is `None` (unlike `WorkerStart` at line 379, which sets `e.exact_failure = Some(Box::new(Approximation::WorkerStart))`). Because `on_exit` also sets `s.failure = Some(message)` and `s.stop = true`, `answer::display(&worker, &result)` always catches it through `worker.take_failure()` and `worker.stopped()`. Only a caller checking `BuildError::exact_build_failure()` without the worker would see `None`.

---

## 1. The split

`Approximation` (`crates/engine/src/approximation.rs:12-30`) has 16 variants, exhaustively matched in `Approximation::exact_build_failure()` (`approximation.rs:44-51`):

- **Non-geometry (`exact_build_failure() -> Some(self.reason())`, 7 variants):** `TimedOut`, `Stuck`, `Watchdog`, `Panicked`, `WorkerStart`, `WorkerStopped(Arc<str>)`, `MeshOnly`. Every one represents an interrupted, crashed, unstarted, or disabled exact build rather than a geometric obstacle.
- **Geometry / recipe limits (`exact_build_failure() -> None`, 9 variants):** `General`, `CurvedRibContact`, `TriangleBudget`, `Triangles`, `Volume`, `Finish`, `FinishDetail(Arc<str>)`, `Shell`, `Explained(Arc<str>)`.

**Audit of every `Approximation::Explained(...)` and `Approximation::FinishDetail(...)` producer:**

- `Approximation::Explained(...)`:
  1. `crates/engine/src/approximation.rs:79-82` (`unsupported`, imported as `explain` in `exact/recipe.rs`):
     - `crates/engine/src/exact/acceptance.rs:68,71` (partial revolve face/volume mismatch).
     - `crates/engine/src/exact/drill.rs:57` (hole on a curved face needs a flat entry).
     - `crates/engine/src/exact/recipe.rs:61,145,153,220,229,299,302,304,307,362,368,393,396,455,463,469,517,521,615,680,819,821,822,826,828,845,882,969` (scaled placement, recipe/outline/copy/hole count limits, sketch tolerance/self-crossing, unsupported draft/sweep/revolve/loft/finish/shell/primitive combinations).
     - `crates/engine/src/exact/recipe/loft.rs:18-29` (`Count`, `Gap`, `RoundAndStraight`, `RectangleSides`, `DifferentOutlines`).
  2. `crates/engine/src/exact.rs:125` (`DiagnosticKind::ShellOffset(wall)`): produced solely by `vendor/csg_brep_model/src/ops.rs:783` (`ShellWrong::Failed` — kernel inward offset failed).
  3. `crates/engine/src/exact.rs:126` (`DiagnosticKind::ShellDetail(reason)`): produced solely by `vendor/csg_brep_model/src/ops.rs:694` (`ops/shell_check.rs:294-409` — normal offset unverified, non-flat opening, offset does not reach opening) and `ops.rs:773-787` (`shell_refused` — wall over round, crossing, thicker than round, stayed solid).
  4. Test-only: `crates/engine/src/final_answers.rs:39` (`Explained(TIMEOUT.into())`).
- `Approximation::FinishDetail(...)`:
  - Sole producer: `crates/engine/src/finish_refusal.rs:66`, called with `reason: Some(...)` solely from `crates/engine/src/exact/recipe.rs:560` when `worker.mesh_diagnostic(...)` returns `Err(error)` with `DiagnosticKind::Finish`.
  - `DiagnosticKind::Finish` is assigned solely at `vendor/csg_brep_model/src/engine.rs:1252` via `BrepError::classify` (`vendor/csg_brep_model/src/guard.rs:45-50`), which only classifies `BrepError::Kernel` and `BrepError::Input` — never `Cancelled`, `Internal`, or `TimedOut`.

Neither `Explained(...)` nor `FinishDetail(...)` can carry a non-geometry failure in production code. **No real `Explained(...)` with timeout wording exists**: grepping `timed out` and `TIMEOUT` across `crates/engine/src/` and `vendor/csg_brep_model/src/` confirms `final_answers.rs:39` is purely a synthetic control verifying variant-based classification.

---

## 2. What a person sees is unchanged, and app tests on HEAD

Nothing under `app/` changed. Every place the app turns an `Approximation` reason into words:

1. **Properties panel (`build_state`):** `app/src/mass_properties.rs:36` reads `mesh.approximation_reason()` -> `app/src/combine.rs:570` (`MeasureState::About(reason)`) -> `app/src/combine.rs:123` (`"approximate: {reason}"`) -> `app/src/refresh.rs:1323-1329`.
2. **Tree row & Rebuild button:** `app/src/combine.rs:392-394` reads `mesh.exact_given_up()` and `BuildError::given_up()` -> `app/src/combine/tree.rs:132,136-137` (`"{name} (failed: {why})"` / `"{name} (not exact: {why})"`).
3. **Status bar:** `app/src/replies.rs:147,263,520` and `app/src/refresh.rs:775,795` read `DisplayWorker::take_failure()`; failed rows use `BuildError.message` via `combine.rs:586-604` and `health.rs`.
4. **STEP export omission (status / CLI):** `app/src/export/step.rs:69,100` reads `mesh.approximation_reason()`.

Comparing `15d2d747` vs `c0f5acbe` across all 16 reasons:

| Reason | `approximation_reason()` (before / after) | `exact_given_up()` (before / after) | `take_failure()` (before / after) |
|---|---|---|---|
| `General` | `"the exact kernel could not verify this shape"` / identical | `None` / `None` | — |
| `CurvedRibContact` | `"a curved Rib contact requires a tessellated section"` / identical | `None` / `None` | — |
| `TriangleBudget` | `"the exact surface needs too many triangles"` / identical | `None` / `None` | — |
| `Triangles` | `"the exact surface failed its triangle check"` / identical | `None` / `None` | — |
| `Volume` | `"the exact volume could not be verified"` / identical | `None` / `None` | — |
| `Finish` | `"the exact finish could not be verified. Try a smaller size"` / identical | `None` / `None` | — |
| `FinishDetail(s)` | `s` / identical | `None` / `None` | — |
| `Shell` | `"the exact shell could not be verified. Try a thinner wall"` / identical | `None` / `None` | — |
| `TimedOut` | `"the exact build timed out"` / identical | `Some("out of CPU time")` / identical | — |
| `Watchdog` | `"the exact build stopped at its elapsed time limit. Choose Rebuild in the row's menu (right button) to try again"` / identical | `Some("stopped by the watchdog")` / identical | — |
| `Stuck` | `"the exact build did not finish in two minutes of processor time. Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body"` / identical | `Some("out of CPU time")` / identical | — |
| `MeshOnly` | `"mesh-only mode is selected"` / identical | `None` / `None` | — |
| `Panicked` | `"an internal error stopped the exact build"` / identical | `None` / `None` | — |
| `WorkerStart` (was `Explained`) | `"the exact worker could not start"` / identical | `None` / `None` | `None` / `None` |
| `WorkerStopped(msg)` (was `Explained`) | `msg` (`"The display refinement worker panicked"` or `"The display refinement worker stopped"`) / identical | `None` / `None` | `Some(msg)` / `Some(msg)` |
| `Explained(s)` | `s` / identical | `None` / `None` | — |

`BuildError.message` and `BuildError.kind` are also untouched when `exact_failure` is attached (`approximation.rs:88-91`, `display_worker.rs:379`).

**App test runs on `c0f5acbe` (`ps` count 0 before each):**

- `mass_properties::`: **39 passed, 0 failed, 0 ignored** (614.92s test binary; 670s wall including 54.12s compile).
- All 25 filters of `notes/app-source-guards.txt`: **136 passed, 0 failed, 0 ignored** (332.66s test binary; 333s wall), disjoint per-filter counts:
  1. `tests::seam::`: 6
  2. `tests::clocks::`: 2
  3. `tests::temp_places::`: 7
  4. `tests::sources::`: 27
  5. `tests::new_features::`: 5
  6. `tests::window::`: 5
  7. `tests::demo_lines::`: 2
  8. `refresh::tests::approx1::routes_come_from_the_code_s_list`: 1
  9. `edit_gate::tests::the_table_holds_every_input`: 1
  10. `refresh::tests::meanings::`: 14
  11. `refresh::tests::seed_off::table::the_table_holds_every_entry`: 1
  12. `tests::toolbar_wrap::every_toolbar_button_is_whole`: 4
  13. `visit::tests::savehand::first_save_without_a_path`: 1
  14. `visit::tests::savehand::save_with_work_in_hand`: 1
  15. `visit::tests::savehand::size_of_the_inventory`: 1
  16. `editor_entry::tests::transition::support_replies_keep_the_tool_ending`: 1
  17. `editor_entry::tests::endings::every_end_as_shown`: 1
  18. `editor_entry::tests::endings::every_end_with_every_bar_reply`: 1
  19. `refresh::tests::field_numbers::intent::operations::text_input_operations_stay_in_the_table`: 1
  20. `senders::field_exits`: 1
  21. `senders::saves`: 1
  22. `senders::held`: 2
  23. `senders::replies`: 1
  24. `sketch_tools::relations::close_tests::worker::exits::`: 29
  25. `refresh::tests::field_numbers::intent::operations::visits::unheld::`: 20

---

## 3. The faults, replayed

| Fault | Tests | On `c0f5acbe` (HEAD) | On `15d2d747` (base) |
|---|---|---|---|
| `panic_probe.diff` (`CV_REFINE_PANIC=1`) on the two `exact.rs` workers | `opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview`, `an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final` | **Red** (`0/2/0`): both panicked at `crates/engine/tests/support/answer.rs:20:9: the worker failed: The display refinement worker panicked` | **Green** (`2/0/0`, 0.52s) |
| `panic_probe.diff` (`CV_REFINE_PANIC=1`) on model helpers | `read_as_tag`, `repeat_history` (5 tests) | **Red** (`0/1/0` and `0/5/0`): all 6 panicked at `answer.rs:20:9: the worker failed: The display refinement worker panicked` | (Not re-run; CY already confirmed `15d2d747` caught CV panic in `tag_body`/`display` helpers) |
| Failed refinement thread start (`spawn.diff` / forced `Err`) | `read_as_tag`, `lever_fillet::compatibility::branch_saved_picks_against_the_frozen_reader`, `chamferend::one_millimetre_at_the_conical_loft`, `volumes::every_part_builds_to_the_recorded_table_of_volumes` | **Red** (`0/4/0`): all 4 panicked at `answer.rs:12:9: the exact build failed: the exact worker could not start` (propagated at `volumes.rs:183:35`) | **Green** on `read_as_tag` (`1/0/0`, 0.82s) |
| Inner panic in guarded exact call (`inner.diff` at `mesh_engine.rs:218`) | `named_files::old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice` | **Red** (`0/1/0`): panicked at `answer.rs:12:9: the exact build failed: an internal error stopped the exact build` | **Green** (`1/0/0`, 0.01s) |

---

## 4. The put-backs

Every check named in the report was taken out alone, verified red with its panic line, restored, and verified green:

| Take-out (alone) | Named test | Panic line when taken out | Restored |
|---|---|---|---|
| Remove `answer::display(&worker, &answer);` in `crates/engine/tests/support/display.rs:26` | `final_answers::a_final_answer_can_be_approximate_only_for_geometry` | `crates/engine/src/final_answers.rs:61:5` (all 16 `final_body`/`final_mesh` failure cells escaped) | Green (`4/0/0`) |
| Remove `answer::check(&result);` in `crates/model/tests/support/last_allowance.rs:22` | `final_answers::a_final_answer_can_be_approximate_only_for_geometry` | `crates/engine/src/final_answers.rs:61:5` (all 8 `LastAllowance` failure cells escaped) | Green (`4/0/0`) |
| Replace `Approximation::WorkerStart` with `Explained(...)` at `display_worker.rs:378` | `display_worker::a_failed_refiner_start_marks_the_batch_and_allows_the_next_start` | `crates/engine/src/display_worker.rs:559:5: assertion 'left == right' failed (left: None, right: Some("the exact worker could not start"))` | Green (`4/0/0`) |
| Drop `e.exact_failure = Some(Box::new(Approximation::WorkerStart))` at `display_worker.rs:379` | `display_worker::a_failed_refiner_start_marks_the_batch_and_allows_the_next_start` | `crates/engine/src/display_worker.rs:562:5: assertion 'left == right' failed (left: None, right: Some("the exact worker could not start"))` | Green (`4/0/0`) |
| Replace `Approximation::WorkerStopped` with `Explained` at `display_worker.rs:91` | `display_worker::a_lost_display_stage_finalizes_the_batch_and_keeps_any_published_preview` | `crates/engine/src/display_worker.rs:605:17: assertion 'left == right' failed (left: None, right: Some("The display refinement worker panicked"))` | Green (`4/0/0`) |
| Replace `Approximation::Panicked` with `Approximation::General` at `mesh_engine.rs:665` | `mesh_engine::tests::an_exact_panic_hands_the_whole_recipe_back_for_mesh_evaluation` | `crates/engine/src/mesh_engine.rs:1256:9: assertion failed: matches!(result, Refinement::Unsupported(Some(why)) if why == Approximation::Panicked)` | Green (`4/0/0`) |
| Remove `answer::display` at `crates/engine/tests/support/display.rs:26` | `display_starts::every_display_worker_start_is_classified` | `crates/engine/tests/display_starts.rs:115:5` (`engine/tests/support/display.rs::final_body must check the final reply with answer::display`) | Green (`1/0/0`) |
| Remove `answer::display` at `crates/engine/tests/exact.rs:655` | `display_starts::every_display_worker_start_is_classified` | `crates/engine/tests/display_starts.rs:115:5` (`engine/tests/exact.rs::opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview must check the final reply with answer::display`) | Green (`1/0/0`) |
| Remove `answer::display` at `crates/engine/tests/exact.rs:720` | `display_starts::every_display_worker_start_is_classified` | `crates/engine/tests/display_starts.rs:115:5` (`engine/tests/exact.rs::an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final must check the final reply with answer::display`) | Green (`1/0/0`) |
| Remove `answer::display` at `crates/model/tests/chamferend.rs:223` | `display_starts::every_display_worker_start_is_classified` | `crates/engine/tests/display_starts.rs:115:5` (`model/tests/chamferend.rs::builder must check the final reply with answer::display`) | Green (`1/0/0`) |
| Remove `answer::display` at `crates/model/tests/lever_fillet.rs:71` | `display_starts::every_display_worker_start_is_classified` | `crates/engine/tests/display_starts.rs:115:5` (`model/tests/lever_fillet.rs::body must check the final reply with answer::display`) | Green (`1/0/0`) |
| Remove `answer::display` at `crates/model/tests/volumes.rs:125` | `display_starts::every_display_worker_start_is_classified` | `crates/engine/tests/display_starts.rs:115:5` (`model/tests/volumes.rs::lines_of must check the final reply with answer::display`) | Green (`1/0/0`) |
| Add `s.failure = Some("the exact worker could not start".into());` on failed start (`notice.diff`) | `display_worker::a_failed_refiner_start_marks_the_batch_and_allows_the_next_start` | `crates/engine/src/display_worker.rs:564:5: assertion failed: worker.take_failure().is_none() && !worker.stopped()` | Green (`1/0/0`) |

---

## 5. One step to the side

### 5.1 `crates/engine/tests/display_starts.rs` probes

Created a temporary test file `crates/engine/tests/_da_probe_tmp.rs` (deleted immediately after), running `display_starts` on each case:

1. **Direct start in a new test file (`DisplayWorker::new(|| {})` in `fn unclassed_start`):** **Red** at `crates/engine/tests/display_starts.rs:115:5` — `engine/tests/_da_probe_tmp.rs::unclassed_start has an unclassified start`.
2. **Hidden behind a local helper (`fn make_worker() -> DisplayWorker { DisplayWorker::new(|| {}) }`):** **Red** at `crates/engine/tests/display_starts.rs:115:5` — `engine/tests/_da_probe_tmp.rs::make_worker has an unclassified start`.
3. **Hidden behind `use solid_engine::DisplayWorker as W; W::new(|| {})`:** **Red** at `crates/engine/tests/display_starts.rs:115:5` — `engine/tests/_da_probe_tmp.rs aliases the worker. Use its full type name at the start`.

### 5.2 Five "Possible" app tests from `notes/workerfinal1-app.tsv` (5 different files)

Injected `spawn.diff` (failed refinement thread start, so every `DisplayWorker` finalizes on a preview marked `Approximation::WorkerStart`) and ran one test from each of five different "Possible" files (`ps` count 0):

| File | Test | Under `spawn.diff` | Verdict for next repair |
|---|---|---|---|
| `app/src/refresh/tests/bar_answers.rs` | `refresh::tests::bar_answers::saved_thin_shell_opens_on_its_stock` | **Passed** | **Real** — passes on a failed-exact preview (`5760`, `Showing Box 1`). |
| `app/src/part_sketch/follows_tests.rs` | `part_sketch::follows_tests::both_bosses_show_the_tags_dimensions_and_volume_before_and_after_release` | **Passed** | **Real** — passes on failed-exact previews (`about 18500 mm3`, `about 9824 mm3`). |
| `app/src/measurement/tests.rs` | `measurement::tests::feature_replies_preserve_a_newer_measure_readout_and_section_edit` | **Passed** | **Real** — `if body.exact` branch explicitly accepts the failed-exact preview (`about 15600 mm2, centre (50, 0, 0) (approximate)`). |
| `app/src/refresh/tests/health_table.rs` | `refresh::tests::health_table::a_free_plane_sketch_s_unheld_end_and_a_split_whole_edge_are_health_in_every_order` | **Passed** | **Real** — checks volumes `3600`, `1980`, `1620` mm³ and health sentences on failed-exact previews without rejecting `exact_build_failure()`. |
| `app/src/editor_entry/tests/reentry.rs` | `editor_entry::tests::reentry::stock_between_requests` | **Failed** (`app/src/editor_entry/tests/reentry.rs:74:5`, 30/30 cells red) | **Not real** for this fault — preview lacks exact projected support edges (`100 mm false`, `first [-5, -6]`, volume `1620` instead of `3600`). |

### 5.3 Is the `take_failure()` claim true in the code?

**Yes, both parts are true in the code:**

1. **Raises a notice in the window:** `app/src/replies.rs:147` collects `DisplayWorker::take_failure` across `worker` and `nested_worker` into `failures`, and `publish_notices` (`replies.rs:263,520`) writes `refresh::join_status(&failures)` to the status bar via `build_status`. Today, a failed refiner start leaves `s.failure` as `None`, so no status-bar notice is raised.
2. **Refuses the next job:** `DisplayWorker::submit_with_previous` (`crates/engine/src/display_worker.rs:174-184`) checks `self.start_error.as_ref().or(s.failure.as_ref())` and, if `Some`, immediately returns `Err(BuildError::new(message))` for every body in every subsequent job. Worse, unless `s.stop = true` is also set, `worker.stopped()` (`display_worker.rs:219`) stays `false`, so `app/src/refresh.rs:774,794` never replaces the worker — permanently wedging it for later submissions. Confirmed by `notice.diff` failing `a_failed_refiner_start` at `display_worker.rs:564:5`.

### 5.4 `volumes.rs` write mode

**No failed exact build (for any of the 7 non-geometry reasons) can be written to `tools/gate/volumes.txt`:**

- By reading `crates/model/tests/volumes.rs`: `every_part_builds_to_the_recorded_table_of_volumes` checks `SOLID_ENGINE != "mesh"` (line 287), calls `table()` (line 292) before checking `SOLID_VOLUMES_WRITE=1` and calling `std::fs::write` (lines 294-295). Inside `table()`, `lines_of` calls `answer::display(&worker, &result)` at line 125 before `lines.push(...)` at line 126, panicking on any `worker.take_failure()`, `exact_build_failure()`, or `worker.stopped()`. The scoped worker panic propagates through `w.join().unwrap()` at line 183, aborting before `std::fs::write`.
- By run against a copy in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-da/volumes.txt` (redirecting `TABLE` temporarily to that copy with `spawn.diff` and `SOLID_VOLUMES_WRITE=1`; `tools/gate/volumes.txt` was never written): exited `101` with `answer.rs:12:9: the exact build failed: the exact worker could not start` (propagated at `volumes.rs:183:35`), and both the copy and `tools/gate/volumes.txt` kept the exact same SHA-256 (`1b5a40474b0a6c6cae3ca0530ac11f8bd1a73e916fb92b708be5f82801c22055`).

---

## 6. The intermediate commit (`81e8d8e7`)

- `cargo build --release --offline -p solid-engine` at `81e8d8e7`: **exit 0** (2.70s), because `final_answers.rs` is gated behind `#[cfg(test)]`.
- `cargo test --release --offline -p solid-engine --lib --no-run` at `81e8d8e7`: **exit 101** — fails to compile with `error[E0425]: cannot find function 'final_body' in module 'display'` at `crates/engine/src/final_answers.rs:44:41`, because `display::final_body` is introduced in the third commit `c0f5acbe`. As noted in the brief, this is not a finding against the head.

---

## Runs

All runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, serially, one cargo command at a time.

| # | Start (`date`) | Exit | Passed/Failed/Ignored | Seconds (test / wall) | Command / purpose |
|---|---|---:|---|---:|---|
| 1 | Sun Dec 20 18:06:02 PST 2026 | 0 | 39/0/0 | 614.92s / 670s | `cargo test --release --offline -p solid --bin solid -- mass_properties::` (`ps` count 0) |
| 2 | Sun Dec 20 18:17:48 PST 2026 | 0 | 136/0/0 | 332.66s / 333s | `cargo test --release --offline -p solid --bin solid -- $(/usr/bin/grep -v '^#' notes/app-source-guards.txt)` (`ps` count 0) |
| 3 | Sun Dec 20 18:24:20 PST 2026 | 101 | 0/2/0 | 0.51s / 5s | HEAD + `panic_probe.diff` + `CV_REFINE_PANIC=1`: `solid-engine --test exact` (2 tests) |
| 4 | Sun Dec 20 18:24:51 PST 2026 | 101 | 0/6/0 | 0.63s / 4s | HEAD + `panic_probe.diff` + `CV_REFINE_PANIC=1`: `solid-model --test read_as_tag --test repeat_history` (`0/1/0`, `0/5/0`) |
| 5 | Sun Dec 20 18:25:21 PST 2026 | 101 | 0/4/0 | 0.86s / 8s | HEAD + `spawn.diff`: `solid-model` (`chamferend`, `lever_fillet`, `read_as_tag`, `volumes`, 1 each) |
| 6 | Sun Dec 20 18:25:54 PST 2026 | 101 | 0/1/0 | 0.00s / 11s | HEAD + `inner.diff`: `solid-model --test named_files old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice` |
| 7 | Sun Dec 20 18:26:38 PST 2026 | 0 | 2/0/0 | 0.52s / 12s | `15d2d747` + `panic_probe.diff` + `CV_REFINE_PANIC=1`: `solid-engine --test exact` (2 tests) |
| 8 | Sun Dec 20 18:27:30 PST 2026 | 0 | 1/0/0 | 0.82s / 8s | `15d2d747` + forced spawn error: `solid-model --test read_as_tag every_file_the_tag_reads_keeps_its_pose_and_builds_as_on_the_tag` |
| 9 | Sun Dec 20 18:28:00 PST 2026 | 0 | 1/0/0 | 0.01s / 11s | `15d2d747` + `inner.diff`: `solid-model --test named_files old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice` |
| 10 | Sun Dec 20 18:28:58 PST 2026 | 101 | 0/1/0 | 4.19s / 26s | Put-back: remove `answer::display` in `display.rs` alone -> `solid-engine --lib final_answers::` |
| 11 | Sun Dec 20 18:29:47 PST 2026 | 101 | 0/1/0 | 4.20s / 6s | Put-back: remove `answer::check` in `last_allowance.rs` alone -> `solid-engine --lib final_answers::` |
| 12 | Sun Dec 20 18:30:12 PST 2026 | 101 | 0/1/0 | 0.21s / 2s | Put-back: remove `WorkerStart` classification alone -> `solid-engine --lib a_failed_refiner_start` |
| 13 | Sun Dec 20 18:30:36 PST 2026 | 101 | 0/1/0 | 0.20s / 2s | Put-back: drop failed-start `Err` marker alone -> `solid-engine --lib a_failed_refiner_start` |
| 14 | Sun Dec 20 18:31:00 PST 2026 | 101 | 0/1/0 | 0.21s / 2s | Put-back: remove `WorkerStopped` classification alone -> `solid-engine --lib a_lost_display_stage` |
| 15 | Sun Dec 20 18:31:32 PST 2026 | 101 | 0/1/0 | 0.00s / 2s | Put-back: remove `Panicked` classification alone -> `solid-engine --lib an_exact_panic_hands` |
| 16 | Sun Dec 20 18:32:01 PST 2026 | 0 | 4/0/0 | 4.16s / 5s | Restored: `solid-engine --lib -- a_failed_refiner_start a_lost_display_stage an_exact_panic_hands final_answers::` |
| 17 | Sun Dec 20 18:32:06 PST 2026 | 0 | 1/0/0 | 0.35s / 11s | Restored: `solid-engine --test display_starts` |
| 18 | Sun Dec 20 18:32:46 PST 2026 | 101 (×6) | 0/1/0 (×6) | 0.03–0.04s / 0.17–0.18s each | Six single-site `answer::display` put-backs (`display.rs:26`, `exact.rs:655`, `exact.rs:720`, `chamferend.rs:223`, `lever_fillet.rs:71`, `volumes.rs:125`) -> `display_starts` |
| 19 | Sun Dec 20 18:32:47 PST 2026 | 0 | 1/0/0 | 0.03s / 0.17s | Restored: `solid-engine --test display_starts` |
| 20 | Sun Dec 20 18:33:16 PST 2026 | 101 | 0/1/0 | 0.21s / 4s | `notice.diff` probe -> `solid-engine --lib a_failed_refiner_start` |
| 21 | Sun Dec 20 18:33:55 PST 2026 | 0 | 1/0/0 | 0.42s / 4s | Restored: `solid-engine --lib a_failed_refiner_start` |
| 22 | Sun Dec 20 18:33:59–18:34:01 PST 2026 | 101 (×3) | 0/1/0 (×3) | 0.06s, 0.03s, 0.03s / 1.62s, 0.17s, 0.16s | `display_starts` probes 5.1a (direct start), 5.1b (helper fn), 5.1c (`use ... as`) |
| 23 | Sun Dec 20 18:34:51 PST 2026 | 101 | 4/1/0 | 68.00s / 80s | 5 "Possible" app tests under `spawn.diff` (`ps` count 0) |
| 24 | Sun Dec 20 18:36:53 PST 2026 | 101 | 0/1/0 | 0.24s / 3s | `SOLID_VOLUMES_WRITE=1` against scratchpad copy of `volumes.txt` with `spawn.diff` |
| 25 | Sun Dec 20 18:37:19 PST 2026 | 0 | — | — / 2.70s | `81e8d8e7`: `cargo build --release --offline -p solid-engine` |
| 26 | Sun Dec 20 18:37:22 PST 2026 | 101 | — | — / <1s | `81e8d8e7`: `cargo test --release --offline -p solid-engine --lib --no-run` |

---

## Probes not run

- Whole-crate runs (`solid-engine`, `solid-model`, `solid`), the demo scripts (`tools/gate/demos.sh`), and normal `tools/gate/volumes.sh` (not owed; run on another machine).
- No app window was started.
- The remaining 23 "Possible" app test files in `notes/workerfinal1-app.tsv` beyond the five sampled.
- Actual OS thread-exhaustion (`spawn` failing naturally without `spawn.diff`) and injecting a B-rep kernel panic inside `vendor/csg_brep_model`.
- Bypassing `display_starts.rs` via a Rust macro (already acknowledged in the engineer's report as outside source-text scanning).

---

## Tree and process state

- `HEAD`: `c0f5acbe`
- `git status --short`: empty
- Nothing of mine is still running.
