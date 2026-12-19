# timeoutmask1, stage 1 (measurement): the agy engineer's report

Handed back on 2026-12-18 at about 23:20; saved here at 23:10. The engineer's report, kept as it came. Its tables are in `timeoutmask1-stage1-evidence/` beside this note.

---

# timeoutmask1, stage 1: measurement report

- **Start / end (`date`):** `Fri Dec 18 22:45:18 PST 2026` / `Fri Dec 18 23:06:47 PST 2026`
- **Branch / HEAD:** `timeoutmask1` at `3c9611ff` (`main`, no source changes kept, no commits made)
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
- **Tables beside this report:** `paths.tsv`, `finding1.tsv`, `stops.tsv`, `volumes_cpu.tsv`, `engine_refusals_cpu.tsv`, `repair_lines.tsv`
- **Probes used:** `probe_volumes.rs` (`--features testtime` over `tools/gate/volumes.txt`), `probe_engine.rs` (`--features testtime` over the 22 refusal tests + `exact_time` + seams), `probe_mesh_engine.patch` & `probe_run3.txt` (temporary unit-probe run in `crates/engine/src/mesh_engine.rs`, immediately reverted)

---

## Summary

- **Finding 1 reproduces directly and measurably across all three failure classes** (plain-words refusals, triangle-and-exact input errors, and **finished exact bodies**):
  1. **Post-checkpoint real refusal discarded:** on a 25 mm Chamfer on a 20 mm-high box (`chamfer_width_box_25mm`), `exact.build` returned `Err(InvalidFeature(FinishWidth), "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.")` at `spent = 2.762 ms` against `allow = 2.722 ms`; `exact_until` (`mesh_engine.rs:184`) threw that refusal away and returned `"Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again."`
  2. **Fresh finished exact body discarded at both allowances:** on `Solid::Torus { radius: 50., tube: 15. }`, `exact.build` finished (`pre=Ready(exact=true, vol=222066.099)`) in the post-last-`check_cancelled` phase (`exact_vertices` + `acceptance::surface`) after both `FIRST_ALLOWANCE` (`spent = 12.744 ms` vs `allow = 10.596 ms`) and `LAST_ALLOWANCE` via `DisplayWorker` (`spent = 13.440 ms` vs `allow = 8.830 ms`). In both cases `exact_until:184` discarded the finished exact body, retired the worker, and returned an approximate preview marked `"the exact build timed out"` (first) or `"the exact build did not finish in two minutes of processor time..."` (final). Even a **kept** exact body reused by `MeshEngine::for_command()` in `0.005 ms` (`chamfer_varying_angle_tee_r6`, `pre=Ready(exact=true, vol=17378.107)`) was discarded when `expired` was true!
  3. **Double CPU spend on drilled named bodies:** on a repeated named Hole (`needs_pick_resolution() == true`), tripping `first_allowance` (`156.106 ms`) retired the worker and cleared its cache, causing `build_cancellable` lines 505–513 to rebuild both stock and drilled body from scratch at `LAST_ALLOWANCE` — **`336.687 ms` vs `164.322 ms` single pass (`2.05x` CPU; `+172.365 ms` spent twice)**.
  4. **Silent command bypass in `app`:** because `mesh_engine.rs:362`, `:430`, and `:538` turn a preview refusal/input error into `BuildError::out_of_time()` (for which `gave_up_for_time() == true`), `app/src/finish.rs:635` (and `app/src/patterns.rs:1019` for radial holes) treats a masked refusal as a timeout and **inserts the refused modifier row into the document** instead of refusing the command.
- **Finding 2 is confirmed to be a test-only artifact for all current production callers:** every `stop` closure passed by `crates/worker`, `DisplayWorker`, `TaskWorker`/`Worker`, `app/src`, and `mesh_engine.rs` itself is strictly monotonic (cannot answer `true` and later `false`), and both `TaskWorker::run` (`worker.rs:183`) and `DisplayWorker::exact_loop` (`display_worker.rs:422`) discard cancelled replies before publishing. Only `crates/engine/tests/finish.rs:757` (`superseded_graph_construction_stops_inside_a_cached_boolean`, using `polls.get() == limit`) triggers `mesh_engine.rs:538` (reproduced: `limit = 5` gave `polls = 6` and `Err(Refused(TimedOut))` instead of `Err(Cancelled)`).
- **How near real parts come to 5 s and 120 s:** across the 39 bodies of `tools/gate/volumes.txt` (315 exact attempts: 313 `ok`, 2 `unsupported` at 20–32 µs, 0 `error`), **15 bodies exceed 5.0 s** of total `build_named` CPU (up to **`31.036 s`** on `knob-hole-timeout.solid`, 25.9% of 120 s; single attempt max **`20.215 s`** on `knob2.solid`, 16.8% of 120 s), and 3 more sit at `4.77–4.97 s` (within 34 ms of 5 s). Across engine refusal recipes, `chamfer_no_sharp_edges` (`tests/finish.rs:573`) spends **`1.284 s`** on a P-core before refusing (`25.7%` of 5 s), and `exact_time::plate_100_holes` spends **`12.902 s`**. Refusals stacked on top of heavy real parts (`knob2`, `cover-6x4`, `enclosure`, `pillow`, `flange`) therefore cross `FIRST_ALLOWANCE` (5 s) in real use.

