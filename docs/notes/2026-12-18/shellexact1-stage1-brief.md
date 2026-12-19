# shellexact1, stage 1: a measurement, no source changed (brief to an agy engineer), 2026-12-18

You are an engineer on Solid, a 3D CAD application in Rust (a workspace of four
crates and a vendored geometry kernel). This stage is a **measurement**: you
change no source that is kept, and you hand back a report with figures. The
architect decides from it and reads every kernel change in person.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`, on the
  branch `shellexact1` (created from `main`; nothing is built there yet).
- Your report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/`.
  Write the report there as `report.md`, with any tables beside it as `.tsv`;
  your last message is the report's text.
- The rules at the end of this brief bind you. Read them before the first command.
- Read `AGENTS.md` and `docs/ARCHITECTURE.md` in the worktree.

## The finding to measure

A review found one exact body whose volume, as the kernel reports it, differs
from the figure by hand and from the sum over the kernel's own faces'
triangles, by more than the doubt the engine assumes for an exact body:

- the exact Shell of "the flat Loft at double size": the kernel gives
  **40096.7561378112 mm³** with an allowance of 1.3441e-9; the hand figure
  (outer less the inward-offset cross-sections, integrated) is
  **40096.757533628**; the window writes 40096.756, one and a half of its last
  digit low. The difference is said to be in the areas of the four inner wall
  faces.

Read, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bu-aboutdigits1-stage2-report.md`, line 82 and
  what leads to it;
- the reviewer's evidence beside it, `review-bu-evidence/` (`sizes.py`,
  `out-size.out` and the files that mention 40096): how the part is made and
  how the hand figure was summed;
- `docs/DECISIONS.md`, row N-419, its last sentences ("A kernel finding,
  queued as `shellexact1`").

The kernel's measure of a body: `vendor/csg_brep_model/src/query.rs`
(`volume_area`, line 66, which takes an `accuracy`) and what it calls under
`vendor/csg_brep`; the engine's use of it and the doubt it assumes are in
`crates/engine/src` (find where an exact body's volume and its allowance are
set).

## What to measure

1. **Reproduce it.** The part (its sections, wall and openings), built exact,
   by a probe of your own: the kernel's volume and area, the allowance the
   engine attaches, and the figure the window would write.
2. **Check the hand figure independently of the reviewer.** Is the inner wall
   of an exact Shell of this Loft the surface the reviewer's sum assumes? Sum
   it your own way (a second method), and sum the kernel's own faces at two
   tessellation finenesses to see what they converge to. State which figure is
   the body's, with the reasoning written out.
3. **Find where the difference arises.** Face by face: each face's kind of
   surface, its area and its share of the volume as the kernel integrates it,
   against your independent figure for that face. Then, for the faces that are
   off: how `volume_area` integrates that kind of face, what `accuracy` the
   engine asks, whether the kernel meets what it is asked, and what happens to
   the figure and to the CPU cost when a finer accuracy is asked (a table of
   accuracy by figure by cost in counted work or CPU time, never the clock).
4. **How far it reaches.** Which other exact bodies have faces of that kind:
   a Shell on other Lofts, at other sizes and walls (five or six cases of your
   making), and among the tracked parts of `tools/gate/volumes.txt`: for each,
   the kernel's volume against the sum over its own faces at a fine
   tessellation. A table as `.tsv`.
5. **What a repair would touch.** The functions that would change, by file
   and line, and the two honest options as you see them (the kernel integrates
   more finely; or the engine's allowance for such faces says what the kernel
   delivers). Do not make the change.

## How

- Probes are tests or small programs of your own in the worktree, run through
  the engine's or the kernel's own test crates. If you commit a probe, it is
  in a file of its own named for this measurement.
- **Do not edit anything under `vendor/`**, not even to try something: a
  private copy outside the worktree is the place for an experiment, and say so
  if you make one.
- Every figure comes from a command's own output or from a formula written in
  the report. A figure you could not obtain is reported as not obtained.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command.
Facade tests run by package (`cargo test --release --offline -p <package>`),
never with `--manifest-path`. Nothing starts the application in this task: do
not run the `solid` binary.

## The report (`report.md`, and your last message)

The five answers in order, each with its evidence (file and line, the probe,
the figures); the tables; what you did not measure and why;
`git status --short` and `git log --oneline main..shellexact1`. Times from
`date`.
