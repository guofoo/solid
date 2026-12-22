# Review CV: exactload1 (tests that failed only on a busy machine), 2026-12-20 (decision N-634)

You are a reviewer who wrote none of this. You start without its
author's context, on purpose. Read the code before the engineer's
report.

## What the branch is

Three of the model's test programs went red only when the machine
was busy: a busy machine runs a build on its efficiency cores, where
an exact build that takes 3 s of CPU on a fast core takes 8 to 11 and
passes the engine's first allowance of 5 s; the test then saw "the
exact build timed out". The project's rule (`AGENTS.md`, "Checking
the running app"): *a check that a body is exact uses the display
worker's final answer.*

`exactload1` (`c44435c2`, `c239a249` on `e8fd753f`) changes four
files, all under `crates/model/tests/`, and no product code:

- `support/display_final.rs` (new, 94 lines): a helper that asks the
  display worker for a body and waits for its final answer;
- `exact_profiles.rs`, `round_part_dimensions.rs`, `named_files.rs`:
  use it where they called the engine's first build.

The engineer's report:
`docs/notes/2026-12-20/exactload1-report-agy.md`, its tables and
scripts in `docs/notes/2026-12-20/exactload1-evidence/` (shared
checkout, `/Users/edwardtan/git/solid-new/`).

## Where

- the trial: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewR`
  at `817ef225` (`main` `1e79d1a1` with `exactload1`; no conflict;
  four files differ from `main`);
- `main`: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm`
  at `1e79d1a1`.

Both need a build of the model's tests.

## The read

1. **No test says less than it did.** For each changed test: every
   expected figure is the same number as on `main`; exactness is
   still asserted, on the final answer; nothing that was asserted is
   gone. `named_files.rs` lost a loop that built twice
   (`for _ in 0..2`): what did the second pass hold, and is it still
   held? Is there a test in these files that *meant* the first
   answer (how quickly, or what a person sees first) and now no
   longer checks it?
2. **The helper.** It may wait only on something it can observe, up
   to the seconds in `tools/gate/hang-seconds`, and must name what
   it waited for if that runs out; no sleep as a wait, no shorter
   deadline, no assertion on elapsed time. Read `take_failure`,
   `poll_retry` and the revisions: can a failure be swallowed; can
   an answer for an earlier body be taken for a later one; what
   happens when two bodies are asked in turn and in a batch?
3. **It still fails when it should.** Each alone, restored after
   each, with the panic line: a wrong expected figure in each of the
   three files; a body that is truly approximate asked through the
   helper (it must not be reported exact); a body whose build is
   refused (the reason must reach the panic, and the test must not
   wait out the whole hang time to say so).
4. **The fault put back.** Each of the three files alone set back to
   `main`'s, run at background priority
   (`taskpolicy -b cargo test …`, which puts the run on the
   efficiency cores): red as the engineer shows, then restored and
   green. And the three programs on the trial five times each at
   background priority: all green?
5. **One step to the side.** The engineer's table
   (`exactload1-evidence/table.tsv`) has 740 rows over 69 programs
   with five red. Which tests that still use the first build are
   nearest the 5 s line at background priority? List the ten
   nearest with their CPU. They are not this branch's to repair; I
   want to know what goes red next.
6. Anything else you find.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground; every run
inside a CPU limit (`( ulimit -t 3600; … )`).

- The three programs
  (`cargo test --release --offline -p solid-model --test exact_profiles --test round_part_dimensions --test named_files`),
  plainly and at background priority.
- The seven guards on the trial, which the engineer was told not to
  run
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. Three engineers are in the app's tests today.
- Not the model's whole crate: the engineer ran it (969 passed, 4
  ignored) and the batch's run repeats it on another machine.

No window is needed and none is opened. (`solid` has no `--help`:
`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen.) Never `kill` or `pkill`. The shell has about
550 aliases (`patch` fetches from the network, `cc` is `cargo clean`,
`grep` is another program): use `git apply`, `/usr/bin/grep`,
`/bin/cp`, `/bin/rm`. Temporary files in your scratch folder
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cv/`,
never `/tmp`. Nothing is committed, pushed, installed or fetched;
both worktrees clean at the end. Do not start other agents.

## Hand back

Your last message is the report and its only copy. First line
"Clean" or "Not clean" (a review is clean when it confirms no loss of
work and no wrong part or number; for a change to tests: no test
that says less, and none that can pass when it should fail). Then
findings, most serious first; what held; the take-outs with their
panic lines; the ten nearest the line; every run with exit, passed,
failed, ignored, seconds, and for the app's the count you read;
every probe you did not run; `git status --short` of both worktrees.
