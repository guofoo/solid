# Review CF, second read: timeoutmask1 round 3 on the trial `d948b046` (Opus reviewer's hand-back, 2026-12-19, received 10:21)

Saved by the architect from the reviewer's last message, which is the only copy.

Clean

Review CF, second read. This read covers timeoutmask1 round 3 (law T(c)) on the trial merge `d948b046` (main `7c22c3a4` + timeoutmask1 `cfb47caf`). I am a Claude subagent on Opus 5.5 and wrote none of the code.

Where things ran:
- Everything ran in private copies made with `git archive d948b046 | tar -x` under `$R` = `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/`.
- The four copies:
  - `trial`: pristine; the four official runs and the stress runs.
  - `tprobe`: probes.
  - `treplay`: the replay.
  - `ttake`: the take-outs, restored after.
- No worktree was edited and nothing was committed. `git status --short` in the shared checkout and in `.worktrees/new/reviewP` both came back empty. No window was started, no demo was run, nothing was killed.

I confirm no loss of work and no wrong part or number. My finding from the first read is gone on the trial. Law T(a) holds by my own replay. The notes below are not faults in the build; one of them is the changelog, which still lacks the two N-505 items.

## 1. My finding, by my own probes, on the trial

**Setup.** My probe forces the clock out just before copy-effects bounds call n (n = 0..5), with and without the worker's first 5 ms answer withheld.

**Forced cells: 84 over 7 recipes**, 12 cells each:
- my 5 recipes: cut, cone_cut, boss, rounded_cut, rounded_cut_on_coned;
- 2 new recipes of mine: pin_cut_on_coned and boss_on_coned.

Results:
- **First build:** 84 of 84 are `approx … "the exact build stopped at its elapsed time limit. Choose Rebuild…" given_up=true`. So every cell says timeout, and Rebuild is offered.
- **The same part again, on the same engine:** 84 of 84 exact, with truth volumes (for example rounded_cut_on_coned is 59996.130435, 47 faces, 94 edges).
- **A torus after it:** 84 of 84 exact, vol 222066.099025.
- **Other answers:** 0.
- **The fault's own path was reached in 29 cells.** The log shows `ASK worker-timed-out`, then `ASK gone`, then `CONVERTED … -> Unsupported`. Every one of the 29 then came out timeout with the worker retired, and the next build was exact.
- On head `bd36f4fe`, 17 of the 60 cells from my first five recipes left the worker dead and lasting (my first read counted 23 of 84).
- Files: `$R/t_side/side-bounds.tsv` and `$R/t_side2/side-bounds.tsv`.

**Kept display door** (`refine_body` on one engine, as `exact_loop` keeps it), with bounds #1 forced on the coned part:
- The part shows timeout with Rebuild offered (`given_up=true`).
- Then, on the same engine, these all come back exact: the torus at 222066.099025, the 10x20x30 box at 6000.000000, and the part again at 59996.130435.
- The control run without forcing gives all four exact.
- File: `$R/t_side/side-display.tsv`.

**Main.** Main recovers in every such cell (my first read). The trial now does the same.

## 2. The five "not reached" places, checked against the code

- **5** (`vendor/csg_brep_model/src/engine.rs:306`): the engineer's reason holds. `send` fails only after `read_body_cancellable` has returned and dropped `receive`, which happens when the ask was cancelled or timed out. The error goes to an abandoned job that nobody reads.
- **6** (`engine.rs:561-564` with `:513`, and `:750`): holds.
  - GIVES_WAY sends no answer; `serve` re-queues the job (`waiting.insert(0, job)`).
  - `:750` answers Cancelled.
- **12** (`crates/engine/src/exact.rs:178-191`): holds.
  - The retry needs `!stop()`, where `stop` is `bounded_stop` (person or clock).
  - TimedOut and Cancelled kinds are excluded by name.
  - A worker is only marked dead while the clock is out, and the clock stays out for the rest of the budget.
- **15b**, the nine General "Build cancelled." sites (`shell.rs:133, 241, 370, 395, 415`; `finish.rs:192, 347, 358`; `topology.rs:75`): holds. Details in section 4.
- **16** (`exact/step.rs:245`, `exact/integral.rs:24`): holds for "no lasting worker", since each export or integral uses a fresh `MeshEngine`. It is not true that nothing can happen there; see section 9.

## 3. (c1) at every holder of an exact worker, and what "still stopping" now costs

