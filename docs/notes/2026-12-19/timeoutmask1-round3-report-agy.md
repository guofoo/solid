# timeoutmask1, round 3 (N-505): the agy engineer's report

Handed back on 2026-12-19 at 08:15; saved here at once. Kept as it came (`report3.md` in its folder).

---

# timeoutmask1, round 3: repair report (decision N-505)

- **Start / end (`date`):** `Sat Dec 19 05:48:13 PST 2026` / `Sat Dec 19 08:14:05 PST 2026`
- **Branch / HEAD:** `timeoutmask1` at `cfb47caf` (`main` merged at `9510e756`; Review CF compared against `3402f2d6`)
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
- **Tables beside this report:** `round3_sites.tsv`, `round3_forced_bounds.tsv`, `round3_display.tsv`, `round3_replay.tsv`, `round3_sweep.tsv` (`round3_sweep_s0..3.tsv`)
- **Logs beside this report:** `r3_sites.log`, `r3_forced_bounds.log`, `r3_forced_extra24.log`, `r3_replay.log`, `r3_sweep.log`, `r3_takeout_1_c1.log`, `r3_takeout_2_c2.log`, `r3_takeout_3_c3.log`, `r3_takeout_4_resolve_timed_out.log`, `r3_takeout_5_guard378.log`, `r3_takeout_6_guard384.log`, `r3_run1_engine.log`, `r3_run2_model.log`, `r3_run3_app.log`, `r3_run4_volumes.log`, `r3_run5_facade.log`

---

## 1. Merge with `main`

