# timeoutmask1, round 4 (go on): post-attempt BuildBudget test maker and deterministic tests (decision N-557)

- **Start / end (`date`):**
  - Round 4 start (`git merge main` + N-553 stop): `Sat Dec 19 15:12:23 PST 2026`
  - Round 4 go-on (N-557) implementation & verification: committed `Sat Dec 19 15:28:08 PST 2026`, completed `Sat Dec 19 15:49:05 PST 2026`
- **Branch / HEAD:** `timeoutmask1` at `7be6a4fc`
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
- **Evidence beside this report:**
  - `report4.md`, `round4_polls_20runs.tsv`, `r4_polls_20runs.log` (the N-553 stop measurement)
  - `r4b_takeout_1_exact_until.log`, `r4b_takeout_2_build_named.log`, `r4b_takeout_3_attempt_exact_stop.log`, `r4b_takeout_4_refusal_masked.log`
  - `run_40_alone.sh`, `r4b_40_alone.log`, `run_40_loaded.sh`, `r4b_40_loaded.log`, `r4b_load1.log`..`r4b_load4.log`
  - `r4b_run1_engine.log`, `r4b_run2_guards.log`, `progress.md`

---

## 1. Merge with `main`

`git merge main --no-edit` (`aa779c81` into `cfb47caf`) -> commit **`263abddd`** (`Merge branch 'main' into timeoutmask1`), **0 conflicts** (`Merge made by the 'ort' strategy.`).

- **Files under `crates/engine/src` or `vendor/` touched by the merge:**
  - `crates/engine/src/shell.rs` (+106/-17, from `main` cleanly with no conflict; untouched by `timeoutmask1`).
  - **Nothing under `vendor/`.**
- Other files brought from `main`: `CHANGELOG.md` (auto-merged cleanly), `crates/engine/tests/finish.rs`, `crates/engine/tests/shell_openings.rs`, `docs/DECISIONS.md`, and `docs/notes/2026-12-19/`.

---

## 2. The test-only maker and its exact diff

No file under `vendor/` was touched, and no law logic changed.

### Where the maker lives

`BuildBudget` in `crates/engine/src/mesh_engine.rs` (lines 74–129):

- `#[cfg(test)] late_after_attempt: Option<(std::cell::Cell<usize>, Approximation)>` on `BuildBudget` (line 77–78).
- `#[cfg(test)] fn late_after_attempt(allowance: Duration, cause: Approximation) -> Self` (line 94): budget stays unexpired while the exact attempt runs (`bounded_stop` sees `false`), then expires immediately after `exact.build(...)` returns.
- `#[cfg(test)] fn late_after_attempts(allowance: Duration, cause: Approximation, attempts: usize) -> Self` (line 101): expires immediately after the `attempts`-th exact attempt returns (`attempts = 2` for a named build that resolves one stock body before the final feature attempt).
- `#[cfg(test)] fn already_expired(allowance: Duration, cause: Approximation) -> Self` (line 111): already spent before the attempt starts.
- `#[inline] fn finish_attempt(&self)` (line 120): empty no-op outside `#[cfg(test)]`; under `#[cfg(test)]`, decrements the remaining attempt count and sets `self.cause` when it hits 0.
- Called at `crates/engine/src/mesh_engine.rs:217` inside `exact_until`'s `attempt_exact` closure, immediately after `exact.build(...)` returns — right before `attempt_exact`'s post-build `check_cancelled(stop)?`, right before `exact_until`'s `let expired = deadline.expired();` (line 220), and right before `build_named_with_budget`'s `resolve_timed_out` check (line 419).
- Thin wrappers `build_named_with_budget` (line 356, called by `build_named`) and `refine_with_budget` (line 500, called by `refine_for`) accept `&BuildBudget` so unit tests can supply a `BuildBudget` directly without changing public signatures or any law logic.

### Exact diff outside `mod tests` (`git diff 263abddd..HEAD -- crates/engine/src/mesh_engine.rs`)