---

## 1. The paths, by reading (`paths.tsv`)

### What the deadline's clock counts

Every `BuildBudget` (`crates/engine/src/mesh_engine.rs:74-95`) wraps `WorkTime` (`vendor/csg_brep_model/src/work_time.rs:20-55`). `WorkTime::expired()` (`work_time.rs:36-38`) checks **both** clocks:
1. **CPU time:** `self.spent() >= self.allowance`, where `spent()` (`work_time.rs:42-45`) sums coordinator `thread_cpu_ns()` since `WorkTime::new` plus `worker_ns` accumulated by the kernel worker thread at `checkpoint()` / `on_worker()` (`work_time.rs:62-79`).
2. **Wall-clock watchdog:** `self.start.elapsed() >= self.wall_limit`, where `wall_limit` (`work_time.rs:30-31`) is `SOLID_TEST_HANG_SECONDS` when set, else `allowance * 3` (15 s for `FIRST_ALLOWANCE`, 360 s for `LAST_ALLOWANCE`).

`expired_reason(spent, allowance)` (`mesh_engine.rs:97-101`) maps `spent < allowance` to `Approximation::Watchdog`, `allowance == LAST_ALLOWANCE` to `Approximation::Stuck`, and otherwise `Approximation::TimedOut`. `timeout_error(cause)` (`mesh_engine.rs:103-109`) turns `TimedOut` into `BuildError::out_of_time()` (`crates/engine/src/lib.rs:675-677`: `"Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again."`) and `Watchdog`/`Stuck` into `BuildError::refused("approximate: <reason>", cause)`.

`crates/worker/src/lib.rs` only supervises thread exits/panics (`supervise`, `spawn_reply`); it never inspects or rewrites build errors or approximation reasons.

### The five callers (plus the 6th `exact_until` call site)

