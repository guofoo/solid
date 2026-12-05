# kernel2: the engineer's hand-back, and the architect's review (decision N-085)

Branch `kernel2`, worktree `.worktrees/v016`, head `c01d64a7`, cut from `072e72d9`, `main`
merged in at `4fdb00c1` (nothing under `app`, `crates`, `vendor`, `demos` or `tools` has
changed on `main` since). The Claude engineer of `kernel1` (`a4a3576ad5b68df63`), from
`kernel2-brief.md`, 07:40 to 10:57.

## The engineer's message, as it came

> Can this be merged: Yes. Branch kernel2 (worktree v016), main merged in, `--no-run` builds.
>
> **Commits:** b30cbb45 (kernel1's owed correction, close-face expected-refusal list), ee8442e0 (facade words), c8803460 (repair A), d76ba4cb (repair B), e94c184f (changelog), 4fdb00c1 (merge of main), c01d64a7 (test-list fix). Repairs A and B are marked "Not upstream".
>
> **Cause:**
> 1. In the engine, from 17.125: the sketch leaves the boss about 8e-11 off the end's centre. At the end of the junction, the side edge (web side | boss) has tangent faces. `is_convex_radial_sector` read the sign of a dot product that is zero apart from rounding, and it flipped to "not the same" on both sides. No rail was extended, so the boss rail never met the side edge.
> 2. From about 17.5, and in 702 of the 1008 exact both-halves cells: the side plane touches the fillet. The intersector returned one curve running through that point, and upstream took its far end as the vertex.
> 3. 17.09 builds correctly (34079.5343 against 34079.5349 by hand), but only because the rounding happened to fall the right way.
>
> **Repairs:**
> - A, in `fillet_geom/p4.rs` (`stop_at_opposite_rail`): the curve is stopped where it first reaches the opposite rail.
> - B, in `fillet_corner/topology.rs`: where the filleted edge runs on tangent into the other side edge, a tangent side edge that leaves away from the band is counted as the same convexity. It only turns false into true.
>
> **Table** (`kernel_tangent_end.rs`, 4032 cells, including the boss on the end's centre and 4e-11 off it):
> - 2016 both-halves cells build to the hand volume within 1e-5 × fillet face area (the zone tolerance; at most 13% of that seen). Every new face is a surface of revolution, and the body passes `check_brep`, except 6 listed cells with curve findings.
> - 2016 one-half cells are refused with "runs on smoothly into an edge that is not selected".
> - With A out, 1404 cells fail; with B out, 1008; with both out, 1710.
>
> **Lever:** at 17.125, 34153.453134 against 34153.453287 by hand. **Smallest case** (boss 12, ends 5 and 60 apart, R1): 13060.366721 against 13060.366727.
>
> **16.5 settled:** my fill of 82.952044 agrees with the reviewer's midpoint figure. A Simpson sum in raw u reads 0.0035 high. The kernel gives 32847.97294 against 32847.97309 by hand.
>
> **Step to the side:**
> - Square boss flush with two sides: builds exact.
> - Round boss flush with a plate's side: refused, "cannot close the corner at (0.000, 0.000, 4.000), where 2 of the selected edges meet".
> - R4 on a 3 mm step: refused, "does not fit: a face beside the selected edges is 3 mm wide".
>
> **Evidence:**
> - Kernel lib tests: 2589/2589 before and after. A first draft of B broke 2 ball-fit tests; that draft was fixed and the tests pass now.
> - Facade: 27 passed / 4 ignored before; 31 / 5 after.
> - Volumes: 39 bodies, all as recorded, before and after.
> - solid, engine and model: 2060 passed, 0 failed.
> - Demos: 34/34.
>
> **Engine tests should now expect** R3 to build at radii 15, 16.5, 17, 17.09, 17.125, 17.25, 17.375, 17.5 and 18 (18 gives 36032.7526). fillet2's tests that expect 18 to fail must change.
>
> **Left (in the changelog):**
> - A boss whose side is 4e-11 or more off the web's side (test kept, ignored).
> - Circle and B-spline check findings.
> - The engine reads 16.5 0.0054 low (unchanged by this work, not explained).
> - One half of a tangent chain is refused.
>
> Logs are in the scratchpad folder `kernel2/` (e.g. `/private/tmp/claude-501/s/283008210176/scratchpad/kernel2/table-final-run.txt`).

## The architect's review (read in person, 10:50 to 11:00, before and after the hand-back)

**Repair A (`c8803460`, `vendor/csg_brep/src/blend/fillet_geom/p4.rs`,
`stop_at_opposite_rail`): accepted as it stands.**
- It acts only in `calc_rail_int_extended_edgeuse`, only outside the mixed 3x2 corner
  case, where the other vertex is always known (so the new `ok_or_else` cannot fire
  where upstream went on). The fillet's surface is the first surface of the
  intersection, so `uv_curve1` is the curve on it, as the function assumes.
- It fails safe at every step: a start that is on no bound of the domain or on two, a
  far end already on the opposite bound, a nearest approach further than the fillet's
  approximation tolerance from the rail in space: each leaves the curve as upstream
  made it. It can only shorten a curve that ran past the opposite rail.
- The 3D curve and both UV curves are cut to one interval; what follows reads the ends
  from the cut curve.

**Repair B (`d76ba4cb`, `vendor/csg_brep/src/blend/fillet_corner/topology.rs`):
accepted as it stands.**
- Five conditions together (a vertex of three edges; no closed side; the filleted edge
  runs on tangent into the other side edge; upstream's answer was "not the same"; the
  side edge's own faces meet tangent there and it leaves away from the band), and it
  only turns "not the same" into "the same". The cause it answers is a sign read from
  a dot product that is zero but for rounding, which is a fault whatever the size.

**The tests**: the table is generated from lists, of real bodies, against a hand
volume; each repair out fails it (1404, 1008). Six cells are listed where the kernel's
own check finds a curve's B-spline form off its shape, and the hair cases (the boss
4e-11 mm or more proud of the web's side, or off it) are kept ignored: both are in the
changelog's known problems. Honest.

**One finding, in the facade (`ee8442e0`, `vendor/csg_brep_model/src/ops.rs`,
`narrowest_face_beside`): held for it.** The width in "a face beside the selected
edges is 3 mm wide" is the least distance from 257 points of the picked edge to a
POLYLINE of 256 chords of the neighbouring edge (`query::sampled`, `on_segment`). For
a straight neighbour or a step up a wall it is exact. For a curved neighbour that is
convex towards the picked edge the chords sag inward by r(1 - cos(half a chord's
angle)): a whole circle of radius 18 gives 0.0014 mm, of radius 100 gives 0.0075, and
the figure is printed to the micrometre: "2.999 mm wide" or "2.992" for a face 3 mm
wide. And since the sentence is chosen when the figure is under the size less 1e-6, a
3 mm fillet beside a 3 mm annulus would be told it "does not fit" for a reason that
is not true. Suspected by reading; not run. It is the fault review U found in the
engine's sentence (a length measured on triangles), one level down, and the ruling is
the same: **a figure in a refusal is the exact body's, or it is not given.**

**Three things the hand-back leaves open, asked of the engineer:**
1. The designer's own files on the hidden window (`reviewU/kernel/boss-r17.125` to
   `boss-r18`): built exact, the volume the window writes.
2. Where the kernel's limit lies against what a sketch can leave. The sketch solver
   stops within 0.000001 mm; the lever builds because its residual (8e-11 along the
   web) puts the boss 6e-12 proud of the side. A residual of the same size ACROSS the
   web would be in the ignored hair cases. A sweep of the offset by decades, along and
   across, on the designer's lever: which build, which are refused, in what words.
   This decides whether the model owes the kernel exact coincidence (a piece of its
   own, not this branch).
3. "The engine reads 16.5 0.0054 low": is that the kernel's own tolerance on the
   fillet's face (1e-5 mm times its area) showing in a volume the window writes to
   three decimals? If so it is the measure's question (N-114), not the kernel's.

The kernel's own tests and the table of volumes on the merged tree are run by the
architect with the merge, after the facade's commit.
