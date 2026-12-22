# `workerfinal1`: a test does not pass on a body whose exact build failed (brief to an engineer, 2026-12-20, decision N-654)

You are an engineer on a Rust CAD application (`solid`, on Makepad). You work alone in your
own git worktree, on the branch `workerfinal1`, which stands on the trial `15d2d747`
(`main` with `exactload1` round 2). You commit on that branch and nowhere else. You merge
nothing in.

Read `notes/common-rules.md` in your folder first, then this brief whole, then the two
notes it is written from, both in `notes/`: `review-cy-exactload1-round2-report.md` (the
three findings) and `review-cy-exactload1-workers.md` (every start of a display worker in
the tests: 92 starts in 58 files, each classed).

## The fault

A test builds a body to check a figure, a name or that two bodies are equal. The exact
build fails for a reason that has nothing to do with the geometry, the body comes back as
its preview, and the test passes all the same. Three ways are shown, each the same on
`main`, each with a fault put in by hand:

1. **The worker's refinement thread cannot be started.** The worker answers the previews
   as final, marked `Explained("the exact worker could not start")`, and records no
   failure (`crates/engine/src/display_worker.rs`, about lines 353 to 374). A helper's
   `take_failure()` is then empty; `read_as_tag`, which checks volumes alone, passes on
   four previews.
2. **A panic inside the exact build.** `named_files`'s old-loft test compares bodies that
   are all `exact=false` with "an internal error stopped the exact build" and passes.
   `Mesh::exact_given_up()` covers a timeout, a stuck build and the watchdog, not
   `Approximation::Panicked`.
3. **A stopped worker.** Two of the engine's own tests in `crates/engine/tests/exact.rs`
   (the workers started at lines 647 and 699) pass with every refinement panicking: one
   checks the final flag alone, the other that two answers are the same allocation.

The reviewer's table says, for each of the 92 starts, whether a preview could make the
test pass. In most it cannot, because exactness is asserted further down. Where it says
"Yes" or "Possible" under `crates/engine/tests` and `crates/model/tests`, it can.

## The law

**A test that takes a body to check a figure, a name or an equality fails when that
body's exact build ended for a reason that is not geometry**: a worker that stopped or
never started, a panic, a timeout, a stuck build, the watchdog. A body that is
approximate for a reason of its geometry (too many triangles, a surface the kernel does
not make) stays allowed wherever the test means it.

## What is asked: thin first

1. **One question the engine answers.** Today the reasons that are not geometry are
   spread over `Approximation::TimedOut`, `Stuck`, `Watchdog`, `Panicked` and two
   `Explained(..)` texts the display worker writes ("the exact worker could not start",
   "The display refinement worker panicked"). Give `Mesh` one public method that says
   whether the exact build failed for such a reason, with its words, and make the
   worker's two cases a reason of their own and not `Explained`. **No word a person reads
   changes**: `approximation_reason()` answers what it answers today for every case, and
   nothing in `app/` is touched. List the engine's reasons from the enum and say for each
   which side it is on; the list is the class.
2. **The worker reports a failed start as it reports a stopped thread**: `take_failure()`
   answers after it, as after a panic. Say what the app does with that today
   (`app/src/replies.rs` about line 147 takes the failure before polling and shows a
   notice): if this changes what a person sees when the thread cannot start, stop there,
   do not change it, and report both behaviours. The helpers can then use the new method
   alone.
3. **The helpers reject it.** `crates/model/tests/support/tag_body.rs::final_body`,
   `crates/engine/tests/support/display.rs::final_mesh` and
   `crates/model/tests/support/last_allowance.rs::LastAllowance::build` fail, with the
   reason in the message, on a body whose exact build failed that way. `named_files.rs`
   uses the same check in place of `exact_given_up()`. The helper's comment that says
   there is no preview pass is made true (`build_within` makes one for a recipe without
   picks to resolve). The engine gives the tests its last allowance by a public name, so
   that the helper's `LAST` is not a second copy of `LAST_ALLOWANCE`.