| Caller (`mesh_engine.rs`) | Engine entries served | Allowance | Clock | Where its words reach `app/src` |
| --- | --- | --- | --- | --- |
| **Line 344** (`build_named` closure -> `timed_out = true`; acts at `:367`, `:368`, `:377`) | `build` / `build_cancellable` on named solids (`:502`, hole retry `:512`); `build_within` on named solids (`:404`); `refine`/`refine_for` on named solids (`:417`, incl. `DisplayWorker` final answer `display_worker.rs:467`). *`DisplayWorker` first answer (`preview_loop`) uses `MeshEngine::mesh_only()` -> `named_preview` and never enters `build_named`.* | `self.first_allowance` (5 s, `:16`) on `:502`; `LAST_ALLOWANCE` (120 s, `:19`) on hole retry (`:512`), `DisplayWorker` final answer (`display_worker.rs:467`), `StepFile::add` (`exact/step.rs:225`), `integral` (`exact/integral.rs:16`); caller `allowance` in `build_within`. | `WorkTime`: CPU + wall watchdog (`work_time.rs:30-45`). | **Display final (`Ok` settled):** tree row `<name> (not exact: out of CPU time)` / `(not exact: stopped by the watchdog)` (`combine/tree.rs:135-136`); Properties `measure` shows `about ...`, `build_state` shows `approximate: <reason>`, `Rebuild` button shown (`combine.rs:123,365,536`, `refresh.rs:1233-1236`); STEP omits as `Approximate` (`export/step.rs:69,100`). **Display final (`Err`):** tree row `(failed: out of CPU time)` (`combine/tree.rs:131`), Properties hides size/mass and shows error in `build_state` + `Rebuild` button (`combine.rs:492-493`, `refresh.rs:1221-1236`), status bar health names failed row (`health.rs:110-135`). **Commands:** status bar, or `finish.rs:635` / `patterns.rs:1019` inserts row on `gave_up_for_time()`. |
| **Line 362** (`build_named` command fallback after `build_preview` `Err`) | `MeshEngine::for_command().build` / `build_cancellable` on named solids (`:502`, hole retry `:512`) when `bindings.prepare` succeeds and `build_preview` returns non-`Cancelled` `Err(e)`. | `self.first_allowance` (5 s, `:16`, budget shared with `bindings.prepare` from `:301`); `LAST_ALLOWANCE` (120 s, `:19`) on hole retry (`:512`). | Same `WorkTime` (`work_time.rs:30-45`). | Command workers (`modifier_worker`, `section_worker`, `extrusion_worker` when `!needs_exact`, `revolve_worker`; `replies.rs:18`, `features.rs:341`): overwrites preview `Err(e)` with `timeout_error` -> status bar on refusal, OR causes `finish.rs:635` / `patterns.rs:1019` to accept an invalid command as timed out and insert the row. |
| **Line 430** (`refine_for` -> `timed_out(preview, ...)`) | `DisplayWorker` final answer on unnamed solids (`display_worker.rs:467`); `MeshEngine::for_command().build` / `build_cancellable` on unnamed solids when `build_preview` fails (`:539 -> refine :411`); `build_within` on unnamed solids (`:407`, incl. `StepFile::add` & `integral`). | `LAST_ALLOWANCE` (120 s, `:19`) for `DisplayWorker` final / `StepFile` / `integral`; `FIRST_ALLOWANCE` (5 s, `:16`) via `refine` (`:411`); caller `allowance` via `build_within`. | Same `WorkTime` (`work_time.rs:30-45`). | **Display final:** same tree `(not exact: ...)` / `(failed: ...)`, Properties `build_state` + `Rebuild`, status health on `Err`, STEP omission. **Command (`:539`):** overwrites preview `Err(e)` with `BuildError::out_of_time()` -> status bar or `finish.rs:635` / `patterns.rs:1019` row insertion. |
| **Line 531** (`build_cancellable`, `build_preview` `Ok` -> `settled(mesh, ...)`) | `Engine::build` (`:493`) and `build_cancellable` (`:496`) on unnamed solids when `!preview_first` (`MeshEngine::new()`). Used by `failed_worker`/`Document::build_history` (`combine.rs:699,713`), `extrusion_worker` when `needs_exact` (`features.rs:341`), `repeat::resolve` (`repeat.rs:88`), `patterns.rs:525`, CLI STL (`export.rs:286`), `Worker` (`worker.rs:137`). | `FIRST_ALLOWANCE` (5 s, `:16`) hardcoded at `:518` (ignores `self.first_allowance`). | Same `WorkTime` (`work_time.rs:30-45`). | `HistoryRow.mesh` settled as approximate (`"the exact build timed out"`) -> Properties `about ...` / `build_state`, STEP omits as `Approximate` (`export/step.rs:69`). `repeat::resolve` refuses non-exact body (`repeat.rs:95`). CLI STL writes approximate triangles. |
| **Line 538** (`build_cancellable`, `build_preview` `Err` -> `timeout_error`) | Same callers as line 531 when `build_preview` returns `Err(_)`. | `FIRST_ALLOWANCE` (5 s, `:16`) hardcoded at `:518`. | Same `WorkTime` (`work_time.rs:30-45`). | `HistoryRow.failure` becomes `BuildError::out_of_time()` -> tree `(failed: out of CPU time)` (`combine/tree.rs:131`), Properties `build_state` + `Rebuild` (`refresh.rs:1230-1236`), status health, STEP omission (`Failed`). Extrusion/pattern/repeat workers report `"Exact geometry timed out..."` to status bar (or `patterns.rs:1019` bypass). CLI STL prints timeout error. Also Finding 2 (no `BuildErrorKind::Cancelled` check). |
| *Note: line 143* (`inherit_rib_references`) | Called from `build_named` (`:339,:373`), `refine_for` (`:426`), `build_cancellable` (`:528`) on settled approximate Ribs. | Shares caller's `BuildBudget`. | Same `WorkTime`. | Emits no timeout words; silently omits inherited stock references on `Refinement::TimedOut`. |

---

## 2. Finding 1, by test (`finding1.tsv`)

Measured in `probe_run3.txt` (via `probe_mesh_engine.patch`) with `exact_until` logging the pre-mask result of `attempt_exact` and `deadline.clock.spent()` right before `if expired`.

**Note on the varying-angle Chamfer on `main` (`3c9611ff`):** `chamfersize1` is not yet merged to `main`, so a tee-joint cylinder intersection chamfer (`chamfer_varying_angle_tee_r1.5` and `_r6`) still builds **exact** on `main` (`Ok(exact)`). Both that recipe and a real Chamfer refusal that `main` produces today (`chamfer_width_box_25mm`, `FeatureRefusal::FinishWidth`) are included below.

