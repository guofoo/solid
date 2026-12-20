# fieldundo1, round 7, turn 2: the runs (to the same engineer), 2026-12-20 (decisions N-625, N-626)

Your turn 1 is in: four commits on `c11e1b9d` (`ac506024` the table,
`fce67bbf` the repair, `b693e05d` the guard, `8c0341cf` the changelog),
five builds, no run. Thank you for the list. This is turn 2: **every
run of the round, in one turn.** (An earlier draft of this message
split it in two for want of a place on the machine; the place is free
now and that draft was never sent.)

**`main` moved.** At 08:39 today a batch of five other branches merged
(`mirrorframe1`, `entryomit1`, `timeoutmask1`, `sweepdoubt1`,
`freeread1`; decision N-626). Two of them change the app where you
work: `entryomit1` (what an entry may leave out) and `freeread1` (what
a free sketch reads). Your branch does not have them, and it merges
into a `main` that does. So the branch takes `main` in this turn, and
the table is counted against the `main` of today.

**The place for the app's tests is yours for the whole turn.** One run
at a time, in the foreground, never two; every run release, offline,
with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front and inside a
CPU limit (`( ulimit -t 3600; … )` for the short ones, `ulimit -t 43200`
for the long one), so that a test that does not end is named and does
not hold the place.

## In this order

1. **The table at its own commit.** `git checkout -q --detach ac506024`,
   build, run the `law_u_h_` tests by name, keep the log, then
   `git checkout -q fieldundo1`. Which cells are red, each with its
   panic line: the reviewers' cases (review CD's three, review CT's F1
   to F9) by name, and any cell red for another reason, which is a
   fault of the table and is said so.
2. **Take `main`.** `git merge main` on `fieldundo1` (I probed it: git
   joins it with no conflict; if yours differs, stop at the conflict
   and report it with both sides). Build. If it does not build, or a
   cell or a test of the branch changes because of the batch, that is
   a finding: say which and why, and repair it as a commit of its own.
3. **The table at the head** (with `main` in it). What is red is one
   of two things: the table (a harness or a figure of yours) or the
   product. Say which for each, repair it as a commit of its own, and
   do not make a cell green by changing what it asserts on the saved
   file unless you can show the hand figure was wrong.
4. **The table on `main`.** A worktree for it:
   `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, detached at
   `main`'s head, yours to write in for this and for nothing else. Your
   `main-tests.diff` was made on the `main` before the batch: apply it
   there, adapt it if it does not apply or build, and say what you
   changed in it. Build (its build is cold: give it the time once), run
   the table, keep the log; then put the worktree back
   (`git status --short` empty there) and commit nothing in it.
   From 1 to 4, the three counts of the round's message on `main` and
   on your head: the entry comes back; it does not and `main`'s does;
   neither build's does. And apart, the count of exits that never hold
   the text, where the branch differs from `main` by design.
5. **The take-outs** of the round's message, step 4, each alone, by
   test name: red on content, restored, green.
6. **The guard:** its two new tests and `tests::sources::` by name;
   then the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
7. `cargo test --release --offline -p solid -- dimensions::ask_ends:: visits:: edit_gate:: sketch_copies::`
   (129 tests before this round, about 23 minutes).
8. **Once, on the final head,** the modules the branch stands in (run 3
   of the round's message):
   `cargo test --release --offline -p solid -- refresh:: dimensions:: fields:: edit_gate:: commands:: sketch_copies:: sketch_ui:: recovery:: visit`
   (about 700 tests, two and a half hours in round 6; one is ignored by
   design: `law_u_e_the_asks_refused_text_keeps_its_visit`). If a
   commit follows it, say which tests that commit can reach and run
   those again.

## Hand back

`report.md` in your folder and your last message the same, in the
form the round's message asks under "Hand back", with: times from
`date`; a finding of your own first, if the runs gave one; the red
cells at `ac506024` by name; what the merge of `main` changed for the
branch; what was red at the head and which kind each was; the counts
on `main` and on your head; the take-outs with their panic lines; the
guard's runs; every run with exit, passed, failed, ignored and
seconds, and how many times the app's binary was built and run;
`git log --oneline c11e1b9d..HEAD`; `git status --short` of both
worktrees.

The rules of the round's message stand: no window, no demo, no
process listing; a take-out only when nothing is building; nothing
pushed.
