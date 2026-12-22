# Review CV of exactload1: the reviewer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

Not clean

Review CV of `exactload1`. Trial is `.worktrees/new/reviewR` at 817ef225, main is `.worktrees/new/reviewRm` at 1e79d1a1. I worked 12:50 to 13:52 PST, 2026-12-20, by `date`.

The branch is not clean for one reason, finding 1: the helper can swallow a display-worker failure, and a test then passes when it should fail. I showed this with an injected fault. It is narrow and the fix is one line, but the brief's rule is "none that can pass when it should fail". Nothing else I checked failed: no figure changed, exactness is asserted on the final answer, every take-out goes red, and the fault comes back with the change taken out.

## Findings, most serious first

**1. `FinalSession::build_batch` can return a stopped worker's previews as if they were final answers.** File: `crates/model/tests/support/display_final.rs`.
- **Why it happens.** In `display_worker.rs`, `on_exit` (lines 75-101) records the failure and then pushes a final reply for the bodies still waiting. For each one that reply holds either the preview, marked approximate with the reason "The display refinement worker panicked", or an `Err`. The helper's loop polls first and checks `take_failure()` only when the poll comes back empty. So it takes that reply, `names` empties, and the loop returns. `take_failure` is reached only if the poll falls in a short race window. The engineer's report says the helper "checks take_failure()"; in practice it almost never does.
- **What breaks.** A test that does not assert exactness gets a preview and can go green. The next build in the same session would fail, so only the last build of a session is exposed. `name_edge` and `bodies` in `named_files.rs` make a fresh session on every call, so every build there is exposed.
- **The probe.** I added an env-gated panic just before `refine_body` in `exact_loop`, as a probe, and removed it afterwards. With every refinement panicking:
  - `named_files::old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice` **passed**. Both `bodies()` strings were previews with `exact=false`, so they matched, and `exact_given_up()` is None for an `Explained` reason.
  - The other three `named_files` tests failed, but only by chance: `edge_name(0)` is None on a preview (named_files.rs:136).
  - `round_part_dimensions` failed 0/6 passed, through the second submit's `Err`. `exact_profiles` failed both tests I ran, because it asserts exactness.
- **The fix.** After the `while` loop, add:
  `if let Some(failure) = self.worker.take_failure() { panic!(...) }`
  With that added (as a probe, removed afterwards), all four `named_files` tests fail: `panicked at crates/model/tests/support/display_final.rs:88:13: CV fix probe: the display worker stopped during this batch: The display refinement worker panicked`.
- **Same shape elsewhere, not this branch's.** `crates/model/tests/support/tag_body.rs::final_body` also polls before `take_failure`. `crates/engine/tests/support/display.rs::final_mesh` never calls it.

**2. `named_files.rs` was never red, so it is a rewrite rather than a repair.** I set it back to main's file and ran it at background priority: green, 4/0. The old `for _ in 0..2` loop rebuilt with a fresh engine up to twice when the answer was "the exact build timed out", then asserted it was not a timeout. So it held that the compared bodies were not timed-out stand-ins. The new code holds that more strongly: the final answer cannot be TimedOut, and `exact_given_up().is_none()` also excludes Stuck and Watchdog. `mesh.exact` is still inside the string compared across processes. Nothing is lost, but the claim that a repair goes red with its change taken out cannot be made for this file.

**3. The tests now cost more CPU.**
- `exact_profiles` at background priority: 126 s user with main's file (my take-out) against 375-407 s on the branch (engineer's numbers).
- The three programs together on the trial: 323 s user plain, and 391-505 s user per background run.
- The causes are the display worker's mesh preview pass per body and its exact thread. That thread runs at class BACKGROUND, which `makepad_cpu_budget` maps to QoS UTILITY (0x11), so it is more likely to land on efficiency cores even in a plain run.
- `MeshEngine::build_within(solid, LAST_ALLOWANCE)` exists, documented as "for a test that must have the exact answer and measures it in CPU time (N-078)". It would avoid both costs, but AGENTS.md names the display worker's final answer, so this is your call, not a fault.

**4. Minor, read only, not probed.** The helper numbers bodies 1..n in every batch, so unrelated bodies share ids across batches in one session. The display worker keeps resolution hints by id, and they are used for the preview only. The product says the preview checks the whole recipe before reusing a hint, and the final exact answer does not depend on hints. Only an approximate final answer for a body with picks could see a stale hint. None of these tests asserts such a body.

**5. A third copy of the same helper.** `support/tag_body.rs::final_body` already existed in the model's tests and does the same job. Not a fault.

## What held

