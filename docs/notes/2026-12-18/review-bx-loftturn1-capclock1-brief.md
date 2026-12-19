# Review BX: two small branches of engine tests written by agy engineers, `loftturn1` and `capclock1` (brief to a reviewer of another kind), 2026-12-18

You are a reviewer on Solid, a 3D CAD application in Rust. You wrote none of
this code and you start without its authors' context. Both branches change
tests of the engine's crate only; neither changes production code. Read each,
run it, try to break it, and say for each whether it is clean.

- `loftturn1`, head `f74accf9`, in the worktree
  `/Users/edwardtan/git/solid-new/.worktrees/new/agyB` (one commit: a test
  added to `crates/engine/tests/loft_frames.rs`, +210 lines).
- `capclock1`, head `024854ea`, in the worktree
  `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (one commit: six
  files of tests, +58 −17).
- Your folder: the one named in the message that gave you this brief. Write
  your report there as `report.md`; your last message is the report's text.
- The rules at the end of this brief bind you. Read them before the first command.
- You may build and run in those two worktrees (their engineers are done, and
  both have a built `target/`). A take-out is an edit you make there and put
  back: **commit nothing, and leave `git status --short` empty in both.**

The briefs their engineers had and what they handed back, in the main checkout
(`/Users/edwardtan/git/solid-new`, read only):
`docs/notes/2026-12-18/loftturn1-brief.md`, `loftturn1-handback-agy.md`,
`capclock1-brief.md`, `capclock1-stop-handback-agy.md`, `capclock1-message2.md`,
`capclock1-handback-agy.md`, `capclock1-cpu-by-test.tsv`; decision N-444 in
`docs/DECISIONS.md`.

## `loftturn1`: what it is for, and what to check

An exact Loft between two rectangles with parallel sides is built in axes
along the first rectangle's sides and turned back
(`crates/engine/src/exact/recipe/loft.rs`: the `turn` of lines 39, 90 and 153,
the sign at line 136). An earlier review found that no test held **where**
such a body is or **which way it is turned**. The new test,
`oblique_off_centre_rectangles_hold_their_place_and_turn_on_every_plane`, is
24 cells: three planes, the second section above and below, each rectangle
drawn both ways; each asserts exact, the volume (12666.666667), the bounds and
the eight corners.

1. **The figures are by hand and right.** Work the corners, the bounds on each
   of the three planes and the volume yourself, from the rectangles as the
   test states them, and compare with the figures written in the test. Say if
   any figure in the test is computed by the code it tests.
2. **The take-out, again.** Flip the sign at `loft.rs:136`: the new test must
   fail on a bound or a corner (the engineer's failing line was
   `loft_frames.rs:334:21`), and
   `parallel_rectangles_need_not_follow_either_grid` must still pass, which is
   why the new test exists. Put the sign back.
3. **One step to the side.** Other faults the table should hold: the turn
   dropped altogether; the two axes exchanged; the sign wrong on one plane
   only (Xz, whose handedness differs), or only when the second section is
   below. For each: does a cell fail, and which. List what the table would not
   catch.
4. **No clock.** The test waits by `build_within(.., hang())` and asserts no
   elapsed time.

## `capclock1`: what it is for, and what to check

One engine test failed once in a whole run on a loaded machine: it asserted a
body exact straight from `MeshEngine::build`, which gives an exact build its
first allowance of CPU (5 s, `crates/engine/src/mesh_engine.rs:16`). The
engineer measured the CPU each of 120 tests spends in its largest exact build
and gave the ten over 1 s the final allowance (`build_within` with
`LAST_ALLOWANCE` inside the crate, with the gate's hang seconds in `tests/`).
Decision N-444 set that scope: tests at risk by measurement, no production
change, the 14 between 0.25 s and 1 s listed and left.

1. **Nothing but the wait changed.** Read the whole diff
   (`git diff main...capclock1`): no assertion weakened or removed, no
   expected figure changed, no production code. In `cap.rs` the change is
   inside the test module.
2. **The same bodies are asserted.** `build_within` and `build` must give the
   same answer where the first allowance is enough: for each of the ten, say
   whether the test still asserts on the same body by the same route (read
   `build_within`, `mesh_engine.rs:401`: a solid that needs pick resolution
   goes by `build_named`; say whether any of the ten changed route).
3. **The take-out.** With the first allowance made zero (an edit you put
   back), each of the ten fails without the repair and passes with it. Do at
   least three of the ten yourself, the `cap.rs` one among them, on `main`'s
   version of the test and on the branch's.
4. **The table.** Re-measure the CPU of three tests from
   `capclock1-cpu-by-test.tsv` your own way (one over 1 s, one between 0.25
   and 1, one under), and say whether the engineer's figures hold within a
   factor of two.
5. **One step to the side.** Is there a test outside the 120 measured that
   asserts an exact body from a first-allowance build and spends over 1 s (in
   `crates/model/tests` or the app, which the engineer did not measure)? A
   list by reading is enough; say what you did not run.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command;
offline; release. In each worktree, at the end, with everything put back:
`cargo test --release --offline -p solid-engine --no-fail-fast`. Nothing
starts the application in this review: **do not run the `solid` binary** (it
has no `--help`; `solid --help`, a bare `solid` or an unknown flag opens a
real window on the owner's screen).

## The report

Its first line, for each branch, is "Clean by N-101" or "Not clean", with the
class of what was found (a review is clean when it confirms no loss of work
and no wrong part or number; here: no test weakened, every figure right, each
take-out red). Then: what you checked and how; each take-out with the failing
line; your own arithmetic for `loftturn1`; findings, each with file and line;
faults of `main` listed apart from the branches'; every probe you did not run
and why; the runs as a table (command, exit, passed, failed, ignored,
seconds); `git status --short` of both worktrees (empty). Times from `date`.