**Holders, by reading:**
- The only place an exact worker is created is `Exact::default()` inside `MeshEngine`. `engine()` in the facade has no caller in `crates`, `app` or the facade.
- Every ask through `MeshEngine.exact` goes through one of two places, and both read `Exact::timed_out()`:
  - `exact_until` (`mesh_engine.rs:168-171`), after every attempt, with no early return in between;
  - `build_named` (`:356-363`), after `bindings.prepare` and `final_build`. This covers the `MaterialVolume`, `Seat` and `DrillLines` asks in its closure. There is no `?` return before that check.
- `inherit_rib_references` goes through `exact_until`. `named_preview` asks no worker. `retain` touches only meshes.
- The display worker's kept engine was probed: section 1, and the still-stopping probe below.
- STEP and the integral read: a temporary engine each, dropped after. No lasting holder.

**"Still stopping" now comes back as TimedOut or Cancelled while the worker is alive.**

Probe `side_still_stopping` on one kept display engine:
1. Build the coned part exact: 26 steps.
2. The person supersedes a build of the cone part while the worker is busy. The probe makes the first 5 ms wait miss and presses the person's stop there. The answer is Cancelled, and the job is left abandoned.
3. Build the coned part again, with the abandoned job forced "still stopping" and the clock forced out.

Results (file `$R/t_side/side-still.tsv`):

| | Control (not forced) | Forced |
|---|---|---|
| Step 3, the part again | exact from the kept bodies, 0 steps built | `approx "…elapsed time limit. Choose Rebuild…" given_up=true` |
| Worker after step 3 | kept | retired: `dead_after=false` is the fresh worker |
| Next build of the part (Rebuild) | 0 steps | exact, **26 steps rebuilt** |
| Plain box after | 1 step | 1 step |

So yes: a live worker is retired for it, and the kept bodies are rebuilt — here 26 steps against 0.

Points about this:
- The forced event came through the **Cancelled** branch (`ASK still-stopping (Cancelled)`), not the TimedOut one. The ask's cancel closure is `bounded_stop`, which is already true once the clock is out. The TimedOut branch is reached only by asks with no cancel closure (`bounds`, `read_body`).
- **Main does the same, by reading:** main retires on `if expired` whatever the answer, so it also rebuilds all 26 steps after this event. Not measured on main.
- In `build_named`'s closure asks (Seat, DrillLines), a still-stopping answer is a timeout and the worker is not retired. Main is the same.
- I found no place where (c2) changes what a person sees.

## 4. (c3): the nine sites left General

**By reading:**
- Every call of `build_preview` passes the person's `stop` or `|| false`: `mesh_engine.rs:309, 335, 340, 371, 384, 432, 469, 476, 480, 550, 720`.
- The nine sites are reached only from `lower()`:
  - `prism`, `valid_inset`, `block_cavity` and `wall_layers` via `exact_shell` (`:909`);
  - `shell_error` (`:913`);
  - `finish::blend` (`:833`) and `fit`;
  - `tag_shell` (`:917`).
- The exact recipe calls only `check_blend_bounds`, `check_cavity`, `check_spans`, `outer_face` and `normal`, which hold none of the nine.
- Main has the same sites at the same counts (5/3/1 at both `9510e756` and `7c22c3a4`). Main touched no file of this branch's since the merge base, except `shell.rs`, whose new stop site uses `BuildError::cancelled()`.

**Forced** (`side_general_sites`, stop at every poll k):

| Solid | Preview door (mesh only) | Exact build door |
|---|---|---|
| Closed shell, 15 polls | 6 × `Err(Cancelled "Build cancelled.")`, 9 × `Err(General "Build cancelled.")` | 0 General |
| Shell with one face open, 15 polls | same as closed | 0 General |
| Fillet, 10 polls | 8 Cancelled, 2 General | 0 General |
| Chamfer, 10 polls | 8 Cancelled, 2 General | 0 General |

At the exact build door, exact answers first.

**What a person sees:** the same words, "Build cancelled.", under their own stop, in a generation the display worker drops. It is the same as main, because the code path is unchanged.

## 5. Law T(a) is not weakened: my replay on the trial

