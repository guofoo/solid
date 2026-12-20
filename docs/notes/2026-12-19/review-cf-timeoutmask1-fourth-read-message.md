# Review CF, fourth read, narrow: timeoutmask1 round 5 (`b4852701`) (message to the same reviewer), 2026-12-19 (decision N-590)

Your third read's two findings went back to the engineer as a round of
tests only. It is in: one commit, `b4852701`, on the `7be6a4fc` you
read; 255 lines added to `crates/engine/src/mesh_engine.rs`
(`git diff 7be6a4fc b4852701`, one hunk at line 1857, inside
`mod tests`). Its report is `docs/notes/2026-12-19/timeoutmask1-round5-report-agy.md`
in the shared checkout, its logs beside it in
`timeoutmask1-round5-evidence/`. The round's message is
`timeoutmask1-round5-message.md` there.

This read is narrow. Take your copy as you did before (a
`git archive` of `b4852701`, or the one-file diff on your pristine
copy; say which), under your own folder.

1. **Nothing outside tests.** The diff's file list, and that every
   added line is inside `#[cfg(test)]`.
2. **F1, the `Cancelled && expired && !stop()` clause.** The new test
   `named_repeated_holes_budget_expiring_before_final_attempt_report_timeout_not_cancelled`:
   is it your probe's case for the three holes, asserting the kind and
   the words? Take the clause out yourself: the test red, its panic
   line; restored, green.
3. **F2, one pass.** `late_truth_runs_a_single_exact_pass_by_kernel_counts`:
   does it assert the three counts equal, in time and late, on a
   filleted and a cut recipe, with no time read? It runs itself alone
   in a child process so that the process's counters are not shared:
   say whether that holds (what happens if the child is not started,
   or fails to start: can the test pass having asserted nothing?).
   Its take-out by you: a private second attempt on a late answer;
   red; restored.
4. **The third test,** `build_named_retires_timed_out_worker_without_exact_until`,
   which the engineer found it could reach: is the worker made to time
   out through the facade as the app would, and does the take-out
   (`let worker_timed_out = false;`) turn it red in your hands?
5. **One step to the side:** anything the three tests share with the
   machine or with each other (an environment variable, the
   process-wide counters, a clock); the three, forty times each, in
   your copy.
6. **Runs:** `cargo test --release --offline -p solid-engine --lib -- mesh_engine::tests::`,
   `--test timeoutmask`, and the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
   Not the model's or the engine's whole crate: no body's build
   changes, and the engineer's engine run is 495 passed.

Not asked: the two doors without a maker test (`refine_body`,
`Engine::build_cancellable`'s named retry). The engineer says what a
wrapper for each would touch outside `#[cfg(test)]`; they are left as
they are and queued (`doorbudget1`). Say only if you see a wrong
answer there, not a missing test.

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; one run at a time; no
window; nothing in the repository or `.worktrees/` edited. Hand back
as your last message: clean or not by the measure of the first reads
(no loss of work, no wrong part or number, and here: the two places
now held), each take-out with its panic line, the runs with exit,
passed, failed, ignored, times from `date`, every probe not run.