- **No figure changed.** Every expected figure in the three files is the same number as on main.
- **Exactness is still asserted, on the final answer:**
  - in `exact()` and in `steps` (each of the four parts in the batch);
  - in the base-resize test's `else` branch, with the same refusal words;
  - in `turned_profiles` (each body exact and near its figure, and the cone's tip at 180 still "about" with its reason);
  - as `rebuilt.exact` and `body.exact` in `round_part_dimensions`.
- **Nothing that was asserted is gone.** `exact_solid` was folded into the batch.
- **No test in the three files meant the first answer** by name or comment.
- **The wait is not a clock.** It waits on the wake channel up to `tools/gate/hang-seconds`, read through `include_str!` from the right path (four levels up). There is no sleep and no assertion on elapsed time. On timeout it panics naming the bodies it waited for. The deadline is per batch, which is stricter than per body.
- **No answer is mixed up between bodies.** The revision rises on every batch, `submit` clears old replies, replies of another revision are skipped, and results are placed by id.
  - Probe `cv_two_bodies_in_turn_each_get_their_own_answer`: cubes 2, 3, 5 and 7 in one session each gave their own volume. Passed.
  - Probe `cv_a_batch_keeps_input_order_with_a_refusal_in_the_middle`: [9-cube, Invalid, 2-cube] came back 729, "Invalid outline.", 8, and the session went on afterwards (64). Passed.
- **The guards pass.** All seven, 49 tests.

## Take-outs and their panic lines

Each was done alone and restored afterwards (`git status` empty after each).

**Fault put back** (file set to main's, background priority, `taskpolicy -b`):
- `exact_profiles`: red, exit 101, 5 passed / 4 failed.
  - `exact_profiles.rs:97:33: base 110 centred: about 185597.18532389976`
  - `exact_profiles.rs:24:5: v1: about 191560.57837421552 (Some("the exact build timed out"))`
  - `exact_profiles.rs:240:5: a ball 0 360: about 4175.515957947023 (Some("the exact build timed out"))`
  - `exact_profiles.rs:24:5: 160: about 215560.57837421552 (Some("the exact build timed out"))`
  - This matches the engineer's take-out.
- `round_part_dimensions`: red, exit 101, 4/2.
  - `round_part_dimensions.rs:11:60: ... BuildError { message: "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.", ... kind: Refused(TimedOut) ... }`, the same in both failing tests (an_older_version..., the_hub_keyway...).
  - The engineer did not take this one out; it matches their red table.
- `named_files`: **green**, exit 0, 4/0 (see finding 2).
- **Restored and green:** the three programs at background priority on the restored tree, exit 0: 9/0, 4/0, 6/0.

**Wrong figures, plain:**
- `exact_profiles` 191555.398 changed to 191556.398: `exact_profiles.rs:32:5: v1: 191555.39784580527 against 191556.398`
- `round_part_dimensions` line 79, 15.3 changed to 15.4: `round_part_dimensions.rs:48:5: 15.3 != 15.4`
- `named_files`, the first " true " in the written expected record changed to " false ": the child fails at `named_files.rs:178:17: assertion left == right failed`, and the parent at `support/child.rs:10:5: the child process did not run ... alone and pass (exit status: 101)`

**Truly approximate body through the helper** (Sphere r=10000, asserted exact): `probe_cv.rs:39:5: PROBE-APPROX big ball: about 4175515957946.9565 (Some("the exact surface needs too many triangles"))`. It is not reported exact.

**Refused build:** `probe_cv.rs:46:28: refused: BuildError { message: "PROBE-REFUSED Invalid outline.", ... }`. Run alone it took 0.21 s in the test and 0.34 s real, so it does not wait out the hang time. `a_profile_that_crosses_its_axis_is_refused_in_words` passes on the trial too.

**Exact switched off** (`SOLID_ENGINE=mesh`): `exact_profiles.rs:27:5: plate: about 37022.666762172135 (Some("mesh-only mode is selected"))`. The helper does not report exact.

## The ten nearest the line

How I measured: `SOLID_ENGINE_TRACE=1`, one test at a time, plain priority, on the trial. I ran every test in the engineer's class except the three changed programs: 54 binaries, 184 rows, 179 parsed, every binary exit 0. The figure is the largest single traced build's process CPU in the test.

I excluded tests that also use a DisplayWorker or `build_within` (columns in `class_tests.tsv`). On efficiency cores the engineer saw 2.6 to 3.8 times the CPU, against the red bodies' 2.4-3.9 s here.

| # | Test | Largest build CPU | Note |
| --- | --- | --- | --- |
| 1 | engine/hole_profiles `mirrors_and_bolt_circles_copy_the_whole_drill_profile` | 2910.6 ms | has holes, so probably saved by the retry at LAST_ALLOWANCE |
| 2 | model/refgone `h1_the_sketchs_door_keeps_the_rim_as_it_is_now` | 2608.8 ms | no hole, no retry |
| 3 | model/linear_grid `a_linear_hole_grid_reopens_and_grows_a_column_in_the_same_feature` | 2389.8 ms | hole grid, probably saved by the retry |
| 4 | model/imported_step `losing_a_mirror_plane_preserves_its_imported_seed_for_the_next_feature` | 1650.5 ms | |
| 5 | model/lasting_faces `the_v35_clevis_pin_follows_the_mirrored_ear_and_its_chamfer_follows_the_pin` | 1535.8 ms | |
| 6 | model/lasting_faces `each_flat_face_on_the_three_saved_parts_resolves_to_itself` | 1505.3 ms | |
| 7 | model/names `removing_the_outline_that_owned_a_named_line_never_moves_the_fillet_to_the_remaining_plate` | 1502.5 ms | |
| 8 | model/lasting_faces `the_old_clevis_rim_acquires_its_unique_name_on_the_next_edit_only` | 1501.4 ms | |
| 9 | model/reference_planes `fixed_dimension_features_place_a_new_shape_before_the_display_worker_finishes` | 1472.7 ms | its name says it means the first answer |
| 10 | engine/shellexact1 `table_1_promoted_loft_shells_controls_and_refusals` | 1312.6 ms | |

- **Excluded but large:** model/through_ends `a_cut_that_goes_through_ends...` at 21653 ms (a mesh build, 9339 builds), and model/review_h_ring `review_h_ring_counts` at 8549.6 ms (exact). Both also use a DisplayWorker, so the largest build may not be a first build.
- **Limits of the figure:** the trace is process CPU over one build, nested builds included. It is not the allowance's own WorkTime, so read it as a ranking, not an exact distance to 5 s.

## Runs

All runs were release, offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and `ulimit -t 3600`, one at a time.

| Run | Exit | Passed / failed / ignored | Time |
| --- | --- | --- | --- |
| Trial plain, the three programs, 12:51:59-12:55:38 | 0 | exact_profiles 9/0/0 (128.68 s), named_files 4/0/0 (60.42 s), round_part_dimensions 6/0/0 (11.11 s) | real 219.18, user 323.16 |
| Trial background ×5, 12:56:19-13:21:50 | all 0 | every run 9/0/0, 4/0/0, 6/0/0 | see below |
| Take-out exact_profiles (bg) | 101 | 5/4/0 | 54.36 s; real 57.58, user 126.11 |
| Take-out round_part_dimensions (bg) | 101 | 4/2/0 | 5.43 s; real 8.51, user 20.29 |
| Take-out named_files (bg) | 0 | 4/0/0 | 71.27 s; real 73.91, user 73.77 |
| A1 wrong figure, exact_profiles, one test | 101 | 0/1 | 5.55 s |
| A2 wrong figure, round_part_dimensions, one test | 101 | 0/1 | 6.56 s |
| A3 wrong record, named_files, one test | 101 | 0/1 | 32.35 s |
| B probe_cv, all four | 101 | 2/2 (the two take-outs failed as intended) | 1.06 s |
| B probe_cv, refused alone | 101 | 0/1 | 0.21 s |
| C SOLID_ENGINE=mesh, one exact_profiles test | 101 | 0/1 | 0.01 s |
| D1 panic probe, named_files | 101 | 1/3 (old_loft_cap passed: finding 1) | 0.84 s |
| D2 panic probe, round_part_dimensions | 101 | 0/6 | 0.43 s |
| D3 panic probe, exact_profiles, two tests | 101 | 0/2 | 0.22 s |
| D4 panic probe plus the fix, named_files | 101 | 0/4 | 0.21 s |
| Seven guards on the trial, 13:26:23-13:27:41, **count read 1** | 0 | 49/0/0, 1585 filtered | real 78.44, user 272.26 |
| Trace measurement, 54 binaries, 13:27:49-13:44:30 | all 0 | | |
| Restored trial, background, the three programs, 13:45:29-13:51:16 | 0 | 9/0/0 (228.19 s), 4/0/0 (99.96 s), 6/0/0 (15.73 s) | real 347.77, user 479.01 |

Background ×5, per run (exact_profiles / named_files / round_part_dimensions test seconds; then real and user):
1. 175.24 / 91.29 / 15.00; real 281.93, user 392.58
2. 165.88 / 97.85 / 17.30; real 281.44, user 397.73
3. 173.21 / 110.04 / 14.25; real 297.94, user 405.20
4. 233.23 / 110.93 / 10.77; real 355.38, user 504.61
5. 198.23 / 100.85 / 14.42; real 313.81, user 390.71

The five-minute load was 7 to 11 throughout.

## Probes I did not run

- A real (not injected) display-worker failure. I know of no solid that panics the worker's own code outside the kernel's catch.
- A probe of the stale-hint path in finding 4.
- A two-body batch where the first body is slow and the second fast, timed against each other.
- Main's worktree `reviewRm` was not built or run. The take-outs were done in the trial by setting each file back to main's.
- The model's whole crate, as the brief said.
- The app's tests beyond the seven guards, the demos and volumes.
- A background-priority trace run of the ten nearest; their figures are plain-priority only.
- Five rows of the trace table did not parse to a result (output layout). Their binaries all exited 0.

## git status --short

- reviewR (817ef225): empty
- reviewRm (1e79d1a1): empty

Every probe file and patch was removed or reversed. Logs, probes and tables are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cv/ (t1 to t7 logs, `probe_cv.rs`, `panic_probe.diff`, `helper_fix_probe.diff`, `trace_joined.tsv`, `trace/`).
