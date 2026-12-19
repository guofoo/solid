# chainend1, stage 1: where a picked edge ends on the triangle route (a measurement; message to the agy engineer of chamferabout1), 2026-12-19 (decision N-550)

Your stage 2 is in and accepted: Law A1 is committed, A2 measured and
left out on its own rule (16 right Fillets at the corner's radius).
The branch now waits for `aboutdigits1`'s merge, then its trial, the
node's run and a read by a reviewer of another kind. Until then, a
measurement that needs what you know about `finish.rs` and its chains.
It is a measurement: **nothing is committed and the worktree is left
as it is.**

## What was found (by another engineer, on another branch, today)

A box 40 × 20 × 25 with one corner cut by the plane x + y + z = 50 has
two leaning edges that meet at a top corner. A Chamfer of 0.5 on one,
then, in a second feature, a Chamfer of 0.5 on the other. By hand
19977.733817 mm³.

- On `main` the triangle route reads 19977.746563, written 19978: it
  holds. But only because `straight_tool` stops the first Chamfer
  square to its edge and leaves a wedge under the end face, and the
  wedge's stub breaks the chain.
- With the cutter repaired so that the first Chamfer reaches the end
  face (`item1_repair.diff`, in your folder), the second pick cuts the
  whole chain from (20, 10, 0) to (20, 5, 25): the picked edge **and a
  20 mm vertical edge of the box that nobody picked.** 19975.238547,
  written 19976.

The cause as that engineer found it, which I checked in the source:
`crates/engine/src/topology.rs:94` (`sharp_chains`) asks the
platform's `feature_edges(mesh, CREASE_DEG)` with `CREASE_DEG` = 30
(`crates/engine/src/display.rs:15`). The platform
(`libs/csg/csg_cad/src/edges.rs` under the platform checkout:
read-only, and you need not open it) takes an edge as sharp where its
faces bend by more than the crease angle, and runs a chain on through
any vertex where exactly two sharp edges meet and turn by less than
35°. The first Chamfer's own rails bend 27° on that obtuse edge, so
they are not edges to it, and the vertex at the Chamfer's end has two
sharp edges that turn 20° and 25°.

So on the triangle route **an angle decides where a picked edge ends,**
and it can decide more than the person picked. The exact route cuts
the edge between the two picked faces. Where the last answer comes
from triangles (a Loft, a Sweep, a Shell from triangles, a Draft), the
part a person keeps is the triangle route's.

In your folder, under `chainend1/`: `item1_repair.diff`; that
engineer's report (`loftmatch1-round4-report-opus.md`; the corner rows
are under "(c) One step to the side"); its table (`round4_end.tsv`)
and the probe that builds the corner rows (`zz_r4_side.rs`).

## The question

For a pick of an edge, what does the triangle route cut: the edge that
was picked, more, or less? On which bodies, how often among the parts
on record, and what would each rule for the chain's end move?

**No stop on what you find.** The stage stops only where it cannot
measure. Another kind of wrong figure goes into `stage1_other.tsv`
with its cell, the hand figure and one line of cause, and is put first
in the report.

1. **The replay.** The corner row on your head (`6df5f7f8`, which has
   Law A1) and on `main`: the chain each pick gets (its points), the
   volume, the written figure, the hand figure. Then with the cutter's
   repair applied privately (by hand if the diff does not apply to
   your `finish.rs`), and reverted.

2. **The class, `stage1_chain.tsv`.** On the three routes (`new`,
   `for_command`, `mesh_only`), a Chamfer and a Fillet (0.5, 1, 2) on
   each straight edge of:
   - an Extrude of a polygon with one corner at an interior angle of
     100, 110, 120, 126, 135, 150, 160 and 170 degrees;
   - regular prisms of 5, 6, 8, 10, 12, 16 and 24 sides (a side edge;
     one edge of the rim);
   - the box with its corner cut, and a wedge;
   - a Loft between two rectangles (its leaning side edges);
   - each of those again **after a first finish** on the adjoining
     edge, in the same feature and in an earlier one;
   - an edge that a Cut has split with a vertex; an edge that ends at
     a T;
   - **controls that must still be cut whole:** the rim of a cylinder,
     an arc, a spline's edge, the twisted edge of a turned Loft, a
     closed chain of tangent lines and arcs (your stadium).

   For each cell and route: the chain or chains the pick got (number
   of segments, the two ends, the length) against the picked edge by
   hand (its two ends and length: the edge between the two picked
   faces); the outcome: **the picked edge**, **more than picked**
   (which edges, how long), **less than picked**, refused (the
   sentence); the volume as written and by hand, right to a step or
   not; whether the last answer is exact or from triangles; whether
   the preview from triangles and an exact last answer are the same
   part.

   **The count that matters:** the cells where what a person keeps
   cuts an edge that was not picked, and the cells where the preview
   does and the exact answer then corrects it.

3. **The cause in the code.** How a pick becomes a chain, file and
   lines, from the pick as it is stored (the faces' names, a point, a
   curve) to the `EdgeChain` the cutter gets. And what the triangle
   route knows, when it cuts, about which triangles belong to which
   face of the drawing (tags, names, nothing). `cause_chain.txt`.

4. **The reach.** Your 554 finish rows on the 321 tracked parts and
   the demo fixtures, both routes: the chain against the picked edge.
   Every row that cuts more or less than was picked, listed.

5. **Private options,** each priced as you priced A1 and A2: what
   moves over the replay, the class, the controls and the reach (more
   than picked to picked; right to changed; right to refused), the
   engine's tests for finishes, CPU. Each applied privately, saved as
   a diff, reverted.
   - (i) The chain is cut at the picked edge's own ends: where the two
     picked faces stop meeting, as the names give them.
   - (ii) A chain follows only edges between the same two faces of the
     drawing. Say first whether the triangle route knows its faces
     well enough.
   - (iii) A chain whose picked member is straight keeps only its
     straight run; a chain that stands for a curve goes on as now.
     Say how the two are told apart, and show every control.
   - (iv) Your own, if the code suggests one.

   Then, with the option you recommend **and** the cutter's repair
   together: the replay's row and the leaning-edge cells of the class
   against their hand figures.

   Recommend one.

## Rules

Nothing is committed. A private change is applied in your worktree,
measured, saved as a diff in your folder and reverted;
`git status --short` is empty when you hand back. No change under
`vendor/`. `main` for comparison is built from an archive under your
folder, as in stage 1.
`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one
heavy run at a time. `git apply` or `/usr/bin/patch`, never the bare
`patch`. A part you keep is named `.solid.unchecked`.

**Run every command in the foreground and wait for it in the same turn;
no background tasks.** If a command is refused by your permission mode,
do not end the turn on it: note it in your report and do the step
another way, or leave it out and list it. Read nothing outside your
worktree and your report folder with your file tool. A window only if
you need one: hidden and private, ended with the remote client's
`quit`, never `kill` or `pkill` in any form; `solid` has no `--help`.
The other rules at the end of your first brief bind you as before.

## Hand back

`chainend1/report.md` in your folder and your last message the same
text: start and end from `date`; anything in `stage1_other.tsv` first;
the replay; the class with its counts by stock, by angle and by route,
and the count that matters; the cause; the reach; the options with a
recommendation; every probe not run; `git status --short` (empty).
