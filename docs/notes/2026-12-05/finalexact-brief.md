# finalexact: a test that asks "is this body exact" takes the final answer

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Three small pieces of test hygiene, three commits, on a branch of
your own; a reviewer of the other kind reads them before they merge. Read
/Users/edwardtan/git/solid-new/AGENTS.md first, the section "Checking the running app"
most of all.

## Piece 1: the model's and the app's tests of exactness

**The fault.** A reviewer ran `crates/model/tests/exact_profiles.rs` on `main` on a busy
machine: 7 passed, 2 failed, one with "v1: about 191560.50124882013" and the reason
"the exact build timed out". The same body, awaited through the display worker's final
answer, is 191555.39784581415 mm3, exact. The test calls `MeshEngine::build`, which
gives the answer of the FIRST allowance (`FIRST_ALLOWANCE`, five seconds of CPU,
`crates/engine/src/mesh_engine.rs`). On a machine shared by five workers a build runs
on the efficiency cores and five seconds of their CPU is not enough. The project's rule
already says it: "A check that a body is exact uses the display worker's final answer."
Its report: section 6 of
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-t-replay.md .

**The class.** It is not two tests. `.exact` is read in 45 files of the model's tests
(145 places) and in the app's tests (58 assertions); the model's tests call
`build(` on an engine 339 times. Every one that asserts exactness, or a volume to more
digits than an approximate body has, on a first answer can fail the same way, and each
such failure costs the architect's merged-tree check an hour.

**The ruling.** In a test, the question "is this body exact, and what is its volume"
is answered by the final answer, by construction and not by remembering:
- A test gets its engine from one function in the tests' support (`crates/model/tests/
  support/`, and its like for the engine's and the app's tests), whose `build` gives
  the final answer: the answer the display worker would end on. Look at
  `MeshEngine::build_within`, the `first_allowance` field and
  `crates/model/tests/exact_time.rs` (which already waits for the worker's final
  answer) before you choose how; the smallest honest way is preferred, and it must be
  the answer the product ends on, not a third path of its own.
- A test whose subject IS the first answer (that a slow build says "timed out" and why;
  the allowances themselves) asks for it by a second, named function, and those tests
  are listed in the hand-back.
- A guard test in each crate's tests (as `tests::temp_places` guards the temporary
  folders) fails if a test file makes an engine any other way.
- No test checks less than it did: an assertion of `exact` stays an assertion of
  `exact`, a volume keeps its digits. Speed is in CPU time or counts, never elapsed
  time (N-078); nothing waits on the clock.

**Done means.** With the first allowance set to nothing in a private copy (so that
every first answer is approximate), the suite fails only in the listed first-answer
tests: the count before and after your change, in the hand-back. The whole of the
model's, the engine's and the app's tests pass, run once WHILE another heavy job runs
(start `tools/gate/volumes.sh` beside them), with the CPU time of the model's tests
before and after (it may rise; say by how much).

## Piece 2: the viewport guard (ten minutes, owed from review V of `viewsplit`)

`crates/viewport/src/view.rs` holds `macro_rules! viewport_semantics`, invoked in
`crates/viewport/src/view/events.rs`: a construct added only because the app's source
guard `app/src/tests/seam.rs` names `view.rs` as the one file allowed to hold
`fn semantics`. Point the guard's `OTHER_FIELDS` at `view/events.rs`, put
`fn semantics` back as a plain function there, remove the macro. The guard must still
fail when the field is reached from anywhere else: show it failing once in the
hand-back.

## Piece 3: a demo that has quit cleanly has passed its quit

**The fault.** `demos/v0.30.sh` failed once for an engineer on a busy machine and
passed three more times for the reviewer: `window.rc('quit')` (line 103) raised because
`solid-remote N quit` returned 2, while the app's log says "[makepad-remote] remote
quit ... the app quit": the reply was lost as the app exited, and the app exited with
status 0. Section F6 of
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-replay.md . The platform
(`../mp/makepad`) is read-only, so the reply's order is not ours to change.

**The class.** 32 of the demo scripts and three files under `demos/lib/` each quit
the app with their own lines. A failed demo takes a merge off `main` and costs a
release check its hour.

**The ruling.** Quitting is judged by the fact: the process has gone and its status is
0, within `tools/gate/hang-seconds`. The client's own status for `quit` is not the
verdict (a reply lost to the exit is not a failure; an app that does not exit, or
exits with another status, is). One function for the shell scripts and one for the
Python ones (`demos/lib/`), every script uses it, and a guard (in `tools/gate/demos.sh`
or a test) fails if a script quits any other way. No demo checks less than it did:
each still fails if the app is left running or exits badly, shown in the hand-back by
one script run against an app that ignores quit and one that exits 1 (a stub is
enough).

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/<WORKTREE> , on
  a new branch `finalexact` cut from `main`. Commit there. Never edit the shared
  checkout /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/finalexact
- Other engineers are at work in the sketch's Trim (`crates/model/src/document/sketch/`,
  `crates/model/tests/trim_meetings/`, `opens_as_main.rs`), repeated Holes, the measure
  of a body (`crates/engine/src/digits.rs`, `exact/measure.rs`), the lever's fillet
  (`crates/engine/src/exact/`, `crates/model/tests/lever_fillet*`) and the kernel
  (`vendor/`). Your change to a test file is its engine's constructor and nothing
  else, so that it merges with theirs; say in the hand-back which files you touched.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch.
- No product behaviour changes: what a window does with a first answer and a final
  answer is as it was. If the engine needs a new constructor for tests, it changes
  nothing a designer can see.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared by five workers.
- You do not need to start the app by hand for this piece. The tests start it their
  own way, and that is allowed. Never use kill or pkill; never touch a `solid` process
  you did not start.
- A test takes its temporary folder from `TempPlace`.
- Changelog: one line under the existing heading `## v0.34.1: repairs only`, before its
  one list of known problems. Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`), then the model's, the engine's and the
  app's whole test crates, `tools/gate/volumes.sh` and `tools/gate/demos.sh` on every
  demo, once.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

About two and a half hours. If the final answer cannot be had in the tests without changing what
the engine does for the window, hand back "No" at one hour with what stands in the way.

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the two commits; how a test now gets its engine and what its `build`
answers; the first-answer tests, listed; the guard, and it failing; the count of
failures with the first allowance at nothing, before and after; the CPU time of the
model's tests before and after; piece 2 in two lines; piece 3: the two functions, the
guard, the two stub runs; the files touched; tests, volumes
and demos run; what is left.