My replay table on the trial (`$R/t_replay.log`; head's figures are the "takeout" block in `$R/replay.log`):
- `torus_ready_late_first` and `torus_ready_late_last`: Ready exact 222066.099, `retired=false`.
- `kept_torus_zero_allowance`: exact.
- Torus scan: 13 late Ready kept; through `build_within`, 22 exact and 27 timeout.
- Chamfer 25 scan: 16 late refusals in their own words, "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm." Through `build_within`, 38 in own words and 11 timeout.
- Hole off the body: 48 "The hole axis no longer meets the body." and 1 timeout.
- `superseded_unnamed_poll1` and `poll5`: Cancelled.
- Named superseded: 760 Cancelled and 2 exact.

This matches head round 2 row for row. Main gave TimedOut for all of these.

## 6. Sweep sample

**Setup.**
- 22 of my 60 recipes, × 8 doors (Within, Build, Command, Display × First, Last).
- Chosen for round 3: named holes and patterns, refusals and input errors, copy-effects patterns, drafts, shells, torus, and 7 saved parts.
- Allowances placed from each budget's total, as in my first read.
- Run time 09:40:36 to 10:20:05, exit 0.

**Results.**
- 5,182 cells: **2,666 truth, 2,516 timeout, 0 other**; 30 skipped by design; no door all-timeout.
- 409 late answers (expired but finished): 406 truth. The other 3 are given up for time with Rebuild: tray-v1 Build/First, tray-v1 Display/Last, pattern-checkpoint Command/Last.
- No dead worker and no still-stopping event occurred unforced.
- Files: `$R/t_sweep/sweep-{0..3}.tsv`.
- With the 12,788 cells of my first read on head, I stand behind "0 other" for this sample. I did not sweep the other 38 recipes on the trial.

## 7. Take-outs and tests

**The six take-outs**, each on `ttake` and restored after (`diff -rq` against `trial` shows nothing):

| Take-out | Test that went red |
|---|---|
| c1: `exact.timed_out() \|\|` removed | `dead_exact_worker_is_retired_and_subsequent_builds_stay_exact` panicked at `mesh_engine.rs:1565:9`: "dead worker must report timed out, not Some(\"the exact kernel could not verify this shape\")" |
| c2: facade still-stopping kinds set back to General | facade `still_stopping_carries_stop_kind…` panicked at `engine.rs:1895:9`: `left: General`, `right: Cancelled` |
| c3: `draft.rs:110` set back to `BuildError::new` | `draft_validate_stop_inside_exact_attempt…` panicked at `mesh_engine.rs:1636:49`: "clock expiry at poll 5 yielded Unsupported(Some(\"the exact kernel could not verify this shape\")) instead of TimedOut" |
| to1b: `resolve_timed_out` replaced by `worker_timed_out \|\| (deadline.expired() && !stop())` | `timeoutmask.rs:178:5`: "expected named 25 mm chamfer refusal to keep its own words after spending past its allowance (base=ExactCost { booleans: 0, volume_integrals: 1, faces_integrated: 6, cpu: 5.915ms })" |
| to3a: guard at `:386` removed | `build_named_cancelled…` panicked at `mesh_engine.rs:1683:17`: "build_named preview target=2/60: expected Cancelled, got Exact geometry timed out. Choose Rebuild…" |
| to3b: guard at `:392` removed | same test, at `:1717:9`: "build_named final_build poll=2: expected Cancelled, got Exact geometry timed out…" |

For c2, every engine test stays green. Only the facade's unit test holds it, which fits section 3: it changes nothing a person sees.

**Are the new tests on real builds?**
- `dead_exact_worker…`: real kernel builds. The worker is poisoned by a real `bounds` ask under a zero WorkTime.
- `draft_validate…`: real `exact_until`. It trips the budget by setting `deadline.cause`.
- `timeoutmask::build_named_late_refusal…`: real builds across a CPU scan.
- The facade test: a hand-made channel with no worker, like main's neighbouring tests.
- `build_named_cancelled…`: real builds, but the timeout is **made up**: `retired_wait = Some(AtomicBool(true))`. It is not produced by a real clock.

**No assertion on elapsed time.**
- The tests compare CPU time only (`step_cost.cpu > allow * 1.05`).
- One note on `dead_exact_worker`: its poisoning step needs the worker to miss the facade's 5 ms wall-clock wait. If a fast machine answered in time, it asserts "expected real bounds ask under zero WorkTime to set timed_out" and goes red. It cannot pass falsely.

**25 runs each under load.** Each of the five new tests ran 25 times, with the take-outs' 4-thread builds and runs as the load (load averages 27 to 34). Result: 125 of 125 passed, no failure. File: `$R/t_stress/results.tsv`.

## 8. Where main meets the branch

- The merge base is `9510e756`. Since then main changed only `crates/engine/src/shell.rs` and two tests (shellmesh1).
- On the trial, the facade's `engine.rs`, `mesh_engine.rs`, `exact.rs` and `draft.rs` are byte for byte the branch's (`git diff cfb47caf d948b046` shows only the shellmesh1 files).
- shellexact1's facade changes, and the `non_plane_flat` fields, are already in the base under round 3's changes.
- No conflict of substance.

## 9. Changelog against the build

The entry's "Still open" names only the 2-of-6 timeout-words case. The two items N-505 names are not in it.

**(a) STEP export, and the integral read, ask outside a budget with no cancel.**
- A person can meet the STEP half. Suggested wording:

  > "If writing a part's exact body into a STEP file takes more than five seconds (a very large part, or a busy machine), the export stops with 'Could not export <part>: exact worker timed out' and no file is written. Exporting again may succeed."

- Measured with a probe that delays the body write by 5.2 s, run without the test runner's hang seconds: `Err("exact worker timed out")`. The same export without the delay gives `Ok((6000.0, 2200.0))`.
- That error becomes `StepError::Encoding`, which `app/src/export/step.rs:175-176` turns into "Could not export {name}: …", ending the whole export.
- Under the test runner (`SOLID_TEST_HANG_SECONDS` set) the same delay passes, so no suite run can meet it.
- Each export uses a fresh engine, so nothing lasts after it. My probe's "next export after" line is void: I reset the delay too late, so it ran delayed too.
- The integral read (`exact/integral.rs`) is "Not used by the app": a person cannot meet it, so it stays in the decisions only.

**(b) A worker whose thread has ended is gone for good.**
- If the B-rep worker's thread fails to start, or a panic escapes `guarded` in `serve`, every ask answers General "the B-rep worker is gone". `timed_out` is not set, so the engine never retires that worker.
- Every later part in that window is then shown approximate as "the exact kernel could not verify this shape", with no Rebuild, until the app is restarted.
- Main is the same (it retires only when the clock is out).
- No run of mine produced it, and I found no input that does. If the architect judges that a person cannot meet it, it stays in the decisions only.

## What held
- My finding is repaired, on the forced cells and on the kept display door.
- T(a) holds by my replay.
- 0 other over 5,182 sweep cells.
- The (c1) checks cover every holder of an exact worker.
- (c2) and (c3) show no visible change against main.
- All six take-outs go red.
- 125 of 125 stress runs pass.

## Official runs on the trial
All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline (`$R/t_official/`):

| Run | Exit | Passed | Failed | Ignored | Seconds | From / to |
|---|---|---|---|---|---|---|
| `-p solid-engine --test timeoutmask` | 0 | 4 | 0 | 0 | 136 | 09:01:27 to 09:03:43 |
| `-p solid-engine --lib mesh_engine::` | 0 | 11 | 0 | 0 | 25 | to 09:04:08 |
| `-p makepad-csg-brep-model --lib deadline_tests` | 0 | 4 | 0 | 0 | 904 | to 09:19:12 |
| the seven guards on `-p solid` | 0 | 43 | 0 | 0 | 113 | to 09:21:05 |

The facade run's length comes from main's own test `a_worker_that_never_replies_times_out_and_receives_no_more_jobs`, which waits out the 900 s hang limit. It does so on the engineer's run too; it is not this branch's.

## Conduct notes
- My replay build ran for about 5 minutes alongside the 2-thread forced-bounds run: two heavy runs at once, against the rule.
- The stress runs ran alongside the take-outs on purpose, as the load.

## Probes not run
- The forced cells and the still-stopping probe on main. Main's side of section 3 is by reading.
- The other 38 sweep recipes on the trial.
- The engineer's two extra recipes (`coned_plate_pin_cut_x5`, `coned_plate_box_boss_x5`). I used my own two coned recipes instead.
- The whole crates, volumes, demos, the kernel's tests and the facade's whole crate (another machine's).
- Any window run.
- A natural (unforced) still-stopping event, or a natural dead worker: none occurred.
- A thread-ended worker (item 9b).
- A STEP export through the real window.
- Sites 5, 6 and 12: by reading only.
