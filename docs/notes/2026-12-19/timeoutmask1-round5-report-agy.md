# timeoutmask1 round 5: the engineer's report (agy, 21:26 to 23:14 with a pause by the architect from 21:39 to 23:02), 2026-12-19

Saved by the architect from the engineer's `report5.md`. Its logs are in `timeoutmask1-round5-evidence/`.

---

# timeoutmask1, round 5: tests holding `resolve_timed_out`'s `Cancelled` clause, single-pass kernel counts, and `build_named` worker retire (decision N-581)

- **Start / end (`date`):**
  - Started: `Sat Dec 19 21:26:45 PST 2026` (committed `b4852701` and completed all three take-out proofs before the architect's 21:39 load pause)
  - Resumed: `Sat Dec 19 23:02:53 PST 2026`
  - Ended: `Sat Dec 19 23:14:28 PST 2026`
- **Branch / HEAD:** `timeoutmask1` at **`b4852701`**
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
- **Tests-only diff (`git diff --stat 7be6a4fc..HEAD`):**
  ```
   crates/engine/src/mesh_engine.rs | 255 +++++++++++++++++++++++++++++++++++++++
   1 file changed, 255 insertions(+)
  ```
  Every changed line is inside `#[cfg(test)] mod tests` (`crates/engine/src/mesh_engine.rs:1859-2112`). Nothing outside `#[cfg(test)]` and `crates/engine/tests` was changed; nothing under `vendor/`, `app/`, or `crates/model/` changed; `--features testtime` builds cleanly with zero warnings.
- **Evidence beside this report:**
  - `r5_takeout_1_to1c.log`, `r5_takeout_2_single_pass.log`, `r5_takeout_3_c1b.log`
  - `r5_run_mesh_engine_mod.log`, `r5_run_timeoutmask.log`, `run_r5_40x.sh`, `r5_40x.log`
  - `r5_run_engine.log`, `r5_run_guards.log`, `progress.md`

---

## 1. Holding `resolve_timed_out`'s `Cancelled && deadline.expired() && !stop()` clause (law T(c))

- **Test:** `mesh_engine::tests::named_repeated_holes_budget_expiring_before_final_attempt_report_timeout_not_cancelled` (`crates/engine/src/mesh_engine.rs:1859-1942`)
- **What it tests:** All three named repeated holes from Review CF's probe (`repeated_straight_hole`, `repeated_counterbore` `{ diameter: 10., depth: 3. }`, `repeated_countersink` `{ diameter: 10., angle: 90. }`), asserting `solid.needs_pick_resolution()`:
  - With `BuildBudget::late_after_attempts(hang, Approximation::TimedOut, 1)` (budget expires right after attempt 1 — stock resolution — so `bindings.prepare` stops with `Err(Cancelled)` before the final attempt): asserts `budget.expired()`, `err.kind == BuildErrorKind::Refused(Approximation::TimedOut)`, `err.gave_up_for_time()`, and `err.message == "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again."`.
  - Same for `Approximation::Stuck` (`BuildBudget::late_after_attempts(hang, Approximation::Stuck, 1)`): asserts `err.kind == BuildErrorKind::Refused(Approximation::Stuck)`, `err.gave_up_for_time()`, and `err.message == timeout_error(Approximation::Stuck).message`.
  - Control: with `BuildBudget::late_after_attempts(hang, Approximation::TimedOut, 2)` (budget expires after the final attempt), each returns `Ok(...)` with `mesh.exact_given_up().is_none()` (and exact volume `23434.513322...` for `repeated_straight_hole`).
- **Take-out proof (`to1c`, alone, restored; `r5_takeout_1_to1c.log`, exit `101`, `0 passed; 1 failed` in `0.01s`):**
  Removed `|| (matches!(e.kind, crate::BuildErrorKind::Cancelled) && deadline.expired() && !stop())` at `crates/engine/src/mesh_engine.rs:422`:
  ```
  thread 'mesh_engine::tests::named_repeated_holes_budget_expiring_before_final_attempt_report_timeout_not_cancelled' panicked at crates/engine/src/mesh_engine.rs:1919:17:
  assertion `left == right` failed: repeated_straight_hole (first): expected Refused(TimedOut), got BuildError { message: "Build cancelled.", hole_failure: None, feature: None, kind: Cancelled, beside: None, lost: None }
    left: Cancelled
   right: Refused(TimedOut)
  ```

---

## 2. Single pass: a late truth is kept and not attempted again (law T(a))

- **Test:** `mesh_engine::tests::late_truth_runs_a_single_exact_pass_by_kernel_counts` (`crates/engine/src/mesh_engine.rs:1945-2034`)
- **What it tests:** Spawns itself alone in a child process (`--exact ... --test-threads=1`, `SOLID_SINGLE_PASS_CHILD=1`) so process-global `exact_cost` counters are never perturbed by sibling `--lib` test threads. Compares `refine_with_budget` in time (`BuildBudget::new(hang)`) against `BuildBudget::late_after_attempt(hang, cause)` at both `first` (`Approximation::TimedOut`) and `last` (`Approximation::Stuck`) on:
  - `fillet3` (`Solid::Fillet` r=3 on 40×20×30 box)
  - `cut` (`Solid::Boolean` Difference of 40×20×30 box minus r=4, h=40 cylinder)
  Asserts `in_time_cost.volume_integrals > 0`, `in_time_cost.faces_integrated > 0`, `in_time_cost.booleans > 0` on `cut`, exact body + matching volume + no approximation reason + no worker retirement, and strict equality of all three counts (`booleans`, `volume_integrals`, `faces_integrated`) between in-time and late builds. Counts only; no time is read.
- **Take-out proof (private second attempt on late `Ready`, alone, restored; `r5_takeout_2_single_pass.log`, exit `101`, `0 passed; 1 failed` in `0.06s`):**
  Added a private second `Exact::default().build(...)` pass inside `exact_until` when `expired && !timed_out && matches!(result, Ok(Refinement::Ready(_)))`:
  ```
  thread 'mesh_engine::tests::late_truth_runs_a_single_exact_pass_by_kernel_counts' panicked at crates/engine/src/mesh_engine.rs:2024:17:
  assertion `left == right` failed: fillet3 (first): volume_integrals must match single pass (late=2, in_time=1)
    left: 2
   right: 1
  ```

---

## 3. Answers to item 3

### 3a. `build_named`'s retire of a timed-out worker (lines 411–418, take-out `c1b`)

- **On a healthy worker (confirming Review CF's reading):** Every facade ask invoked by `build_named`'s non-`exact_until` arms (`Exact::material_volume`, `Exact::seat`, `Exact::drill_lines` in `crates/engine/src/exact/drill.rs` and `recipe::lower` in `crates/engine/src/exact/recipe.rs`) passes `Some(cancel)` into `Engine::ask`, where `cancel` checks `deadline.expired()` (the same `WorkTime` clock that `Engine::ask`'s `expired()` checks). Because `Engine::ask` checks `cancelled` before `expired()` (`vendor/csg_brep_model/src/engine.rs:401-411`), those asks return `Cancelled` before setting `self.timed_out`. Asks without a cancel closure (such as `copy_effects`'s `BrepEngine::bounds`) run inside `exact.build`, which is retired right after by `exact_until`.
- **Reachable in a unit test and now held:** With a worker made to say `timed_out() == true` through the real facade (`WorkTime::new(Duration::ZERO).run(|| BrepEngine::bounds(exact.worker(), steps))`), calling `build_named_with_budget` on a `MeshEngine::for_command()` engine with a `tag.capture = true` Box (`needs_pick_resolution() == true`) completes `bindings.prepare` without calling `exact_until` and skips `exact(&prepared, Exact)` because `command == true`, reaching lines 411–418 directly.
- **Kept test:** `mesh_engine::tests::build_named_retires_timed_out_worker_without_exact_until` (`crates/engine/src/mesh_engine.rs:2036-2111`). Asserts `build_named_with_budget` retires and replaces the dead worker (`!engine.exact.as_ref().unwrap().timed_out()`, `engine.retired_wait.is_some()`), marks the returned mesh `exact_given_up().is_some()`, and leaves the replacement worker healthy so the next build is exact (`vol = 6000`).
- **Take-out proof (`c1b`: `let worker_timed_out = false;` at line 411, alone, restored; `r5_takeout_3_c1b.log`, exit `101`, `0 passed; 1 failed` in `1.11s`):**
  ```
  thread 'mesh_engine::tests::build_named_retires_timed_out_worker_without_exact_until' panicked at crates/engine/src/mesh_engine.rs:2093:9:
  build_named must retire and replace a timed-out worker even when exact_until did not run
  ```

### 3b. What test-only wrappers for `refine_body` and `Engine::build_cancellable` would touch (not built)

Neither wrapper can be added strictly under `#[cfg(test)]` without modifying non-`#[cfg(test)]` production functions, so neither was built in this tests-only round:

- **`display_worker::refine_body`** (`crates/engine/src/display_worker.rs:455-470`): hardcodes `engine.refine_for(solid, preview, crate::mesh_engine::LAST_ALLOWANCE, cancelled)` inside a non-`#[cfg(test)]` function. Passing a `BuildBudget` to it would touch:
  1. `crates/engine/src/mesh_engine.rs`: raise `struct BuildBudget` (line 74) and `fn refine_with_budget` (line 500) to `pub(crate)`.
  2. `crates/engine/src/display_worker.rs`: split `refine_body` (lines 455–470) to create `BuildBudget::new(LAST_ALLOWANCE)` and delegate to `refine_body_with_budget(engine, solid, preview, &budget, cancelled, still_building)` (keeping `long_build` setup/teardown intact).
- **`Engine::build_cancellable`** (`crates/engine/src/mesh_engine.rs:582-629`): constructs `BuildBudget` internally in three places — `build_named(..., self.first_allowance, ...)` (line 588), the Hole retry `build_named(..., LAST_ALLOWANCE, ...)` (line 598, created only if `unfinished && !stop()` so the retry clock does not tick during the first attempt), and `BuildBudget::new(FIRST_ALLOWANCE)` on the unnamed path (line 603). Testing both the first allowance and the named `LAST_ALLOWANCE` retry with a maker would touch:
  1. `crates/engine/src/mesh_engine.rs`: extract `fn build_cancellable_with_budgets(&mut self, solid: &Solid, first: &BuildBudget, retry: impl FnOnce() -> BuildBudget, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>, BuildError>` on `MeshEngine`, delegating the named path to `self.build_named_with_budget(..., first, stop)` and `self.build_named_with_budget(..., &retry(), stop)` and the unnamed path to `self.exact_until(solid, stop, first, false)`, and have `Engine::build_cancellable` call it with `BuildBudget::new(self.first_allowance)` (or `FIRST_ALLOWANCE`) and `|| BuildBudget::new(LAST_ALLOWANCE)`.

---

## 4. Runs on `b4852701`

All runs executed offline in release mode with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time in the foreground:

| Run | Command | Exit | Passed | Failed | Ignored | Seconds (`real` / `user` / `sys`) | Log |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `cargo test --release --offline -p solid-engine --lib -- mesh_engine::tests::` | `0` | **17** | **0** | **0** | `6.34s` / `7.71s` / `0.87s` | `r5_run_mesh_engine_mod.log` |
| 2 | `cargo test --release --offline -p solid-engine --test timeoutmask` | `0` | **4** | **0** | **0** | `3.42s` / `1.34s` / `0.62s` | `r5_run_timeoutmask.log` |
| 3 | 40 consecutive runs of the 3 new tests (`run_r5_40x.sh`) | `0` | **40/40** (120/120 test cases) | **0** | **0** | `53.77s` / `99.56s` / `3.02s` | `r5_40x.log` |
| 4 | `cargo test --release --offline -p solid-engine --no-fail-fast` (49 test binaries / result lines) | `0` | **495** | **0** | **0** | `344.88s` / `601.62s` / `32.35s` | `r5_run_engine.log` |
| 5 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` (4 test binaries; 1,458 filtered out) | `0` | **43** | **0** | **0** | `107.00s` / `159.18s` / `5.54s` | `r5_run_guards.log` |

---

## 5. Git state and probes not run

- **`git log --oneline --first-parent 7be6a4fc..HEAD`:**
  ```
  b4852701 engine: hold resolve_timed_out Cancelled clause, single-pass counts, and build_named worker retire (N-581)
  ```
- **`git status --short`:** *(empty)*
- **Probes not run:**
  - `solid-model` whole crate (not asked in Round 5: no body's build changed; only `#[cfg(test)]` tests were added).
  - `makepad-csg-brep-model` facade crate, kernel tests, `tools/gate/volumes.sh`, `tools/gate/demos.sh`, and app window (not asked in Round 5; nothing outside `#[cfg(test)]` changed, app was not started).
  - Test-only wrappers for `refine_body` and `Engine::build_cancellable` (not built; both would require non-`#[cfg(test)]` changes as detailed in §3b).

