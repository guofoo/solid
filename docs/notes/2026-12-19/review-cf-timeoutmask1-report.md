# Review CF of timeoutmask1 at `bd36f4fe`: the Opus reviewer's report

Handed back on 2026-12-19 at about 04:58; saved here at once (the hand-back is the only copy: the
harness did not let the reviewer write `report.md`). Kept as it came. `$R` is
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/`.

---

Not clean

Review CF of `timeoutmask1` at `bd36f4fe`, compared against main `3402f2d6`. I am a Claude subagent on Opus 5.5 and wrote none of the code. Every build and probe ran in private copies under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/`, written `$R` below. The worktree was not touched.

The harness refused to let me write `report.md` ("Subagents should return findings as text"), so this message is the only copy.

## Why "Not clean": one new fault that main does not have

**A late answer can now leave a dead exact worker on the engine. From then on, every part built on that engine is shown approximate, with a reason that is not true.**

How it happens on the head:
1. A feature pattern's Boolean runs `copy_effects` (`crates/engine/src/exact.rs:602-639`).
   - Its `bounds` closure (`exact.rs:609`) calls `BrepEngine::bounds`, which asks the worker with **no cancel closure**.
   - Any error is thrown away with `.ok()?`.
2. Suppose the recipe's clock has already run out (the CPU allowance, or in the real app the wall watchdog at 3x the allowance) and the worker misses its first 5 ms wait.
   - `ask` (`vendor/csg_brep_model/src/engine.rs:395-400`) then returns TimedOut and **sets `timed_out` on the worker permanently**.
   - `copy_effects` swallows that, and the build carries on.
3. The next ask before the build's own `check_cancelled` gets `gone()` (`engine.rs:352-353`, `406-408`): General, "the B-rep worker is gone".
   - In my probe that ask was `pattern_axes::read` at `exact.rs:362`. It runs whenever the part has a named curved face that is not a cylinder or a sphere, for example a cone.
4. The head's `attempt_exact(.., stop)` (`mesh_engine.rs:576-595`) checks only the person's `stop`, which is false.
   - It turns the General error into `Unsupported("the exact kernel could not verify this shape")`.
   - `stopped_for_time` (`mesh_engine.rs:599-606`) says no, so the worker is **not retired** (`mesh_engine.rs:186-191`).
5. Every later exact build on that `MeshEngine` gets "worker is gone" again and answers approximate, "the exact kernel could not verify this shape".
   - The display worker keeps one `MeshEngine` for the life of the app (`display_worker.rs:385`, `exact_loop`). After one such cell, every part in the session is shown approximate with a false reason, a plain box included.
   - That reason is not "given up for time", so Rebuild is not offered (`app/src/combine.rs:365-367` needs `exact_given_up`).
   - Nothing brings the exact bodies back short of restarting the app.

On main the same cell goes `attempt_exact(.., &bounded_stop)` → Cancelled → `timed_out = expired` → the worker is retired. Main answers "timed out", and the next build is exact again.

Evidence. Both sides ran the same instrumented probe. Head: `$R/probe2` and `$R/probe3`, which are head plus logging. Main: `$R/main`, which is main plus the same logging in vendor and `exact.rs` and a test inside `mesh_engine.rs`. One knob forces the clock to run out just before copy-effects bounds call n; an optional second knob makes the worker miss its first 5 ms answer.

