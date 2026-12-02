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

## How to work

- Five versions are being built at the same time, each by one engineer in a worktree of its
  own, all cut from the same commit of `main` (tag `v0.14.5` plus the roadmap):
  - v0.15 "On the face" (branch `v015`): a sketch on a face follows its face; Extrude on it
    adds to the body by default. Works in the sketch's placement in `crates/model`, the names
    code in `crates/engine`, and the Extrude commands in `app/src/features.rs`.
  - v0.16 "History" (branch `v016`): a failed feature passes its body on; roll back and roll
    forward. Works in the document's evaluation in `crates/model`, the tree and the commands'
    choice of body in `app`.
  - v0.17 "Outlines" (branch `v017`): a sketch's outlines are found from its curves. Works in
    the sketch code of `crates/model` and `crates/engine/src/sketch*`, and `app/src/sketch_*`.
  - v0.18 "Exchange" (branch `v018`): STEP export. Works in `crates/engine/src/exact/` and
    `app/src/export.rs`.
  - v0.19 "Everyday" (branch `v019`): the view without perspective, units and sums in fields,
    a warning for a second copy, a pattern's direction from an edge. Works in
    `crates/viewport`, the panel's fields in `app`, `app/src/disk.rs`, `app/src/patterns*`.
  Stay out of the others' places where you can. Where you must change a file another version
  lives in, make the smallest change, and name it in your hand-back so the merge is no surprise.
- Read `docs/ROADMAP.md` (your version), and the decisions N-040 to N-052 in
  `docs/DECISIONS.md`, before you start. The rulings below say what must happen, not how.
  Where a ruling turns out wrong or deep, do the thin thing, say what stands in the way, and
  list it as a known problem. Do not add a feature nobody asked for; nothing a build produces
  is stored in the document.
- Tests where the logic lives. For every case you make work, name its neighbours (the same
  thing one step to the side) and test them too: three reviews found that fixes covered the
  exact case and not the one beside it.
- The demo scripts read button names, field order, status texts and click places. If you
  change any of those, search `demos/` and change the script in the same commit, with the
  smallest change, and list each in your hand-back.
- Before you hand back, on a release build of your branch: your demo script five times in a
  row; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`. The
  machine is busy with five other builds: a step that times out under load is run again when
  it is quieter and reported as that; any other failure is a failure.
- Measure the exact build of `samples/flange.solid`, `samples/bracket.solid` and
  `samples/plate.solid` with `SOLID_ENGINE_TRACE=1` (v0.14.5 on an idle machine: 926, 954 and
  201 ms) and say what changed and why.
- Write the changelog entry for your version at the top of `CHANGELOG.md`, in the style of
  the entries there: what a person can now do, how, and the known problems. Add or change the
  few README lines your version makes untrue. Leave `docs/ROADMAP.md`, `docs/DECISIONS.md` and
  `AGENTS.md` to the architect: say in the hand-back what should change in them. Add to
  `docs/ARCHITECTURE.md` only what a new engineer must know about your mechanism, in a few
  lines.
- Timebox: aim to hand back within about three hours. When time runs short, cut scope and say
  what was cut. Do not run long to finish everything.
- Commit on your branch as you go. Your hand-back is your last message and a copy in
  `DIR/report.md`. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what
  stands in the way.** Then, per ruling: what happens now, shown by which test or which step
  of the demo. Then: what you cut, what you changed in other demo scripts, the timings, the
  known problems, and the three things a person trying it by hand should try first to break it.

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in DIR (your scratch and report folder, path at the end).
  Tools may write where they normally write: cargo's `target/`, git's metadata for this
  worktree, the app's socket under /tmp/makepad-501. Do not wrap commands in sandbox-exec.
- `../mp/makepad` and `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. The main checkout and the other worktrees under `.worktrees/` belong to other
  engineers: read them if you must, never write there.
- No network requests of any kind. No installs. No external crates.
- Start the app only with its window hidden:
  `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file>` (it prints
  `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or pkill.
  Never press Open, Save As or an Export button on a real window (they open the system's file
  panel on the owner's screen), and never Save a document that has no path. Leave no process
  behind when you finish.
- Commit on your branch only, with plain `git commit` (the configured identity, no overrides).
  Never check out, merge into or commit on `main`. Never push. Never rewrite history.
- Builds are offline, and five other engineers are building on this machine at the same time:
  use `CARGO_BUILD_JOBS=4`. Your `target/` folder starts as a copy of the main checkout's, so
  the platform's crates are already built.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018
