# chamfersize1, stage 2: the exact Chamfer follows "Size along each face" where the edge's angle is constant (message to the agy engineer), 2026-12-18

Your measurement is what the decision needed (kept at
`docs/notes/2026-12-18/chamfersize1-stage1-report-agy.md` in the main checkout,
with its tables; decision N-445 in its `docs/DECISIONS.md`). Stage 2 is yours,
on the same branch and worktree (`chamfersize1`,
`/Users/edwardtan/git/solid-new/.worktrees/new/agyC`).

## The ruling (N-445)

**Law C: a Chamfer's Size is the distance from the edge along each face, on
both builds** (N-412). You showed the exact build blends with a ball of radius
Size, so its rails stand at Size / tan(a/2) from the edge, and the two builds
agree only at a right angle.

**Your option 1 is taken, and option 2 is not built.**
- In the facade (`vendor/csg_brep_model/src/ops.rs`, `chamfer`): each selected
  edge whose angle `a` is **the same along its whole length** is blended with
  the radius `Size * tan(a/2)`, so both rails stand at Size along each face.
  Nothing under `vendor/csg_brep` changes, and `fillet` is not touched.
- An edge whose angle **changes along it** has no exact Chamfer by this law
  yet: the facade refuses it with a reason in plain words, the engine passes
  that reason on as the approximation's reason, and the mesh builds it by the
  rule, as it does today for what the kernel cannot build. A true
  equal-setback solver in the kernel (your option 2) is a later piece.

## The task

1. **Measure first: what "the same along its length" is.** For every edge of
   your section 3 cases and for the 234 exact Chamfer rows of the tracked
   parts, the spread of the angle along the edge (largest less smallest, at
   enough points to see it). Put the table in the hand-back. Choose the
   tolerance from the gap between the two populations and say what it is and
   why. **If there is no clear gap, stop and send me the table.**
2. **Build it**, the facade's change as commits of its own (a change under
   `vendor/` is read by the architect in person), tests in commits apart.
3. **The tables, with figures written out by hand** (not computed by what is
   tested), on the kernel and through the engine:
   - flat faces at 60, 90, 120 and 135 degrees, convex and concave, Size 2:
     rails at 2 mm along each face, the volume 1/2 * s^2 * sin(a) * H
     (34.641016, 40, 34.641016, 28.284271 for H = 20), exact;
   - the cone's two rims (your 3.1 and 3.2): rails at Size along the plane and
     along the cone's generator, the volume by your own hand sum, exact;
   - your 3.9 (a 60 degree wedge whose face is 3 mm wide, Size 2): it now
     builds exact, 70 * sqrt(3) = 121.243557;
   - the edges whose angle varies (3.3, 3.4, 3.5, 3.6, 3.10): not exact; the
     body is built approximately, says why, and its figures are the rule's
     within the doubt it writes;
   - corners: three edges of a box at one vertex (the volume as on `main` to
     1e-9); two edges of different angles meeting at a vertex, both selected:
     built exact with both rails right, or refused to the mesh with a reason,
     and the table says which.
4. **Nothing built today changes.** Every tracked part with an exact Chamfer
   (your scan: all on right angles) has the volume it had, by your scan run
   again; `tools/gate/volumes.sh` shows the 39 recorded volumes. A Fillet's
   results are the same to the last digit (the facade's and the engine's own
   Fillet tests pass untouched).
5. **The engine's two assumptions you noted** (`crates/engine/src/exact/finish_width.rs:69-74`,
   `crates/engine/src/exact/acceptance.rs:77-83`) already read Size as the
   distance along a face: say what each does with the new exact results (does
   the 60 degree edge now pass the envelope it failed?), and change neither
   unless a table's cell needs it; if one does, stop and tell me.
6. **Take-outs:** with the scaling taken out, the angle tables fail on
   content; with the refusal of a varying edge taken out, its cells fail. Show
   the failing lines.
7. **The changelog** (an entry under the unreleased heading, in the style of
   the entries there): what changes for a person (an exact Chamfer on an edge
   that is not a right angle now cuts Size along each face: less than before
   on an acute edge, more on an obtuse one; a saved part with such a Chamfer
   changes shape when it is opened; no tracked part has one), and what is
   left (an edge whose angle varies is built approximately).

## Stop and report, rather than decide, if

- a tracked part's volume or a Fillet's result changes;
- a corner needs a change under `vendor/csg_brep`;
- the tolerance has no clear gap;
- an edge with a constant angle between curved faces (a cone's rim) does not
  put both rails at Size with the scaled radius.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command and
gate script; offline; release.

- `cargo test --release --offline -p makepad-csg-brep-model` (by package,
  never `--manifest-path`)
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --no-fail-fast -- chamfer digits fitted_edges` and
  the model's `every_tracked_part_round_trips`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (it builds the app and runs every demo in a hidden
  window of its own; **you do not start the `solid` binary yourself**: it has
  no `--help`, and `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen)

Not yours: the app's whole crate on the head merged with `main`.

## Hand-back (`report2.md` in your report folder, and your last message)

The tolerance table and the choice; what you changed, by file and commit; each
table with what was red before; the take-outs; the scan of tracked parts
before and after; the runs as a table (command, exit, passed, failed, ignored,
seconds), each figure from the command's own output; what you did not run;
`git status --short` (empty) and `git log --oneline main..chamfersize1`. Times
from `date`.
