# The architect's read of `chamfersize1`'s facade commit `f8adcb64` (2026-12-22, decision N-085)

Read on 2026-12-22 at 02:14, in person, as every change under `vendor/` is. The commit answers
my read of `2ddead93` (decision N-640): `chamfer_as_before` built a Chamfer whose angles it
had read on a part of an edge only, or on none.

## What it changes

- `vendor/csg_brep_model/src/tess.rs`: `ChamferTarget` gains `read_whole`. It is true when the
  target is made and false where the sampling loop of `inspect_chamfer_edge` leaves at a
  zero-length normal.
- `vendor/csg_brep_model/src/ops.rs`: `chamfer_as_before` refuses, with
  `CHAMFER_UNTARGETED_REFUSAL`, an edge whose read gave no target or a target not read whole.
- Three tests: a cylinder's rim picked with its seam, a box edge beside a face whose normal
  vanishes at the first sample (picked with an edge read whole), and a frustum's rim read
  "as before" that leaves the stock and the Chamfer's own step as they were.

## What I checked

1. **The flag tells the truth.** The loop has one way out that still returns a target: the
   `break` at a zero-length normal, which now sets the flag. Every other way out is an error
   passed up by `?` (a trim that does not evaluate, a normal that cannot be oriented, `accept`
   refusing), and `chamfer_as_before` passes it on. The sample list is never empty: seventeen
   on simple faces, at least one span otherwise.
2. **The refusal comes before the bevel.** The read runs on `pre`, a clone of the body, and the
   refusal returns from inside that block. The body handed in is not touched; the first test
   asserts its volume.
3. **The other caller is as it was.** `chamfer_prepare` does not read the flag. It measures the
   built rails afterwards, as before.
4. **The safe side.** A refusal sends the engine to its next link and at the end to the build
   in triangles, as `main` does where its exact Chamfer fails. No refusal here can write a
   wrong figure.

## What it does not do

The angles are still sampled and not bounded: seventeen samples on simple faces, a few per
span otherwise, and a curve whose knots are not available adds no breaks. The engine's
allowance takes the least and the most of them with half as much again either way. That is
`2ddead93`'s design, which I read before; this commit does not change it, and the round's
table (2,009 rows that are not exact, all inside their figure, the worst at 0.354 of its
allowance) is what holds it.

## Owed

The facade's whole crate and the kernel's on the Mac mini at `f8adcb64` (the engineer ran the
facade's whole crate on `2ddead93` and the Chamfer tests alone after it), and the table of
volumes on `main` and on the branch. The engineer's run of `tools/gate/volumes.sh` on
`f8adcb64` read 39 bodies as recorded.

Sound. Nothing to send back from this read.
