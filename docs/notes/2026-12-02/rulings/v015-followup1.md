`v0.14.5` is tagged with your repairs in it: fourteen demo scripts and 990 tests pass on
`main`, and the tester who rechecked `v0.14.4` found every one of their eight findings gone or
repairable. Thank you. The owner has told us to keep going down the roadmap. The first item
is the one you left out of the names version with a note on what stood in the way, so it is
yours: **v0.15 "On the face"**.

## The bigger picture

A boss sketched on the top of a plate is left in the air when the plate is made thinner. It
is the last place where an ordinary edit puts something silently in the wrong spot (the Union
now says "The bodies do not touch", which is a notice of the fault, not the cure). And every
tester has asked why a circle sketched on a part and extruded is a separate body until one
Shift-clicks. Both come from the same thing: a sketch on a face does not know its face
(N-021). After your version it does, and the most common thing a SolidWorks user does, sketch
on a face and extrude, gives what they expect and keeps giving it when the part changes.

## In your worktree

You are in a new worktree, `.worktrees/v015`, on a new branch `v015` cut from `main`.

## Rulings

1. **A sketch on a face belongs to that face.** Sketch on Face stores the face's name
   (N-042) with the sketch. After any edit below it (the plate's thickness, a dimension of
   the sketch under the plate, a position, a rotation), the sketch lies in the plane of the
   face with that name, wherever it now is. Proof: a 60 by 40 by 10 plate, a circle of radius
   8 sketched on its top, extruded 8; the plate's thickness changed to 4 and then to 20; each
   time the boss stands on the plate and the volume is the plate's plus the boss's, exactly.
   The same with a pocket: its depth below the face stays what was typed.
2. **Where on the face** follows the rule for holes (N-044): the sketch's place is fixed in
   the frame of the item that made the face and follows the face only along the face's
   normal. A sketch on the side of a plate moves out with that side when the plate is made
   wider, and does not slide along it.
3. **A sketch needs only the plane.** A face that a cut has split in two still carries its
   sketch: both pieces lie in one plane. This differs from a hole, which needs a piece.
4. **When the face is gone, the sketch says so** in the document's words ("Sketch 2: the top
   of Extrude 1 is gone"), as a failed feature does, and what is built on it says that it
   waits for the sketch. It never moves to another face by itself. Select the sketch, pick a
   flat face, **Use Pick**: the sketch is on that face, and the status says what it did, as a
   repaired Hole's does. The same Use Pick attaches a sketch from an older file.
5. **Extrude on a sketch that has a face adds to the body the face belongs to**, with no
   Shift-click, and Extrude Cut cuts that body. What goes into the tree is what "Extrude with
   the body selected" makes today. A person who wants a separate body can still have one: say
   how (one switch, in the place a person would look), and keep "Extrude with the body
   selected" working. A sketch on a base plane behaves as today.
6. **The body a command acts on is the one the view shows.** Another engineer is building
   "roll back" (v0.16): the view can then show the part as it was before some feature, and a
   feature made in that state goes in at that place: it wraps the item shown, and what was
   above stays above. Today the item shown is the top of the part. So do not write "find the
   top of the part" into your code: the new Union or Cut wraps the item whose face the sketch
   is on, and takes that item's place under whatever was above it. With nothing above, that
   is what happens today.
7. **No cycles.** A sketch follows a face of the body as it is below the feature built from
   that sketch. However a person tries to make it follow a face that its own feature made or
   changed (Use Pick on a face of its own boss), it is refused with words, and no build can
   run in a circle.
8. **The preview agrees with the truth** (ruling 6 of the names brief): the preview places
   the sketch where the last exact build found its face, and moves it by what it can work
   out itself where it can (a thickness change). Say what can still flicker. A build never
   changes the document, does not mark it modified and adds no undo step.
9. **Files.** The file version goes up by one, written only when a document has such a
   sketch. Every older file opens to the bodies it had: its face sketches stay where they
   are, as today, until attached with Use Pick.
10. **The seam** as before: no kernel type crosses it, and the app does not look inside a
    name except to show the engine's or the document's words for it.
11. **Not in this version**, but do not close the door on them: projecting a body's edges
    into the sketch, and a dimension from a sketch's point to an edge of the body. They will
    use the reference you are making. Say in the hand-back what each would need.
12. **The demo**, `demos/v0.15.sh`: the plate and boss of ruling 1, made with no Shift-click;
    thinner and thicker; a pocket keeping its depth; the plate turned and the sketch turning
    with it; a sketch on a side face following a width change; the face taken away (delete
    the feature that made it, or shell it open), the message, and Use Pick onto another face;
    an older file with a face sketch building as before; save, reopen, same bodies.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015
