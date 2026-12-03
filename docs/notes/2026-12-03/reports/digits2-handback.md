# The digits a body can bear: first hand-back of branch `digits2` (2026-12-03, about 10:55), and the ruling that followed

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/digits2-brief.md`; the findings are review J's fourth and sixth, its first
"found on the way", and review I's sixth.

**Can this be merged: No**: ruling 1 not done and ruling 4 partly; `main` had moved; one
test failed once under load.

- **Ruling 2, the cause, under `vendor/`, nothing changed there.** The kernel's boundary
  for a cylinder cut by a cylinder is itself off. Integrated at 1e-9, 1e-10, 1e-11 and
  1e-12 it converges to a value that misses the closed form (two half Steinmetz volumes,
  by the elliptic integrals K and E), and how far depends only on the world axis the
  drill runs along. The smallest case uses no Hole code: a cylinder of radius 10 by 40
  less a cylinder of radius 2 through it. **Along Z: off by 2.9e-4 mm3. Along X: 2e-7. At
  45 degrees: 7.2e-5.** Turning the drill or the stock about its own axis changes
  nothing. The bound was left as it was. The probe: `zz_probe_cause.rs` in the
  engineer's scratch folder (`digits2`).
- **Ruling 3, done.** The facets' shortfall is worked out from the mesh's normals and
  added back, with a bound from the mesh (`crates/engine/tests/facet_digits.rs`, 15
  closed forms). Review J's Revolve read "about 5752" and reads "about 5760" (5,759.587).
  Many approximate bodies show a digit or two fewer: the loft of v0.10 reads "about 7900".
- **Ruling 6, done.** The primitive's override in `combine.rs` is removed: in the
  triangles-only mode all four numbers come from the body shown and all say "about"
  (`every_number_of_a_body_of_triangles_says_about_and_all_come_from_one_body`).
- **Ruling 4, partly.** The panel's measure line, the mass, the area and the centre go
  through `Mesh::shown_*`. Not routed: face areas in `parts.rs` and `measurement.rs`,
  the message in `mesh_boolean.rs:73`.
- `demos/v0.10.sh` changed: its bodies are written to coarser steps (tolerances: handle
  2, longer handle 10, loft 100).
- Checks: 33 of 34 demo scripts on the first run (`v0.10.sh` after its change); the
  table of volumes all as recorded; two app tests on old figures repaired, 773 pass.
  `review_h_ring_counts` failed once under load (55,297.14 against 55,291.65) and passes
  alone.

## The architect's ruling (10:58)

1. **No kernel change in this round.** The exact kernel keeps a fitted curve where two
   cylinders meet, and its body is that curve's body. The window must not claim more
   than the kernel delivers: the bound of an exact body counts what the kernel fitted,
   measured where both surfaces are known by formula (how far an intersection edge's
   points lie from the two surfaces), times the area it can move. A hub with crossing
   holes will show two decimals where it showed three. The smallest case stays as a test
   that records today's miss per axis. The engineer was sent back with this, with ruling
   1, the rest of 4 and a merge of `main`.
2. **For the owner** (the vendored kernel is theirs): a cylinder through a cylinder is
   exact to about 3e-4 mm3 in the worst orientation and 2e-7 in the best, by the world
   axis of the drill. Every volume a designer checked by hand tonight agreed to 0.001;
   this is below what the window writes, and it is the reason the window may write one
   digit fewer for such parts.
3. The test that failed once read an early preview where it must wait for the final
   exact body; the sketch engineer repaired the test on `sketch7`.

## Second hand-back (about 12:55), merged at 13:13 as v0.33.17

**Can this be merged: Yes.** Head `c13564a2`, with `main` merged. On it: all 104 test
targets pass; `tools/gate/demos.sh` 34 passed; the table of volumes 38 bodies, all as
recorded.

- **What the bound of an exact body counts now**: the integral's own error, and two
  terms. Fitted edges: for every edge that the facade reports as neither a line nor a
  circle, its length times how far its sample points lie from each of its two faces
  (planes and cylinders by formula; any other face assumed 1e-5 mm off), times the edge's
  farthest reach from the middle of the body's box. The sketch's miss:
  `SketchGeometry::miss` reads the pose without solving it; for the volume, the miss
  times the body's area; for the area, the miss along the sharp edges and miss/r for
  round faces. An approximate body's bound comes from its facets' normals.
- **The family against closed forms** (half Steinmetz solids): two holes 30 to 120
  degrees apart are off by 1.7 to 2.9e-4, bound 2.5e-3; three, six and twelve holes off
  by 2.4e-4, 4.9e-4 and 9.7e-4; the hub ten times the size off by 0.017, bound 0.25;
  three turns of the part, 2.4e-4 or less. **The bound is about ten times the measured
  error.**
- **A digit fewer**: parts drilled across a cylinder go to two decimals; six or twelve
  holes to one; the hub ten times the size to the whole mm3.
- **Per axis** (a cylinder of radius 10 less a through drill of radius 2;
  `crates/engine/tests/fitted_edges.rs`): along Z 2.9e-4; at 45 degrees 1.45e-4 through
  (7.2e-5 for one wall); along X 4e-8. **Why, confirmed**: the kernel integrates
  z n_z dA about the middle of the box (`vendor/csg_brep/src/topology/face/p2.rs:1956`),
  so a trim's miss on the stock cylinder counts in proportion to z n_z there: 10 along Z,
  0 along X. **Suspected**: the miss is in the faces' trims in parameter space, since the
  3D samples miss both cylinders by 1 to 2.5e-6 mm alike in all three cases.
- **Ruling 1**: the stored block with one corner 0.99e-6 mm off reads 8000000 mm3; the
  same block solved by the app keeps its three decimals
  (`crates/model/tests/sketch_miss.rs`).
- **Formatting**: through `Mesh::shown_*`: the panel's measure line, the mass, the area,
  the centre, a picked face's area and the picked total. Left as they are: a sketch's
  area (exact, from its curves), Measure (lengths, angles, distances), the refusal in
  `mesh_boolean.rs` (the triangles' own volume to the whole mm3).
- **Scripts and tests changed**: `demos/v0.10.sh` (approximate bodies to coarser steps:
  2, 10 and 100); `demos/v0.32.sh` and `demos/lib/v034-cylinder-hole.py` (drilled parts
  to two decimals, compared within 0.006; the hub with four holes to one decimal, within
  0.06); two app tests against their closed forms. In shared files: `app/src/combine.rs`
  (the primitive's override removed; the sketch's miss passed to `from_mesh`),
  `solver/accuracy.rs` (a new function beside `verify`).

Architect's note: the merge's one conflict was the changelog. On the merged tree, with
the Hole repairs, the sketch's ties and Revolve Cut in it, the architect ran the app's
suite (821 passed, 0 failed) and `tools/gate/demos.sh` on `v0.34`, `v0.32`, `v0.31`,
`v0.10` and `v0.26` (5 passed) before committing. Left open and said in the changelog:
the bound is about ten times the measured error, so such a part loses about one digit
more than the measurements strictly need.
