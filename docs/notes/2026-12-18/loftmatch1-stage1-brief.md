# loftmatch1, stage 1: a measurement. The brief, 2026-12-18 (decision N-466)

You are an engineer on a Rust CAD application (`solid`, on Makepad). Read
the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**This stage changes no source.** It measures, and it ends with a table
and a recommendation. The ruling and the repair come after it.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, on a
  new branch `loftmatch1` that stands on `main`. It has a release build.
  A probe is a test file you put in and take out again, or a file in your
  folder; `git status --short` is empty when you finish; you commit
  nothing in this stage.
- Your folder (probes, logs, tables):
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/`.
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  There: `docs/DECISIONS.md` (N-465, N-466) and the review that found
  this, `docs/notes/2026-12-18/review-by-chamfersize1-report.md`: its
  finding F2 and its section (c).

## What was found

A Loft has two builds. The exact one is the kernel's
(`crates/engine/src/exact/recipe/loft.rs`, `prepare`): it joins the two
sections corner to corner. The approximate one is the engine's own mesh
(`crates/engine/src/sections.rs`, `loft`, through `matched_rings`): it
starts each ring where the ray from its area centroid along +u leaves it
(`start_right_of_centroid`) and joins the rings at equal fractions of
their perimeter (`perimeter_fractions`).

For a section that is turned against the other, those are two different
solids. The reviewer's case: a 30 mm square lofted to the same square
turned 20 degrees. Corner to corner the volume is
7500 x (2 + cos 20 degrees) = 22047.69 mm3. The approximate route's solid
is 22662.97 mm3: 615 mm3, 2.8 %, more. The bar then shows 23595.94 with a
doubt of 1272.94, and with a Chamfer the kernel refuses 23530.177 with a
doubt of 1255.646 where the part is 21988.145: the true figure is outside
the doubt that is shown. A person meets the approximate build when the
exact one has not answered yet, and for good when a later feature is
refused by the kernel and the whole part is built approximately.

## What to measure

1. **Replay the reviewer's case** by your own arithmetic and your own
   probe: the exact volume, the approximate route's solid (its mesh volume
   and the volume of the surface the mesh stands for), the shown value and
   the shown doubt (`crates/engine/src/digits.rs`), with and without the
   later Chamfer. Say where in the code each of the three figures comes
   from.
2. **How far it reaches.** A table of Lofts that have an exact body, each
   built both ways (find how the engine's tests force the approximate
   build; do not invent a new switch in the source): the exact volume, the
   approximate value, the doubt, whether the doubt holds the exact figure,
   and the largest distance between the two surfaces. Rows: a square to
   the same square turned by 0, 1, 5, 10, 20, 30, 44 and 45 degrees; the
   same with the second section off centre; a rectangle; sections of
   different size; a circle to a circle; a slot or another outline with
   arcs; three sections (`crates/engine/tests/loft_frames.rs` has an
   oblique, off-centre Loft on three planes); and the cells of
   `crates/model/tests/loft_grids.rs` that have an exact body, as far as
   they can be run both ways in reasonable time (say how many you ran and
   how you chose them). For each row a hand figure where one can be had
   in closed form, and say which rows have none.
3. **Where the doubt does not hold: why.** Is it only the turn (the start
   of the ring), or also the fractions of the perimeter (sections whose
   corners sit at different fractions), or the doubt's own arithmetic (the
   reviewer notes that the shown value adds 1093 mm3 to a mesh that is
   160 mm3 below its own surface)? Separate the three with rows that
   differ in one thing.
4. **What a person sees.** When the exact answer replaces the approximate
   one, does the picture move, and by how much (from the two meshes; no
   window is needed)? Does any saved figure, name or pick depend on the
   approximate solid (the names of a Loft's sides,
   `crates/model/tests/loftsides.rs`, `loftnames.rs`)?
5. **The ways out, measured, not built.** (A) The approximate Loft joins
   the rings as the exact one does wherever the exact recipe gives a
   joining: what does `prepare` know (its `sides`, its `turn`) that
   `matched_rings` could be given, for which outlines, and which outlines
   have no exact joining at all (they keep today's rule, since there is no
   exact solid to disagree with)? (B) The doubt is widened to hold the
   other solid: by how much on your rows, and what that does to the digits
   shown. (C) Anything better you see. For each: what it would change in
   the recorded table of volumes (`tools/gate/volumes.txt`, 39 parts: which
   of them are approximate Lofts today) and in the tracked parts.

## Rules of the road

- `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; every cargo command is
  offline and release. The machine is busy: a long run is not a hang, and
  no run gets a deadline. A run of more than a minute is one you can stop.
- No app window is needed. If you start one all the same: hidden
  (`MAKEPAD_HIDE_WINDOWS=1`), `--remote`, a file path, private
  `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's
  `quit`, never `kill` or `pkill`. **The `solid` binary has no `--help`:
  `solid --help`, a bare `solid` or an unknown flag opens a real window on
  the owner's screen.**
- No short bare words as commands (the shell has about 550 aliases): `git
  apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`, `/bin/mv`,
  `/bin/rm`, `/bin/mkdir`, `/usr/bin/grep`, `command cargo`.
- Nothing under `vendor/` is touched. Nothing is pushed or installed.

## Hand back

Your last message is the report (a write of `report.md` in your folder may
be refused; try it once, and keep the tables there). First lines: how far
the fault reaches, in one paragraph a person who has not read the code can
follow. Then the reviewer's case replayed; the table (its summary in the
message, the whole of it in your folder); the causes separated; what a
person sees; the ways out with what each would change; **what you did not
measure**; the runs; `git status --short` (empty). Times from `date`.
