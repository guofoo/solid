`v0.14.5` is tagged with your STL and saving fixes in it: fourteen demo scripts and 990 tests
pass on `main`. Thank you. The owner has told us to keep going down the roadmap, and the next
piece in your area is a version of its own: **v0.18 "Exchange": STEP export**.

## The bigger picture

The people this is for use SolidWorks. Until a part made here can be opened there as a real
solid, with its cylinders as cylinders and its rounds as rounds, Solid is a place to try
things and not a tool in anyone's work. STL cannot do that: it is triangles. STEP is the file
every CAD system reads. No kernel we looked at reads or writes it (the trial in
`docs/DECISIONS.md`), so the writer is ours, over the exact bodies that v0.6 brought in. The
owner will open your files in SolidWorks: that is the real test, and it happens after you
hand back, so the file has to be right without it.

## In your worktree

You are in a new worktree, `.worktrees/v018`, on a new branch `v018` cut from `main`. Your old
branches are merged and gone.

## Rulings

1. **Export STEP** from the window (a button beside Export STL, with an icon in the style of
   the others) and from the command line: `solid --export-step out.step part.solid`. Every
   visible part of its own goes into one file, as Export STL chooses them today.
2. **True geometry.** Each exact body is written as a closed solid with its real surfaces and
   curves: planes, cylinders, cones, spheres, tori, and whatever else the kernel holds for
   blends, lofts and sweeps (as B-spline surfaces if that is what they are). Not triangles.
   Millimetres. The part's name in the tree is the solid's name in the file. A part's own
   position and rotation are applied, so the file shows what the view shows. Choose the
   application protocol that SolidWorks, Fusion and FreeCAD all read without complaint (AP214
   or AP242 with an advanced B-rep) and say why.
3. **A body that is only "about" is left out** (decision N-052): it is not written as facets.
   The status and the command line say which parts were left out and why, in the words the
   build state row uses. If nothing can be written, no file is made and the export is refused
   with that reason. The same for a part that has failed.
4. **The file is what the body is.** You have no outside reader here, so prove it three ways:
   - Structure: every reference resolves, every edge of a shell is used exactly twice and in
     opposite directions, every face's bounds lie on its surface, every vertex lies on its
     edges, within the tolerance the file states.
   - An independent reading: a small reader, written for the tests and sharing no code with
     the writer, reads the file text back into faces and works out the volume and the surface
     area from the file alone. They agree with the engine's for the body to 1e-6 relative.
   - The four samples, and one body of each kind the exact path builds (box, cylinder,
     sphere, cone, torus, extrude with arcs, revolve, a cut, a union, fillet, chamfer, shell,
     hole, a pattern), each go through both.
   If a tool that reads STEP is already on this machine (look, read-only: for example
   `freecadcmd`, `gmsh`, a Python with OCC), use it as a fourth check and say so. Install
   nothing and launch no application with a window.
5. **Behind the seam.** The engine offers the export; `app` hands it the recipe as it does for
   the exact build and never sees a kernel type. It runs on a worker: the window stays live,
   the status says what is happening and then "Exported N bodies to <file>".
6. **Never a half file.** Written beside the target and renamed, as Save does. Failure leaves
   no file and any older file untouched (you fixed the same for STL).
7. **The old project** (`../solid`, read-only) had STEP in its plan (milestone M4): look
   there for a writer, a reader, research notes or sample files before you start. Code may be
   copied if it fits; name the source commit in your hand-back so it can go in
   `docs/DECISIONS.md`.
8. **Not in this version:** import. It is the next version, and it will want your test
   reader's cases, so say in the hand-back what a real reader needs beyond it. Colours and
   assemblies are also not in this version.
9. **The demo**, `demos/v0.18.sh`: the four samples exported from the command line; each file
   checked for its header, units and closed shells, read back by the test reader and its
   volume compared with the body's; a document with one exact part and one that is "about"
   (more than 32 copies in a pattern will do) exporting one body and naming the other; a
   document with nothing exact refused, and no file left. The button's path with the file
   panel goes into `demos/manual/dialogs.sh` beside Export STL, with the substitute reply.
10. **For the owner.** Put the four samples' STEP files, and one part that has every surface
    kind you write, in `DIR/for-solidworks/`, with a short `README.md` there saying what each
    should look like and its volume, so the owner can open them in SolidWorks and compare.