4. **The sites where a preview can pass**, under `crates/engine/tests` and
   `crates/model/tests`: each "Yes" and "Possible" row of the table (`exact.rs` 647 and
   699, `lever_fillet.rs` through `lever_fillet/compatibility.rs`, `volumes.rs` in its write mode,
   `chamferend.rs`'s check at 287, and any other you find) is repaired by the same check
   or by the helper. A row you judge wrongly classed is said so, with the line.
5. **A table of faults, kept as a test.** For each reason on the "not geometry" side,
   times each helper: the fault made (the first reviewer's `panic_probe.diff` shows one
   way; a failed start and a panic inside the guarded exact call are the reviewer CY's
   `spawn2.diff` and its inner probe, in its folder), and the helper failing with that
   reason. Faults are made through a seam that a test can reach and a person cannot (an
   environment variable read only under `cfg(test)` or a test-only constructor), not by
   a patch applied by hand. If such a seam costs more than a few lines in the engine,
   say what it costs and do the three reasons that are cheap.
6. **A source test that holds the list of starts**: every file under
   `crates/engine/tests` and `crates/model/tests` that starts a `DisplayWorker`, with its
   class (takes its answer from a helper; asserts exactness itself; is a test about the
   worker). A new start that is not classed fails the test and is told what to do.
7. **The app's 64 starts are measured and not changed.** For each row the table marks
   "Possible" under `app/src`, one line: is a figure, a name or an equality of a body
   checked there, or only the state of the window? The list is your hand-back's; the
   repair, if one is needed, is another stage.
8. **Take each repair out**: the test that holds it is red, with its line; back in,
   green.

## Not yours

- Anything a person reads, any figure, the app's code and tests, `CHANGELOG.md`.
- The three programs' figures and the two rewrites of `exactload1`.
- Runs at background priority: your sandbox refuses `taskpolicy -b`.

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time)

- Yours: the engine's whole crate (about eight minutes); of the model's crate, every test
  file you touched and every file that uses a helper you touched (`builds_as_tag`,
  `follows_as_tag`, `read_as_tag`, `repeat_history`, `named_files`, `exact_profiles`,
  `round_part_dimensions`, and the files of step 4); `cargo test --release --offline -p
  solid --no-run`, to show that the app's tests still compile.
- Not yours: the model's whole crate (ninety minutes), any run of the app's test binary
  (you cannot count the runs on the machine), the demos. They run on another machine at
  your hand-back.
- The app's source guards read the test sources of the model and the engine, so a round
  that changes a file under `crates/model/tests` or `crates/engine/tests` owes them
  (decision N-460). You cannot run them. Say in the hand-back every such file you
  changed or added; the guards are run on your head by another hand before any merge.

## Other rules

- This shell has about 550 aliases: `patch` fetches from npm (use `git apply`), `grep` is
  another program (use `/usr/bin/grep`), `cc` is `cargo clean`. Use full paths for
  `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`, `/usr/bin/diff`.
- Never `git stash`, never `git add -A`; `git add <paths>` and commit those paths. The
  change to `crates/engine/src` comes as commits of its own, before the tests'.
- A wait is for something you can observe, never a sleep; no assertion on elapsed time.
- A test takes its temporary folder from `TempPlace`, never from `temp_dir()` or `/tmp`.
- No window, no web request, no install, no new crate.

## The hand-back

Write it to `report.md` in your folder; your last message is the same text.

- The engine's reasons and the side each is on; the new method and what changed in the
  worker; what the app does with a failed start before and after.
- The table of faults: reason × helper, red or not, with the line.
- Each site of step 4: what was there, what is there, its take-out.
- The app's list of step 7.
- Every run: the command, when it started (from `date`), its exit, passed / failed /
  ignored, seconds.
- What you did not run or could not decide.
- `git log --oneline 15d2d747..HEAD`, `git status --short`, and that nothing of yours is
  still running.
