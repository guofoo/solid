# v0.34 "Straight on the part": Revolved Cut (decisions N-091 and N-093)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, built in small versions that a person can use. Read
/Users/edwardtan/git/solid-new/AGENTS.md , docs/ARCHITECTURE.md , the entry for v0.34 in
docs/ROADMAP.md (step 8 of its demo script is yours), and decisions N-050, N-076, N-087,
N-088, N-089 and N-093 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built a stepped shaft on Solid two hours ago. For
its retaining-ring groove they reached for Revolved Cut, which every SolidWorks user has
under the hand, and it is not there: a Revolve of a sketch makes a new part, so the
groove took a second Revolve body, two parts selected, and a Cut of bodies. It worked,
and the volume was right (60,790.341 mm3); it cost an extra part, an extra step and a
tree that reads "Cut 1 (Revolve 2, Sketch 2)" by accident, not by intent. The report:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/by-hand-7-on-v0.33.5.md (finding 6).
The part: docs/notes/2026-12-03/by-hand-7/shaft-v1.solid and `shaft.solid`.

## What must be true (the rulings; they say what, not how)

1. **Find first what a Revolve does with its result today, and what Extrude and Extrude
   Cut do**: when each makes a part of its own, when it joins the part its sketch belongs
   to or lies on, how Extrude Cut chooses what it cuts (a cut from a sketch on a free
   plane "found the fins by itself"), and what the **Separate body** tick does. Write it
   in four sentences in your hand-back. Revolve Cut is to Revolve what Extrude Cut is to
   Extrude, with the same rules; do not invent a second set.
2. **Revolve Cut**: a command beside Revolve, as Extrude Cut is beside Extrude. A closed
   profile revolved about its axis is removed from the part or parts that Extrude Cut
   would cut for the same sketch. Pressed with a sketch selected, pressed first and then
   the sketch picked (decision N-087), and pressed while still in the sketch, as Revolve
   can be. It asks for its axis as Revolve does (a centreline, a line, the sketch's own
   axis; the same list, the same words). Fields: **Angle** (360 by default, any angle
   Revolve takes) and Reverse, as Revolve has them.
3. **Its row in the tree** reads as an Extrude Cut's does, and its input can be edited
   the same way (Edit Sketch, the angle, the axis). Roll Back, Undo and Redo, Suppress,
   Delete: as for an Extrude Cut.
4. **A Revolve whose sketch belongs to a part** (made by Sketch on Face on it, or on a
   plane through it) **adds to that part as an Extrude of the same sketch would**, with
   the same Separate body tick, if that is what Extrude does today (ruling 1). If Revolve
   differs from Extrude there, make it the same and say what changed for a person.
5. **Exact, with volumes from formulas**: a groove of width w between radii r and R
   removes pi (R^2 - r^2) w. The designer's shaft: journal 20 dia, a groove 1.5 wide and
   18 dia at its bottom, 5 from the end: 60,879.877 before, **60,790.341** after
   (89.535 removed). A V groove (a triangle revolved); a round-bottomed groove (a
   semicircle: half a torus, by Pappus); a partial groove of 90 degrees; a bore opened
   from the end with a stepped profile. Every acceptance check of the exact path stays;
   a body is never called exact that was not verified; the table of volumes reads as
   recorded.
6. **What it must refuse or say**, in the words Revolve and Extrude Cut already use where
   they have them: a profile that crosses its axis; a profile that meets no part (it cuts
   nothing: say so, and make nothing); an open profile; a cut that leaves the part in two
   pieces (the notice of decision N-076); a cut that removes the whole part.
7. **It repeats like a cut**: a Linear Pattern of a groove along the shaft, a Mirror of
   it, with features after it (`Document::repeats_in_place`), if a cut by Extrude does;
   test three grooves at a pitch of 4 against the formula.
8. The window asks the engine and the document what a pick is (decision N-089); no kernel
   type in `app`, `crates/viewport` or `crates/model`; everything a person does goes
   through the input queue. Older files open to the same part. If the file format
   changes, take the next free file version when you merge (38 is taken; two other
   engineers take numbers today: read how `crates/model/src/file.rs` chooses and say
   which you took).
9. **The demo script and the changelog.** `demos/v0.34.sh` is on `main` with the Hole's
   steps (it runs `demos/lib/v034-cylinder-hole.py`); another engineer adds a Fillet's
   edges and Delete. Add yours as step 8 in the same style, on a shaft your step makes or
   opens itself: the groove by Revolve Cut pressed inside the sketch, the volume against
   the formula, then the groove's bottom diameter changed and the volume again. Whoever
   lands second merges `main` and keeps every step. The changelog: your bullets under
   the heading `## v0.34 "Straight on the part" (2026-12-03)` that is at the top of
   `CHANGELOG.md` on `main`. And one line in the README where Revolve is described.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too: the axis a centreline that is not through the origin; the axis the edge of
the profile itself; the sketch on a face of the part and on a plane; two parts on the
axis; the profile changed so that it no longer meets the part (the feature fails with
its reason and passes the body on, decision N-050); a file saved and opened.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v019 , on branch `revcut`, cut from
  `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/revcut
- Others at work. Delete with what is built on it and a Fillet's Edges mode (the
  document's delete code, `app/src/tree_menu.rs`, the Fillet's panel). The sketch: a
  clicked point tied to its curve, Undo inside a sketch, Hole pressed in a sketch
  (`app/src/sketch_tools/`, `app/src/sketch_ui/`); dimensions and the solver
  (`app/src/dimensions.rs`, `crates/engine/src/sketch/`). A review's repairs in
  `app/src/commands/picking.rs` (the rule that a command never builds on another
  command's picks: your command must obey it too) and `app/src/patterns/`. The names of
  faces and a sketch belonging to its part (`crates/engine/src/names.rs`, `bindings.rs`,
  `app/src/finish/face_sketch.rs`): that engineer is making a boss from a "fixed" sketch
  join its part; keep your ruling 4 to Revolve and name what you share. The status while
  a part is checked (`app/src/refresh.rs`). Where you must change a file one of them
  lives in, make the smallest change and name it.
- A test takes its temporary folder from `TempPlace` (decision N-092).
- **Change nothing under `vendor/`.** A change to the kernel or its facade is reviewed by
  the architect itself (decision N-085). If something cannot be done without it, stop and
  say what is missing.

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
- Commit on `revcut` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: the heading `## v0.34 "Straight on the part" (2026-12-03)` at the very top of
  `CHANGELOG.md`, your bullets under it, written for a person who uses the app (what they
  can now do, how, and what is left out). Another engineer writes bullets under the same
  heading; whoever lands second merges `main` and joins them. Leave `docs/` and `AGENTS.md`
  to the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Check rulings 2, 3 and 5 on the hidden window, with frames you look at (a section of
  the groove), not by unit tests alone.
- Timebox: about three hours. Order: 1, 2, 5, 3, 6, 9, 4, 7. When time runs short, cut
  scope, stop at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the four sentences of ruling 1; per ruling
what is true now and which test or step on the window shows it, with the volumes and the
formulas; what changed for a person in ruling 4, if anything; the file version if you
took one; the files you share with others; the demo scripts you changed, each with its
reason; what you did not do. Do not hand back while a check is still running.