```diff
diff --git a/crates/engine/src/mesh_engine.rs b/crates/engine/src/mesh_engine.rs
index fec2a539..92897761 100644
--- a/crates/engine/src/mesh_engine.rs
+++ b/crates/engine/src/mesh_engine.rs
@@ -74,11 +74,58 @@ enum Refinement {
 struct BuildBudget {
     clock: WorkTime,
     cause: std::cell::OnceCell<Approximation>,
+    #[cfg(test)]
+    late_after_attempt: Option<(std::cell::Cell<usize>, Approximation)>,
 }
 
 impl BuildBudget {
     fn new(allowance: Duration) -> Self {
-        Self { clock: WorkTime::new(allowance), cause: Default::default() }
+        Self {
+            clock: WorkTime::new(allowance),
+            cause: Default::default(),
+            #[cfg(test)]
+            late_after_attempt: None,
+        }
+    }
+
+    /// Test-only budget (N-557): stays unexpired while the exact attempt runs, then
+    /// expires immediately after the attempt returns.
+    #[cfg(test)]
+    fn late_after_attempt(allowance: Duration, cause: Approximation) -> Self {
+        Self::late_after_attempts(allowance, cause, 1)
+    }
+
+    /// Test-only budget (N-557): expires immediately after the `attempts`-th exact attempt
+    /// returns (e.g. `2` for a named build that resolves one stock before the final build).
+    #[cfg(test)]
+    fn late_after_attempts(allowance: Duration, cause: Approximation, attempts: usize) -> Self {
+        Self {
+            clock: WorkTime::new(allowance),
+            cause: Default::default(),
+            late_after_attempt: Some((std::cell::Cell::new(attempts), cause)),
+        }
+    }
+
+    /// Test-only budget (N-557): already spent before the attempt starts.
+    #[cfg(test)]
+    fn already_expired(allowance: Duration, cause: Approximation) -> Self {
+        Self {
+            clock: WorkTime::new(allowance),
+            cause: std::cell::OnceCell::from(cause),
+            late_after_attempt: None,
+        }
+    }
+
+    #[inline]
+    fn finish_attempt(&self) {
+        #[cfg(test)]
+        if let Some((remaining, cause)) = &self.late_after_attempt {
+            let left = remaining.get().saturating_sub(1);
+            remaining.set(left);
+            if left == 0 {
+                let _ = self.cause.set(cause.clone());
+            }
+        }
     }
 
     fn expired(&self) -> bool {
@@ -165,7 +212,11 @@ impl MeshEngine {
         };
         #[cfg(feature = "testtime")]
         let timing = crate::testtime::Attempt::begin(&deadline.clock);
-        let result = deadline.clock.run(|| attempt_exact(|| exact.build(solid, self.batch, &bounded_stop, extrusion_next_faces), stop));
+        let result = deadline.clock.run(|| attempt_exact(|| {
+            let out = exact.build(solid, self.batch, &bounded_stop, extrusion_next_faces);
+            deadline.finish_attempt();
+            out
+        }, stop));
         let expired = deadline.expired();
         let timed_out = exact.timed_out() || (expired && stopped_for_time(&result));
         #[cfg(feature = "testtime")]
@@ -298,9 +349,13 @@ impl MeshEngine {
     }
 
     fn build_named(&mut self, solid: &Solid, verified_preview: Option<Arc<Mesh>>, allowance: Duration, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
+        let deadline = BuildBudget::new(allowance);
+        self.build_named_with_budget(solid, verified_preview, &deadline, stop)
+    }
+
+    fn build_named_with_budget(&mut self, solid: &Solid, verified_preview: Option<Arc<Mesh>>, deadline: &BuildBudget, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
         let mut prepared = solid.clone();
         let mut bindings = crate::bindings::Bindings::default();
-        let deadline = BuildBudget::new(allowance);
         let mut timed_out = false;
         let mut reason = None;
         let for_command = self.preview_first;
@@ -328,7 +383,7 @@ impl MeshEngine {
                 *out.borrow_mut() = deadline.clock.run(|| worker.drill_lines(s, axes.to_vec(), &cancel))?;
                 return Ok(None);
             }
-            match self.exact_until(s, stop, &deadline, matches!(input, crate::bindings::ResolveInput::ExtrusionNext))? {
+            match self.exact_until(s, stop, deadline, matches!(input, crate::bindings::ResolveInput::ExtrusionNext))? {
                 Refinement::Ready(mesh) => Ok(Some(mesh)),
                 Refinement::Unsupported(why) => {
                     if matches!(input, crate::bindings::ResolveInput::Bounds) {
@@ -338,7 +393,7 @@ impl MeshEngine {
                     if matches!(input, crate::bindings::ResolveInput::SketchPlane | crate::bindings::ResolveInput::HoleReferences)
                         && crate::rib::references::stock(s).is_some() {
                         let mut mesh = self.build_preview(s, stop)?;
-                        self.inherit_rib_references(s, &mut mesh, &deadline, stop)?;
+                        self.inherit_rib_references(s, &mut mesh, deadline, stop)?;
                         if mesh.has_reference_geometry() { return Ok(Some(mesh)); }
                     }
                     Ok(None)
@@ -372,7 +427,7 @@ impl MeshEngine {
                 Ok(mesh) => mesh,
                 Err(e) if matches!(e.kind, crate::BuildErrorKind::Cancelled) || stop() => return Err(e),
                 // What the triangles cannot build, the kernel may.
-                Err(e) => match self.exact_until(&prepared, stop, &deadline, false)? {
+                Err(e) => match self.exact_until(&prepared, stop, deadline, false)? {
                     Refinement::Ready(mesh) => mesh,
                     Refinement::TimedOut => return Err(timeout_error(deadline.timeout())),
                     Refinement::Unsupported(why) => return Err(approximation::finish_error(e, why.as_ref())),
@@ -396,7 +451,7 @@ impl MeshEngine {
         };
         let mut result = result;
         if !result.exact && !timed_out {
-            self.inherit_rib_references(&prepared, &mut result, &deadline, stop)?;
+            self.inherit_rib_references(&prepared, &mut result, deadline, stop)?;
         }
         let mut mesh = (*result).clone();
         if !mesh.exact {
@@ -438,18 +493,22 @@ impl MeshEngine {
     }
 
     pub(crate) fn refine_for(&mut self, solid: &Solid, preview: Result<Arc<Mesh>,BuildError>, allowance: Duration, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
+        let deadline = BuildBudget::new(allowance);
+        self.refine_with_budget(solid, preview, &deadline, stop)
+    }
+
+    fn refine_with_budget(&mut self, solid: &Solid, preview: Result<Arc<Mesh>,BuildError>, deadline: &BuildBudget, stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>,BuildError> {
         let started = trace_start();
         if self.exact.is_some() && solid.needs_pick_resolution() {
-            let mesh=self.build_named(solid,preview.ok(),allowance,stop)?;
-            trace(&mesh,started);
+            let mesh = self.build_named_with_budget(solid, preview.ok(), deadline, stop)?;
+            trace(&mesh, started);
             return Ok(mesh);
         }
-        let deadline = BuildBudget::new(allowance);
-        match self.exact_until(solid, stop, &deadline, false)? {
+        match self.exact_until(solid, stop, deadline, false)? {
             Refinement::Ready(mesh) => { trace(&mesh, started); Ok(mesh) }
             Refinement::Unsupported(Some(reason)) => {
                 let mut mesh = preview.map_err(|e| approximation::finish_error(e, Some(&reason)))?;
-                self.inherit_rib_references(solid, &mut mesh, &deadline, stop)?;
+                self.inherit_rib_references(solid, &mut mesh, deadline, stop)?;
                 Ok(settled(mesh, reason))
             },
             Refinement::Unsupported(None) => preview,
```

