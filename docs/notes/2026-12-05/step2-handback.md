# step2: a STEP file Solid writes, Solid reads back: hand-back before its runs (received 23:26)

From the engineer of `step2` (`step2-brief.md`), stopped at 23:25 for the release check
of v0.34.1: everything is committed, four runs are waiting.

## The hand-back, as received

step2: everything is committed on branch step2. Runs waiting for the release check: the facade suite, app tests, volumes.sh and demos.sh on the final commit. I started no run after 23:25; the engine run started at 23:21 and finished at 23:26.

Can this be merged: No, not yet. The facade suite, app tests, tools/gate/volumes.sh and tools/gate/demos.sh have not run on the last kernel commit (1419887a).

Cause (scratch cause.md): face 10 of the lever file is the boss's cylinder. It is closed by a STEP seam line that sits 8.7e-10 mm off the cylinder's parametric seam. The kernel's CreateUVTrimCurve (vendor/csg_brep, edgeuse/p3.rs) finds the seam's second side only within the drop's point-solve tolerance, which is edge tolerance / 100 = 1e-11 mm. So both uses of the seam got the same trim, the loop folded, and the tessellator dropped 128 of 255 edges. The tessellator and the importer are not at fault.

Commits, oldest first. The vendor commits touch only vendor/:
- 84443e9a, vendor: new UpstreamFixes flag `uv_trim_seam_within_zone_tol`. A drop that comes back as one curve lying along the seam, within the zone tolerance of 1e-5 mm in space, is given both sides, and the binormal picks the side. It comes with the facade's own test kernel_seam_trims (cylinder and cone × seam 0 to 1e-6 mm off). With the flag off, 4 of 12 cells fail.
- ed3b9d0a, vendor: also requires the curve to be within 1e-6 of the period in parameters. Without this, a revolve 2e-6 mm from its axis failed (engine exact.rs test).
- 1419887a, vendor: the other side is the seam one true period over, towards the face's domain. An edge its face uses only once and that lies exactly on the seam keeps the drop's own trim. Without this, model review_h_edge_grids "Z opposite" failed: a half bore became approximate.
- 6a4b03c2, model: the step_seams table, 9 faces × 4 placements × 4 noise levels, 128 cells. 35 fail with the repair out. With it in, 3 still fail, all at 1e-7 mm of noise, and they are held by name in STILL_REFUSED: there the drop finds no curve at all, which is a different fault.
- 5b5d50ae, engine (piece 3): the read-back now compares the count of solids, the volume and the area to 1e-6 relative. Its test fails with the comparison removed.
- f2b3dd42, model (piece 4): every part in tools/gate/parts and samples is exported and read back. The read-back volume matches volumes.txt within 1e-8 relative, but not to the last recorded digit: 12 of 21 bodies differ in the 6th decimal, at most 6e-9 relative. This table passes even with the kernel repair out.
- 67d86493, app (piece 5): the export now gives each failed feature its own reason. The table of 5 ways × 1 and 2 parts fails with the change out. Two expectations change from "(failed)" to "(failed: <reason>)".

The lever on the command line now prints: "Exported 1 body …, without Fillet 1 (failed: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.)", exit 0.

Runs so far:
- At 1419887a: model 736 passed, 0 failed, 4 ignored; engine 446 passed, 0 failed.
- At ed3b9d0a: facade 33 passed, 0 failed, 5 ignored. Its a_worker_that_never_replies test waits the full 900 s hang limit.
- Build of all targets: clean, at 67d86493.

## The architect's reading of the kernel change (N-085), 23:27, before any run of mine

Read: `git diff main...step2 -- vendor/csg_brep/src` (165 lines in
`topology/edgeuse/p3.rs`, a flag in `kernel.rs`) and the commits' messages. The
kernel's own tests and the volumes table before and after wait for the release check.

- **The cause is the kernel's and is well found.** `CreateUVTrimCurve` gives a seam its
  two trims only when the drop itself returns two curves, and the drop sees the seam
  only within its point-solve tolerance (a hundredth of the edge's, 1e-11 mm for an
  edge from a STEP file). A seam line 8.7e-10 mm off the parametric seam got one trim
  for both uses and the loop folded. Neither the importer nor the tessellator is wrong.
- **The repair's rule is sound for a seam by topology**: an edge its face uses twice
  has two sides whatever the drop says, and the existing binormal test chooses each
  use's side. "Within the zone tolerance" is the kernel's own measure of one place,
  not a loosened figure.
- **What is not yet shown, and was asked of the engineer at 23:28** (answers by reading
  now, changes and runs after the release check):
  1. An edge its face uses **once**. The third commit exists because offering both
     sides to such an edge lying exactly on the seam made a half bore approximate
     (`review_h_edge_grids`, "Z opposite"). It now excludes only the exact case; the
     same edge a hair off the seam is still offered both sides. If the binormal chose
     wrongly at 0 it has not been shown to choose rightly at 1e-9. Either a cell
     holds it or the repair is restricted to seams by topology.
  2. Whether the once-used case repairs any of the 35 cells at all. If not, the
     smallest repair is the seam by topology alone (the brief: nothing else in the
     kernel changes).
  3. The edge's tolerance is raised to `moved_by * 1.01` when the far side is chosen:
     how large it can get, whether the kernel's own two-curve path does the same,
     and what reads it afterwards.
  4. The period found by trying a quarter, a third and a half of the natural domain
     against a thousandth of the zone tolerance: which surface needs it, which test
     fails without it.
  5. Cost: nine samples of the curve and the surface for every edge use whose drop
     is one curve, on every surface, before the surface is asked whether it is
     periodic. The periodic test goes first; the volumes table's CPU figure is set
     beside `main`'s (314 s on the tree of `holes6`).
- Three kernel commits, the second and third each made after a test elsewhere failed
  (a revolve 2e-6 mm from its axis; the half bore). That is the pattern of a rule not
  yet stated at its right width, which is why 1 and 2 are asked before the runs.
- The other pieces, read by their hand-back only so far: the read-back compares the
  count of solids, the volume and the area (piece 3); every part of the release
  check goes out and back within 1e-8 relative, 12 of 21 bodies differing in the
  sixth decimal, which the brief's "to the digits recorded" did not foresee and is
  accepted as measured (piece 4: a file is measured exactly on import, the part by
  the kernel is not, as the changelog already says of the clamp); the words (piece
  5). They go to a reviewer with the rest when the kernel part is settled.
