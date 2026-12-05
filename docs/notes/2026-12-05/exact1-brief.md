# exact1: what a sketch hands the kernel, measured (a diagnosis, read-only)

To an engineer who wrote none of the sketch solver's adapter and none of the kernel's
repairs. You change no product file and commit nothing: this is a measurement, and the
architect decides from your tables. About an hour and a quarter.

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v015 ; first
  `git checkout --detach 93abbb51` (the kernel fillet branch's head: `main` with the kernel's second repair, whose merge is being checked) there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/exact1 (make
  it). The report goes there as `exact1-report.md`, probes in `probes/`.

## Why

The kernel's engineer swept the designer's lever (a web whose ends are two circles
joined by their tangents, a round boss on the large end as wide as it, their union, a
3 mm fillet at the boss's foot) with the boss moved off the web end's centre by decades
(/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/kernel2-work/sweep.txt , 64 rows;
the reading of it is the end of `kernel2-handback-2.md` beside this brief):

- off by 1e-11 mm or less in any direction, the fillet builds to its hand volume;
- off by 1e-10 to 1e-6 mm across the web, or by 1e-9 to 1e-6 towards the small end,
  it is refused, sometimes as a raw "upstream status 1007";
- **the union's own volume moves by 8e-4 mm3 for an offset of 1e-10 mm** (35942.867602
  to 35942.868431): a third decimal, which the window writes.

The sketch solver stops within 0.000001 mm (`crates/engine/src/sketch/solver/accuracy.rs`,
`crate::SMALLEST_LENGTH`; the solver itself is the platform's `makepad_csg_cad::constrain`,
which is read-only; ours is the adapter in `crates/engine/src/sketch/solver.rs` and
`solver/`). The designer's lever, as the app builds it, has the boss 8e-11 mm off,
along the web, where it happens to build. And the engine's lever with a boss of radius
16.5 reads 32847.968 mm3 where the hand figure is 32,847.973 and the same kernel builds
the same lever from code to 1.5e-4: not explained.

So the question is what a sketch really hands the kernel, how far that is from what
its relations and typed sizes say, and what it would cost to make it exact.

## What to measure (each answer is a table or a number, with how it was got)

1. **The lever's sketches against their ideal.** The files:
   `docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid` (the designer's) and
   the reviewer's ten at
   /private/tmp/claude-501/s/283008210176/scratchpad/reviewU/kernel/boss-r*.solid .
   For each sketch in them: every stored coordinate and every size beside the value
   its relations and typed sizes give in closed form (work the closed form yourself;
   say how), the difference to the last digit. Where does the 8e-11 between the boss's
   axis and the web end's centre come from: which relation ties them (or do two
   sketches each tie theirs to something else), which solve leaves it, the residual
   at the stop, the iterations it took, and the tolerance it was given.
2. **The 5.4e-3 at radius 16.5.** The body the engine hands the kernel beside the body
   the kernel's table builds from code (`vendor/csg_brep_model/tests/kernel_tangent_end.rs`,
   `lever`): the outline's points, the depths, the boss's centre and radius, the order
   of the operations, the edges given to the fillet. Which input differs, by how much,
   and does that difference account for 5.4e-3 (the union's volume before the fillet,
   the volume after, each beside its hand figure)? Is the number the window writes the
   kernel's own volume of the body it was given (then the body is off) or something
   the engine works out (then the measure is off)?
3. **How far off the stored sketches are, everywhere.** For every tracked `.solid`
   (`tools/gate/parts`, `samples`, `crates/model/tests/fixtures`,
   `docs/notes/*/by-hand-*/parts`; say how many sketches): the largest residual of the
   stored pose, by kind of relation and for typed sizes (a typed 18 stored as what?),
   as a distribution by decades from 1e-16 to 1e-6. Which sketches are worst, and
   through which relation.
4. **What the solver can reach.** In a private copy, solve on from each stored pose
   with the tolerance taken down by decades to the floor (the platform's option; do
   not edit the platform): does it converge, in how many more iterations, to what
   residual, how far does each coordinate move (the largest move, by decades), and
   does anything get worse (a sketch that no longer converges, a different branch of a
   solution, a pose that jumps)? CPU time before and after, summed over the corpus.
5. **What could be exact by construction.** Which relations and sizes the adapter
   hands the solver as equations to be iterated that are plain equalities: two points
   at one place (Coincident, a shared end), a point at the origin or on a fixed
   reference, Concentric, Horizontal and Vertical between two points, Equal, a typed
   radius, diameter or distance along an axis. For each: could the adapter give the
   solver one unknown instead of two, or the typed number itself, without touching the
   platform; and after a solve, is anything that the relations say is equal stored as
   two different numbers today (count them over the corpus)?
6. **What exactness would move.** With 4's tightest converged pose put in place of
   the stored one (a private copy): the lever's ten files (which fillets build, each
   volume beside its hand figure); the 39 lines of `tools/gate/volumes.txt` (how many
   change in a written digit, each beside its hand figure if the table gives one);
   how many tracked files change their bytes on open and save, and in which digits;
   how many tests and demo scripts would need a new expectation (run the model's and
   the engine's tests and `tools/gate/demos.sh` once on the copy and count; do not fix
   anything).

## What to hand back

The report, then at most 300 words: the cause of the 8e-11; the cause of the 5.4e-3 or
"not found" with what was ruled out; the distribution of 3 in one line; what 4 reaches
and what it costs; the count of 5; the table of 6 in three lines; and your
recommendation among (a) solve on to the floor in the adapter, (b) equalities by
construction, (c) both, (d) neither, each with what it would move in saved files, in
the volumes table and in the demos. Every probe you did not run, and why.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; experiments in
private copies under your scratch folder (`git archive` of your head, its own target).
`../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network requests, no
installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared by five
workers. By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1
SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of yours>
./target/release/solid --remote <a COPY of a file, in your scratch folder> > app.log
2>&1 &`, always with a file path, and stopped with `solid-remote N quit` (confirm with
pgrep that it has gone); never kill or pkill; never touch a `solid` process you did not
start. Never press Open, Import STEP, Save As, Export STL or Export STEP in a window,
and never Save a document with no path. A check that a body is exact uses the display
worker's final answer. Times from `date`. Wait for your own runs to end. Honest
reporting: a probe not run is listed as not run.
