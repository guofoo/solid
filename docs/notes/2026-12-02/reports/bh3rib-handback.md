# An exact Rib over a filleted corner: hand-back of branch `bh3rib` (2026-12-02, about 12:35)

Begun by a Codex engineer (one commit of unfinished work, thirteen files), who was stopped by
the usage limit at 11:34, and finished by a Claude engineer (Opus). This is the architect's
record of the second engineer's report, which was delivered as a message.

**Can this be merged: Yes.** On a release build `demos/v0.26.sh`, `v0.22.sh`, `v0.18.sh` and
`v0.21.sh` pass, and the whole suite passes: 1,530 tests, 0 failed.

## The unfinished commit

Kept whole. It did not build until one repair (it read a private field of the face trim; a
small accessor was added). Its exact Rib path is sound: the Rib is made as a prism cut by the
part's own faces, and is refused unless only the expected faces remain. Added to it: a straight
edge beside a fillet is taken over by a point of its own (the triangle mesh joins it to the
fillet's arc as one edge, so it could not be picked); mirror planes and Up to Face still ask
for an exact body (`app/src/patterns.rs`, `app/src/extrusion_ends.rs`), so that they do not
take the new names and fail later with vaguer words; tests for a thin-sheet bracket, a line
that stops short of the wall, and an open side.

## The four points

1. **A Rib over a fillet is exact.** `a_gusset_fills_only_the_air_above_the_inside_fillet`
   checks radii 2, 5 and 10 to 0.0005 mm3; `both_rib_ends_can_land_on_the_round_itself` covers
   ends on the fillet. Both fail on `main`. The tester's bracket reads 57,817.013 mm3, the
   formula's value; it read "about 57,819".
2. **Other contacts.** Exact: a cylindrical boss, a drafted round boss, a drafted wall, a
   chamfer (the boss tests fail on `main`; the drafted-wall and chamfer tests already passed
   there and guard against regressions). A bent Rib against a curved face is still approximate
   and still says "a curved Rib contact requires a tessellated section". A notch under the Rib
   is still refused.
3. **One approximate feature no longer locks the part.** The refusals came from this: a body
   of triangles carries no names for its faces and edges, and sketch references and holes from
   two edges work by name. Now, under an approximate Rib, the flat faces and straight edges
   that the Rib did not touch take their names from the exact body below
   (`a_bent_approximate_rib_keeps_references_on_the_original_plate`,
   `a_hole_on_the_top_of_the_base_under_an_approximate_rib_takes_the_edge_beside_the_fillet`).
   In the app, on a bracket with a bent Rib, Sketch on Face on the base and Hole From two edges
   both work.
4. **STEP.** `solid --export-step` on the tester's bracket writes one body, and the independent
   reader gives 57,817.0134 mm3 (`a_gusset_over_an_inside_fillet_reads_back_at_the_volume_of_the_formula`).

## Files changed

`crates/engine/src/rib/{blank,references}.rs`, `rib.rs`, `exact/{recipe,rib_contact}.rs`,
`mesh_engine.rs`, `bindings.rs`, `bindings/sketch.rs`, `face_plane.rs`, `part_reference.rs`,
`measurement/trim.rs`, `app/src/finish/edge_hole.rs`, `app/src/patterns.rs`,
`app/src/extrusion_ends.rs`, `crates/engine/tests/{rib,step}.rs`, `CHANGELOG.md`.

## Not done

- Names are taken over only when the approximate Rib is the last feature of the body. After a
  further feature, or under another approximate feature such as a Sweep or a Loft, the part is
  still locked.
- Faces that are not convex (the L-shaped end faces) and curved edges get no names.
- An approximate Rib is still left out of STEP.
