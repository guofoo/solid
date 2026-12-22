# `propswrap1` round 3: two reasons `main` gained are not in the settle table. The go-on to the engineer (agy, its own conversation), 2026-12-22 (decision N-680)

propswrap1: your round 2 is reviewed clean, and your own guard is red on the tree it merges into. A short round.

The node ran the whole suite on `main` with your change and two other branches in it. One test of yours failed:

```
mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table
app/src/mass_properties/settle.rs:452
engine approximation reasons missing from SETTLE_OUTCOMES:
Approximation::WorkerStart
Approximation::WorkerStopped
```

`main` gained those two after your branch was cut (the engine now tells an exact worker that could not start, and one that was stopped, from a geometric approximation: `crates/engine/src/approximation.rs`). The guard did what it is for.

## Your tree

Your worktree is now on a new branch, **`propswrap1b`**, clean: today's `main` with one other reviewed branch and your round 2's own change on top as one commit (your seven files: six as on your head `079fd486`, and `app/src/main.rs` with your lines on `main`'s later text). The two reasons are in its engine. Work and commit there.

## What is asked

1. **The two reasons in the table**, as rows made the way the table's other approximation rows are made: the engine's own words for each, whether Rebuild stands beside it (read it from the code that decides, do not guess), whether the size and mass notes hide. `WorkerStopped` carries a reason made where the worker is stopped: list every text it can carry, from the engine's sources, and give each a row or say why one stands for them.
2. **What each does to the panel**: rows taken at the least window and in a new one; whether a settle to it moves a field, and by how many rows. If one does, it joins your list of settles that still move a field; give the list again whole.
3. **The laws hold as before**: every row of the settle table and of the wrap table green, the count before and after.
4. **Take-out**: one of the two rows removed, the guard red with its line. Put it back: green.

Nothing else changes: no file but `app/src/mass_properties/settle.rs`, unless the two reasons show a fault in the layout, and then stop there and report it.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground. Before a run of the app's tests, count the runs of them on the machine (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`); with two there, wait for one to end.

- The app's `mass_properties::` module.
- Every filter of the guard list `notes/app-source-guards.txt`.

No window is needed for this round. If you start one: only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's `quit`, never `kill`; the `solid` binary has no `--help`, and with it, alone or with a flag it does not know it opens a window on the owner's screen. `patch` is an alias that fetches from the network in this shell: use `git apply`.

## The report

`report4.md` in the folder beside your prompt, and your last message the same text: the rows added with their texts, items 1 to 4, the take-out's panic line, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline -3`, `git status --short`, and that nothing of yours is still running.
