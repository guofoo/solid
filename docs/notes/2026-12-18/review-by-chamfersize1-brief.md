# Review BY of chamfersize1 stage 2 (`e890483b`): the brief, 2026-12-18

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The author
was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- The branch: `chamfersize1` at `e890483b`, four commits on `df78d684`:
  `6b11972e` (the facade: `vendor/csg_brep_model/src/ops.rs`, `tess.rs`),
  `f097d509` (the facade's tests, `vendor/csg_brep_model/tests/chamfer_size.rs`),
  `82b5e884` (the engine's tests, `crates/engine/tests/chamfer_size.rs`),
  `e890483b` (`CHANGELOG.md`). Nothing under `vendor/csg_brep`, the engine's
  sources, the model or the app changes.
- The worktree for the read: `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
  (the author is done; it has a release build). You change no source there:
  a probe is a file in your folder or a test put in and taken out again;
  `git status --short` is empty when you finish; you commit nothing.
- Your folder (probes, logs, tables):
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-by/`.
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  There: `docs/DECISIONS.md` (N-412, N-445, N-456), the author's hand-back
  `docs/notes/2026-12-18/chamfersize1-stage2-report-agy.md` and its tables
  in `chamfersize1-stage2-evidence/`.

## What was ruled

- **N-412**: a Chamfer's Size is the distance from the edge along each
  adjacent face.
- **N-445** (measured): the exact Chamfer blended with a ball of radius
  Size, so its rails stood at Size / tan(a/2) from the edge and agreed with
  N-412 only at a right angle. Stage 2 is the facade alone: where the
  edge's angle is constant the radius is Size · tan(a/2); an edge whose
  angle varies is refused by the exact route and built approximately.
- **N-456**: the hand-back and the architect's own reading of `6b11972e`,
  with three things passed to you (below).

## The test of this read

The owner's: **a review is clean when it confirms no loss of work and no
wrong part or number.** Your first line is "Clean" or "Not clean — " and
why. Whatever else you find is listed with its reach and the side of the
law it is on (a refusal, a wait or an approximate figure inside its stated
doubt is the safe side; an exact figure that is wrong, or a doubt that
does not hold the true value, is not).

## What to do

1. **The figures by your own arithmetic**, not the author's formulas: the
   flat faces at 60, 90, 120 and 135 degrees, outside and inside corners
   (rails and volume removed); both rims of the cone; the 60 degree wedge
   3 mm wide; the corners where two or three chamfered edges meet (the box
   corner, the mixed 60 and 90). Say how you worked each.
2. **Put each repair back out** and see the tests fail on content: the
   scaling (`chamfer_radii`'s `size * tan`), the refusal of a varying edge,
   and one of your own choosing. Yours, not the author's script.
3. **The three things from the architect's reading:**
   - **(a) The trim curves are now made before the blend.**
     `edge_dihedral_angle_range` calls `get_or_create_uv_trim_curve` on the
     edge's two uses; before, the blend made them itself. The author's scan
     of the tracked parts moved nothing. Probe bodies it does not hold: a
     Chamfer on an edge left by a Boolean, by a Shell, on a Loft's and a
     Sweep's edge, on a mirrored and a patterned body, on an edge beside a
     Fillet: is each exact right-angle Chamfer the same body, to the last
     digit of its volume, on this branch and on `main`? A private `main`
     build in your folder serves; say its commit.
   - **(b) Seventeen samples.** A closed edge (a full circle: the interval's
     ends, the seam); an edge whose angle leaves the constant only between
     two samples (a short tilt or a small bump inside one sixteenth of its
     length): does the exact route then build with one radius on an edge
     whose angle varies, and how far from Size do the rails land? That is
     the unsafe side: an exact figure that is wrong. Say the smallest
     feature you could make pass unseen and what it costs in rail and
     volume.
   - **(c) The twisted Loft (the author's case 3.5).** Its hand figure
     stands about 1,542 mm³ from the engine's shown value where the shown
     doubt is about 1,256. The approximate route is `main`'s, not the
     branch's. Settle which is off, the hand integral or the doubt: your
     own figure for the removed volume, by a method you state, against the
     shown value and its doubt. If the doubt does not hold the true value,
     that is a fault of `main`'s and is reported as such.
4. **One step to the side**, where the author's tables do not go:
   - edges of different angles chamfered in one feature, and a chain of
     edges that meet smoothly but have different angles (each gets its own
     radius: what happens where they meet?);
   - an edge that turns from an outside to an inside corner along its
     length; a smooth edge (angle near 180 degrees) and a knife edge (near
     0): what is said and built;
   - an angle within 1e-9 of a right angle on either side of the 1e-12
     line: is the body continuous across it?
   - the engine's room check (the narrowest face beside the picked edges
     against Size) on an acute and an obtuse edge: a Size that fits now and
     did not before, and one that does not fit: the sentence is true;
   - Fillet: untouched by the change; show it on three bodies against
     `main`.
5. **A saved part.** A file made on `main` with an exact Chamfer on a 60
   degree edge, opened on the branch in a hidden private window: what the
   person sees, that the body is the new one, and that the file's bytes
   are unchanged until Save. The changelog on the branch says the shape
   changes on open: is what it says true and enough?
6. **By hand in a hidden private window**: the Chamfer command on a wedge
   at 60 and at 120 degrees, Size 2: the bar's sentence, Properties, and
   the chamfer face's width by Measure (by hand it is 2 · Size · sin(a/2):
   2.000 at 60 degrees, 3.464 at 120, 2.828 at 90).
7. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release): `cargo test --release --offline -p makepad-csg-brep-model
   --test chamfer_size`, `cargo test --release --offline -p solid-engine
   --no-fail-fast`, and what your probes need. The facade's tests are run
   by package, never with `--manifest-path`. The facade's whole crate (37
   minutes), the app's whole crate, the volumes and the demos on the head
   merged with `main` are the architect's, on the node.

## Rules of the road

- Hidden private windows only: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; each ended with the
  remote client's `quit`, never `kill` or `pkill`. **The `solid` binary has
  no `--help`: `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen.** Never press Open, Import STEP, Save
  As or an Export, and never Save a document that has no path.
- No short bare words as commands (the shell has about 550 aliases): `git
  apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`, `/bin/mv`,
  `/bin/rm`, `/bin/mkdir`; `command cargo`.
- A run of more than a minute is one you can stop. No wait on the clock:
  wait for something you can observe.
- Never edit `/Users/edwardtan/git/mp` (the platform) or anything under
  `vendor/` on the branch beyond a take-out you put back.
- Local only: nothing is pushed.

## Hand back

Your last message is the report (a write of `report.md` in your folder may
be refused; try it, and keep the tables there). The first line; the
findings, each with its body, its steps, the figure by hand and the figure
that came; what held; the take-outs with their panic lines; (a), (b) and
(c) each answered; the runs (exit, passed, failed, ignored, seconds); the
windows started and that each ended with `quit`; **every probe you did not
run**; `git status --short` (empty). Times from `date`.