Verified `grep -rn "saw_late" crates/engine/` returns zero matches, and `--features testtime` builds cleanly with zero warnings.

---

## 3. The four tests before and after

All four CPU-time scans (`saw_late_*`) and every time-ratio assertion (`reuse_cost.cpu < base_cost.cpu`, `reuse_clock.clock.spent() < base_cpu / 10`) are removed.

| # | Before (`263abddd`) | After (`7be6a4fc`) |
| --- | --- | --- |
| 1 | `crates/engine/tests/timeoutmask.rs:58-100` (`fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu`): measured `exact_base`, scanned 11 CPU fractions (`0.05..=0.95`), asserted `saw_late_exact` (`cost.cpu > allow.mul_f64(1.05)`). Failed on the Mac mini when cold vs warm CPU times did not straddle a step. | **Deterministic module test:** `mesh_engine::tests::fresh_torus_late_after_attempt_keeps_exact_body_and_already_expired_times_out` (`mesh_engine.rs:1460-1491`): via `refine_with_budget` at both `first`/`TimedOut` and `last`/`Stuck`, `late_after_attempt` keeps exact torus body at `2π²·50·15²`, `approximation_reason() == None`, worker not retired; `already_expired` returns approximate timeout.<br>**Machine-independent integration test:** `fresh_torus_across_allowances_returns_exact_body_or_timeout` (`timeoutmask.rs:58-83`): across `[ZERO, 1ms, 5ms, hang()]`, every answer is exact body at expected volume or `exact_given_up().is_some()` (and exact at `hang()`). |
| 2 | `crates/engine/tests/timeoutmask.rs:103-143` (`late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door`): scanned 11 CPU fractions (`0.05..=0.95`), asserted `saw_late_own_words`. | **Deterministic module test:** `mesh_engine::tests::chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`mesh_engine.rs:1493-1523`): via `refine_with_budget` at both allowances, `late_after_attempt` keeps exact 25 mm Chamfer sentence, `!gave_up_for_time()`, `feature_refusal() == Some(FinishWidth)`, worker not retired; `already_expired` returns `gave_up_for_time()`.<br>**Machine-independent integration test:** `chamfer_refusal_across_allowances_returns_own_words_or_timeout` (`timeoutmask.rs:86-111`): across `[ZERO, 1ms, 5ms, hang()]`, every answer is own refusal words or `gave_up_for_time()` (and own words at `hang()`). |
| 3 | `crates/engine/tests/timeoutmask.rs:146-182` (`build_named_late_refusal_keeps_own_words_instead_of_timeout`): scanned 11 CPU fractions (`0.05..=0.95`), asserted `saw_late_own_words`. | **Deterministic module test:** `mesh_engine::tests::named_chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`mesh_engine.rs:1526-1563`): via `build_named_with_budget` at both allowances, `late_after_attempts(hang, cause, 2)` keeps `"The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`, `!gave_up_for_time()`, `feature_refusal() == Some(FinishWidth)`, worker not retired; `already_expired` returns `gave_up_for_time()`.<br>**Machine-independent integration test:** `named_chamfer_refusal_across_allowances_returns_own_words_or_timeout` (`timeoutmask.rs:114-141`): across `[ZERO, 1ms, 5ms, hang()]`, every answer is own named refusal words or `gave_up_for_time()` (and own words at `hang()`). |
| 4 | `crates/engine/src/mesh_engine.rs:1165-1424` (`late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances`): part 1b asserted `reuse_clock.clock.spent() < base_cpu / 10`; part 2 (lines 1352–1420) scanned 33 CPU fractions (`step in 0..=32`) and asserted `saw_late_truth`. | `mesh_engine.rs:1224-1457`: part 1 & 1b use `BuildBudget::already_expired` and assert `Arc::ptr_eq(&mesh, &reused)` (no time ratio); part 2 runs all 5 recipes (`torus_50_15`, `chamfer_width_box_25mm`, `hole_counterbore_inverted`, `loft_circle_to_rect`, `hole_off_body`) at both `first`/`TimedOut` and `last`/`Stuck` with `BuildBudget::late_after_attempt` (asserting each recipe's own truth and no worker retirement) and `BuildBudget::already_expired` (asserting `Refinement::TimedOut`). |
| + | `crates/engine/tests/timeoutmask.rs:22-55` (`kept_torus_reused_at_zero_allowance_keeps_exact_body_and_spends_no_kernel_work`): checked kernel counts + `reuse_cost.cpu < base_cost.cpu`. | `timeoutmask.rs:28-55`: removed the CPU-time comparison; asserts `Arc::ptr_eq(&kept, &reused)` and zero kernel counts (`booleans == 0`, `volume_integrals == 0`, `faces_integrated == 0`). |

---

## 4. Take-outs (each alone, verified red on content, then restored)

Commit **`7be6a4fc`** was tested against four isolated take-outs (each reverted immediately afterward with `git checkout -- crates/engine/src/mesh_engine.rs`, `git status --short` empty before the next run):

1. **T(a) out of `exact_until`** (`let timed_out = exact.timed_out() || expired;` at `mesh_engine.rs:221`; `r4b_takeout_1_exact_until.log`, exit `101`, **0 passed; 4 failed**):
   - `fresh_torus_late_after_attempt_keeps_exact_body_and_already_expired_times_out` (`crates/engine/src/mesh_engine.rs:1478:13`):
     `torus refine (first): expected exact body, got Some("the exact build timed out")`
   - `chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`crates/engine/src/mesh_engine.rs:1512:13`):
     `assertion left == right failed` — `left: "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again."`, `right: "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`
   - `named_chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`crates/engine/src/mesh_engine.rs:1548:13`):
     `assertion left == right failed: named chamfer (first): wrong refusal words` — `left: "Exact geometry timed out..."`, `right: "The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`
   - `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` (`crates/engine/src/mesh_engine.rs:1276:17`):
     `torus at first allowance discarded finished exact body`

2. **T(a) out of `build_named`** (`timed_out |= deadline.expired();` at `mesh_engine.rs:424`; `r4b_takeout_2_build_named.log`, exit `101`, **3 passed; 1 failed**):
   - `named_chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`crates/engine/src/mesh_engine.rs:1544:13`):
     `assertion left == right failed: named chamfer (first): wrong refusal words` — `left: "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again."`, `right: "The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`

3. **`attempt_exact` stop take-out (reviewer `to2`: passing `&bounded_stop` instead of `stop` to `attempt_exact`)** (`r4b_takeout_3_attempt_exact_stop.log`, exit `101`, **3 passed; 1 failed**):
   - `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` (`crates/engine/src/mesh_engine.rs:1436:25`):
     `loft_circle_to_rect (first) late_after_attempt: unexpected answer Ok("TimedOut")`

4. **Refusal's own words masked by timeout** (`stopped_for_time` treating `Err(_)` as `true` so `FeatureRefusal` is replaced by `Refinement::TimedOut`; `r4b_takeout_4_refusal_masked.log`, exit `101`, **1 passed; 3 failed**):
   - `chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`crates/engine/src/mesh_engine.rs:1512:13`):
     `assertion left == right failed` — `left: "Exact geometry timed out..."`, `right: "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`
   - `named_chamfer_refusal_late_after_attempt_keeps_own_words_and_already_expired_times_out` (`crates/engine/src/mesh_engine.rs:1548:13`):
     `assertion left == right failed: named chamfer (first): wrong refusal words` — `left: "Exact geometry timed out..."`, `right: "The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`
   - `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances` (`crates/engine/src/mesh_engine.rs:1436:25`):
     `chamfer_width_box_25mm (first) late_after_attempt: unexpected answer Ok("TimedOut")`

---

## 5. 80 runs of each new test (40 alone + 40 loaded)

All 8 tests (the 4 unit tests in `mesh_engine::tests` and the 4 integration tests in `crates/engine/tests/timeoutmask.rs`) were run 40 consecutive times alone and 40 consecutive times concurrently with four other `cargo test --release --offline -p solid-engine` runs (`--test facet_table`, `--test shell_round`, `--test exact`, `--test finish`), `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`:

| Suite | Mode | Runs | Passed | Failed | Wall (`real`) | Load averages (`uptime`) | Log |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 4 unit tests + 4 integration tests | 40 alone | 40 + 40 | **40/40 + 40/40** (320/320 test cases) | **0** | `78.56s` (`user 44.45s`, `sys 7.32s`) | `41.80 -> 38.92` | `r4b_40_alone.log` |
| 4 unit tests + 4 integration tests | 40 loaded (+ 4 concurrent cargo test runs) | 40 + 40 | **40/40 + 40/40** (320/320 test cases); loaders exited `0,0,0,0` | **0** | `160.96s` (`user 545.81s`, `sys 17.96s`; 40 loops finished in `74s`, remainder waiting for `facet_table` loader) | `35.78 / 36.64 / 36.74 / 35.54 / 35.63` during the 40 loops | `r4b_40_loaded.log` |

Every single one of the 80 runs of all 8 tests (640 test executions) passed with zero failures.

---

## 6. Runs on the final head (`7be6a4fc`)

All final-head runs ran offline in release mode with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one heavy run at a time:

| Run | Command | Exit | Passed | Failed | Ignored | Seconds (`real` / `user` / `sys`) | Log |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `cargo test --release --offline -p solid-engine --no-fail-fast` (49 test binaries / result lines) | `0` | **492** | **0** | **0** | `468.51s` / `777.92s` / `31.79s` | `r4b_run1_engine.log` |
| 2 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` (4 test binaries; 1,458 filtered out) | `0` | **43** | **0** | **0** | `69.73s` / `165.28s` / `5.95s` | `r4b_run2_guards.log` |

---

## 7. Git log, status, and probes not run

- **`git log --oneline --first-parent cfb47caf..HEAD`:**
  ```
  7be6a4fc engine: replace CPU-time scans with post-attempt BuildBudget test maker (N-557)
  263abddd Merge branch 'main' into timeoutmask1
  ```
  (`git log --oneline cfb47caf..HEAD` lists 59 commits: the 2 commits above plus the 57 commits from `main` up to `aa779c81` merged in `263abddd`.)
- **`git status --short`:** *(empty)*
- **Probes not run:**
  - `makepad-csg-brep-model` facade crate: not re-run in Round 4b because nothing under `vendor/` changed since `cfb47caf` (previously passed green on the second machine and in Round 3).
  - `solid-model` tests, `tools/gate/volumes.sh`, `tools/gate/demos.sh`, and app window: not required for Round 4b per the brief (no app/model/kernel/law code changed; app was not started).
