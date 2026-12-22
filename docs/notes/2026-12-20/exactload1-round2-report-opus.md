# `exactload1` round 2: the engineer's report (Opus), 2026-12-20

Saved by the architect at the hand-back (about 16:42), verbatim. Head `09f6ef44` on
`exactload1`, worktree `loadX`. The engineer's ruling asked for by decision N-638.

---

# exactload1 round 2: report (Opus engineer), 2026-12-20

Times are from `date`, PST. I worked from 13:58:41 to 16:40:38. The work is one commit, `09f6ef44`, on `exactload1` in `/Users/edwardtan/git/solid-new/.worktrees/new/loadX`. Only test files changed. Every run asked for is green, with one exception: main's `round_part_dimensions.rs` never went red in six background runs, so that take-out did not reproduce (finding 2).

## My own findings, first

1. **The review's "three times the CPU" (finding 3) compares a red run with a green one.**
   - Its 126 s figure is main's `exact_profiles` going red. A red run stops 3 or 4 tests early. My own take-out of the same file took 118.65 s user.
   - Built one at a time, the ten bodies cost the same CPU either way, plain and at background priority (table below).
   - Whole programs, plain: the branch head took 326.82 s user (the review had 323.16). Round 2 took 198.19 s, and that figure includes a rebuild.
   - Whole programs, at background priority: round 2 took 309 to 466 s user, against the review's 391 to 505 s for the branch. At background priority the cost comes from the efficiency cores, not from the worker.
2. **The take-out of `round_part_dimensions.rs` did not go red.** With main's file, at background priority, it passed 6 of 6 times (five-minute load 10.5 to 11.3; 9.6 to 16.7 s per run, user 14.7 to 17.3). The review saw it go red 4 passed / 2 failed. Its bodies sit on the line: at background priority, bodies 8 to 10 take 4.8 to 6.5 s of process CPU, preview included. Today, nothing in its own runs shows a red for this file's repair.
3. **Finding 1's class is wider than the two helpers in the brief.** I surveyed these by grep only. I did not change or run them.
   - Seven more model tests poll before they ask `take_failure()`: `volumes.rs`, `lever_fillet.rs`, `seed_off.rs`, `approx1.rs`, `fillet_runs_on.rs`, `one_pose_lever.rs`, `chamferend.rs`.
   - Test files that start a `DisplayWorker` and never call `take_failure()`:
     - engine: `names.rs`, and `exact.rs` with four workers (some of them tests of the worker itself);
     - model: `up_to_next.rs`, `exact_time.rs`, `many_holes.rs`, `through_ends.rs`, `review_h_ring.rs`, `holes_from_planes.rs`;
     - app: `patterns/tests/source_timing.rs`, `visit/tests/body_timing.rs`, `finish/tests.rs`.
   - `loft_grids.rs` already asserts after its loop.
4. **Test 7 of the ten nearest (`names` `removing_the_outline...`) runs in 0.08 s at background priority.** The review's 1502 ms for it does not hold, and the test is far from the line.
5. The branch's own `AGENTS.md` still has the old rule ("uses the display worker's final answer"). Main amended it in `c7249b4b`. I did not touch it; a merge takes main's.

## The ten bodies by the two ways

The probe built each body with a fresh `MeshEngine::build_within(solid, 120 s)`, then through a fresh display worker's final answer, with `take_failure()` asked after its loop. Plain run: 14:00:06, load 9.08. Background run (`taskpolicy -b`): 14:01:11, load 9.56.

- Every body is exact both ways, plain and at background priority.
- Volume and area are identical to six decimals by the two ways, and the volumes match the engineer's item 4 table.
- No body answered differently, so the worker is kept for none of them.
- CPU is process CPU from `exact_cost`, in seconds, written build_within / worker. "Retries" is how many times the worker said "still building" at background priority.

