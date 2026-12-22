# Review CY of `exactload1` round 2: the reviewer's report (Codex), 2026-12-20

Saved by the architect at the hand-back (16:57), verbatim (`report.md` in the reviewer's folder; the run was 16:47 to 16:56, session `01a29611-a34d-7301-b097-75fd34722bba`). Its table of every display-worker start in the tests is beside this file: `review-cy-exactload1-workers.md`.

---

Not clean

## Review CY · exactload1 round 2 · 15d2d747 against 7055b9e4

**1. A failed refinement thread start still lets `read_as_tag` pass on four previews.** In `crates/engine/src/display_worker.rs:355–374`, a spawn error returns the previews as final with “the exact worker could not start” and never sets `failure`. The new check in `support/tag_body.rs:27` therefore gets `None`. `read_as_tag.rs:75–76` checks only volume. I forced the spawn result to `Err` and logged the existing fallback. The test passed on 0.005, 0.00003, 0.0011 and 500.00000005 mm³ (rounded). The other two tag tests failed. See `spawn2.diff` and `spawn2.log`. This pre-existing path survives the repair. I would have the worker report this failure through the same channel and test both failure paths.

**2. The old-loft check can compare two failed exact builds successfully.** I injected a panic inside the guarded exact call at `mesh_engine.rs:217`. On both main and trial, `named_files::old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice` passed with all four builds reporting `exact=false` and “an internal error stopped the exact build” (`innerHEAD.log`, `inner7055b9e4.log`). This is distinct from CV’s worker panic. The guard converts the panic to `Panicked`, which passes the time check. I would reject internal failures separately while allowing ordinary geometric approximations. The comment at `support/last_allowance.rs:5–6` also overstates the guarantee. The helper starts no worker, but `build_within` calls `build_preview` at `mesh_engine.rs:496` for recipes without pick resolution.

**3. Two existing engine tests passed with CV’s panic.** In `exact.rs`, the worker started at 647 checks only the final flag and the one at 699 checks allocation identity. Both passed. Starts at 616 and 661 failed at 635 and 693 (`phase.log`). These belong to the wider follow-up.

## What held

The six-file diff is +81/−41, tests only. All expected figures, exactness checks, refusal checks and saved-body comparisons remain. All 31 requested tests passed plainly. With CV’s fault, all 12 helper callers failed at the helpers, both initially and after restoration. The three rewritten programs passed 9/9, 4/4 and 6/6 with the fault in. They call `build_within` with 120 CPU seconds directly.

| Take-out or fault | Test | Result and line |
|---|---|---|
| Remove only the post-loop check in `final_body`, CV panic in | `read_as_tag` | **Passed** on preview volumes at 75–76 |
| Same | `builds_as_tag`, `follows_as_tag` | Failed at 81 and 78 |
| Remove only the post-loop check in `final_mesh`, CV panic in | `repeat_history` | One preview failed at 14, four errors at `display.rs:25` |
| Same | `exact`, `shell_round` | Four previews failed at 759, 1157, 1196 and 109 |
| Restore both checks, CV panic still in | All 12 | Three failed at `tag_body.rs:27:48`, nine at `display.rs:26:9` |
| Main’s `exact_profiles` at background priority | All nine | Blocked before Cargo, five-minute load 8.90 |
| Main’s `round_part_dimensions` at background priority | Six runs | Blocked, no readings or results |
| Wrong pillow volume, wrong hub clearance, flipped saved exact flag | One per program | Failed at `exact_profiles.rs:32`, `round_part_dimensions.rs:43`, `named_files.rs:168` and parent `child.rs:10`. All three passed restored. |

**Named files.** Main rebuilt with a fresh engine up to twice on the literal timeout reason and rejected a third timeout. Trial builds once and rejects `TimedOut`, `Stuck` and `Watchdog` via `exact_given_up`. Both allow ordinary explained approximations, compare the exact flag along with the measurements and unwrap a refused build immediately. In copies of both loops (`named_probes.rs`, `named.log`), a 1 ms allowance failed after three attempts versus one, a radius-10000 sphere passed both as approximate for too many triangles, and an invalid outline failed both. This is a rewrite. I have no independent red for `round_part_dimensions` and count it as a rewrite in this review. CV had two failed tests in one run and the engineer had six green runs.

**Empty reply.** The early `?` at `tag_body.rs:17` cannot bypass the check for this one-body job. Submission records one outstanding ID. Exit maps every pending ID to a preview or error. Normal refinement removes the ID and clears an empty outstanding set under the same lock as queuing its one-body answer (`display_worker.rs:75–99,174–201,433–443`). Only a nonfinal preview can omit a failed body. I would expose an engine method for the final allowance so tests need no copy of the private constant.

## Wider class and measurements

`workers.md` gives every start, line, failure check and preview assessment. I counted 92 sites in 58 files. I agree with the engineer’s seven empty-poll files, six model files that never ask, both named engine files and `loft_grids`. I found two engine files that never ask. The decision summary counts three. The third, `support/display.rs`, now asks after polling. In the app I found two additional direct starts in inline tests, `parts.rs:568` and `replacement.rs:422`. The factory adds 64 sites in 37 files, including `finish/tests.rs` and `replacement.rs`. The app often asks before polling at `replies.rs:147`. It reports a notice without automatically failing the test.

**CPU comparison.** The engineer is right about the mismatched runs. CV’s `t3-takeout.log` records 126.11 user seconds with 5 passed and 4 failed. The failing tests skipped later builds. CV’s green `t2-bg5.log` times all three programs together. The engineer’s `m1-plain.log` and `m2-bg.log` total 28.756 versus 28.522 CPU seconds plainly and 72.289 versus 70.405 in background for the same ten bodies, direct versus worker. Those totals are close. They establish neither a threefold penalty nor a single cause for scheduling differences.

## Runs and omissions

All tables and logs are beside `report.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-cy/`.

`runs.tsv` lists each run’s log stem, start from `date` in PST, five-minute load from `uptime`, exit, passed/failed/ignored per target, real seconds and command. All used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, serially. The first spawn probe failed to compile due to my missing delimiter. I corrected it in `spawn2`. The wrong-record log includes both parent and child failure summaries.

The sandbox refused `taskpolicy -b` before Cargo with `taskpolicy: setpriority(): Operation not permitted` (exit 70). I did not retry. No background results for either take-out, the restored three programs or the 30 sample runs. `sample.tsv` names my ten distinct tests, exact assertion lines and each blocked run, selected by largest traced build CPU from CV’s table after excluding the engineer’s ten. A separate load query failed with `sysctl: sysctl fmt -1 1024 1: Operation not permitted`.

No whole crates, app tests, windows, demos, volumes gate, process listing, real worker crash or actual resource exhaustion. The empty-answer check and wider class beyond the helper callers and four engine cases were source reviews. No changes committed.

`git status --short` was empty. All foreground runs exited. Nothing of mine is still running.
