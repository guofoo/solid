# fieldundo1, round 7, turn 2a: the short runs (to the same engineer), 2026-12-20 (decision N-625)

Your turn 1 is in: four commits on `c11e1b9d` (`ac506024` the table,
`fce67bbf` the repair, `b693e05d` the guard, `8c0341cf` the changelog),
five builds, no run. Thank you for the list. This is turn 2a: **the
short runs.** The second place for the app's tests is yours until
**09:45 by `date`**; after that another worker has it. No run of the
app's test binary is started after 09:45, whatever is left. The long
run of the modules (run 3 of the message, two and a half hours) is
**not** in this turn: I resume you for it when a place is free for
that long.

Every run: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
in front, one at a time, in the foreground, inside a CPU limit
(`( ulimit -t 3600; … )`), so that a test that does not end is named
and does not hold the place.

## In this order

1. **The table at its own commit.** `git checkout -q --detach ac506024`,
   build, run the `law_u_h_` tests by name, keep the log, then
   `git checkout -q fieldundo1`. Which cells are red, each with its
   panic line: the reviewers' cases (review CD's three, review CT's F1
   to F9) by name, and any cell red for another reason, which is a
   fault of the table and is said so.
2. **The table at the head.** What is red is one of two things: the
   table (a harness or a figure of yours) or the product. Say which
   for each, repair it as a commit of its own, and do not make a cell
   green by changing what it asserts on the saved file unless you can
   show the hand figure was wrong.
3. **The table on `main`.** A worktree for it:
   `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, detached at
   `main`'s head (it differs from `c7a7539c` only under `docs/`), yours
   to write in for this and for nothing else. Apply your
   `main-tests.diff` there, build, run the table, keep the log; then
   put the worktree back (`git status --short` empty there) and commit
   nothing in it. Its build is cold: give it the time once.
   From 1 to 3, the three counts of the message on `main` and on your
   head: the entry comes back; it does not and `main`'s does; neither
   build's does. And apart, the count of exits that never hold the
   text, where the branch differs from `main` by design.
4. **The take-outs** of the message's step 4, each alone, by test
   name: red on content, restored, green.
5. **The guard:** its two new tests and `tests::sources::` by name;
   then the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
6. **If it can start before 09:20:**
   `cargo test --release --offline -p solid -- dimensions::ask_ends:: visits:: edit_gate:: sketch_copies::`
   (129 tests before this round, about 23 minutes). If it cannot, say
   so; it goes with the long run.

## Hand back

`turn2.md` in your folder and your last message the same: times from
`date`; a finding of your own first, if the runs gave one; the red
cells at `ac506024` by name; what was red at the head and which kind
each was; the counts on `main` and on your head; the take-outs with
their panic lines; the guard's runs; every run with exit, passed,
failed, ignored and seconds, and how many times the app's binary was
built and run; what is left for the long run;
`git log --oneline c11e1b9d..HEAD`; `git status --short` of both
worktrees.

The rules of the message stand: no window, no demo, no process
listing; a take-out only when nothing is building; nothing pushed.