- **`mine_feature_pattern_rounded_cut_on_coned_x5`** (a plate with a cone cut, then a 5-copy feature pattern of a cut by a filleted 6x30x6 box). No slow injection was needed here: the filleted tool's `bounds` takes more than 5 ms on its own.
  - **Head, bounds #1 to #5:**
    - The first build gives `Ok(approx reason="the exact kernel could not verify this shape" given_up=false vol=59996.977952)`. Truth is `exact vol=59996.130435 faces=47 edges=94`.
    - The same part again on the same engine gives the same false approximation.
    - A torus built after it is approximate "could not verify" at vol 220660.075442, against an exact 222066.099025.
    - Count: 5 of 6 cells are `other` (bounds #0 gives timeout), and 6 of 6 with the slow answer.
  - **Main, the same 12 cells:**
    - The first build gives `approx "the exact build stopped at its elapsed time limit…" given_up=true`.
    - The part again gives `exact vol=59996.130435`, and the torus gives `exact vol=222066.099025`.
    - All 12 recover.
  - Files: `$R/side/side-bounds.tsv`, `$R/side/main-bounds-coned.log`.
- **`mine_feature_pattern_cone_cut_x5`** with the worker's first 5 ms answer withheld (a busy machine): head 6 of 6 `other` and lasting; main 6 of 6 timeout, then recovers. Files: same TSV, `$R/side/main-bounds.log`.
- **Display door on one kept engine**, as `exact_loop` keeps it (`side_display`, `$R/side3/side-display.tsv`).
  - With the clock run out before bounds #1 of the coned part, the part shows approximate "could not verify".
  - Then on the same engine, three more builds all lose their exact bodies: the torus (approximate, vol 220660.075442), a 10x20x30 box (approximate "could not verify", vol 6000) and the part again.
  - The control run without forcing: all four exact.
- **How often it happens without forcing.** None of my unforced cells hit it:
  - The CPU sweep (12,788 cells) never landed the expiry inside a slow `bounds` ask.
  - Neither did a scan of 82 allowances placed across the copy-effects CPU window, 51 of which expired inside copy effects (`$R/side3/side-window.tsv`).
  - Under the CPU clock the window is narrow. In the real app it is wider: without `SOLID_TEST_HANG_SECONDS` the wall watchdog fires at any moment on a loaded machine, and a loaded machine is also what makes `bounds` miss its first 5 ms.
  - The forced cells model exactly that moment: expiry with spent < allowance is the watchdog's own cause.

Possible repairs, the architect's call:
- treat a dead worker as stopping for time, and retire it (`gone`, or "still stopping" after an expired clock);
- give `copy_effects`' bounds the stop;
- or stop swallowing its error.

**Weak, but not a wrong answer by itself: three parts of the repair are held by no test.**
- The T(a) change in `build_named` (`resolve_timed_out`, `mesh_engine.rs:356-361`). Put back to main's `deadline.expired() && !stop()`, every test passes (take-out to1b).
- The `Cancelled` guards at `mesh_engine.rs:378` and `:384`. Removed one at a time, every test passes (to3a, to3b). The superseded test's named half does not reach them.

## 1. Replay of the fault (main against the head's engine answer)

The replay test is `mod review_replay`, appended to `mesh_engine.rs` in private copies of main and of the head (`$R/replay_module.rs`). Output: `$R/replay.log`; main ran 03:07:12, the head 03:09:39.

| Case | Main | Head |
|---|---|---|
| Finished torus returned late, first allowance (`exact_until`, clock already out) | `TimedOut`, retired | `Ready(exact vol=222066.099)`, not retired |
| Same, last allowance | `TimedOut`, retired | `Ready(exact vol=222066.099)`, not retired |
| Kept torus, `for_command().build_within(.., ZERO)` | approx "the exact build timed out" | exact vol=222066.099 |
| Torus, 49 allowances 0 to 1.2x its CPU (15.2 / 12.4 ms) | expired attempts: 36 TimedOut. Answers: 35 timed out, 14 exact | expired attempts: 16 Ready, 26 TimedOut. Answers: 26 timed out, 23 exact |
| 25 mm chamfer refusal, 49 allowances | expired: 25 TimedOut. Answers: 25 refusal, **24 "Exact geometry timed out…"** | expired: 12 refusal, 9 TimedOut. Answers: **39 refusal**, 10 timed out |
| Input error (hole axis off the body), 49 allowances | expired: 29 TimedOut. Answers: 21 error, **28 timed out** | expired: 38 Unsupported, 1 TimedOut. Answers: **48 "The hole axis no longer meets the body."**, 1 timed out |
| Superseded unnamed build, stop at poll 1 / poll 5 | Cancelled / **Refused(TimedOut) "Exact geometry timed out…"** | Cancelled / Cancelled |
| Superseded named build, first allowance 0, stop at every poll k | Cancelled for k=1..763, exact for k=764..766 | Cancelled for k=1..759 |

The fault is on main and gone on the head in every case.

## 2. Take-outs

Run in the private copy `$R/takeout`, with the head's file restored after each, 02:58:24–03:00:40. Logs: `$R/takeout_to*.log`.

| Take-out | Result |
|---|---|
| to1: T(a) out of both `exact_until` and `build_named` | 4 tests fail, with these panic lines:<br>• `mesh_engine.rs:1208:17: torus at first allowance discarded finished exact body`<br>• `timeoutmask.rs:96:5 expected fresh torus to keep its exact body when finishing past its allowance (exact_base=22.436ms …)`<br>• `timeoutmask.rs:39:5 kept torus returning after zero allowance was discarded: Some("the exact build timed out")`<br>• `timeoutmask.rs:139:5 expected the 25 mm chamfer refusal to return its own words after spending past its allowance` |
| to1a: `exact_until` only (`let timed_out = expired;`) | the same 4 fail (`mesh_engine.rs:1212:17`, `timeoutmask.rs:96`, `:39`, `:139`) |
| **to1b: `build_named` only** | **all pass: not held by any test** |
| to2: `attempt_exact(.., &bounded_stop)` (d5ee3eb8 undone) | `mesh_engine.rs:1411:13: loft_circle_to_rect: never observed a late truth after budget expired (base_cpu=96.834µs)`; the 3 integration tests pass |
| to3: all three Cancelled guards out | `mesh_engine.rs:1442:13: unnamed limit=5: expected Cancelled, got Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.` |
| **to3a: guard at :378 only** | **all pass: not held** |
| **to3b: guard at :384 only** | **all pass: not held** |
| to3c: guard at :556 only | fails at `mesh_engine.rs:1442:13`, as to3 |

## 3. The sweep

**12,788 cells: 6,260 `truth`, 6,528 `timeout`, 0 `other`. No recipe is all-timeout.**

How it was run:
- Harness: `$R/probe/crates/model/tests/review_sweep.rs`, on the head plus logging only.
- Doors: Within is `build_within`; Build is `Engine::build_cancellable`; Command is `for_command().build_cancellable`; Display is the display's `refine_body`.
  - Last at Build and Command means a first allowance of 0 and the named last pass at a. It is skipped when the recipe has no last pass.
  - Display/First counts only the "still being built" notice (3 values).
- Allowances came from the recipe's own CPU in this harness, C = the largest budget spent with no deadline:
  - 0, then 0.0005 to 0.02 C, then 36 even steps from 0.03 to 1.35 C, then 1.6, 2.2 and 3.5 C;
  - that is 45 values, or 41 when C > 4 s.
- Truth is the same door with no deadline.
- Verdicts:
  - `truth`: exact volume within 1e-7 and the same faces and edges; or the same reason, given-up flag and volume; or the same error words and kind.
  - `timeout`: given up for time.
  - `other`: anything else.

The 60 recipes:
- The engineer's 16 stage-1 definitions.
- His 8 `long_*` recipes, rebuilt by name because their source was not kept.
- 19 bodies from 17 files: cover-6x4, knob2, knob-hole-timeout, plate, handle-and-funnel (3 bodies), flange, bracket, m4-countersink-v0.30.6, pattern-checkpoint, mirror2, history-plate, enclosure and pillow, plus small2, tray-v1, seatmatrix-outside-sink-next-Linear and draft-pocket copied from docs/notes as `.solid.unchecked`.
- 17 of my own:
  - Revolve 360 and 270, Sweep along a curved path, Mirror of an L with a hole, a drafted stadium, a Circular pattern cut;
  - Shell with two faces open, a Fillet the kernel refuses for width (r11 on a 10 mm box), Fillet all edges r4.9;
  - a Cut leaving two bodies, a Union of two disjoint bodies, a countersink feature pattern;
  - STEP cylinder with Fillet, STEP cone with Shell;
  - feature patterns of a cut, a cone cut and a boss.
- Up to Next is covered by small2, tray-v1 and seatmatrix.

| Door / allowance | truth | timeout |
|---|---|---|
| Within/First | 1151 | 1521 |
| Within/Last | 1093 | 1579 |
| Build/First | 1532 | 1140 |
| Build/Last | 145 | 338 |
| Command/First | 894 | 304 |
| Command/Last | 176 | 151 |
| Display/First | 174 | 0 |
| Display/Last | 1095 | 1495 |

Per recipe, truth/timeout:
- box_zero_width 176/52
- chamfer_varying_angle_tee_r1.5 59/127
- chamfer_varying_angle_tee_r6 93/135
- chamfer_width_box_25mm 151/77
- file:bracket#13 112/119
- file:cover-6x4#14 144/146
- file:draft-pocket#4 56/130
- file:enclosure#17 150/152
- file:flange#10 55/131
- file:handle-and-funnel#3 150/36
- file:handle-and-funnel#6 152/34
- file:handle-and-funnel#8 58/128
- file:history-plate#13 135/102
- file:knob-hole-timeout#13 102/83
- file:knob2#13 58/154
- file:m4-countersink-v0.30.6#2 101/130
- file:mirror2#3 137/49
- file:pattern-checkpoint#3 179/139
- file:pillow#15 65/163
- file:plate#5 64/122
- file:seatmatrix-outside-sink-next-Linear#5 164/154
- file:small2#4 71/157
- file:tray-v1#18 67/161
- fillet_too_large_cyl_r10 72/156
- finish_108_edges 69/159
- hole_counterbore_inverted 218/10
- loft_circle_to_rect 165/21
- long_boolean_two_cylinders 53/133
- long_boolean_two_round 159/27
- long_drafted_frustum_shell 152/34
- long_fillet_many_edges 62/120
- long_loft_exact 55/131
- long_pattern_of_holes 187/131
- long_shell_filleted_box 48/122
- long_sweep_exact 60/126
- mine_circular_pattern_cut 54/132
- mine_countersink_feature_pattern 181/137
- mine_cut_leaves_two_bodies 52/134
- mine_draft_stadium 158/28
- mine_feature_pattern_boss_x5 61/125
- mine_feature_pattern_cone_cut_x5 44/126
- mine_feature_pattern_cut_x5 58/128
- mine_fillet_all_edges_r4_9 54/120
- mine_fillet_width_refused_r11 151/77
- mine_mirror_l_with_hole 53/133
- mine_revolve_arc_270 56/130
- mine_revolve_ring_360 61/125
- mine_shell_two_open 56/130
- mine_step_cone_shell 55/131
- mine_step_cylinder_fillet 63/123
- mine_sweep_curved_path 156/30
- mine_union_two_disjoint 58/128
- repeated_named_hole 176/142
- shell_beyond_cavity_tagged 176/52
- shell_blind_pocket_3mm 80/106
- shell_non_outermost_ledge 70/158
- sketch_two_points 154/74
- sketch_zero_thickness_wall 162/66
- sphere_negative_radius 176/52
- torus_50_15 96/90

Points from the sweep:
- **Late answers.** 707 cells had an attempt that came back after expiry without noticing: 703 are truth.
  - The 4 timeouts are multi-attempt named builds whose late `Ready` was an intermediate body. For example, in repeated_named_hole Within/First the late Ready is the 24,000 mm³ stock and the hole never started.
  - In one of the 4, the worker's own wait timed out.
  - All 4 gave up for time, so none is `other`.
- **Why the engineer's heavy recipes were all-timeout.** His `volumes_cpu.tsv` shows knob-hole-timeout making 10 attempts and spending about 31 s in one budget, while its largest single attempt is 13.4 s. Allowances placed from one attempt never reach the budget's total. Mine are placed from the budget's total, and every recipe has truth cells.
- **Not swept in full.** I stopped the first run at 04:05 to leave time for the official runs:
  - knob-hole-timeout#13: no Display, and Command/First 21 of 41 cells;
  - history-plate#13: no Display, and Command/Last 16 of 45 cells.
- Doors that never reached exact for a recipe have 3 cells (Command/First, where the preview is enough).
- **Complements to the sweep:**
  - Forced expiry at every poll k (`forced_all`, 407 cells on the cut and cone feature patterns): all timeout, as designed, no `other`.
  - Forced expiry before every copy-effects bounds call: 84 cells over 6 recipes, 23 `other`, all of them the fault above.
- Files: `$R/sweep/sweep-{0..3}.tsv` (03:05:33 until I stopped it at 04:05) and `$R/sweep2/sweep-{0..3}.tsv` (04:06:05–04:23:53, exit 0). The tally script is `$R/tally.py`.

## Places where a stop that fires makes something other than a cancellation

**vendor/csg_brep**
- `limits::probe` (`limits.rs:141-157`) unwinds with `Unwound::Cancelled`.
- Every `catch_unwind` under `vendor/csg_brep/src` is inside `#[cfg(test)]`: `p3.rs:4936`, `kernel_adapter.rs:2264`, `merge.rs:1286` and `:1332`.
- Status: read only. No site makes anything else.

**vendor/csg_brep_model**
1. `engine.rs:352-353`: once `timed_out` is set, every ask returns `gone()`, General "the B-rep worker is gone".
   - Status: **probed. This is the fault above.**
2. `engine.rs:367-375`: an abandoned job still running, with the ask cancelled or the clock out, returns General "The previous exact operation is still stopping."
   - Status: never reached (no event in any run), not probed directly. The head would show it as "could not verify".
3. `engine.rs:389-393`: cancelled gives Cancelled.
   - Status: probed (616 `ASK cancelled` events in the sweep). Fine.
4. `engine.rs:395-400`: the clock out during an ask gives TimedOut and poisons the worker.
   - With a cancel closure: 1 sweep cell (repeated_named_hole Build/Last). It was converted to "timed out" and the worker retired. Fine.
   - Without one (the `bounds` ask): the fault.
5. `engine.rs:301`: a failed `read_body` send gives BrepError::Cancelled.
   - Status: not probed.
6. `engine.rs:549-552` (GIVES_WAY gives GaveWay) and `engine.rs:727-729` (a cancelled job gives Cancelled).
   - Status: not probed directly.
7. `guard.rs:126-139` `from_panic`, and `caught` at `engine.rs:840-847` and `:959-963`: both pass Cancelled through.
   - Status: read only.
8. `work_time.rs:37-39`: the wall watchdog gives the Watchdog cause.
   - Status: probed (164 cells with the hang variable unset; it did not fire naturally). The forced cells carry its cause.

**crates/engine/src/exact\***
9. `exact.rs:609`: `bounds` with no cancel closure, error swallowed.
   - Status: **probed. The fault.**
10. `exact.rs:614-633`: Cancelled swallowed by `.ok()?`.
    - Status: probed (2 sweep cells, 400+ forced cells, 51 natural window cells). Each time the build reached `check_cancelled` and answered timeout.
11. `exact.rs:316-321`: the `ineffective_copy` closure swallows in the same way.
    - Status: probed with item 10. Fine.
12. `exact.rs:172-182`: the fused retry is gated by `!stop()`.
    - Status: read only.
13. `exact/recipe.rs:557-558`: the finish shortage returns its error when stop() is true.
    - Status: not probed separately.
14. `exact.rs:359`, `:362`, `:455` (`read_next_faces`, `pattern_axes::read`, `qualify_shared_edges`) get General from a dead worker.
    - Status: `pattern_axes` probed as part of the fault; the other two not probed.
15. `BuildError::new("Build cancelled.")` with kind **General**, not Cancelled, at `draft.rs:110`, `shell.rs:61, 155, 281, 306, 326`, `finish.rs:192, 347, 358` and `topology.rs:75`.
    - Inside an exact attempt with the clock out, the head would answer "could not verify".
    - Status: read only, not probed.
16. `exact/integral.rs:24` and `exact/step.rs:245`: `read_body` with no cancel closure, outside a budget (5 s wall).
    - Status: not related to this branch, not probed.
17. `mesh_engine.rs:316`: MaterialVolume `.ok()` after `check_cancelled`.
    - Status: read only.

## 4. The tests' honesty: each new test run 25 times under load

All runs used the head's binaries, with my 4-thread sweep loading the machine.

The five new tests:
- `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances`
- `superseded_graph_construction_stays_cancelled_after_exact_timeout`
- `kept_torus_reused_at_zero_allowance_keeps_exact_body_and_spends_no_kernel_work`
- `fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu`
- `late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door`

Results:
- **Round 1**, 03:05:55–03:06:41, 1-minute load average 47.7–49.1: 125 runs, all exit 0.
- **Round 2**, 03:34:36–03:36:08, load 48.9–53.2: 125 runs, each one `exit=0 1 passed; 0 failed`.
- No failure in either round. Files: `$R/stress/results.tsv`, `$R/stress2/results.tsv`.

## 5. One step to the side

- **Retired worker and the next build** (`side_next`, one engine; `$R/side3/side-next.tsv`): 164 cells over the 25 mm chamfer, the torus, the Fillet r11 refusal and the inverted counterbore.
  - 41 cells timed out and retired the worker; the next torus on that engine was exact every time.
  - The 78 late answers all kept their truth.
  - A rebuild with no deadline gave the truth in all 164.
  - No "retired wait gave up".
- **Wall watchdog:** the same 164 cells with `SOLID_TEST_HANG_SECONDS` unset (`$R/side4`). The watchdog never fired; I saw only CPU timeouts (19 cells said "timed out").
- **Rebuild after a timeout:** at the engine level it gives the truth.
  - In the app, `rebuild_part` clears only failures that gave up for time. A late refusal now shows its own words and is not offered Rebuild, which is right.
  - After the fault, "could not verify" gets no Rebuild either. This is read from the code, not driven in a window.
- **Display's last answer and its reason:** 2,590 Display/Last cells, all truth or timeout, plus `side_display` (the fault).
- **Status words:** not checked in the app.
- **App command door with a late refusal makes no row:** read only (`finish.rs:634-636`; `patterns.rs:1019-1022`).
  - I saw no way to make a refusal cost more than the 5 s command allowance in a hidden window without making a part by hand, so no window was started.
  - At the engine level, every late cell at Command/First was truth.
- **Part saved after a late answer versus in time:** not probed.
  - The `.solid` file holds the feature history, not build answers.
  - So the only possible difference is whether a row exists: main made a row on a late refusal, the head does not.

## Main has these too

- The worker being poisoned by an expired ask that has no cancel closure, and `copy_effects` swallowing errors. Main recovers only because it calls every expired attempt a timeout.
- The General-kind "Build cancelled." errors (item 15).
- The STEP export and integral `read_body` calls with no cancel closure (item 16).

## Official runs on the head

Run in the pristine copy `$R/head`; `diff -rq` against the worktree's crates, vendor and app is empty. Settings: `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`, release, offline. Logs: `$R/official/`.

| Run | Time | Exit | Result |
|---|---|---|---|
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 04:24:31–04:31:33 (422 s) | 0 | 473 passed, 0 failed, 0 ignored, 46 test binaries |
| `cargo test --release --offline -p solid-model --test volumes --test named_files --test legacy_hole_open --test history` | 04:31:33–04:41:38 (605 s) | 0 | 33 passed (11 + 5 + 4 + 13), 0 failed, 0 ignored |
| `cargo test --release --offline -p solid -- finish:: patterns:: tree_menu:: deferred_input:: tests::new_features:: tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines::` | 04:41:38–04:52:24 (647 s, build included) | 0 | 231 passed, 0 failed, 0 ignored, 1229 filtered out |
| `tools/gate/volumes.sh` | 04:52:25–04:58:32 (367 s) | 0 | "volumes: 39 bodies compared, 0 not compared, all as recorded"; 298.8 s of CPU |

- **Demos: not run.** `tools/gate/demos.sh` runs scripts that call `kill` (`kill -0`, and `kill` on a stuck app, for example `demos/v0.1.sh:47-55`), and my rules forbid `kill` in any form.
- Earlier builds: head's engine tests 02:47:25–02:51:14, exit 0; main's 02:51:55–02:55:49, exit 0.

## Windows started

None.

## Probes not run

- The demos.
- A hidden-window app probe of the command door with a late refusal, the Rebuild menu and the status words.
- A saved file after a late answer against one in time.
- The rest of the sweep for knob-hole-timeout and history-plate (Display, and part of Command).
- "Still stopping" (item 2); `read_next_faces` and `qualify_shared_edges` on a dead worker; the General-kind "Build cancelled." sites inside an exact attempt (item 15).
- An unforced CPU cell that lands the fault: none of 12,788 sweep cells plus 82 window cells did.

## Worktree

`git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewP status --short` printed nothing (HEAD `bd36f4fe`). Nothing under `docs/notes` changed, and no part was kept. All my test processes have ended; the only `solid` process running at the end was another agent's trialA demo.
