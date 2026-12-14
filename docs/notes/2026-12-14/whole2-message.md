# whole2: the whole suite on `main` once more (to the tester of `whole1`), 2026-12-14

The same job as before, on `main` as it now stands. You repair nothing, edit no source
file and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/gate   (now detached at `main`, `b37324f5`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/whole1/   (new files named `w2-*`; the report is `report2.md`)

## Why

Since your run at `735e5d9c`, `main` took five more branches, each read and run by a
reviewer on its own, and no one has run the whole suite on the five together:

- `areawait1` (the editor refuses to work while the part's edges are being checked; N-326),
- `chamferend1` (a Chamfer whose edge ends at a curved wall is shown as the exact body;
  two lines under `vendor/csg_brep_model`; N-328),
- `relzero1` (Release Reference and Replace Reference keep the size that is shown; the
  model, the engine and the app; N-331),
- `barfit2` and `barfit3` (the readout's place on the status bar in a sketch; the app
  only; N-333, N-335).

A release check will run before the tag; this run is ahead of it, so that a failure
reaches the engineer who can explain it while the work is fresh.

## The runs

As before: serial, release, offline, `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`
exported for every one (four other workers share the machine), each run's whole output
in a file of its own with `date` before and after, in this order, going on to the next
whatever the last one showed:

1. `cargo build --release --offline -p solid -p solid-remote-client`
2. `cargo test --release --offline -p solid-engine --no-fail-fast`
3. `cargo test --release --offline -p solid-model --no-fail-fast`
4. `cargo test --release --offline -p solid --no-fail-fast`
5. `cargo test --release --offline -p solid-viewport -p solid-worker -p solid-remote-client --no-fail-fast`
6. `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` (the facade's
   crate, by package: `chamferend1` changed it; about forty minutes)
7. `tools/gate/volumes.sh`
8. `tools/gate/demos.sh`

No timeout of your own on a run short of three hours; a test's own wait is the seconds
in `tools/gate/hang-seconds` and is not changed.

## A failure

As before: its name and the lines of its failure; run once more alone and say whether it
failed again; if it did, which merge brought it, by running that one test at the merge
commits on `main`'s first-parent line (`git log --first-parent --merges -8 --oneline`),
each in a detached checkout of your own worktree, returning to `b37324f5` afterwards. No
search for the cause beyond that and no repair.

## The hand-back

`report2.md` and its substance as your last message: one table (run, passed, failed,
ignored, seconds) beside your first run's counts, so that a count that moved is seen;
each failure as above; what you did not run. Every hidden window gone at the end (pgrep
for `target/release/solid` under your worktree; never `kill` or `pkill`: a window is
ended with the remote client's `quit`), the tree clean, nothing of yours running. The
house rules you were given bind you as before.