| # | Body | Volume | Plain CPU (bw / worker) | Background CPU (bw / worker) | Retries |
|---|---|---|---|---|---|
| 1 | pillow-v1 Chamfer 1 | 191555.397846 | 3.586 / 3.450 | 9.947 / 9.995 | 1 |
| 2 | pillow-160 Chamfer 1 | 215555.397846 | 3.327 / 3.289 | 9.457 / 9.536 | 1 |
| 3 | pillow-h60 Chamfer 1 | 222167.666255 | 1.189 / 1.155 | 3.200 / 3.239 | 0 |
| 4 | base 110 centred | 185592.405262 | 3.630 / 3.568 | 10.197 / 9.104 | 1 |
| 5 | base 100 off centre | 181445.596912 | 3.469 / 3.449 | 8.678 / 9.073 | 1 |
| 6 | base 160 centred | 215555.397846 | 3.254 / 3.291 | 8.519 / 7.675 | 1 |
| 7 | a ball 0 180 | 2094.395102 | 2.406 / 2.438 | 5.662 / 5.786 | 1 |
| 8 | hub resized sketch_plane_query(5), 39 sketch edges | 136511.597302 | 2.391 / 2.380 | 5.318 / 5.449 | 1 |
| 9 | hub resized tagged_solid_of(7) | 135625.969374 | 3.100 / 3.115 | 6.546 / 6.693 | 1 |
| 10 | hub original sketch_plane_query(5), 39 sketch edges | 127675.867964 | 2.404 / 2.387 | 4.765 / 3.855 | 0 |

The probe was a temporary file, never committed. Its copy is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/exactload1-r2/probe_r2_item4.rs`.

## What the helper is now

`crates/model/tests/support/display_final.rs` is renamed to `crates/model/tests/support/last_allowance.rs` (27 lines):
- `pub const LAST: Duration = Duration::from_secs(120)`;
- `pub struct LastAllowance(MeshEngine)` with `new()` and `build(&mut self, &Solid) -> Result<Arc<Mesh>, BuildError>`, which calls `self.0.build_within(solid, LAST)`.

There is no worker, no thread and no batch.

The three programs went back to main's shape, with `MeshEngine` replaced by `LastAllowance` and the `Engine` import dropped. Against main that is the smaller change: the whole branch is now 81 insertions and 41 deletions across 6 files. No figure and no assertion differs from main.

In `named_files.rs`, the retry loop on "the exact build timed out" stays replaced: one build, then `assert!(mesh.exact_given_up().is_none(), "item {}: {:?}", ...)`.

## The two older helpers with the reviewer's injected fault

The fault was `panic_probe.diff`, applied with `git apply`, run with `CV_REFINE_PANIC=1`, reversed with `git apply -R`, and never committed.

| Helper | Users run | Before | After |
|---|---|---|---|
| `final_body` (`crates/model/tests/support/tag_body.rs`) | `builds_as_tag`, `follows_as_tag`, `read_as_tag` | `read_as_tag` passed (1/0) on previews; `builds_as_tag` failed on previews returned as answers; `follows_as_tag` failed on the worker's words | all three fail at the helper |
| `final_mesh` (`crates/engine/tests/support/display.rs`) | model `repeat_history` (5 tests); engine `exact` (3 tests); engine `shell_round` (1 test) | 5 of the 9 tests got the preview back as their answer | all 9 fail at the helper |

Panic lines before the change:
- `builds_as_tag`: `builds_as_tag.rs:81:5 ... Ok((false, 500.0000000625, Some("The display refinement worker panicked"))), where the tag's is Approximate(...)`
- `final_mesh` returned a preview:
  - `exact.rs:1196:9: Some("The display refinement worker panicked")`
  - `exact.rs:759:5: Some("The display refinement worker panicked")`
  - `exact.rs:1157:21: left: Some("The display refinement worker panicked") right: Some("the profile is too close to the axis for an exact partial revolve")`
  - `shell_round.rs:109:5: 2596.723418690884 Some("The display refinement worker panicked")`
  - `repeat_history.rs:14:5: volume 288, Some("The display refinement worker panicked")`
