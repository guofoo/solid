# step2: a STEP file Solid writes, Solid reads back

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a repair of what a diagnosis found in the export of STEP:
the file is right and Solid's own reader refuses it. You work alone, in a worktree and
on a branch of your own. A reviewer who wrote none of it reads and runs your work
before it merges, and the part of it that is in the kernel's facade is read by the
architect in person.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the project's rules).
- The diagnosis: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/stepback-report.md
  (sections 3 to 5 and its list at the end). Its probes are beside it in
  `stepback-probes/`; its whole work folder, while the scratchpad lasts, is
  /private/tmp/claude-501/s/283008210176/scratchpad/stepback/ (the files of section 4
  are in `x/`: `lever-firstround.solid`, `lever-unchecked.step`, `lever-rounded.step`;
  its test is `copy/crates/model/tests/stepback_lever.rs`).
- Decision N-109 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : a fault of the
  kernel is repaired in the kernel, not worked around in the engine.

Setup:
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewA (free; it stands
  detached at an old commit): `git checkout -b step2 main` there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/step2 (make it).

## The fault

`solid --export-step out.step lever-firstround.solid` exits 1 with "No exact bodies to
export. Left out Fillet 1: it would not read back from STEP (Solid 1
'lever-firstround' was left out: tessellating face 10: 128 of 255 boundary edges did
not survive triangulation). Nothing of it was written".

What happens: the part's Fillet 1 fails for its own reason (a lost pick); the export
falls back to the part without it (exact, 24,131.419894 mm3, 18 faces); that body is
written correctly (an independent oracle measures the file at 24,131.419893 mm3, 18
faces, every edge used once each way); and then the export's own read-back check
fails, in the importer's preview mesh (`crates/engine/src/exact/import.rs:235`,
`tess::tessellate`, the error raised at `vendor/csg_brep_model/src/tess.rs:585`).
Face 10 is a plane annulus (outer circle R10, inner circle R5, concentric). The same
file with its coordinates rounded to 1e-8 mm is imported without trouble, and the
modeling body the file was written from was tessellated for display without trouble.
The annulus's points in the file carry z = 1.746e-9 and x = 80.00000000002413. So the
reader's tessellation fails on coordinate noise of 1e-9 to 1e-11 mm, far inside the
file's own tolerance of 1e-5 mm. It was not traced to a line.

## Piece 1: the cause, before any change (write it down first)

Find why the imported annulus loses its boundary and the modeled one does not. Follow
the data: what the importer builds for face 10 (its loops, their edges and vertices,
the circles' single vertices, the surface's frame) beside what the modeling body has
for the same face; where in `tess::tessellate` the 128 edges are lost (the points in
the surface's parameters, the constrained triangulation, the test of which triangles
are kept); and which number of the noise decides it. Put the answer in your scratch
folder as `cause.md`, twenty lines, before you change anything: the line, the
quantity, and whether the fault is the tessellator's (it mishandles something an
importer may legitimately hand it) or the importer's (it builds a face that is not
what the file says).

## Piece 2: the repair, where the cause is

- If the cause is in `vendor/csg_brep_model` (or `vendor/csg_brep`): repair it there,
  **in commits of their own that touch nothing outside `vendor/`**, with the facade's
  own test beside it. A tolerance loosened is not a repair unless you can say what
  the tolerance is a tolerance of and why the new figure is the right one; a
  comparison that should have been relative to the face's size, or made in the
  surface's parameters and not in space, is. Nothing else in the kernel changes.
- If the cause is the importer's (`crates/engine/src/exact/import.rs` and beside it):
  repair it there.
- Held by a table made from lists, of real files written by Solid's own writer and
  read by its reader: the faces a part can have that bound a hole or a ring (a plane
  annulus, a plane face with several holes, a cylinder's band, a cone's band, a
  torus's patch, a face with a hole that touches its outer boundary at a point if the
  modeler makes one) × where the body sits (at the origin; at 80 and at 1000 mm from
  it; turned by an angle that is not a multiple of 90 degrees, so that every
  coordinate carries rounding) × the noise (as written; every coordinate of the file
  moved by a seeded amount up to 1e-11, 1e-9 and 1e-7 mm). Each cell: the file is
  read, the body's volume and area are the writer's body's within 1e-6 relative, and
  the preview mesh closes. The diagnosis's lever is a cell. With the repair out the
  table fails: the count.

