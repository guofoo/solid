# Review CF, fourth read (narrow): timeoutmask1 round 5 (`b4852701`) (the reviewer's hand-back, saved by the architect; its only copy), 2026-12-19

The reviewer's files are under
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/`; a
selection is in `review-cf-timeoutmask1-evidence4/`.

---

Review CF, fourth read (narrow): timeoutmask1 round 5 at `b4852701`. Started Sat Dec 19 23:50:00 PST 2026, ended Sat Dec 19 23:58:06 PST 2026.

## Verdict: not clean, on one narrow point (F2 is held only in part)

- **Measure.** There is no loss of work and no wrong part or number. Nothing outside tests changed.
- **F1:** held. With the clause taken out, the test goes red with the exact words.
- **F2 (single pass):** held only against a second pass that does kernel work. A second attempt on a late answer, made on the same engine, keeps the test green. My take-out T2a below shows it. The worker's own cache answers that second build, so booleans, volume_integrals and faces_integrated do not move.
  - The engineer's take-out builds the second pass on a fresh `Exact::default()`, which goes around that cache. That is why their take-out is red.
  - A regression that "retries a late Ready" would most naturally call `exact_until` again on the same engine, so this matters.
  - A fix that stays inside `#[cfg(test)]`: a test-only count of `exact.build` / `exact_until` calls per engine, or a count of `finish_attempt` calls kept across budgets, asserted to be 1 on the late path beside the three kernel counts.