| Recipe | Allowance | Returned at (exact_until) | Truth (no deadline in the way) | First answer's words | Final answer's words | True? |
| --- | --- | --- | --- | --- | --- | --- |
| `chamfer_varying_angle_tee_r1.5` *(note: `chamfersize1` not on `main`)* | `FIRST=0 ms` / `LAST=0 ms` | `0.003 ms` / `0.016 ms` *(truth `494.562 ms`)* | `Ok(exact, vol=16969.770)` | Display preview: `Ok(approx, no reason)`; `build`: `Ok(approx, "the exact build timed out")` | Display final (`LAST=0`): `Ok(approx, "the exact build did not finish in two minutes of processor time...")` | **No** |
| `chamfer_varying_angle_tee_r6` *(kept body reused by `for_command`)* | `FIRST=0 ms` (`for_command`) / `LAST=0 ms` | **`0.005 ms` (`pre=Ready(exact=true, vol=17378.107)`!)** / `0.011 ms` | `Ok(exact, vol=17378.107)` *(preview fails)* | `for_command`: `Err("Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `chamfer_width_box_25mm` *(post-checkpoint real refusal)* | **`FIRST=2.722 ms`** / `LAST=0 ms` | **`2.762 ms` (`pre=Err(InvalidFeature(FinishWidth))`!)** / `0.014 ms` | `Err(FinishWidth): "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."` | Display preview: none (failed); `build`: `Err("Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `loft_circle_to_rect` (Loft exact refuses) | `FIRST=0 ms` / `LAST=0 ms` | `0.001 ms` / `0.023 ms` *(truth `0.029 ms`)* | `Ok(approx): "a loft between a round and a straight-sided section uses triangles"` | Display preview: `Ok(approx, no reason)`; `build`: `Ok(approx, "the exact build timed out")` | Display final (`LAST=0`): `Ok(approx, "the exact build did not finish in two minutes of processor time...")` | **No** |
| `shell_blind_pocket_3mm` (Shell exact refuses) | `FIRST=0 ms` / `LAST=0 ms` | `0.003 ms` / `0.015 ms` *(truth `78.442 ms`)* | `Ok(approx): "the exact kernel could not offset the shell walls inward by 3 mm"` | Display preview: `Ok(approx, no reason)`; `build`: `Ok(approx, "the exact build timed out")` | Display final (`LAST=0`): `Ok(approx, "the exact build did not finish in two minutes of processor time...")` | **No** |
| `fillet_too_large_cyl_r10` (Fillet too large; `finish.rs:342`) | `FIRST=0 ms` / `LAST=0 ms` | `0.002 ms` / `0.013 ms` *(truth `7.492 ms`, exact `Unsupported("the finish is too large for this rim. Try a smaller size")`)* | `Err(MeshFinish): "The triangle model could not verify the 10 mm fillet."` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `finish_108_edges` *(22-list: `finish.rs:782`)* | `FIRST=0 ms` / `LAST=0 ms` | `0.003 ms` / `0.015 ms` *(truth `30.633 ms`)* | `Err: "This body has 108 sharp edges. Pick the ones to round, at most 96 at a time"` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `shell_non_outermost_ledge` *(22-list: `finish.rs:773`)* | `FIRST=0 ms` / `LAST=0 ms` | `0.002 ms` / `0.019 ms` *(truth `7.082 ms`)* | `Err: "Only the outermost face can be opened. The picked plane is at -0.005 mm and the outermost is at 0.000 mm along its normal."` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `shell_beyond_cavity_tagged` *(22-list: `names.rs:425`, named)* | `FIRST=0 ms` / `LAST=0 ms` | `0.002 ms` / `0.009 ms` *(truth `0.008 ms`)* | `Err: "The wall is too thick to leave a cavity. Reduce its thickness."` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `hole_counterbore_inverted` *(22-list: `hole_profiles.rs:169`)* | `FIRST=0 ms` / `LAST=0 ms` | `0.001 ms` / `0.009 ms` *(truth `1.309 ms`)* | `Err(RecessDiameter): "The recess diameter must be larger than the drill diameter."` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `sketch_zero_thickness_wall` *(22-list: `sketch.rs:407`)* | `FIRST=0 ms` / `LAST=0 ms` | `0.001 ms` / `0.021 ms` *(truth `0.005 ms`)* | `Err: "The hole only touches the plate's edge, which would leave a wall of no thickness. Move it in, or let it cross the edge"` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `box_zero_width` (input error) | `FIRST=0 ms` / `LAST=0 ms` | `0.001 ms` / `0.008 ms` *(truth `0.005 ms`)* | `Err: "the box width (X) must be greater than zero (it is 0)"` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `sketch_two_points` (input error) | `FIRST=0 ms` / `LAST=0 ms` | `0.001 ms` / `0.007 ms` *(truth `0.004 ms`)* | `Err: "A path needs at least three different corners"` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `sphere_negative_radius` (input error) | `FIRST=0 ms` / `LAST=0 ms` | `0.001 ms` / `0.009 ms` *(truth `0.004 ms`)* | `Err: "the sphere radius must be greater than zero (it is -1)"` | Display preview: none; `build`/`for_command`: `Err("Exact geometry timed out...")` | Display final (`LAST=0`): `Err("approximate: the exact build did not finish in two minutes of processor time...")` | **No** |
| `torus_50_15` *(fresh finished exact body, late at `FIRST_ALLOWANCE`)* | `FIRST=10.596 ms` | **`12.744 ms` (`pre=Ready(exact=true, vol=222066.099)`)** | `Ok(exact, vol=222066.099)` *(spent `12.161 ms`)* | `build`: `Ok(approx, "the exact build timed out")` | Same (`build` does not retry unnamed solids): `Ok(approx, "the exact build timed out")` | **No** |
| `torus_50_15` *(fresh finished exact body, late at `LAST_ALLOWANCE` via `DisplayWorker`)* | `LAST=8.830 ms` (`first=4.415 ms`) | **`13.440 ms` (`pre=Ready(exact=true, vol=222066.099)`)** | `Ok(exact, vol=222066.099)` | Display preview: `Ok(approx, no reason)`; `poll_retry=true` (`"checking exact geometry: the exact body is still being built"`) | Display final: `Ok(approx, "the exact build did not finish in two minutes of processor time...")` | **No** |
| `repeated_named_hole` *(drilled named body, late at `FIRST_ALLOWANCE`, retried at `LAST_ALLOWANCE`)* | `FIRST=156.106 ms`, retry `LAST=120000 ms` | Attempt 1: `158.414 ms` (`expired=true`); Attempt 2: `165.969 ms` (`exact=true`) | `Ok(exact, vol=23434.513)` *(single-pass CPU `164.322 ms`)* | Attempt 1 expired -> preview built & discarded, worker retired & cache cleared | Attempt 2 (`:509-513`): `Ok(exact, vol=23434.513)`; total CPU **`336.687 ms`** vs `164.322 ms` | **Yes** *(exact, but 2.05× CPU)* |

### What happens to a finished exact body that returns after the allowance

- **At `FIRST_ALLOWANCE` (`Engine::build` / `build_cancellable`, unnamed or non-hole named):** the finished `Arc<Mesh>` is **lost**. `exact_until` (`mesh_engine.rs:184-190`) drops `result`, retires the exact worker (dropping `exact.meshes` and expiring the `Weak<Mesh>` just inserted into `kept`), replaces `*exact = Exact::default()`, and returns `Ok(Refinement::TimedOut)`. `build_cancellable` then runs `build_preview` on top of the finished exact work (on `torus_50_15`, spending `38.007 ms` total CPU — `+25.263 ms` for fallback triangles after exact already finished at `12.744 ms` — vs `12.161 ms` exact alone) and returns the approximate preview marked `"the exact build timed out"`.
- **At `FIRST_ALLOWANCE` on a drilled named body (`build_cancellable` lines 502–513):** the finished/expired attempt is **built again from scratch**. Because attempt 1 retires `exact` and discards its cache (including the uncut stock), attempt 2 (`LAST_ALLOWANCE`) rebuilds both stock and holes from scratch — measured **`336.687 ms` vs `164.322 ms` (`+172.365 ms`, `2.05×` CPU spent twice)**.
- **At `LAST_ALLOWANCE` (`DisplayWorker` final answer, `display_worker.rs:467` -> `refine_for:430`):** the finished exact body is **lost** and the worker is retired. While building past `FIRST_ALLOWANCE`, `poll_retry` makes the window show `"(checking exact geometry: the exact body is still being built)"` (`combine.rs:108,121`, `combine/tree.rs:120`). When `exact_until` discards the finished body after `LAST_ALLOWANCE`, the window displays:
  - Tree row (`combine/tree.rs:135-136`): `<name> (not exact: out of CPU time)` (or `<name> (failed: out of CPU time)` if no preview).
  - Properties `measure` (`mass_properties.rs:56`, `combine.rs:533`): `about <size>, about <vol> mm3` (approximate).
  - Properties `build_state` (`combine.rs:123,536`, `refresh.rs:1233`): `approximate: the exact build did not finish in two minutes of processor time. Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body`.
  - Properties and row context menu offer **Rebuild** (`combine.rs:365-370`, `refresh.rs:1234-1237`); choosing Rebuild rebuilds the entire part from scratch (`2×` CPU).

---

## 3. Finding 2: every `stop` passed to a build (`stops.tsv`)

| Scope | Location | Closure / logic | Can answer `true` then `false`? | Why |
| --- | --- | --- | --- | --- |
| `crates/worker` | `crates/worker/src/lib.rs` (none) | No `stop` closure (thread supervision only) | **No** | Does not invoke builds. |
| `DisplayWorker` | `crates/engine/src/display_worker.rs:70-73` (used at `:296`, `:410`) | `s.stop \|\| s.generation != generation` | **No** | `s.stop` only flips `false -> true` (`on_exit :79`, `Drop :258`); `s.generation` only increments (`+= 1` at `:188`). `exact_loop:422` also discards cancelled results. |
| `TaskWorker` / `Worker` (all `app/src` command & history workers) | `crates/engine/src/worker.rs:177-180` (used by `worker.rs:137`; `app/src/combine.rs:713`; `features.rs:340,437`; `finish.rs:49`; `patterns.rs:316,492,520`; `sections.rs:121`; `model/document/history.rs:136,187`; `extrusions.rs:150,184,195`; `engine/repeat.rs:88`) | `state.stop \|\| state.cancellation != cancellation \|\| state.queued.is_some()` | **No** | `state.stop` only flips `false -> true` (`Drop :150`). While a task runs, `state.queued` can only be cleared by `cancel()` (`:105`), which simultaneously increments `state.cancellation` (`:107`), keeping `state.cancellation != cancellation` true. `run():183` also discards cancelled replies. |
| Engine internal `&\|\| false` & CLI export | `mesh_engine.rs:493,:402,:404,:406,:407`; `app/src/export.rs:291`; `app/src/export/step.rs:225` | `&\|\| false` | **No** | Constant `false`. |
| Engine internal budget wrappers | `mesh_engine.rs:144,:162-165,:310,:318,:324,:347` | `stop() \|\| deadline.expired()` | **No** *(if caller `stop` is monotonic)* | `BuildBudget::expired()` (`:84-89`) latches on first expiry via `OnceCell<Approximation>`. |
| **Test (edge-triggered)** | **`crates/engine/tests/finish.rs:757` (`:763-766`)** | `polls.set(polls.get() + 1); polls.get() == limit` | **YES** | Exact equality (`== limit`, `limit` in `[1, 5]`): returns `true` on poll `#limit` and `false` on poll `#(limit + 1)`. |
| Other tests (`exact.rs:457`, `finish.rs:299,:806`, `sweep_loft_draft.rs:161`, `sketch_holes.rs:476`, `model/tests/history.rs:124,:257`) | Various | `>=` / `>` / constant `true` / constant `false` | **No** | Monotonic or constant. |

**Verdict on Finding 2:** **No production caller** in `crates/worker`, `crates/engine`, `crates/model`, or `app/src` can answer `true` and later `false`. The architect's hypothesis is confirmed: today this triggers only through the edge-triggered `stop` in `crates/engine/tests/finish.rs:757` (reproduced in `probe_run3.txt`: at `FIRST_ALLOWANCE = 0`, `limit = 5` returned `Err(Refused(TimedOut))` after `polls = 6` instead of `Err(Cancelled)` after `polls = 5`). Note that `mesh_engine.rs:367-368` (`build_named`) has the same unguarded `&& !stop()` pattern as line 538 (unlike line 358, which checks `matches!(e.kind, BuildErrorKind::Cancelled) || stop()`).

---

## 4. How near it is in real parts (`volumes_cpu.tsv`, `engine_refusals_cpu.tsv`, `capclock1-cpu-by-test.tsv`)

### A. Parts of `tools/gate/volumes.txt` (39 bodies, measured via `DisplayWorker` with `--features testtime`)

- **Total exact attempts (`B` rows):** `315` — **`313 ok`**, **`2 unsupported`**, **`0 error`**, `0 timeout`, `0 cancelled`.
- **The 2 non-`ok` exact attempts:** `samples/handle-and-funnel.solid` `Loft 1 #6` (`unsupported`, **`0.000032 s`**) and `Sweep 1 #3` (`unsupported`, **`0.000020 s`**). (`crates/model/tests/fixtures/review-missing-line.solid` fails in `bindings.prepare` after its input builds `ok` in `0.006400 s`.)
- **Top bodies by shared `build_named` CPU (full 39-body table in `volumes_cpu.tsv`):**

| Rank | File & body | Exact attempts | Max single attempt CPU (s) | Total `build_named` exact CPU (s) | Share of 5 s | Share of 120 s |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` `#13` | 10 (`ok:10`) | 13.405005 | **31.036169** | 620.7% | **25.9%** |
| 2 | `crates/model/tests/fixtures/knob2.solid` `#13` | 9 (`ok:9`) | **20.214763** | 24.254181 | 485.1% | 20.2% |
| 3 | `tools/gate/parts/knob2.solid` `#13` | 9 (`ok:9`) | 13.324404 | 15.798636 | 316.0% | 13.2% |
| 4 | `tools/gate/parts/cover-6x4.solid` `#14` | 12 (`ok:12`) | 6.484550 | 14.932861 | 298.7% | 12.4% |
| 5 | `crates/model/tests/fixtures/by-hand-5/cover-fresh-hole-timeout.solid` `#15` | 22 (`ok:22`) | 2.992865 | 14.583053 | 291.7% | 12.2% |
| 6 | `crates/model/tests/fixtures/by-hand-5/cover-planecut-timeout.solid` `#15` | 13 (`ok:13`) | 5.113093 | 11.704618 | 234.1% | 9.8% |
| 7–15 | `cover.solid`, `cover-v1.solid` (x2), `cover-6x4.solid`, `cover-mirror-timeout.solid`, `flange.solid`, `cap.solid`, `pillow.solid`, `enclosure.solid` | 8–37 | 1.046–5.452 | **5.436–11.379** | 108.7–227.6% | 4.5–9.5% |
| 16–18 | `pb2.solid`, `pillow-v1.solid`, `pillow-160-approx.solid` | 8 (`ok:8`) | 2.412–2.620 | **4.769–4.966** | 95.4–99.3% | 4.0–4.1% |

- **15 of 39 bodies exceed 5.0 s** (`FIRST_ALLOWANCE`) in total `build_named` CPU (7 exceed 5.0 s in a single `exact_until` call), and 3 more sit within `0.03–0.23 s` of 5.0 s. Any refused feature or failed history evaluation built on top of these real parts already crosses `FIRST_ALLOWANCE` (5 s).

### B. Engine test recipes (`engine_refusals_cpu.tsv` + `docs/notes/2026-12-18/capclock1-cpu-by-test.tsv`)

- **Reused from `capclock1-cpu-by-test.tsv` (120 tests, 564 exact builds, not repeated):**
  - Nearest to 5 s: `a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals` (**`4.219926 s`**, 84.4% of 5 s) and `extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop` (**`4.158951 s`**, 83.2% of 5 s); 10 tests > 1.0 s, 14 in `0.25–1.0 s`, 96 < `0.25 s`.
- **Measured with `--features testtime` (`engine_refusals_cpu.tsv`, 46 non-timeout `B` rows across all 22 refusal tests + `exact_time` + Item 2 recipes):**
  - **Refusal / error exact attempts (`37` `B` rows: `35 unsupported`, `2 error`):**
    - Largest refusal CPU: **`refusal22:chamfer_no_sharp_edges`** (`tests/finish.rs:573`) — `unsupported` at **`1.283979 s`** on a P-core (`25.7%` of 5 s; ~`2.2 s` on a background E-core).
    - Next largest refusals: `shell_blind_pocket_3mm` (`0.158382 s` on `solid-refine`, `0.090685 s` on `test`), `finish_108_edges` (`0.069547 s` on `solid-refine`, `0.034812 s` on `test`), `fillet_too_large_cyl_r10` (`0.016217 s` / `0.008865 s`), `shell_non_outermost_ledge` (`0.012270 s` / `0.007027 s`), `inside_step_shell` (`0.003314 s`), `empty_cut` (`0.002656 s`), `hole_counterbore_inverted` (`error`, `0.002413 s` / `0.001293 s`), `disjoint_intersect` (`0.002292 s`), `hole_miss` (`0.001047 s`). All remaining 20+ sketch/parameter/loft/cavity refusals took `0.000002–0.000036 s`.
  - **Heavy `exact_time.rs` recipes (not in `capclock1-cpu-by-test.tsv` because they use `build_within(LAST)`):**
    - `exact_time:plate_100_holes`: `ok` at **`12.901559 s`** (`258.0%` of 5 s, `10.8%` of 120 s).
    - `exact_time:plate_24_holes`: `ok` at `2.121384 s`.
    - `exact_time:plate_25_pockets`: `ok` at `0.350670 s`.
    - `exact_time:touching_holes_refusal`: `unsupported` at `0.000020 s`.

### C. Nearest overall to 5 s and to 120 s

- **Nearest to 5 s (`FIRST_ALLOWANCE`):**
  - *Already over 5 s:* 15 of 39 `volumes.txt` bodies (`5.44–31.04 s` total `build_named` CPU; 7 over 5 s in one attempt, up to `20.21 s`) and `exact_time:plate_100_holes` (`12.90 s`).
  - *Nearest below 5 s:* `tools/gate/parts/pb2.solid` (`4.966 s`, 34 ms below 5 s), `pillow-v1.solid` (`4.873 s`), `pillow-160-approx.solid` (`4.769 s`), `recheck-border.solid` (`4.538 s`), and in engine tests `a_ball_pointed_cone_and_nearly_horn_torus...` (`4.220 s`).
  - *Nearest refusal below 5 s (standalone):* `refusal22:chamfer_no_sharp_edges` (`1.284 s` on P-core). (A refusal on top of any of the 15 heavy `volumes.txt` parts exceeds 5 s immediately.)
- **Nearest to 120 s (`LAST_ALLOWANCE`):**
  - `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` at **`31.036 s`** total (`25.9%` of 120 s; `88.96 s` margin); single attempt max `crates/model/tests/fixtures/knob2.solid` at **`20.215 s`** (`16.8%` of 120 s); heaviest engine test `exact_time:plate_100_holes` at **`12.902 s`** (`10.8%` of 120 s). No measured part or refusal is close to 120 s on its own (though note the `~1.5–1.75x` CPU multiplier observed on background E-cores).

---

## 5. What a repair would touch (`repair_lines.tsv`)

No repair was written. In `crates/engine/src/mesh_engine.rs` of `main` (`3c9611ff`):

### Smallest change per finding

1. **Finding 1 — core (`crates/engine/src/mesh_engine.rs:169, 173-190`, `exact_until`):**
   - Only treat `expired` as a timeout (and retire `exact`) when `result` actually gave up for time — i.e., `Ok(Refinement::TimedOut)`, `Ok(Refinement::Unsupported(Some(why)))` where `why.given_up().is_some()` (covers kernel `DiagnosticKind::TimedOut` from `exact.rs:118`), or `Err(e)` where `matches!(e.kind, BuildErrorKind::Cancelled) || e.gave_up_for_time()`.
   - When `result` is already `Ok(Refinement::Ready(mesh))` (finished exact body), `Ok(Refinement::Unsupported(Some(why)))` with `why.given_up().is_none()` (plain-words exact refusal/fallback), or `Err(e)` that is neither `Cancelled` nor `gave_up_for_time()` (e.g. `FeatureRefusal`), **return `result` untouched without retiring `exact`** — and mirror that classification in the `#[cfg(feature = "testtime")]` match at lines `173-181`.
2. **Finding 1 — secondary (preview-error masking when `exact_until` genuinely stopped early at a checkpoint: `crates/engine/src/mesh_engine.rs:111-116`, `:362`, `:367-368`, `:430`, `:538`):**
   - When `exact_until` truly stopped for time (before reaching validation, or deferred by `retired_wait`) and `build_preview` returned `Err(e)`:
     - Valid exact-only geometry whose preview fails (`notch` with crossing outlines in `src/tests.rs:398`, `named_preview`'s `"Checking the named edge."` placeholder in `mesh_engine.rs:1066`, `HoleToNext` / `ExtrudeUntil` / `OnFace` / `DeferredRepeat`) **must keep returning `timeout_error`**.
     - Provably invalid inputs / feature refusals that `build_preview` already caught (`Box` width 0, `Sphere` radius -1, 2-point sketch, `FeatureRefusal`, `EmptyResult`) could be preserved if distinguished by `BuildErrorKind` (or if fast parameter validation runs before `exact_until`'s deadline check). That distinction is a design choice for the architect.
3. **Finding 2 (`crates/engine/src/mesh_engine.rs:538` and `:367-368`):**
   - Guard `matches!(e.kind, crate::BuildErrorKind::Cancelled)` before rewriting `Err(_)` to `timeout_error` at line `538` (and identically at `build_named` lines `367` and `368`), matching line `358`.

### Lines of `main`'s `crates/engine/src/mesh_engine.rs` a repair would change (for coordination with `aboutdigits1` and `copysay1`)

- Minimal repair (Finding 1 core + Finding 2): lines **`173-190`**, **`367-368`**, and **`538`**.
- If also preserving preview input/refusal errors after early checkpoint timeouts: additionally lines **`111-116`**, **`362`**, and **`430`** (and `BuildErrorKind` classification in `crates/engine/src/lib.rs`).

### Existing tests asserting today's words

- **Must keep passing (valid timeout semantics):**
  - `crates/engine/src/tests.rs:321` (assert `:398`, `a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers`): builds exact-only `notch` while `retired_wait` is true and asserts `reason.message.contains("timed out")`.
  - `crates/engine/src/mesh_engine.rs:1028` (`:1043-1046`, `elapsed_time_and_cpu_exhaustion_give_distinct_final_answers`): directly tests `timed_out(Err(BuildError::new("no preview")), reason)` for `"elapsed"`/`"Rebuild"`, `"processor time"`/`"Suppress"`, `"timed out"`.
  - `crates/engine/src/mesh_engine.rs:1052` (`:1064-1066`, `a_retired_exact_worker_keeps_a_verified_named_preview`): asserts `refine(&recipe, Err("Checking the named edge."))` returns `timeout_error(Approximation::TimedOut)`.
  - `crates/model/tests/volumes.rs:23,126`, `named_files.rs:143,151`, `legacy_hole_open.rs:66,85`, and `app/src` UI tests (`tests/new_features.rs:78,98`, `finish/tests.rs:198,222`, `tree_menu/tests.rs:74`, `deferred_input.rs:69`): test genuine timeouts or inject `BuildError::out_of_time()` directly — unchanged.
  - `app/src/patterns/tests.rs:435` (`:473`): already accepts either `"Linear Pattern 1 (failed: out of CPU time)"` or `"Linear Pattern 1 (failed)"`.
- **Tests that would flip from red to green under `FIRST_ALLOWANCE = 0` (already pass on `main`):**
  - Finding 2 repair fixes `crates/engine/tests/finish.rs:757` (`superseded_graph_construction_stops_inside_a_cached_boolean`).
  - Finding 1 (including preview-error preservation) fixes `worker::tests::builds_in_the_background_and_wakes` (`src/worker.rs:254`), `sketch_refusals_start_with_a_capital_letter` (`tests/sketch.rs:512`), and the 22 refusal tests listed in `capclock1-stop-handback-agy.md`.

---

## What I did not measure

- Did not launch the hidden `solid` GUI binary or run demo scripts (the app's window text for late bodies/refusals was verified directly by reading `app/src/combine/tree.rs`, `app/src/combine.rs`, `app/src/refresh.rs`, `app/src/mass_properties.rs`, and `app/src/health.rs`).
- Did not re-run the 120 engine tests already measured in `docs/notes/2026-12-18/capclock1-cpu-by-test.tsv`, nor the remaining non-refusal tests of `solid-engine`, `solid-model`, or `app`.
- Did not measure `chamfersize1`'s varying-angle Chamfer refusal itself because `chamfersize1` is not yet merged on `main` (`3c9611ff`).
- Did not inspect branches `aboutdigits1` or `copysay1` (not read outside worktree, per brief).

## Worktree state

`git status --short`:
```
(empty)
```