## Piece 3: the export's read-back check compares what it read

`StepFile::add` (`crates/engine/src/exact/step.rs`, lines 229 to 237) reads the solid
back and compares nothing: a file that read back as a different body would pass. It
compares the volume and the area read back with the body's own (1e-6 relative, the
figure the engine's own round-trip test uses), and the count of solids. A solid that
fails is left out with words that say which figure differed.

## Piece 4: every part of the release check goes through export and read-back

No test sends the parts of `tools/gate/parts` through export and read-back. One table
in the model's tests does (the list is the directory's, not written out; the samples
too): for each exact root, the file is written, read back, and its volume is the
part's recorded volume (`tools/gate/volumes.txt`) to the digits recorded there; a body
that is approximate is left out with its words. Speed is counted in CPU time if at
all; the test waits on nothing but its own work.

## Piece 5: the words blame what failed

`app/src/export/step.rs`, `add_root`: when a feature failed for its own reason and the
part without it is what could not be written, the message says both, each with its
own reason, and no longer "Left out Fillet 1: it would not read back". After piece 2
the lever's case exports the part without Fillet 1: what does the person read then?
It must say that Fillet 1 is not in the file and why. A table over the ways a root
can be left out or cut short (a failed last feature; a failed feature in the middle;
an approximate body; a body that does not read back, made in a test by a writer that
is deliberately wrong) × one and two roots: the words, the exit status, and what is
in the file.

## Order and time

Pieces 1 and 2 first; they are what the brief is for. Then 3, 4, 5, each in a commit
of its own. About three hours. If the time runs out, hand back what is whole and list
the rest; a kernel change that is half-understood is not handed back as a repair.

## Runs, once, at the end, one at a time, in the foreground of your own turn

Build every target; the facade's own tests if you touched `vendor/csg_brep_model`
(`cargo test --release --offline -p makepad-csg-brep-model`; if you touched
`vendor/csg_brep` itself, say so in the hand-back: that crate is outside the
workspace and its own tests are run by the architect from a copy); the engine's
tests; the model's whole test crate; the app's whole test
crate; `tools/gate/volumes.sh` (every line as recorded: a tessellator that changes a
display mesh must not change a volume, and if a line moves, stop and say so);
`tools/gate/demos.sh` on every demo. `CARGO_BUILD_JOBS=6`; the machine is shared by
five workers: never two heavy runs side by side. Do not leave a run in the background
and end your turn.

## Rules that are not negotiable

Work only in your worktree and your scratch folder; never edit the shared checkout
`/Users/edwardtan/git/solid-new` in place; commit on the branch `step2`, never rewrite
its history, never push. `../mp/makepad`, `../mp/relax` and `../solid` are read-only.
A change under `vendor/` comes as commits of its own. No network requests, no
installs, no new crates. UI code reaches geometry only through `engine`; the UI
thread never blocks. Nothing under `docs/notes/` is edited. By hand the app is
started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file,
in your scratch folder> > app.log 2>&1 &`, always with a file path, and stopped with
`./target/release/solid-remote <pid> quit` (confirm with pgrep that it has gone);
never kill or pkill; never touch a `solid` process you did not start. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path: export and import go by the command line
(`solid --export-step <out> <file>`) and by tests. A test waits for something it can
observe and never on the clock; a test takes its temporary folder from `TempPlace`. A
repair is done when its test fails with the repair taken out. Times from `date`.
Honest reporting: a failure is a failure, a check not run is not run.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
cause in three sentences (the line, the quantity, whose fault); the commits, those
under `vendor/` named apart; the repair and why it is not a loosened tolerance; the
table's lists, its cells and how many fail with the repair out; pieces 3 to 5, a line
or two each with what fails when each is taken out; every sentence and expectation
that changed, old and new; the volumes table (all as recorded, or the lines that
moved); the runs with counts; what is left.