Merged `main` (`9510e756`, holding `removealone1` and `shellexact1`, including `shellexact1`'s changes to `vendor/csg_brep_model/src/engine.rs`) into `timeoutmask1` in commit `554d575b`.

- **Conflict:** one file only — `CHANGELOG.md`, where `main` added the `removealone1` and `shellexact1` entries at the same heading where `timeoutmask1` added its Stage 2 entry.
- **Resolution:** kept both sides in full (`main`'s `removealone1` and `shellexact1` entries followed by `timeoutmask1`'s entry). No source file conflicted.

---

## 2. Sites table (`round3_sites.tsv`) and `(c3)` reader audit

Every one of Review CF's 17 sites was audited and measured (uncommitted, in `round3_sites.tsv`, 22 rows covering all 17 sites, splitting multi-path sites `2`, `4`, `14`, `15`):

- **Summary counts:**
  - **Total rows:** 22 (covering all 17 sites).
  - **Reached with clock forced out:** **17 rows**; **not reached:** **5 rows** (`5`, `6`, `12`, `15b`, `16`, reasons below).
  - **Head (`554d575b`, merged `main` + Stage 2):** `timeout = 9`, **`other = 8`** (`1`, `2a`, `4a`, `4b`, `9`, `14a`, `14b`, `15a`), **`next_exact = false` on 6 rows** (`1`, `4a`, `4b`, `9`, `14a`, `14b`).
  - **Change (`c1` + `c2` + `c3`):** **`timeout = 17`**, **`other = 0`**, **`next_exact = true` on 22 of 22 rows**.

| Site | Location | Reached | Head verdict | Head next exact | Change verdict | Change next exact | Summary |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `1` | `vendor/csg_brep_model/src/engine.rs:352-353` | yes | `other` | `false` | `timeout` | `true` | `timed_out` set on `bounds#1`; `pattern_axes::read` gets `gone()` -> `c1` retires worker |
| `2a` | `vendor/csg_brep_model/src/engine.rs:367-375` | yes | `other` | `true` | `timeout` | `true` | Abandoned job still stopping with cancel closure & clock out -> `c2` returns `Cancelled` |
| `2b` | `vendor/csg_brep_model/src/engine.rs:367-375` | yes | `timeout` | `true` | `timeout` | `true` | Abandoned job still stopping on `bounds#1` (no cancel closure) & clock out -> `c2` returns `TimedOut` |
| `3` | `vendor/csg_brep_model/src/engine.rs:389-393` | yes | `timeout` | `true` | `timeout` | `true` | `ask` sees `bounded_stop` cancelled -> `DiagnosticKind::Cancelled` |
| `4a` | `vendor/csg_brep_model/src/engine.rs:395-400` | yes | `other` | `false` | `timeout` | `true` | Clock out on `bounds#0` with slow answer -> `timed_out` set; `c1` retires worker |
| `4b` | `vendor/csg_brep_model/src/engine.rs:395-400` | yes | `other` | `false` | `timeout` | `true` | Clock out on `bounds#1` (`cone_cut`, slow) poisons worker; `c1` retires worker |
| `5` | `vendor/csg_brep_model/src/engine.rs:301` | not reached (`not_reached_as_non_cancel`) | `-` | `true` | `-` | `true` | Worker-side only: `send` fails only after coordinator already returned `Cancelled`/`TimedOut` and dropped receiver; cannot surface to coordinator |
| `6` | `vendor/csg_brep_model/src/engine.rs:549-552,727-729` | not reached (`not_reached_by_clock`) | `-` | `true` | `-` | `true` | `GIVES_WAY` unwinds a `Background` job for a higher-class job and re-queues internally (never returned); `:727` returns `DiagnosticKind::Cancelled` |
| `7` | `vendor/csg_brep_model/src/guard.rs:126-139,engine.rs:840-847,959-963` | yes | `timeout` | `true` | `timeout` | `true` | Mid-kernel `limits::probe` unwinds `Unwound::Cancelled` -> `DiagnosticKind::Cancelled` |
| `8` | `vendor/csg_brep_model/src/work_time.rs:37-39` | yes | `timeout` | `true` | `timeout` | `true` | Forced expiry with `spent < allowance` maps to `Approximation::Watchdog` (`given_up=true`) |
| `9` | `crates/engine/src/exact.rs:609` | yes | `other` | `false` | `timeout` | `true` | `copy_effects` `bounds#2` without cancel closure swallows `TimedOut`; `c1` retires dead worker |
| `10` | `crates/engine/src/exact.rs:614-633` | yes | `timeout` | `true` | `timeout` | `true` | `copy_effects` `check_cancelled` swallowed -> `ineffective_copy` -> `exact.rs:526` catches `Cancelled` |
| `11` | `crates/engine/src/exact.rs:316-321` | yes | `timeout` | `true` | `timeout` | `true` | `copy_effects` returns `None` -> `ineffective_copy` closure swallows `Cancelled` -> `exact.rs:526` catches `Cancelled` |
| `12` | `crates/engine/src/exact.rs:172-182` | not reached (`not_reached_separately`) | `-` | `true` | `-` | `true` | Retry only runs when `!stop()` and fused failed with non-`Cancelled`/non-`TimedOut`; with clock out, `!stop()` is false so fused error propagates directly |
| `13` | `crates/engine/src/exact/recipe.rs:557-558` | yes | `timeout` | `true` | `timeout` | `true` | Clock expires + slow ask in `finish_width::shortage` -> `entities_cancellable` returns `Cancelled` -> `timeout` |
| `14a` | `crates/engine/src/exact.rs:359` | yes | `other` | `false` | `timeout` | `true` | `read_next_faces` on dead worker gets `gone()`; `c1` retires worker and reports `timeout` |
| `14b` | `crates/engine/src/exact.rs:362` | yes | `other` | `false` | `timeout` | `true` | `pattern_axes::read` on dead worker gets `gone()`; `c1` retires worker and reports `timeout` |
| `14c` | `crates/engine/src/exact.rs:455` | yes | `timeout` | `true` | `timeout` | `true` | `qualify_shared_edges` (slotted drum, multiplicity 2) on dead worker gets `gone()`; `c1` retires worker |
| `15a` | `crates/engine/src/draft.rs:110` | yes | `other` | `true` | `timeout` | `true` | Reached inside exact attempt via `exact/recipe.rs:365` (circular `DraftedExtrude` inside `Boolean`); head returned `General` -> "could not verify" (`other`); `c3` returns `BuildError::cancelled()` -> `timeout` |
| `15b` | `crates/engine/src/shell.rs:61,155,281,306,326`; `finish.rs:192,347,358`; `topology.rs:75` | not reached (`not_reached_in_exact`) | `-` | `true` | `-` | `true` | Called only by `mesh_engine.rs` triangle `lower()` (`build_preview`) with user `stop`, never inside `exact_until` or under the recipe clock |
| `16` | `crates/engine/src/exact/integral.rs:24`; `exact/step.rs:245` | not reached (`not_reached_by_recipe_clock`) | `-` | `true` | `-` | `true` | Runs after `build_within` drops its `BuildBudget`, on a temporary `MeshEngine` dropped immediately after `read_body` (5 s standalone wall clock; no persistent worker) |
| `17` | `crates/engine/src/mesh_engine.rs:316` | yes | `timeout` | `true` | `timeout` | `true` | `MaterialVolume` checks `check_cancelled(&cancel)?` before `.ok()`; `build_named` also retires if `worker.timed_out()` |

- **Note on whether the worker is lost needlessly on `bounds`:** No. In `vendor/csg_brep_model/src/engine.rs:395-400`, `self.timed_out` is only set when the recipe clock has *already* expired and `bounds` missed its first 5 ms wait. On an unexpired recipe `timed_out` is never set; when the clock is out, retiring the worker and starting a fresh one for the next build matches `main` and prevents poisoning the kept engine.
- **`(c3)` reader audit of `BuildErrorKind::Cancelled` before changing `crates/engine/src/draft.rs:110`:**
  - `BuildErrorKind` is crate-private to `solid-engine` (`crates/engine/src/lib.rs:488`); no external crate inspects it directly.
  - `BuildError::cancelled()` (`lib.rs:673`) keeps the identical `.message` (`"Build cancelled."`).
  - `lib.rs:584` (`may_be_lost_reference`): returns `false` for `Cancelled` vs `true` for `General` (right: a cancelled build is not a lost pick).
  - `lib.rs:596` (`is_size`): returns `false` for both `General` and `Cancelled`.
  - `lib.rs:640` (`given_up`): returns `None` for both.
  - `exact.rs:177`: skips `separate_copies` retry on `Cancelled` (right).
  - `exact/recipe.rs:557`, `bindings.rs:1330,1834,1868`, `combination.rs:150`: propagate `Cancelled` directly without wrapping in `BuildError::about_feature`.
  - `mesh_engine.rs:180,367,373,386,392,564,589,611`: treats `Cancelled` as a cancellation (or as `TimedOut` when `deadline.expired() && !stop()`).
  - The other 9 sites (`15b`: `shell.rs`, `finish.rs`, `topology.rs`) are never reached inside an exact attempt and were left unchanged.

---

## 3. Three go-on checks (measured uncommitted before committing)

All three checks passed with **`other = 0`** and zero dead workers left on any engine:

1. **84 forced cells before each `bounds` call + kept display door (`round3_forced_bounds.tsv`, `round3_display.tsv`, `r3_forced_bounds.log`, `r3_forced_extra24.log`):**
   - **84 forced cells** across 7 feature-pattern recipes (each 6 `bounds` calls × `slow ∈ {false, true}`):
     - Review CF's 5 active recipes (60 cells): `mine_feature_pattern_cut_x5` (12), `mine_feature_pattern_cone_cut_x5` (12), `mine_feature_pattern_boss_x5` (12), `mine_feature_pattern_rounded_cut_x5` (12), `mine_feature_pattern_rounded_cut_on_coned_x5` (12).
     - 2 additional coned feature-pattern recipes (24 cells): `coned_plate_pin_cut_x5` (12), `coned_plate_box_boss_x5` (12).
     - **Result:** **`first = 84 timeout, 0 other`**, **`again = 84 truth (exact)`**, **`torus = 84 truth (exact)`**, **`bad_after = 0`**. (Review CF's other 2 recipes, `mine_feature_pattern_torus_cut_x5` and `file:pattern-checkpoint#3`, make 0 `bounds` calls in `copy_effects` and answered their unchanged truth.)
   - **Kept display door (`display_worker::refine_body`, `round3_display.tsv`):** on `mine_feature_pattern_rounded_cut_on_coned_x5` with `force = None`, `Some((1, false))`, and `Some((1, true))`: **`0 other`**, and all three follow-up builds on the same kept engine (`torus` `exact vol=222066.099025`, `box` `exact vol=6000.000000`, `part_again` `exact vol=59996.130435`) stayed exact (`all_after_exact = true`).

2. **Reviewer replay table (`round3_replay.tsv`, `r3_replay.log`):**
   - `torus_ready_late_first`: `Ready(exact=true vol=222066.099)`, `retired=false`.
   - `torus_ready_late_last`: `Ready(exact=true vol=222066.099)`, `retired=false`.
   - `kept_torus_zero_allowance`: `Ok(exact vol=222066.099025 faces=1 edges=0)`.
   - `scan_torus` (49 steps, `cpu=12.934ms`): 22 exact / 27 timeout (18 expired `Ready` kept).
   - `scan_chamfer25` (49 steps, `cpu=5.432ms`): 37 `InvalidFeature(FinishWidth)` (`"The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."`) / 12 timeout (16 expired refusals kept).
   - `scan_hole_off_body` (49 steps, `cpu=1.167ms`): 48 `General` (`"The hole axis no longer meets the body."`) / 1 timeout (39 expired `Unsupported` kept).
   - `superseded_unnamed_poll1` & `poll5`: both `Err(kind=Cancelled gave_up=false msg="Build cancelled.")`.
   - Law T(a) is not weakened.

3. **27-recipe whole-budget sweep (`round3_sweep.tsv`, `r3_sweep.log`):**
   - Allowances placed from each recipe's whole CPU budget `C` as in Review CF (`0`, `0.0005..0.02 C`, 36 or 32 steps `0.03..1.35 C`, `1.6, 2.2, 3.5 C`: 45 values, or 41 when `C > 4 s`).
   - **Totals:** **1,199 cells** across all 27 Stage 2 recipes: **`truth = 612`**, **`timeout = 587`**, **`other = 0`**, **0 all-timeout recipes** (including `tools/gate/parts/cover-6x4.solid` 12/29, `tools/gate/parts/knob2.solid` 12/29, `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` 12/29, `long_shell_filleted_box` 11/30).

---

## 4. Commits on `timeoutmask1` (facade first)

1. **`554d575b`** — `Merge branch 'main' into timeoutmask1` (`CHANGELOG.md` merge resolution; merged `main` `9510e756`).
2. **`8b657306`** (facade alone) — `brep-model: expose Engine::timed_out and return stop kind on still-stopping (N-505, c1+c2)`
   - Touches **only `vendor/csg_brep_model/src/engine.rs`** (+48/-2): adds read-only `pub fn timed_out(&self) -> bool`, returns `DiagnosticKind::Cancelled` / `DiagnosticKind::TimedOut` on `"The previous exact operation is still stopping."`, and adds `engine::deadline_tests::still_stopping_carries_stop_kind_and_timed_out_tracks_abandoned_worker`.
   - Nothing under `vendor/csg_brep`.
3. **`0e0397f9`** (engine) — `engine: retire dead exact worker on timed_out and return Cancelled in draft validate (N-505, c1+c3)`
   - `crates/engine/src/exact.rs` (+4): `Exact::timed_out(&self) -> bool`.
   - `crates/engine/src/mesh_engine.rs` (+10/-2): `exact_until` computes `let timed_out = exact.timed_out() || (expired && stopped_for_time(&result));`; `build_named` checks `self.exact.as_ref().is_some_and(Exact::timed_out)` after `final_build`, retires and replaces `self.exact` if true, and folds `worker_timed_out` into `resolve_timed_out`.
   - `crates/engine/src/draft.rs` (+1/-1): line 110 returns `BuildError::cancelled()`.
4. **`ff8a509e`** (tests) — `engine: add tests for dead-worker retirement, draft stop, and unheld build_named guards (N-505)`
   - `crates/engine/src/exact.rs` (+5), `crates/engine/src/mesh_engine.rs` (+216), `crates/engine/tests/timeoutmask.rs` (+39).
5. **`cfb47caf`** (tests) — `engine: trip budget across lowering polls in draft::validate stop test (N-505, c3)`
   - `crates/engine/src/mesh_engine.rs` (+27/-19): tightened `draft_validate_stop_inside_exact_attempt_reports_timeout_not_unsupported` after Take-out 3 showed an already-expired budget short-circuited in `recipe::lower` before reaching `draft::validate`.

- **Changelog:** no new sentence added against `main` (the lasting "could not verify" never shipped on `main`).

---

## 5. Tests holding the three unheld Stage 2 parts

All three tests run on real builds with no wall-clock assertions (decision N-078: CPU work counts and deterministic poll counts only):

1. **`to1b` — `resolve_timed_out` in `build_named` (`mesh_engine.rs:364-370`, was `:356-361`):**
   - Held by `crates/engine/tests/timeoutmask.rs::build_named_late_refusal_keeps_own_words_instead_of_timeout`.
   - Builds a named 25 mm Chamfer on a `Plate` with `tag.picks` set (`needs_pick_resolution() == true`, entering `build_named`), scans 32 allowances scaled from `exact_cost`, and asserts that late refusals keep `"The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."` with `!err.gave_up_for_time()` and `FeatureRefusal::FinishWidth`.
2. **`to3a` — `Cancelled` guard at `mesh_engine.rs:386` (was `:378` before merge):**
   - Held by `mesh_engine::tests::build_named_cancelled_preview_and_final_build_stay_cancelled_after_timeout` (part 1).
   - Builds a named `Union` with `tag.capture = true` (`needs_pick_resolution() == true`) and `retired_wait = true` (forcing `exact(&prepared, Exact)` to return `TimedOut` -> `Ok(None)`), then fires an edge-triggered `stop` at each preview poll inside `build_preview` and asserts `BuildErrorKind::Cancelled` with `!err.gave_up_for_time()`.
3. **`to3b` — `Cancelled` guard at `mesh_engine.rs:392` (was `:384` before merge):**
   - Held by `mesh_engine::tests::build_named_cancelled_preview_and_final_build_stay_cancelled_after_timeout` (part 2).
   - Builds a named `Fillet` with `tag.capture = true` (`needs_pick_resolution() == true`) and `retired_wait = true`: `bindings.prepare` times out on `Plate` (setting `timed_out = true` without `deadline.expired()`) yet returns `Ok(())` (`bindings.rs:786`), then poll 2 cancels `exact(&prepared, ResolveInput::Exact)` so `final_build` returns `Err(Cancelled)` directly into the `:392` match arm; asserts `BuildErrorKind::Cancelled` with `!err.gave_up_for_time()`.

---

## 6. Take-outs (each run alone, restored cleanly after)

| Take-out | What was taken out | Command & log | Verbatim panic line |
| --- | --- | --- | --- |
| 1 (`c1`) | `exact.timed_out() \|\|` removed in `mesh_engine.rs:170` | `cargo test --release --offline -p solid-engine --lib -- dead_exact_worker_is_retired_and_subsequent_builds_stay_exact` (`r3_takeout_1_c1.log`, exit 101) | `panicked at crates/engine/src/mesh_engine.rs:1565:9: dead worker must report timed out, not Some("the exact kernel could not verify this shape")` |
| 2 (`c2`) | `"The previous exact operation is still stopping."` reverted to `DiagnosticKind::General` in `vendor/csg_brep_model/src/engine.rs:381,384` | `cargo test --release --offline -p makepad-csg-brep-model --lib -- still_stopping_carries_stop_kind` (`r3_takeout_2_c2.log`, exit 101) | `panicked at vendor/csg_brep_model/src/engine.rs:1895:9: assertion \`left == right\` failed` (`left: General`, `right: Cancelled`) |
| 3 (`c3`) | `BuildError::cancelled()` reverted to `BuildError::new("Build cancelled.")` in `crates/engine/src/draft.rs:110` | `cargo test --release --offline -p solid-engine --lib -- draft_validate_stop_inside_exact_attempt_reports_timeout_not_unsupported` (`r3_takeout_3_c3.log`, exit 101) | `panicked at crates/engine/src/mesh_engine.rs:1636:49: clock expiry at poll 5 yielded Unsupported(Some("the exact kernel could not verify this shape")) instead of TimedOut` |
| 4 (`to1b`) | `resolve_timed_out` reverted to `timed_out \|= deadline.expired();` in `mesh_engine.rs:364-370` | `cargo test --release --offline -p solid-engine --test timeoutmask -- build_named_late_refusal_keeps_own_words_instead_of_timeout` (`r3_takeout_4_resolve_timed_out.log`, exit 101) | `panicked at crates/engine/tests/timeoutmask.rs:178:5: expected named 25 mm chamfer refusal to keep its own words after spending past its allowance (base=ExactCost { booleans: 0, volume_integrals: 1, faces_integrated: 6, cpu: 8.441ms })` |
| 5 (`to3a`) | `!matches!(e.kind, crate::BuildErrorKind::Cancelled) &&` removed at `mesh_engine.rs:386` (was `:378`) only | `cargo test --release --offline -p solid-engine --lib -- build_named_cancelled_preview_and_final_build_stay_cancelled_after_timeout` (`r3_takeout_5_guard378.log`, exit 101) | `panicked at crates/engine/src/mesh_engine.rs:1683:17: build_named preview target=2/60: expected Cancelled, got Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.` |
| 6 (`to3b`) | `!matches!(e.kind, crate::BuildErrorKind::Cancelled) &&` removed at `mesh_engine.rs:392` (was `:384`) only | `cargo test --release --offline -p solid-engine --lib -- build_named_cancelled_preview_and_final_build_stay_cancelled_after_timeout` (`r3_takeout_6_guard384.log`, exit 101) | `panicked at crates/engine/src/mesh_engine.rs:1717:9: build_named final_build poll=2: expected Cancelled, got Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.` |

---

## 7. Runs on the final head (`cfb47caf`)

All five runs ran sequentially with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline:

| Run | Command | Exit | Passed | Failed | Ignored | Real s (User / Sys) | Log |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 486 | 0 | 0 | `500.07s` (`868.72s` / `36.37s`) | `r3_run1_engine.log` (48 binaries/doc-tests) |
| 2 | `cargo test --release --offline -p solid-model --test volumes --test named_files --test legacy_hole_open --test history` | 0 | 33 | 0 | 0 | `378.51s` (`352.21s` / `5.93s`) | `r3_run2_model.log` (11 + 5 + 4 + 13) |
| 3 | `cargo test --release --offline -p solid -- finish:: patterns:: tree_menu:: deferred_input:: tests::new_features:: tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines::` | 0 | 234 | 0 | 0 | `526.67s` (`1409.59s` / `134.47s`) | `r3_run3_app.log` (1267 filtered out) |
| 4 | `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | `220.81s` (`291.10s` / `3.27s`) | `r3_run4_volumes.log` (`volumes: 39 bodies compared, 0 not compared, all as recorded`; 294.3 s CPU; `git diff main -- tools/gate/volumes.txt` empty) |
| 5 | `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` | 0 | 48 | 0 | 10 | `2372.00s` (`5245.58s` / `11.09s`) | `r3_run5_facade.log` (14 binaries/doc-tests; includes the 900.00 s idle test in `src/lib.rs` and 1017.24 s `kernel_tangent_end.rs`) |

---

## 8. What was not run

- `tools/gate/demos.sh` (not requested for Round 3; already passed 34/34 in Stage 2).
- Whole `solid-model` crate outside the 4 specified suites (`volumes`, `named_files`, `legacy_hole_open`, `history`) and whole `solid` app crate outside the specified modules/guards.
- `vendor/csg_brep` crate tests (no file under `vendor/csg_brep` was touched).
- No hidden window was started in Round 3 (none requested).
- The 5 non-reachable sites in `round3_sites.tsv` (`5` worker-side only; `6` internal `GIVES_WAY` re-queue; `12` fused retry gated by `!stop()`; `15b` 9 preview-only `lower()` sites never called in `exact_until`; `16` standalone `read_body` outside the recipe budget on a temporary `MeshEngine`).

---

## 9. Git state and times

- **`git log --oneline --first-parent bd36f4fe..HEAD`** (omitting the ~150 upstream `main` commits brought in by merge `554d575b`):
  ```
  cfb47caf engine: trip budget across lowering polls in draft::validate stop test (N-505, c3)
  ff8a509e engine: add tests for dead-worker retirement, draft stop, and unheld build_named guards (N-505)
  0e0397f9 engine: retire dead exact worker on timed_out and return Cancelled in draft validate (N-505, c1+c3)
  8b657306 brep-model: expose Engine::timed_out and return stop kind on still-stopping (N-505, c1+c2)
  554d575b Merge branch 'main' into timeoutmask1
  ```
- **`git log --oneline 9510e756..HEAD`** (every commit on `timeoutmask1` over merged `main`):
  ```
  cfb47caf engine: trip budget across lowering polls in draft::validate stop test (N-505, c3)
  ff8a509e engine: add tests for dead-worker retirement, draft stop, and unheld build_named guards (N-505)
  0e0397f9 engine: retire dead exact worker on timed_out and return Cancelled in draft validate (N-505, c1+c3)
  8b657306 brep-model: expose Engine::timed_out and return stop kind on still-stopping (N-505, c1+c2)
  554d575b Merge branch 'main' into timeoutmask1
  bd36f4fe changelog: document timeoutmask1 repair and remaining T(b) cases (N-475)
  7d9e5163 engine: tighten fresh-torus exact-only CPU window in timeoutmask test
  9e741c87 engine: add timeoutmask1 tests for late bodies, refusals, work counts, and cancellation (N-475)
  d5ee3eb8 engine: pass user stop to attempt_exact so late refusals and input errors stay unmasked (timeoutmask1, N-475)
  57abec4d engine: keep late exact answers and preserve cancellation (timeoutmask1, N-475)
  ```
- **`git status --short`:** *(empty)*
- **Times (`date`):**
  - Round 3 start: `Sat Dec 19 05:48:13 PST 2026`
  - `main` merged (`554d575b`): `Sat Dec 19 05:49:49 PST 2026`
  - Uncommitted measurements & 3 go-on checks passed: `Sat Dec 19 06:42:08 PST 2026`
  - Commits landed (`8b657306`..`ff8a509e`): `Sat Dec 19 06:51:45 PST 2026`
  - All 6 take-out proofs complete (`cfb47caf`): `Sat Dec 19 07:04:03 PST 2026`
  - Final head runs complete (Runs 1–5 all exit 0): `Sat Dec 19 08:14:05 PST 2026`

