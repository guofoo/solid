# capclock1: an engine test that asserts an exact body takes the engine's last allowance (brief to an agy engineer), 2026-12-18

You are an engineer on Solid, a 3D CAD application in Rust (a workspace of four
crates and a vendored geometry kernel). This is a small repair of the tests of
one crate. You work alone, in one git worktree, and hand back a report.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`, on the
  branch `capclock1` (created from `main`; its `target/` is already built).
  You edit files only there and commit on that branch.
- Your report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/capclock1/`.
  Write the hand-back there as `report.md`; your last message is the same text.
- The rules at the end of this brief bind you. Read them before the first command.
- Read `AGENTS.md` in the worktree (the sections "Done means" and "Checking the
  running app").

## The fault

`crates/engine/src/extrusion_end/cap.rs`, the test
`a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop`
(line 112) builds two bodies with `engine.build(..)` and asserts at line 149
`input.exact && wrong.exact`. It failed once in a whole run of the engine's
crate on a loaded machine (466 passed, 1 failed) and passed alone.

The engine gives an exact build a first allowance of CPU
(`FIRST_ALLOWANCE`, 5 s, `crates/engine/src/mesh_engine.rs:16`) and a last one
(`LAST_ALLOWANCE`, 120 s, line 19); `MeshEngine::build_within(solid, allowance)`
is at line 401. On a busy machine a build runs on slower cores and can pass its
first allowance. The project's rule (`AGENTS.md`): "A check that a body is
exact uses the display worker's final answer", and a test never depends on the
clock.

## The task

1. **Measure first, and make the fault certain.** In an edit you do not commit,
   make the first allowance nothing (`FIRST_ALLOWANCE` zero, or what has that
   effect) and run the engine's whole crate. List every test that fails. Sort
   the list: (A) tests that assert a body exact, or a figure only an exact body
   gives, straight from a first-allowance build: this is the class; (B) tests
   that are about the allowance itself and are right to change: listed, not
   touched. If a test fits neither, say so and stop at it.
2. **Repair the class.** Each test of (A) takes the engine's final answer
   (`build_within` with `LAST_ALLOWANCE`, or one helper in the engine's test
   code that does so and is used by all of them). No assertion is weakened, no
   expected figure changes, and **no code outside tests changes**. If
   production code seems to need a change, stop and report.
3. **Show it.** With your uncommitted zero allowance in place, every test of
   (A) failed before your repair and passes after it; give both runs' own
   summary lines. Then take the zero allowance out (`git diff` shows only your
   repair) and run the engine's whole crate.
4. **Say what holds the class from here.** If a few lines can hold it (the
   helper's name and a comment where `MeshEngine::new()` is used in tests),
   do that. Do not build machinery for it.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command.

- `cargo test --release --offline -p solid-engine --no-fail-fast` (the whole
  crate, before and after, as described above)

Nothing starts the application in this task: do not run the `solid` binary.

## Hand-back (`report.md`, and your last message)

The two lists (A) and (B) with file and line; what you changed, by file; the
runs as a table (command, exit, passed, failed, ignored, seconds), each figure
from the command's own output; what you did not run; `git status --short`
(empty) and `git log --oneline main..capclock1`. Times from `date`. A failure
is reported as a failure.
