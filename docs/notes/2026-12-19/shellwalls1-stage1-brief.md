# shellwalls1, stage 1: a measurement. A Shell of a very large block can lose walls and be shown with no word (the brief, 2026-12-19, decisions N-536, N-539)

You are an engineer on a Rust CAD application (`solid`, on Makepad).
Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**This stage changes no source and commits nothing.** It ends with
tables and a report. I rule the repair on them.

**Your sandbox is on** (decisions N-531, N-532). You can build, run
tests and write in your worktree and your report folder. You cannot
start the app's window, run a demo script or list processes, and this
stage needs none of them: if a step seems to need one, leave it out and
list it. Do not try to get around the sandbox.

- Worktree (yours): `/Users/edwardtan/git/solid-new/.worktrees/new/shellW`,
  branch `shellwalls1`, at today's `main`.
- Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellwalls1/`.
  Probes are a private cargo package there that takes the worktree's
  crates by path, with its own target folder there.

## What was seen

A reviewer of another branch found it; `main` has it to the same
figures. The report: `docs/notes/2026-12-19/review-bu-aboutdigits1-report4.md`
in the main checkout (sections 1 and 2), eight of its parts in
`review-bu-aboutdigits1-read4-evidence/parts/` (named `.solid.unchecked`),
all 473 of its documents and its scripts in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/r4/`
(`parts/`, `combine.py`, `faces.txt`).

A Box of 100000000 x 60000000 mm, open at +X and at both Y ends, wall
0.06 mm. At height 120000000 the Shell is right. At 120000001 only one
wall is left: the body reads "about 430000000000000 mm3" where
(W D − (W − t)(D − 2t)) H = 1872000014735999.99 (I redid it), with no
failure and no word beyond "approximate: a dimension is outside the
exact size range". The same at wall 0.05999999. At 100 x 100 x 60 km
with a 0.05 mm wall all three outside sizes are right and one wall's
material is missing (1000000000000000 for 1299999999500000). 24 of the
reviewer's 473 documents, on both routes, across Save and reopen.

What lets it through: the result is closed and has positive material
less than the stock, so `crates/engine/src/shell.rs`, `check_volume`
(line 461) passes it. The Shell of a block or a prism with faces open
is built by `shellmesh1` (`block_cavity`, line 34; `prism`, 98;
`wall_layers`, 355; merged as `ce00f7dc`), which was meant to close
this class and did not.

## The tables

Every figure through the engine's door, as the app builds
(`MeshEngine::new()`, `for_command()`, and `mesh_only()` beside it),
against a hand figure whose arithmetic you state: for a block of W, H,
D with wall t and a set of open faces, the cavity is the inset block
run out through each open face, and volume, area and centre follow
from it. Per cell: built or failed with its sentence; exact or not;
the outside sizes; the written volume and area and their steps; the
count of faces; which walls and which inner partners are there
(by planes, as the reviewer's `faces.txt` does); verdict: right to a
step / off within its doubt / off outside its doubt / walls missing /
failed with a sentence.

1. **`stage1_replay.tsv`:** the eight named parts and the reviewer's
   24, on `main`.
2. **`stage1_class.tsv`, where it begins.** Blocks by decade of size
   (10 mm to 1000000000 mm, and the two sizes each side of where the
   exact route gives way), three shapes (a cube, 1 : 1.2 : 0.6, a slab
   1 : 1 : 0.01); walls 0.05, 0.06, 0.1, 1, a hundredth of the smallest
   side; open faces: each one, each pair, each three, the reviewer's
   sets; the height stepped by 1 mm across the reviewer's edge. And a
   straight prism with both ends open (a triangle, a hexagon, an L) at
   the same sizes. Say for each size which route builds it.
3. **The cause, shown by a probe:** which operation first loses a wall
   (the reviewer did not isolate it): the planes present after each
   step of `block_cavity` and `wall_layers` and after the platform's
   subtraction, for the first replay cell and its right neighbour at
   120000000; what in the numbers differs (a tolerance that scales
   with size, a coincident plane, a cancelled slab). Name the lines.
   If the loss is inside the platform's Boolean, say so and show its
   input and its output; the platform is not edited.
4. **`stage1_reach.tsv`, when a person meets it.** Every tracked part
   with a Shell that the triangle route builds (`git ls-files '*.solid'`;
   the count opened and how you tell the route): its sizes, its wall,
   its figure as written and by hand. The smallest block and the
   thickest wall at which any cell of table 2 is wrong.
5. **`stage1_options.tsv`, what each repair would move** (private
   changes, saved as diffs in your folder, none kept), over tables 1
   and 2, the tracked parts and the engine's existing Shell tests:
   (i) what was built is held to the construction's own arithmetic:
   for the block and the prism the cavity is known, so the built
   volume is compared with stock less cavity inside the figure's
   doubt, and a Shell that misses fails with a sentence;
   (ii) each kept wall and its inner partner are looked for among the
   built faces, and a Shell without one fails with a sentence;
   (iii) the block and the prism are written out directly, outer faces,
   inner faces and rims, with no subtraction to lose a wall;
   (iv) any narrower one you see.
   Per option: walls missing to right; walls missing to failed with a
   sentence; right to failed; right to off; right with changed digits;
   the cost in CPU time on an ordinary Shell (counts or CPU seconds,
   not elapsed time).

## Stop and report

- A Shell of ordinary size (every side under 100000 mm, wall 0.05 mm
  or more) is wrong in any cell: stop with that cell first.
- If the engine's code would have to change for a table: stop and say
  what you had.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo
command; release, offline; one heavy run at a time; every command in
the foreground. No test suite is owed in this stage.

## Hand back

`report.md` in your report folder and your last message the same text:
start and end from `date`; the tables with their counts; the cause
with its lines; the reach; the options with a recommendation and what
it leaves; every probe you did not run; `git status --short` of your
worktree (empty).
