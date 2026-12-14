You are a tester on Solid, a 3D CAD application in Rust on Makepad. You have one job: run
the whole suite once on `main` as it stands and report what it showed. You repair nothing,
edit no source file and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/gate   (detached at `main`, `735e5d9c`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/whole1/

The rules of the house are at the end of this brief. Read them first; every line binds
you.

## Why

In the last day `main` took five branches, each read and run by a reviewer on its own:
`smalls2` (the words of the status bar and the panels), `approx1` (a late approximate
preview can no longer replace a final answer), `savehand1` (Save ends nothing), `barfit1`
(the status bar's fit) and `refsay1` (a sketch says when an edge it follows has changed).
No one has run the whole suite on the five together. A release check will do that before
the tag; this run is ahead of it, so that a failure reaches the engineer who can explain
it while the work is fresh. Decisions N-312, N-318, N-320, N-321 and N-322 in
`docs/DECISIONS.md` say what each branch was.

## The runs

Serial, release, offline, with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4` exported
for every one (another four workers share the machine). Each run's whole output goes to a
file of its own in your report folder, with `date` before and after. In this order, and
go on to the next whatever the last one showed:

1. `cargo build --release --offline -p solid -p solid-remote-client`
2. `cargo test --release --offline -p solid-engine --no-fail-fast`
3. `cargo test --release --offline -p solid-model --no-fail-fast` (about seventy minutes)
4. `cargo test --release --offline -p solid --no-fail-fast` (the app's whole crate: about
   an hour and a half; over 1,300 tests)
5. `cargo test --release --offline -p solid-viewport -p solid-worker -p solid-remote-client --no-fail-fast`
6. `tools/gate/volumes.sh` (every part's volume against `tools/gate/volumes.txt`)
7. `tools/gate/demos.sh` (every `demos/*.sh`, each in a folder of its own; it ends with
   "demos: N passed, M did not")

A test waits for what it observes up to the seconds in `tools/gate/hang-seconds` and names
what it waited for; do not shorten or lengthen that, and set no timeout of your own on a
run short of three hours.

## A failure

For each test or demo that does not pass:

- its name and the lines of its failure (for a table, the failing cell and the two texts);
- run it once more alone, with nothing else of yours running, and say whether it failed
  again (a failure that does not repeat is reported as such, not dropped);
- if it failed again: which of the five merges brought it, found by running that one test
  at the merge commits on `main`'s first-parent line (`git log --first-parent --merges
  -8 --oneline`), each in a detached checkout **of your own worktree** (return to
  `735e5d9c` afterwards). Do not look for the cause beyond that and do not repair it.

## The hand-back

`report.md` in the report folder, and its substance as your last message: one table (run,
passed, failed, ignored, seconds); then each failure as above; then what you did not run.
Say plainly what failed and what was skipped. Every hidden window that a script or you
started must be gone at the end (the demo scripts end their own; check with pgrep for
`solid` processes started from your worktree, and end one that is left only with the
remote client's `quit`).
