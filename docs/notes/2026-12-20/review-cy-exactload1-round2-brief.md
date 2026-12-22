# Review CY: `exactload1` round 2, exact bodies asked with the last allowance (brief, 2026-12-20, decision N-652)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this
code and you start without its author's context. You commit nothing: what you take out to
see a test fail you put back, and the tree is clean when you end.

Your first line is `Clean` or `Not clean`. A review is clean when it confirms no loss of
work and no wrong part or number; for a change to tests alone, as this one is, that means
no test that can pass when it should fail, and nothing that `main` asserts gone.

## What you read

- Your working directory is a git worktree, detached at the trial `15d2d747`: `main`
  (`7055b9e4`) with the branch `exactload1` (`09f6ef44`) merged in. **The change under
  review is `git diff 7055b9e4 15d2d747`**: six test files, 81 lines in and 41 out.
  `main`'s own file is `git show 7055b9e4:<path>`.
- Your folder, for scripts, logs and the report: the folder this prompt names as yours.
  In it, `notes/` holds `DECISIONS.md` (read row N-638), the first review's report
  (`review-cv-exactload1-report.md`), round 2's brief and its report
  (`exactload1-round2-brief.md`, `exactload1-round2-report-opus.md`) and `common-rules.md`.
  Read `common-rules.md` first.
- To read and copy from, not to write in: the first reviewer's folder
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cv/` (its injected fault
  `panic_probe.diff`, its probes and logs) and the engineer's
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/exactload1-r2/`.

## The fault and the rule (decision N-638)

A busy machine runs builds on its efficiency cores. An exact build of 3 s of CPU then
takes 8 to 11 s and passes the first allowance (5 s) that `Engine::build` gives, the body
comes back approximate with "the exact build timed out", and a test that asserts an exact
figure fails. The rule: **a check that a body is exact asks with the last allowance,
`MeshEngine::build_within` with 120 s of CPU. The display worker's final answer is for a
test about the display worker, and a helper that takes it asks `take_failure()` after its
loop**, because a stopped worker answers the waiting body with its preview.

## What round 2 says it did

- `crates/model/tests/support/last_allowance.rs`: `LastAllowance(MeshEngine)` whose
  `build` is `build_within(solid, 120 s)`. No worker, no thread.
- `exact_profiles.rs`, `named_files.rs`, `round_part_dimensions.rs`: `main`'s shape with
  `MeshEngine` replaced by `LastAllowance`; no figure and no assertion differs from `main`.
  In `named_files.rs` the loop that rebuilt up to twice on a timeout is one build and
  `assert!(mesh.exact_given_up().is_none(), …)`.
- The two older helpers, `crates/model/tests/support/tag_body.rs::final_body` and
  `crates/engine/tests/support/display.rs::final_mesh`, take their answer with `break` and
  ask `take_failure()` after the loop.
- Its own findings: the first review's CPU comparison set a red run against a green one;
  `round_part_dimensions.rs` set back to `main`'s did not go red in six runs at background
  priority; and by search alone, seven more of the model's tests poll before they ask
  `take_failure()` and a dozen test files start a `DisplayWorker` and never ask.

## What to do

1. **Read the diff.** Every expected figure and every assertion is `main`'s, and nothing
   asserted is gone. For `named_files.rs` say exactly what `main` held and what the branch
   holds: a body that timed out, a body approximate for a reason given in words, a build
   that is refused. One probe for each if it is cheap (an allowance of a millisecond makes
   a timeout).
2. **Replay the injected fault.** `git apply` the first reviewer's `panic_probe.diff`, run
   with `CV_REFINE_PANIC=1`: every user of `final_body` (`builds_as_tag`, `follows_as_tag`,
   `read_as_tag`) and of `final_mesh` (the model's `repeat_history`, the engine's `exact`
   and `shell_round`) fails at the helper, with its line. The three programs do not go
   through the worker any more: say what they do with the fault in. `git apply -R`, tree
   clean.
3. **Take each repair out.**
   - Each helper's `take_failure()` after the loop out, the fault in: which tests pass on
     a preview. Back in: red.
   - `exact_profiles.rs` set to `main`'s, at background priority (`taskpolicy -b <the
     command>`; if that is refused, say so and do not try another way): red on "timed
     out". Restored: green.
   - `round_part_dimensions.rs` set to `main`'s, six runs at background priority. The
     first reviewer saw four pass and two fail, the engineer six pass. Say what you get,
     with the five-minute load before each run. If it has no red of its own, say that it
     is a rewrite and not a repair, as `named_files.rs` is.
4. **One step to the side**, by name. Run each or list it as not run:
   - `final_body` returns early from inside its loop on `ok_or("no body in the answer")?`:
     can a stopped worker's last answer be empty, so that an `Err` comes back and the
     failure is never asked?
   - **The wider class, by your own search.** Every test file under `crates/engine/tests`,
     `crates/model/tests` and `app/src` that starts a `DisplayWorker`: file, line, whether
     it asks `take_failure()` and where (before the poll, only on an empty poll, after the
     loop, never), and whether a stopped worker's preview could make it pass (does it
     assert exactness, or compare two answers that would both be previews?). Compare your
     list with the engineer's and name every difference. Do not repair any: the list
     defines a follow-up.
   - **The branch's own class.** Tests that assert an exact body after a build with the
     first allowance (`MeshEngine::new().build`, `Engine::build`). The engineer ran ten
     "nearest the line" five times each at background priority, all green. Take a sample
     of your own: ten that are not among the engineer's ten, chosen by the size of what
     they build, three runs each at background priority.
   - `LAST` in the new helper repeats the engine's `LAST_ALLOWANCE`, which is
     `pub(crate)`: if the engine's changes, the helper's does not. A remark, with what you
     would do.
5. **The engineer's first finding** (the CPU comparison): right or wrong, from its logs.
   It decides nothing about the merge.
6. **Runs** (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time):
   the three programs plainly and once at background priority; the users of the two
   helpers. Not yours: the model's whole crate (85 minutes; the engineer ran it, 969
   passed, and it runs again on another machine), the engine's whole crate, any test of
   the app, the demos.

## Rules

- No window: the app is not started at all. The `solid` binary has no `--help`; `solid`
  alone or with any flag it does not know opens a real window on the owner's screen.
- No run of the app's test binary by any filter: you cannot count the runs already on the
  machine.
- A step that is refused is reported and not tried another way.
- A wait is for something you can observe, never a sleep; no assertion on elapsed time.
- This shell has about 550 aliases: `patch` fetches from npm (use `git apply`), `grep` is
  another program (use `/usr/bin/grep`), `cc` is `cargo clean`. Use full paths for
  `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`, `/usr/bin/diff`.
- Never `git stash`, never `git add -A`, no commit, no web request, no install.

## The report

Write it to `report.md` in your folder; your last message is the same text.

- The first line, then the findings, most serious first.
- The take-outs in a table: what was taken out, the test, red or not, its line.
- The wider class as a table (file, line, where the failure is asked, can it pass on a
  preview).
- Your ten and their runs.
- Every run: the command, when it started (from `date`), its exit, passed / failed /
  ignored, seconds.
- Every probe you did not run.
- `git status --short`, and that nothing of yours is still running.
