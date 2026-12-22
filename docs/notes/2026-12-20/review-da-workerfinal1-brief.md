# Review DA: `workerfinal1`, a test does not pass on a body whose exact build failed (brief, 2026-12-20, decision N-656)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this code and you start without its author's context. You change nothing on the branch: what you take out to see a test fail you put back, and the tree is clean when you end.

Your first line is `Clean` or `Not clean`. A review is clean when it confirms no loss of work and no wrong part or number. A finding on an input that no command of the app can make is listed apart and does not make the read not clean (decision N-645).

## What you read

- Your working directory is a git worktree, detached at `c0f5acbe`, the head of the branch `workerfinal1`. **The change under review is `git diff 15d2d747 c0f5acbe`**: three commits, 16 files, 373 lines added and 102 removed. Five are the engine's sources (`crates/engine/src/approximation.rs`, `display_worker.rs`, `final_answers.rs`, `lib.rs`, `mesh_engine.rs`), four the engine's tests, seven the model's tests. Nothing under `app/` changes.
- Your folder, for scripts, logs and the report: the one named at the top of this prompt. In it, `notes/` holds what your tree's `docs/` is too old to have: `DECISIONS.md` (today's; read rows N-638, N-652, N-654 and N-656), `workerfinal1-brief.md` (what the engineer was asked), `workerfinal1-report-codex.md` with its four tables, `review-cy-exactload1-round2-report.md` and `review-cy-exactload1-workers.md` (the review whose three gaps this repairs), `app-source-guards.txt` and `common-rules.md`. Read `common-rules.md` first.
- The engineer's scratch folder and the earlier reviewer's fault, to read and copy from, not to write in: the two other folders named at the top of this prompt (the engineer's logs and diffs of every fault it injected; `panic_probe.diff`, a panic injected into the refinement).
- Read no file outside your worktree and these three folders.

## The fault and the law

A test builds a body and checks a figure, a name or an equality on it. If the body's exact build ended for a reason that is not geometry (it timed out, was stopped, panicked, its worker could not start), the test was reading a preview, and several tests passed on one. The law of this branch:

**A test that takes a body to check a figure, a name or an equality fails when that body's exact build ended for a reason that is not geometry.**

The engineer added `Mesh::exact_build_failure()`, which splits the reasons a body is not exact into seven that are not geometry (`TimedOut`, `Stuck`, `Watchdog`, `Panicked`, `WorkerStart`, `WorkerStopped`, `MeshOnly`) and nine that are, and made the three shared helpers (`final_body`, `final_mesh`, `LastAllowance::build`) ask it before any figure is read.

## Asked, in this order

1. **The split.** Is each reason on the right side? Find every place the engine makes an `Approximation::Explained(...)` or a `FinishDetail(...)`: can one of them carry a failure that is not geometry, and so pass the helpers? The report says an explanation with timeout wording passes as a geometric control; say whether any real one exists.
2. **What a person sees is unchanged.** Two reasons that were words in an `Explained` are now variants of their own. Find every place the app turns a reason into words (status bar, Properties, the tree's row) and show that each of the sixteen reasons gives the same words before (`15d2d747`) and after. The engineer could not run the app's tests. **You run them**: `mass_properties::` and every one of the 25 filters of `notes/app-source-guards.txt`, on the head, and name the count of each.
3. **The faults, replayed.** Each on the head (red) and on `15d2d747` (green, as review CY found): the panic of `panic_probe.diff`; a refinement thread that cannot start; `named_files`' old-loft test with its inner builds panicked; the two workers in the engine's `exact.rs`.
4. **The put-backs.** Each check the report names, taken out alone, red on its named test, restored, green.
5. **One step to the side.**
   - The new source guard `crates/engine/tests/display_starts.rs` counts the display workers the tests start. The report says it reads source text and cannot see through a macro. Add a start in a new test file that does not go through a helper: is the guard red? Hide one behind a small function of your own, and behind a `use ... as`: does the guard still see it?
   - The engineer's table `notes/workerfinal1-app.tsv` marks 28 of the app's tests "Possible" (they may pass on a preview). Take five of them from different files and settle each by an injected fault: does the test pass with the exact build failed? This is the next repair's list; say which are real.
   - `take_failure()` was left as it is, on the claim that recording a failed start there would raise a notice in the window and refuse the next job. Is the claim true in the code?
   - A reason that is not geometry reached through the model's `volumes` test in its writing mode: could a failed build be written into `tools/gate/volumes.txt`? Do not write that file; show it by reading and by a copy in your folder.
6. **The intermediate commit.** The report says the second commit names a helper that the third introduces. Does the second commit build alone? If not, say so; it is not a finding against the head.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. Before any run of the app's tests, the count: `n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi`, and a refusal is waited out, not worked around.

Not owed: the engine's, the model's and the app's whole crates, the demos. They run on another machine. No window is needed for this read. If you start the app at all: only with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path and a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; the `solid` binary has no `--help`, and `solid --help`, `solid` alone or any unknown flag opens a real window on the owner's screen; end it with the remote client's `quit`, never `kill` or `pkill`.

## The hand-back

`report.md` in your folder, and your last message the same text. First line `Clean` or `Not clean`. Then findings, most serious first, each with the steps, what happened, what it should be and whether an app command can make the input; then each of the six with what you ran; every take-out with its panic line; every run with its start from `date`, exit, counts and seconds; the probes you did not run; `git status --short`; and that nothing of yours is still running.
