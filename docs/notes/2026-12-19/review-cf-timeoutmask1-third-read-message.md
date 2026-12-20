# Review CF, third read: timeoutmask1 round 4 (`7be6a4fc`) on a new trial (`81b275e1`) (message to the reviewer), 2026-12-19 (decision N-560)

Your second read was clean, and the branch still did not merge: the
whole run on the second machine was red on one of the branch's own
tests, `fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu`
(`crates/engine/tests/timeoutmask.rs:96` on the old trial). The test
scanned allowances as fractions of a CPU time it had just measured and
asked that one step land late; on that machine none did. The law was
not at fault. The tests were: their verdict depended on the machine
(N-553).

Round 4 replaces them. A first design, lateness at the budget's N-th
poll, was stopped by its own engineer in five minutes: the count of
polls varies between runs too (N-557). What is built: **a test makes
the budget expire at the check after the attempt.** One commit,
`7be6a4fc`, on top of a merge of `main` (`263abddd`).

Read: `docs/DECISIONS.md` rows N-553, N-557, N-560;
`docs/notes/2026-12-19/timeoutmask1-round4-report-agy.md` and
`timeoutmask1-round4-evidence/`; `node-whole-timeoutmask1-d948b046.md`.

## The trial is new, and wider than the branch

    trial/timeoutmask1-main3 = 81b275e1
      parents: 8fc04a3d (main 194525a6 with the trial of another branch,
               aboutdigits1, 18ea0829), timeoutmask1 7be6a4fc

`aboutdigits1` (how many digits a figure in doubt is written with) is
read clean and merges before this branch. It changes
`crates/engine/src/mesh_engine.rs` and `exact.rs` too. Git merged the
two without conflict, in three files that both sides changed
(`CHANGELOG.md`, `exact.rs`, `mesh_engine.rs`). **Nobody has compiled
or run this tree.** Take it into a private copy as before
(`git -C /Users/edwardtan/git/solid-new archive 81b275e1 | tar -x -C <folder>`).

## What I ask

1. **Outside tests nothing changed.**
   `git -C /Users/edwardtan/git/solid-new diff 263abddd 7be6a4fc -- crates/engine/src/mesh_engine.rs`,
   above `mod tests`: a field and three makers under `#[cfg(test)]`,
   `finish_attempt` (empty outside tests), and two wrappers
   (`build_named_with_budget`, `refine_with_budget`) that hand one
   budget through. Confirm by reading that no path's budget, order of
   checks or answer differs from `263abddd` in a build without tests.
2. **The makers are what N-557 ruled.** During the attempt the budget
   is not expired; at the first check after it, it is. Where
   `finish_attempt` is called, against `check_cancelled`, the
   `deadline.expired()` of `exact_until` and the `resolve_timed_out`
   check of `build_named`. **Then the list I want most:** every place
   where laws T (a) and T (c) act, and for each whether a test that
   does not depend on the machine now holds it. A place only the
   "timeout or truth" loops reach is held by nothing: name it.
3. **The take-outs, each alone, then restored:** the engineer's four
   (panic lines), and the take-outs of your first two reads, on this
   trial.
4. **What the old tests held that the new ones do not.** The old torus
   test's name promised one pass of CPU: a late truth is kept and the
   build is not attempted a second time. Is that still held, by a
   count (Booleans, volume integrals, attempts) and not by a time? The
   reuse test now asserts the same `Arc` and zero kernel counts where
   it asserted a time ratio: as strong? A promise dropped without a
   word is a finding of the kind "a test is missing", and I want it
   even if every number is right.
5. **No test reads a clock.** The test file and the module tests of
   `mesh_engine.rs`: nothing compares a measured time. Then try to
   make them fail by load: the four module tests and the four tests of
   `--test timeoutmask`, 40 times alone and 40 times beside four other
   test runs, as the engineer did.
6. **The merged regions.** In the trial's `mesh_engine.rs` and
   `exact.rs`, where both branches changed: read them. A figure's
   digits after a late answer, and a timed-out build's wording, are
   where the two meet.
7. **Runs on the trial** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one heavy run at a time): the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   the engine's whole crate; the model's whole crate (`--no-fail-fast`,
   about an hour and three quarters: start it first, in the background,
   with a bounded wait; `every_tracked_part_round_trips` needs a copy
   with a git index, as you know). **Not yours:** the facade's crate
   and the kernel's tests (the trial's `vendor` tree is the one both
   were green on, `4a764122`); the app's whole crate, the volumes and
   every demo run on the second machine on this commit, with the
   branch's tests twenty times more.

No window is asked. If you open one, the rules of your first read
hold, and never a window script under `timeout`.

## The report

Your last message, as before, and its only copy. First line `Clean` or
`Not clean — …`. **A finding here is: an answer, a sentence or a
worker's state that differs from `263abddd` outside tests; a test
whose verdict can differ between two machines or two runs; a law's
place that no machine-independent test holds, where one did or was
promised; a red run on the trial.** Then: item 2's list; the take-outs
with panic lines; item 4; the 80 runs with counts and the load; the
merged regions; the runs with exit, passed, failed, ignored, seconds;
times from `date`; every probe not run.
