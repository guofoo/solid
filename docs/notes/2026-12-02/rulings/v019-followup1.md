`v0.14.5` is tagged with your view and panel work in it: fourteen demo scripts and 990 tests
pass on `main`. Thank you. The owner has told us to keep going down the roadmap. Four small
things that testers asked for by name sit in or beside your part of the code, and together
they are a version: **v0.19 "Everyday"**.

## The bigger picture

None of these four is hard, and each is something a SolidWorks user does in their first ten
minutes and finds missing: a Front view that is a true elevation, typing "1in" or "20+5"
into a field, being told that a file is already open elsewhere, and running a row of holes
along an edge. They are the difference between "it works" and "it feels like a tool I know".

## In your worktree

You are in a new worktree, `.worktrees/v019`, on a new branch `v019` cut from `main`.

## Rulings

1. **The model view has no perspective** (decision N-051). The app starts that way, the six
   standard views are true elevations, and turning the view by hand keeps it so. A
   **Perspective** button among the view buttons, with an icon in the style of the others,
   turns perspective on and off; it is a way of looking, not saved. Picking, the handles,
   the section plane and its arrow, Measure, Fit and zooming at the pointer all work the
   same in both. The sketch view is as it is today. The demo scripts click at places worked
   out for the old view: change each with the smallest change that keeps it testing what it
   tested, and list them. Do not keep the old scripts alive with a hidden switch back to
   perspective: they must test what a person gets.
2. **Fields take units and sums.** Every field that takes a length reads "12mm", "1.2cm",
   "0.5in", "1 in", "2ft", and sums with + - * / and brackets: "3+4", "60/2", "2*(3+4)",
   "1in+2mm". A bare number is millimetres, as today. Every field that takes an angle reads
   "90deg" and "1.5708rad"; a bare number is degrees. After Return the field shows the value
   in millimetres or degrees. What cannot be read is refused in the words fields use today,
   naming what was not understood ("'12mn': mn is not a unit"). One reader, in one place,
   with its own unit tests; every numeric field of the panel goes through it, a dimension's
   Value too. Counts (a pattern's number of copies) take whole numbers and sums, no units.
3. **A file that is open elsewhere.** Opening a document that another running copy of Solid
   has open says so, before anything else, and offers the choice a person expects: open it
   anyway, or not. The command line's path and the Open button behave the same. A copy that
   crashed must never leave a file that cannot be opened: say how you know the other copy is
   still running. The refusal of a Save over a file changed underneath, which exists, stays.
   The warning is words in the window, not a system dialog.
4. **A pattern's direction from an edge.** With a straight edge picked, Linear Pattern runs
   along that edge. The pattern remembers the edge by name (N-042), so it follows the edge
   when the part changes, and says which edge is gone when it is, as a fillet does. The
   panel shows that the direction comes from an edge and lets a person go back to X, Y or Z.
   Proof: a plate with one slanted side, a hole, a row of four holes along the slanted edge;
   the slant changed; the row follows. For a pattern of a whole body and for a pattern of a
   hole or cut alike. The engine already resolves a named edge for Fillet: use that, and do
   not look inside a name in `app`.
5. **The demo**, `demos/v0.19.sh`: the six views as true elevations (two parallel edges at
   different depths land on the same pixels, checked on a frame); Perspective on and off; a
   box sized with "1in" and "20+5" and a rotation typed as "90deg", and a refusal; the same
   file opened by two copies, the warning, and both answers; the row of holes along a
   slanted edge and the slant changed.
6. **Not in this version:** saved preferences, a choice of display units, named views.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
