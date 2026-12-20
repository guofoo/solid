# The architect's read of shelldrop1's kernel and facade commits (N-085), 2026-12-19, 20:49

Read in person, on the branch `shelldrop1` at `cbfc0379` (three commits on
`4e4d8471`, which is `main` with `shallowarc1`): **K** `ad86991e`
(`vendor/csg_brep/src/offset/offset_executive/p2.rs`, +210 −1, that file
alone), **F** `75e44560` (`vendor/csg_brep_model/src/ops/shell_check.rs`,
+191 −5, that file alone), **E** `cbfc0379` (an engine test file, the demo's
three figures, the changelog; nothing under `vendor/`). The kernel and the
facade come as commits of their own.

## K: which regions of a stitched inward offset are the cavity

Before: after stitching, `make_manifold(None, false)` keeps every finite
region and deletes the faces between them. Around a bevel that survives the
wall, the stitched offset has two finite regions, the cavity and a pocket
between the bevel's offset and the corner of its neighbours' offsets; keeping
both deletes the bevel's inside face and leaves the wall thin there.

Now (`cavity_regions`, called only for an inset with at least one opening):

- fewer than two finite regions: `None`, as before;
- for each face between a finite region and the infinite one: its interior
  point and five stations on each of its edges; each is projected on every
  stock face that is not an opening; a region is marked only when a foot lands
  **strictly inside that stock face's trim** (`PointClassType::Face`) at less
  than the wall less `max(the body's tolerance, 1e-6)`;
- nothing measured, no region marked, or every region marked: `None`, as
  before; otherwise the regions not marked are handed to `make_manifold`,
  which keeps a face only between a kept region and one not kept
  (`topology/brep/p5.rs`, `keep1 != keep2`): the pocket's outer faces go,
  the bevel's face between pocket and cavity stays.

What I checked:

- *The sign.* `configured_executive` stores `options.distance.abs()` and the
  inset as a flag (`p2.rs:1581`–1586), so `wall` is the magnitude.
- *The measure is positive only.* A foot inside a face's trim nearer than the
  wall is a true witness that the region's boundary is nearer the skin than
  asked. At a concave stock edge the extended offset is nearer than the wall
  to the neighbour's *plane*, but the foot is outside that face's trim and is
  not counted. A round smaller than the wall: the inner corner is
  (t − r)√2 + r ≥ t from the round. A bevel that does not survive
  (c ≤ (2 − √2)t): the corner is (2t − c)/√2 ≥ t from it. The pocket of a
  surviving bevel: its corner is (2t − c)/√2 < t from the bevel, on the
  bevel's centre line: marked. The plate: (4 − 1.5)/√2 = 1.768.
- *If the true cavity were marked and a pocket not,* the cavity would be left
  out and the result is no Shell; the facade's volume check and F refuse it.
  No route publishes it. Before this change that case was published thin.
- *The hand figure of the kernel's test.* Prism 10 × 10 × 10, one bevel 1.5,
  wall 2, open at z = 0: stock (100 − 1.125) × 10 = 988.75; inside bevel leg
  1.5 − 2(2 − √2) = 0.328427; cavity (36 − 0.053932) × 8 = 287.568542; Shell
  701.181458; with the bevel dropped 700.75. As the test has it.
- `source` is taken `&mut` for the classification's lazily made trim
  geometry; nothing of the body is changed.

## F: the facade measures the wall

`verify` already held each inside face to an offset of a parent within 1e-6.
It now also takes the same samples of every inside face and refuses, with
"the shell wall measures 1.768 mm at (…), thinner than 2 mm", when one lies
nearer than t − 1e-6 to a stock face that is not an opening, foot strictly
inside the trim. The cull by the carrier is a lower bound (plane, sphere, one
nappe of a cone, torus) and is used only where the parent's own surface is
that analytic kind. It can miss (a foot outside the trim with a nearer point
of the face elsewhere); it cannot refuse a Shell whose wall is whole. The
facade's Shell is inward only (`thickness <= 0` is refused at the door), so
"inside" has one meaning.

## What the engineer measured before committing (its progress file; the report is owed)

0 right → off, 0 right → refused, 148 off → right with 144 of 144 exact dropped
bevels, 0 exact thin; of 109 tracked Shells only the plate changes
(20034.231 mm³, 20737.472 mm²); 704 shallow-arc cells identical; CPU of 50
Shells, median, 12.69 s for 11.90 (+6.6%). Take-outs K and F red. My recount
of its logs on `cbfc0379`: the kernel's crate 2,590 passed, 0 failed (the new
test among them); the engine's 50 result lines, 493 passed; guards 44; the
volume table 39 bodies as recorded, and `tools/gate/volumes.txt` on the
branch is `main`'s byte for byte (the plate is not in it). The model's whole
crate was cut at 10 result lines by my pause and is owed.

## Open, asked of the engineer in its resume note

**A Shell with no opening.** K runs only when `shell_faces` is not empty. A
closed hollow of a chamfered stock keeps the old selection, and F now measures
it: where `main` published a thin wall, the head should refuse. I have not
run it. The engineer measures three cells (c/t = 0.6, 0.75, 0.9) on the base
and the head through the facade and through the engine, and says why the
selection is limited to Shells with an opening.

## Not done by me

No run of mine: the kernel's tests, the facade's whole crate and every crate
on the trial go to the Mac mini once the model's crate is in and the trial is
built (N-490). The engine test file `crates/engine/tests/shelldrop.rs` (647
lines), the demo and the changelog are the reviewer's.
