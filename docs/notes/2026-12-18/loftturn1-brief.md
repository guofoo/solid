# loftturn1: the Loft review's probe becomes a test that holds a turned body's place and the turn's sign (brief to an agy engineer), 2026-12-18

You are an engineer on Solid, a 3D CAD application in Rust (a workspace of four
crates and a vendored geometry kernel). This task adds one test to the engine's
crate. You work alone, in one git worktree, and hand back a report.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, on the
  branch `loftturn1` (created from `main`; nothing is built there yet). You
  edit files only there and commit on that branch.
- Your report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/loftturn1/`.
  Write the hand-back there as `report.md`; your last message is the same text.
- The rules at the end of this brief bind you. Read them before the first command.
- Read `AGENTS.md` in the worktree (the section "Done means").

## Why

A Loft between two rectangles whose sides are parallel is built exact by
expressing both in axes along the first rectangle's sides and turning the skin
back (`crates/engine/src/exact/recipe/loft.rs`, the `turn` of lines 39, 90 and
153 and the comment at line 180). A review of that work (review BQ) found the
bodies right and the tests with a gap: no test checks **where** an exact Loft
is or **which way it is turned** (a volume does not see a shift or a turn), and
in the tests' grid the first rectangle is never oblique, so nothing holds the
sign of the turn. The reviewer's own probe covered it. By the project's rule a
review's probe stays as a test.

Read, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-15/review-bq-loftflip1-report.md`, the lines about F3
  (12 and 122 to 125);
- the probe: `docs/notes/2026-12-15/review-bq-evidence/probes/review_bq_probe.rs`.

## The task

1. **The test.** An oblique, off-centre first rectangle (the reviewer's: sides
   along (4,3) and (−3,4), centre (30,5); the second the same scaled 1.5, 40 mm
   apart), on each of the three planes Xy, Xz and Yz, with the second section
   above and below, and drawn in both directions. Each cell asserts that the
   body is exact, its volume against the hand figure (12666.666667; write the
   hand sum in a comment), **its bounds on all three axes and the place of its
   corners against figures written out by hand**, not computed by the code
   under test. Put it where the engine's Loft tests are (find `loft_frames`).
2. **See it fail.** Flip the sign of the turn in `loft.rs` in an edit you do
   not commit: the new test must fail on content (a bound or a corner), and
   you report the failing line and what it printed. Then put the sign back.
   If the test passes with the sign flipped, the test is not done.
3. **Nothing else changes.** No production code. If the test as described
   fails on `main` as it is, that is a finding: stop and report it with the
   figures, and do not change the code to make it pass.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command.

- `cargo test --release --offline -p solid-engine --no-fail-fast` (the whole
  crate, at the end, with the sign as on `main`)

Nothing starts the application in this task: do not run the `solid` binary.

## Hand-back (`report.md`, and your last message)

The test's name and place; the hand figures and where each comes from; the
take-out (what you flipped, the failing line, what it printed); the runs as a
table (command, exit, passed, failed, ignored, seconds), each figure from the
command's own output; what you did not run; `git status --short` (empty) and
`git log --oneline main..loftturn1`. Times from `date`. A failure is reported
as a failure.
