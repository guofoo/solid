# Up to Next from every side, and the window's words (decision N-090)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-082, N-083,
N-087, N-088 and N-090 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid last night, finished all
three with every volume equal to a hand figure, and gave it 21 of 25 for "it does what it
says", 21 of 25 for "it tells the truth" and 15 of 20 for "a SolidWorks user needs no
guide". The pass mark of the whole is 90 of 100 and the product stands at 85. Two engineers
have the large findings (names of faces; the sketch). The rest is yours: one false refusal,
and a list of words and small behaviours, each cheap, that together are points. The report:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/by-hand-6-on-v0.33.1.md (findings 3, 7
and 8, and the list "Reached for and not found"). The parts:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/by-hand-6/ .

## What must be true (the rulings; they say what, not how)

1. **A Hole with Up to Next builds from every side (finding 3).** `hub-tapped-utn-fail.solid`:
   a revolved hub with a bore of 20 and a keyway; Plane 1 at Right +30; Sketch 4 with one
   point at (0, 25); Hole 2, Tapped M5, Up to Next, drilled radially through the hub's wall
   into the bore. It is refused: "Up to Next meets the curved face (the side of Revolve 1
   along Line 6) again before the whole profile clears the curved face (... Line 4). Choose
   Blind or Up to Face." With the plane at Right -30, at Front +30 or at Front -30 the same
   hole builds exact, and Blind 15 from Right +30 reads 93,529.607, which is right. So it
   is the side, and the keyway is on one side of the bore. **Find the cause first**, with
   that file in a test, and write it in two sentences: which face the check believes the
   drill meets again, and why from this side only (the keyway's faces; a seam of the
   revolved surface; the bands that guard an uncertain trim, which were narrowed yesterday
   for a bore whose far side is flat: `crates/engine/src/extrusion_end/first_wall.rs`,
   `first_wall/band.rs`, and the Hole's `drill_next_depth` in `extrusion_end.rs`). Then
   the hole builds exact from all four sides with the same volume, and what was refused
   rightly yesterday is still refused: a tool that comes within the triangles' chord
   tolerance of a wall behind the first; the sphere cases at overlaps of 0.001, 0.01 and
   0.03 mm; the check after the cut that compares every stock face outside the first wall
   (`crates/model/tests/up_to_next.rs`, `up_to_next_drills.rs`, `holes_from_planes.rs` all
   still pass). The neighbours: the hole over the keyway itself (it leaves into the
   keyway's slot); a bore with two keyways; the same on a Revolve of 180 degrees; a cut in
   place of the Hole.
2. **The status never says a feature failed while it is being checked (finding 7).** After
   Redo of a failed chamfer the status reads "Hole 1 failed. 2 features wait for it" while
   the rows read "(checking)", and then it settles. While a build is out, the status says
   that it is being built; "failed" is said when the build has said so.
3. **Words that say what is so (finding 7).** "The rest of Hole 2 is built without it":
   say what was left out and what was built. A depth typed for a cut whose End is Mid
   Plane says "Blind depth 4 mm" while End stays Mid Plane: the words name the End that
   is set.
4. **A panel shows the fields of what is being made (finding 8).** With Fillet or Chamfer
   pressed first, the panel shows the fields of the feature that was selected before. A
   tool's panel is the tool's from the moment it is pressed, and empty of another
   feature's values.
5. **Two rows cannot have the same name (finding 8).** A rename to a name another row has
   is refused in words; a new feature never takes a name that is in use; an older file
   that has two rows of one name opens, and says so once.
6. **Plane is a command like the others (finding 8, decision N-087).** Pressed with nothing
   selected it made Plane 1 from Top at 0 at once. Pressed with nothing selected it asks
   what to pick (a face, a base plane from its list, or two parallel faces) and waits;
   with a selection it works as today. Every demo script that presses Plane with a
   selection still passes unchanged.
7. **Rebuild is in every feature row's menu**, not only where a build was given up: it
   builds the feature and what follows it afresh. A designer looks for it there (it is
   Ctrl+B where they come from): add that key if the window's keys allow it, and say so.
8. **What a click will pick is shown before the click.** The designer needed four tries
   and about six minutes to pick a hidden inside edge for a Fillet. Find out what the view
   shows under the pointer today while a pick tool is active (a highlight of the face or
   the edge that a click would take; nothing). If nothing: the face or edge that a click
   would pick is lit while the pointer rests on it, in every tool that picks, and the
   status names it. The pick itself costs a fraction of a millisecond since yesterday
   (an index over the drawn mesh), so this can be done on every pointer move. And say in
   the status of a pick tool, once, that the right button offers Select Other.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. Tests where the logic lives.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA , on branch `words3`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/words3
- Two other engineers are at work. One gives faces lasting names through a cut and a
  mirror (the engine's `names.rs`, `exact/names.rs`, `bindings.rs`,
  `app/src/finish/face_sketch.rs`). One is in the sketch (degrees of freedom, Sketch
  Mirror of points, a diameter across a centreline, feature commands pressed in an open
  sketch; `app/src/sketch_*`, `dimensions.rs`, `crates/model/src/document/sketch*`).
  Where you must change a file one of them lives in, make the smallest change and name it.
- The window asks the engine and the document what a pick is, and never works it out for
  itself (decision N-089); a test, `app/src/tests/seam.rs`, fails if it does. Everything a
  person does goes through the window's input queue (`app/src/deferred_input.rs`).
- **Change nothing under `vendor/`.** A change to the kernel or its facade is reviewed by
  the architect itself (decision N-085). If the cause of ruling 1 is there, stop at the
  cause, write it down with the smallest case, and hand back.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `words3` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: bullets under a new heading at the very top of `CHANGELOG.md`,
  `## v0.33.5: Up to Next from every side, and the window's words (2026-12-03)` (if another engineer's heading is above it when you merge, yours goes above theirs) (create it if it is
  not there; another engineer may have: then add yours). Leave `docs/` and `AGENTS.md` to
  the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about three hours. Order: 1, 8, 2, 3, 4, 6, 5, 7. When time runs short, stop at a
  clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
shows it; for ruling 1, the cause in two sentences, the volume from each of the four
sides, and that yesterday's refusals still refuse; for ruling 8, what was shown before and
what is shown now; the table of volumes' lines that differ, if any; the files you share
with others; the demo scripts you changed, each with its reason; what you did not do.