- The other four `repeat_history` tests failed on an `Err`: `display.rs:17:54: final Shell build failed: BuildError { message: "The display refinement worker panicked" ...`

The change: each helper takes its answer with `break` instead of returning, then asks `take_failure()` after the loop.

Panic lines after the change:
- `tag_body.rs:27:48: the worker failed: The display refinement worker panicked` (`builds_as_tag`, `follows_as_tag`, `read_as_tag`)
- `display.rs:26:9: the display worker stopped before its final answer: The display refinement worker panicked` (all 5 in `repeat_history`, all 3 in engine `exact`, the 1 in `shell_round`)

My own helper with the fault applied: `named_files` passed 4/0 and `round_part_dimensions` 6/0, with no "CV probe" panic in the log. It no longer goes through the worker.

## The ten nearest

Each test ran five times at background priority, one at a time, from 14:39 to 14:52:51. The five-minute load was 10.44 to 11.77 before every run, all under 12, with no waits.
- All 50 runs: exit 0, "1 passed; 0 failed", and no "timed out" line in any log.
- No test was moved to the last allowance.

| # | Test | Count | User CPU per run (s) |
|---|---|---|---|
| 1 | engine hole_profiles `mirrors_and_bolt_circles...` | 5/5 | 16.1 to 17.0 |
| 2 | model refgone `h1_the_sketchs_door...` | 5/5 | 37.0 to 86.0 |
| 3 | model linear_grid `a_linear_hole_grid...` | 5/5 | 6.9 to 7.9 |
| 4 | model imported_step `losing_a_mirror_plane...` | 5/5 | 2.9 to 3.3 |
| 5 | model lasting_faces `the_v35_clevis_pin...` | 5/5 | 7.5 to 11.9 |
| 6 | model lasting_faces `each_flat_face...` | 5/5 | 10.2 to 10.8 |
| 7 | model names `removing_the_outline...` | 5/5 | 0.14 to 0.17 |
| 8 | model lasting_faces `the_old_clevis_rim...` | 5/5 | 4.9 to 8.5 |
| 9 | model reference_planes `fixed_dimension_features...before_the_display_worker_finishes` | 5/5 | 3.1 to 4.7 |
| 10 | engine shellexact1 `table_1_promoted_loft_shells...` | 5/5 | 6.2 to 7.0 |

Test 9 means the first answer by its name. I left it as it is; it was green 5 of 5.

## Every run

All runs were release and offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and `ulimit -t 3600` (the whole crates 14400), one at a time. Results read passed/failed/ignored. CPU is `time -p` user, which includes any build in the run.