- **Third place (build_named's `worker_timed_out` retire):** held. Red with `let worker_timed_out = false;`.

## Copy method
I used `git archive b4852701 | tar -x` into my own folder `.../scratchpad/opus/review-timeoutmask1/t4`, with a cloned target. After every take-out the file was restored, and `cmp` checked it against `git show b4852701:crates/engine/src/mesh_engine.rs`; the last check was at 23:58. I edited nothing in the repository or in `.worktrees/`, and `git status` is clean.

## Item 1: the file list
- One commit, one file: `crates/engine/src/mesh_engine.rs`, +255 lines, 0 removed.
- It is one hunk at lines 1857–2111. That is inside `#[cfg(test)] mod tests` (opened at 1100–1101, closed at 2112).
- `81b275e1` differs from `7be6a4fc` outside tests only because it is the trial merge with main (FinishSpread and other changes). `b4852701` is not merged with main, and I tested it as archived.

## Items 2–4: the three tests
**1. `named_repeated_holes_budget_expiring_before_final_attempt_report_timeout_not_cancelled`**
- It is my probe's case: Box 40x20x30, a Hole at [0,10,0] with normal +y, diameter 6, depth 10, Repeat Linear 15 count 2, seed 6, tag (6, "Hole 1"), `solid_for(.., Some(7))`, for straight, counterbore 10/3 and countersink 10/90.
- It asserts `needs_pick_resolution`, `budget.expired()`, the kind `Refused(cause)`, `gave_up_for_time`, and the exact words. It does this for TimedOut (the Rebuild words) and for Stuck.
- The control at k=2 keeps the truth: not given up, and the straight hole is exact at vol 24000 − 180π.

**2. `late_truth_runs_a_single_exact_pass_by_kernel_counts`**
- It asserts all three counts equal in time and late, for TimedOut and Stuck, on fillet3 and on the cut. It reads no time.
- It also asserts the counts are non-zero, booleans > 0 on the cut, `expired`, no retire, exact, and the same volume.
- **The child process cannot pass having asserted nothing:**
  - `Command::output().unwrap()` panics if the child fails to start.
  - The parent needs the child's exit 0, plus `running 1 test`, plus `test result: ok. 1 passed`.
  - My probe V1 misspelled `NAME`, so the child ran 0 tests with exit 0. The parent went red: `panicked at mesh_engine.rs:1959:13: child test did not run ...kernel_count alone and pass (exit status: 0): running 0 tests`.
- The isolation holds the counts: `exact_cost` resets and reads the `cost` stages for the whole process.

**3. `build_named_retires_timed_out_worker_without_exact_until`**
- The timeout comes through the facade: a real `BrepEngine::bounds` ask with no cancel, under `WorkTime::new(Duration::ZERO)`. That is the same poisoning as `dead_exact_worker...`.
- Leaving a worker timed out *between* builds is staged by the test calling the facade on the engine's worker directly. I did not find an app path that leaves it so. The guard itself is reached for real: a `for_command` engine and a capture-tagged Box skip `exact_until`.

## The take-outs (each alone, by my hand, restored, `--lib -- --exact <test>`)
| Take-out | Start–end | Exit | Result | Panic line |
|---|---|---|---|---|
| T1: clause removed (`Err(e) if e.gave_up_for_time()` only) | 23:54:35–23:54:39 | 101 | 0 passed, 1 failed | `panicked at crates/engine/src/mesh_engine.rs:1919:17: assertion left == right failed: repeated_straight_hole (first): expected Refused(TimedOut), got BuildError { message: "Build cancelled.", ..., kind: Cancelled, ... }` (left: Cancelled, right: Refused(TimedOut)) |
| T2a: in `refine_with_budget`, on a late `Ready`, `exact_until` called again on the same engine with a fresh `BuildBudget` | 23:55:04–23:55:06 | **0** | **1 passed (green)** | none. A marker file showed the second attempt ran 4 times (2 recipes × 2 causes). |
| T2b: inside `exact_until`, on expired && !timed_out && Ready, a second `build` on a fresh `Exact::default()` | 23:55:18–23:55:23 | 101 | 0 passed, 1 failed | child: `panicked at mesh_engine.rs:2025:17: fillet3 (first): volume_integrals must match single pass (late=2, in_time=1)`; parent: `panicked at mesh_engine.rs:1963:13: child test did not run ... alone and pass (exit status: 101)` |
| T3: `let worker_timed_out = false;` | 23:55:25–23:55:31 | 101 | 0 passed, 1 failed | `panicked at crates/engine/src/mesh_engine.rs:2093:9: build_named must retire and replace a timed-out worker even when exact_until did not run` |
| V1 (probe): `NAME` misspelled | 23:55:40–23:55:43 | 101 | 0 passed, 1 failed | quoted under test 2 above |

## Runs (all on the pristine `b4852701` copy, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground)
| Run | Start | End | Exit | Passed | Failed | Ignored |
|---|---|---|---|---|---|---|
| `cargo test --release --offline -p solid-engine --lib -- mesh_engine::tests::` (load 14.4 at the start) | 23:51:51 | 23:53:35 | 0 | 17 | 0 | 0 (144 filtered) |
| `cargo test --release --offline -p solid-engine --test timeoutmask` | 23:53:38 | 23:53:53 | 0 | 4 | 0 | 0 |
| The three new tests, 40 times each, in sequence. The lib binary was run directly from `crates/engine` with `SOLID_TEST_HANG_SECONDS=900 RUST_TEST_THREADS=4` and `--exact`. | 23:56:01 | 23:57:32 | all 0 | 40/40 each (120/120) | 0 | 0 |

The 40 runs were on a quiet machine: five-minute load 6.9 to 10.2.

## Item 5: what the tests share
- **No wall clock in any of them.** Tests 1 and 2 use the `late_after_attempt(s)` fake: a `Cell` count inside each test's own budget. Test 3 uses a zero `WorkTime`. The allowance comes from `include_str!` of `tools/gate/hang-seconds` at compile time, not from an env var.
- **Env var.** Test 2 uses `SOLID_SINGLE_PASS_CHILD`. If it were set in the parent's environment, the counts would run in-process beside sibling tests. The test would still assert, so it is not vacuous, but the counts could be disturbed. The child inherits the whole parent env, `SOLID_TEST_HANG_SECONDS` included.
- **Process-wide state:**
  - The kernel `cost` counters: isolated by the child.
  - The `exact::kept` cache (static `KEPT`), which a `reuse_kept` worker reads. Test 3's replacement worker gets `reuse_kept = true` from `for_command`'s `preview_first`, and the test sets `preview_first = false` only after that. So its last assertion ("replacement builds exact", Box 10x20x30) can be answered from a kept Box 10x20x30 that a sibling holds, for example `dead_exact_worker...` at line 1644.
  - That weakens only the last check, not the hold on the place. I did not show it by a run.

## Not run
- The seven guards (`-p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`), left out as asked.
- The engine's whole crate and the model's whole crate.
- The facade or kernel tests, volumes, demos, any window.
- The 40 runs under load (no load loops). The 40 runs inside the full lib binary at 4 threads. A run with `SOLID_SINGLE_PASS_CHILD` set in the parent.
- A run beside `dead_exact_worker...` to show the kept-cache answer in test 3.
- `--features testtime`.
- The two doors without a maker test (`refine_body`, `build_cancellable`'s named retry, queued as doorbudget1). I saw no wrong answer there.

## Files
All under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/`:
- run logs: `r4_mod.log`, `r4_tm.log`
- take-out logs: `to4_T1.log`, `to4_T2a.log`, `to4_T2b.log`, `to4_T3.log`, `to4_V1.log`
- the take-out definitions and runner: `takeout4.py`, `takeout4_run.sh`
- the 40-run results: `t4_40/results.tsv`
- T2a's marker file: `t2a_marks.txt`
