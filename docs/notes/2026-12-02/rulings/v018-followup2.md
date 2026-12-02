v0.18 "Exchange" is merged into `main` and at the gate. The independent reader and the
corrupted-file tests are exactly the proof I asked for, and the owner's folder is ready for
SolidWorks. Thank you. Import was promised as the next version, and it is yours:
**v0.27 "Exchange in": STEP import.** One repair from a code audit comes first.

## In your worktree

You are on a new branch `v027`, cut from `main` (v0.15, v0.17, v0.18, v0.19, v0.20).

## First, a repair from the audit: Save drops what it does not know without a word

An engineer who wrote none of the code audited v0.14.5. They opened a version 9 file with an
extra key at the document level and one on an item, changed a box's width, pressed Save: the
width was saved and both keys were gone, silently (`crates/model/src/file.rs`: the reader
takes the fields it knows, the writer builds the document again). The ruling: a document is
not a place to keep other tools' data, so unknown fields are not kept; but a person is told.
Opening a file with fields this build does not know says so in the status, with how many and
the first few names, and says that Save will not keep them. The archived `pattern_previews`
of old files, which are dropped on purpose, are not reported. One commit, with tests.

## The bigger picture of v0.27

The people this is for have years of parts in SolidWorks. The shortest way for one of them
to judge Solid is to open a part they know: turn it, cut it open, measure a bore, drill one
more hole in it, and send it back. Today Solid can only show what was made in Solid. After
your version it can take in a solid from anywhere and treat it as its own.

## Rulings

1. **Import STEP.** A button beside Open, and the command line: `solid part.step` opens a
   new document with the file's solids in it, and `solid --export-stl out.stl part.step` and
   `--export-step` work on a STEP file as they do on a document. Each solid in the file
   becomes a part in the tree, named as in the file.
2. **Exact.** An imported part is an exact body in the kernel: planes, cylinders, cones,
   spheres, tori, B-spline surfaces (rational too), surfaces of extrusion and of revolution;
   lines, circles, ellipses, B-spline curves. Its volume and area are those of the file. Its
   faces are true faces: a bore picks as one face and Measure gives its diameter.
   Millimetres, centimetres, metres and inches are read and become millimetres. A solid's
   placement in the file is applied.
3. **An imported part is a body like any other.** Move, Rotate, Measure, Section; Fillet,
   Chamfer, Hole and Shell on its faces and edges; Sketch on Face with Extrude and Extrude
   Cut; patterns and Mirror; Union, Cut and Intersect with other parts; Export STL and
   STEP. Its faces and edges have names (N-042) that are the same every time the document
   is opened, so that a hole drilled in an imported part is on its face after save and
   reopen.
4. **The document is whole by itself.** A `.solid` file with an imported part does not need
   the STEP file again. The part's geometry is kept in the document as STEP text for that
   one solid, as your own writer writes it. This is source data, like a sketch's points: it
   is not something a build produces. A new file version, written only when a document has
   an imported part; take the number that is free on `main` when you merge.
5. **Never a wrong body.** An imported solid passes what the exact path asks of every body:
   closed, every face on its surface, every edge used twice; and the volume worked out from
   the file agrees with the built body's to 1e-6. A solid that does not pass is not brought
   in as something else. It is listed with its reason in words a person can act on ("Solid
   3 'Housing' was left out: face 41 lies on an OFFSET_SURFACE, which this version does not
   read"), and the others are imported. If nothing can be imported the document does not
   change.
6. **Round trip.** Every file your writer makes reads back to the same volume, area and
   number of faces. Export, import, export again: the second and third files agree.
7. **Files from other systems.** There is none on this machine. Look first, read-only, for
   `.step` and `.stp` files in `../solid` and `../mp`. Then write the reader for what
   SolidWorks, Fusion, Onshape and FreeCAD write, from the standard and from what is known
   of them: AP203, AP214 and AP242; complex entity instances; seam edges on cylinders and
   spheres; a vertex loop at a cone's apex; pcurves present or absent; names with escaped
   characters; units declared in different ways. Write test files that exercise each of
   these by hand, and say plainly in the hand-back that they are yours and not those
   systems'. The owner will be asked for real files; do not wait for them.
8. **Behind the seam, on a worker.** The window stays live and says what is happening. Say
   what a file of 1 MB and of 5 MB takes.
9. **The demo**, `demos/v0.27.sh`: the five files of your `for-solidworks` folder imported
   from the command line, each volume against its number; in the window, an imported
   bracket with a hole drilled and an edge rounded, cut by a section, saved, reopened with
   the hole on its face, exported to STEP again and read back; a file with one solid that
   cannot be read and one that can; a broken file refused, naming where; a file in inches.
   The Import button's path with the file panel goes into `demos/manual/dialogs.sh`.
10. **Not in this version:** assemblies and their mates, colours, bodies that are surfaces
    and not solids, annotations, IGES.

If time runs short, cut from the bottom of ruling 7, then surfaces of extrusion and
revolution. Rulings 1 to 6 on your own files and on planes, cylinders, cones, spheres, tori
and B-splines are the version.

## How to work

- In work beside you: v0.16 (history, merging now), v0.21 (an exact Shell, in the engine's
  shell code), v0.22 (sketches that refer to the part's edges), v0.24 (reference planes),
  v0.25 (more sketch tools). Yours is the most separate of them: keep it so, and name every
  shared file you change.
- Everything else as in your last brief: tests with their neighbours; the demo scripts'
  texts and click places (a new toolbar button moves others: `demos/v0.12.sh` counts them);
  the changelog entry, README lines, a few lines of `docs/ARCHITECTURE.md`; the release
  checks before you hand back (your demo five times, every other demo once, the whole
  suite; `CARGO_BUILD_JOBS=4`); the timing table; about three hours; and a hand-back that
  **leads with "Can this be merged: Yes" or "No"**, in your last message and in
  `DIR/report-v027.md`.

The environment rules are the ones you were given. Commit on `v027` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018