| Run | Time | Exit | Result | Seconds / CPU |
|---|---|---|---|---|
| Probe, plain | 14:00:06–14:01:06 | 0 | 1/0/0 | 59.83 s; user 57.06 |
| Probe, background | 14:01:11–14:03:42 | 0 | 1/0/0 | 150.38 s; user 141.69 |
| Branch head c239a249, three programs, plain | 14:03:53–14:07:49 | 0 | 9/0/0, 4/0/0, 6/0/0 | 161.35, 65.03, 9.40 s; real 236.14, user 326.82 |
| Fault, before, model users | 14:08:15 | 101 | 0/1, 0/1, **1/0**, 0/5 | real 10.24, user 4.37 |
| Fault, before, engine users | 14:08:35 | 101 | exact 0/3, shell_round 0/1 | real 8.71, user 12.96 |
| Fault, after, model users | 14:09:04 | 101 | 0/1, 0/1, 0/1, 0/5 | real 3.62, user 3.23 |
| Fault, after, engine users | 14:09:14 | 101 | 0/3, 0/1 | real 8.35, user 12.32 |
| Fault, new helper: named_files and round_part_dimensions | 14:10:06 | 0 | 4/0, 6/0 | 27.77 and 4.73 s; real 34.74, user 41.29 |
| Round 2, three programs, plain | 14:10:49–14:12:46, load 8.64 | 0 | 9/0/0, 4/0/0, 6/0/0 | 77.23, 30.00, 4.75 s; real 116.45, user 198.19 |
| Round 2, background ×5 (five-minute load 10.21, 7.86, 10.47, 10.71, 10.12) | 14:12:53–14:35:15 | all 0 | every run 9/0/0, 4/0/0, 6/0/0 | see below |
| Take-out: exact_profiles set to main's, background | 14:35:24, load 10.05 | 101 | 6/3/0 | 72.72 s; user 118.65 |
| Take-out: round_part_dimensions set to main's, background ×6 | 14:36:47–14:38:17 | all 0 | 6/0/0 each | user 14.7 to 17.3 |
| Wrong figure, exact_profiles (line 64) | 14:38:34 | 101 | 0/1 | 4.01 s |
| Wrong figure, round_part_dimensions (line 80) | 14:38:46 | 101 | 0/1 | 4.65 s |
| Wrong record, named_files (written `.expected`) | 14:38:57 | 101 | 0/1 | 14.01 s |
| Ten nearest | 14:39–14:52:51 | all 0 | 50/50 | |
| Model crate, whole | 14:53:11–16:22:58 | 0 | 969/0/4, 109 results | real 5387.03, user 7188.03 |
| Engine crate, whole | 16:24:03–16:32:04 | 0 | 507/0/0, 50 results | real 480.04, user 878.23 |
| Seven guards (**count read: 1**) | 16:33:49–16:36:04 | 0 | 49/0/0, 1585 filtered | real 134.50, user 495.97 |
| Restored, background: exact_profiles and round_part_dimensions on HEAD | 16:37:00–16:40:13 | 0 | 9/0/0, 6/0/0 | 178.99 and 13.81 s; real 193.26, user 374.16 |

Background ×5, per run (exact_profiles / named_files / round_part_dimensions test seconds, then real and user):
1. 200.52 / 86.71 / 13.24; real 300.94, user 466.46
2. 209.18 / 66.57 / 19.75; real 296.00, user 361.35
3. 203.10 / 59.47 / 10.26; real 275.13, user 348.01
4. 158.54 / 80.91 / 12.08; real 251.93, user 329.40
5. 146.59 / 62.50 / 8.50; real 217.89, user 309.45

Take-out and wrong-figure panic lines:
- exact_profiles take-out, red on "timed out":
  - `exact_profiles.rs:97:33: base 110 centred: about 185597.18532389976`
  - `exact_profiles.rs:24:5: v1: about 191560.57837421552 (Some("the exact build timed out"))`
  - `exact_profiles.rs:24:5: 160: about 215560.57837421552 (Some("the exact build timed out"))`
- Wrong figures:
  - `exact_profiles.rs:32:5: v1: 191555.39784580527 against 191556.398`
  - `round_part_dimensions.rs:43:5: 15.3 != 15.4`
  - named_files, child: `named_files.rs:168:17: assertion left == right failed`
  - named_files, parent: `support/child.rs:10:5: the child process did not run ... alone and pass (exit status: 101)`

Each take-out was restored, and I checked the files with `cmp` against the saved round-2 copies.

## What I did not run

- A red for `round_part_dimensions` with main's file (six background runs, all green). I also did not run the named_files take-out again: the review showed it green, and N-638 rules it a rewrite.
- Any fix or run of the wider class in finding 3.
- The app's tests beyond the seven guards, the demos and `tools/gate/volumes.sh`.
- A real, not injected, display-worker failure.
- A plain-priority run of the ten nearest.
- A background run of the branch head's programs (I used the review's figures for that comparison).

Logs and copies are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/exactload1-r2/`. They include `nearest.tsv`, `m1-plain.log`, `m2-bg.log`, `f1`–`f5`, `r1`, `r2-bg-*`, `t1`, `t2-*`, `w1`–`w3` and `c1`–`c4`.

## git log --oneline c239a249..HEAD

```
09f6ef44 tests: exact bodies with the last allowance by build_within; stopped workers fail the final-answer helpers (N-638)
```

## git status --short

Empty.
