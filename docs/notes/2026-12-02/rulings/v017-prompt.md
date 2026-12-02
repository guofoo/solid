You are an engineer joining Solid: a SolidWorks-class 3D CAD application in Rust on Makepad,
built in small versions that a person can use. Read `AGENTS.md`, `docs/ARCHITECTURE.md`
(above all "Sketches"), `docs/ROADMAP.md` and `docs/DECISIONS.md` (N-024, N-042, N-049)
first. Your version is **v0.17 "Outlines"**. You build it whole: the code, its tests, the
check on the real window, its demo script and its changelog entry.

## The bigger picture

A person draws a rectangle, extrudes it, rounds an edge and drills a hole. Then they change
their mind about the shape of one end. In SolidWorks they delete that side of the rectangle
and draw something else, and the part comes back with its round and its hole. Here, deleting
one side removes the whole rectangle, and a rectangle drawn again in its place is a new one:
every feature above has lost its faces and must be picked again. A tester called this the
thing that blocks a person. The cause is one early decision: an outline exists only because a
drawing tool made it (N-024). Decision N-049 replaces that: an outline is whatever the curves
close. After your version a sketch can be edited like a drawing, and the part built on it
survives the edit.

## Rulings

1. **Outlines are found from the curves.** Every closed chain of lines and arcs that meet at
   shared points is an outline, however and whenever it was drawn: by Rectangle, by Line one
   segment at a time, by a slot, after Sketch Fillet, after one side was deleted and another
   drawn. A circle is an outline by itself. An outline inside another is a hole in it, as
   today. Everything today's tools draw gives the same outlines as before, and so the same
   bodies: the four samples and every demo script build to the same volumes.
2. **Deleting a line removes that line**, and the relations and dimensions that cannot live
   without it; the status says what went ("Deleted Line 3 and 2 dimensions"). One undo step,
   with a name. The points other curves use stay.
3. **An open outline shows.** It is not filled; its open ends are marked in the view; the
   sketch says how many ("The outline is open at 2 points"). A feature built on a sketch
   with no closed outline fails as features fail today, with words that name the sketch and
   say why, and the last good body stays on screen.
4. **Closing it brings the part back.** Draw from one open end to the other, the ends
   snapping to the points that are there: the outline is closed, the feature builds, and
   every feature named after what stayed (the top, the sides along the lines that were not
   deleted, the edges between them) is on its face or edge with no new pick. A feature on
   the side that was deleted says which face is gone (N-042) and is repaired with Use Pick.
   Proof: a 60 by 40 rectangle extruded 10, a fillet on the top edge of one long side, a hole
   in the top; one short side deleted; two lines drawn in its place that meet in a point
   beyond it; the body is a plate with a pointed end, with its fillet and its hole, and no
   pick was needed.
5. **A name does not depend on bookkeeping.** N-042 names a side face by the sketch line it
   comes from. Nothing in a name may depend on the order in which outlines were found or
   drawn: adding a second outline beside the first, or deleting and redrawing a side, must
   not change what the first one's faces are called. Where one feature has several outlines
   and so several tops, say how they are told apart, in a way that survives this.
6. **A branch is reported, never guessed.** Where three or more curves meet in one point,
   that point is marked and the sketch says "Lines branch at a point"; curves that belong to
   no single closed chain are in no outline. Regions between crossing lines are not worked
   out in this version.
7. **Paths and centrelines as today.** An open chain is still what Sweep takes as a path.
   Centrelines are never part of an outline.
8. **A sketch in a document is always solved** (N-024): that stays. Curves that meet share a
   point: that stays.
9. **Files.** Every older file opens to the bodies it had. If what an older file stored as
   its outlines differs from what you find in its curves, say in which cases, and keep the
   body the file had. A new file version is written only when a document needs it.
10. **Not in this version:** Trim, Split, lines that cross without a shared point, Offset.
    Say in the hand-back what Trim would need from what you built.
11. **The demo**, `demos/v0.17.sh`: the proof of ruling 4, with the open state and its marks
    and words in between; a rectangle drawn with the Line tool one side at a time and
    extruded; a second outline added beside the first and the first one's fillet still on
    its edge; a branch reported; undo and redo through all of it; an older file opening to
    the same volume; save, reopen, same bodies.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017
