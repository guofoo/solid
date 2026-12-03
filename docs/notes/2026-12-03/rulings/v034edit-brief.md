# v0.34 "Straight on the part": Delete with what is built on it, and a Fillet's edges changed (decision N-091)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, built in small versions that a person can use. Read
/Users/edwardtan/git/solid-new/AGENTS.md , docs/ARCHITECTURE.md , the entry for v0.34 in
docs/ROADMAP.md (steps 5 and 6 of its demo script are yours), and decisions N-050, N-087,
N-088, N-089 and N-091 in docs/DECISIONS.md.

## Why

Designers with ten years of SolidWorks have built parts on Solid in six sessions. The
product stands at 85 of 100 and its weakest row is "a SolidWorks user needs no guide", 15
of 20. Two things they reached for and did not find are yours:

- **"Delete with children."** Sessions 5 and 6. Delete on a feature that others are built
  on answers "Extrude 1 was not deleted: Union 1 is built on it. Press Shift+Delete to
  remove the whole part." The words are clear and the designer is stuck: to remove a
  keyway with its chamfer they must find and delete each dependent by hand, last first.
- **"Adding an edge to an existing Fillet."** Session 6: the hidden inside edge of a
  clevis took four tries, and when it was picked at last the designer made a second Fillet
  for it, because the first could not take another edge.

The reports: /Users/edwardtan/git/solid-new/docs/notes/2026-12-03/by-hand-6-on-v0.33.1.md
and docs/notes/2026-12-02/by-hand-5-on-v0.32.md . Parts to try things on:
docs/notes/2026-12-03/by-hand-6/ (`hub.solid`, `clevis.solid`, `fins.solid`).

## What must be true (the rulings; they say what, not how)

### Delete with what is built on it

1. **Find first what "built on" means in the document today** (a feature's sketch, a face
   or an edge it names, the body it works on, a repeat's seed, a plane a sketch lies on, a
   reference from a sketch to another part's edge) and where the refusal is decided. That
   meaning is the document's; the window asks for it in a type of its own and never works
   it out (decision N-089; the seam's engineer listed "Delete over a selection" as a rule
   the window still holds: move it behind the document while you are there).
2. **Delete on something that others are built on names them and asks once.** A bar, as
   the bar that asks at close: what will go, by name and in the tree's order ("Delete Cut 1
   and what is built on it: Sketch 3, Chamfer 1?"), with **Delete 3** (the number is how
   many rows go) and **Cancel**. Everything built on those goes too, to the end of the
   chain. A sketch that only the deleted features use goes with them and is named; a
   sketch or a plane that something else still uses stays. When the list is long the bar
   names the first few and says how many more, and the full list is where a person can
   read it (say where).
3. **Yes removes them all in one step that one Undo brings back**, with their names, their
   order and their values; Redo removes them again. Cancel or Escape changes nothing. The
   question is part of the input queue (`app/src/deferred_input.rs`): another command
   pressed while it is asked cancels it, and nothing is deleted that was not named
   (decision N-088).
4. **What merely comes later stays** and is rebuilt on what is left. If one of those then
   fails because the geometry it stood on is gone, it is shown as failed with its reason,
   as today (N-050); it is never removed silently. If you can tell beforehand that it will
   fail, the bar says so ("Fillet 2 comes after it and may fail").
5. **Delete with nothing built on it is as today**, without a question. **Shift+Delete**
   still removes the whole part. Delete over several selected rows asks once, for the
   union.
6. The same for a **sketch** that a feature uses and a **plane** that sketches lie on,
   which are refused today.

The neighbours, each tested: a pattern's or a Mirror's seed (the repeat goes with it); a
Hole at the points of a sketch; a feature in a part that is rolled back; a suppressed
dependent; a dependent in another part (a Convert of this part's edge: named with its
part); the first feature of a part (everything is built on it: say what the bar offers,
and whether that is the same as Shift+Delete); Undo after other edits were made on top;
a file saved after the delete and opened.

### A Fillet's or a Chamfer's edges changed after it is made

7. **With a Fillet or a Chamfer selected, its panel shows how many edges it has and a
   button, Edges** (and "Edit Edges" in the row's menu). Pressed, the view shows the part
   as it was just before that feature, as the feature's first pick saw it, with the
   feature's edges lit, and the status says what a click does.
8. **A click on an edge that is not lit adds it; a click on a lit edge takes it away.**
   What is under the pointer is named before the click (v0.33.3), and Select Other reaches
   an edge behind. The count in the panel follows each click. The last edge cannot be
   taken away: the status says that a Fillet needs an edge and that Delete removes the
   Fillet.
9. **Finish (the button, or Return) applies the new set as one edit; one Undo takes it
   back. Escape or Cancel keeps the feature as it was.** Through the input queue.
10. The edges are stored as the feature stores its picks today (a lasting name where there
    is one), so an added edge survives a resize as the first ones do. An edge of another
    part, or one that cannot be stored, is refused in words.
11. **The result is built as any Fillet**: exact where it can be, with every acceptance
    check; a set that cannot be built (a radius too large at the new edge) fails with its
    reason and passes the body on (N-050), and the edit can be undone. Features after it
    are rebuilt; one that stood on an edge the change consumed fails with its words.
12. Volumes against hand figures you work out (a fillet of radius r along a straight
    convex edge of length L removes (1 - pi/4) r^2 L; say what you used for a round edge).

The neighbours, each tested: an edge that continues an edge already in the set; the same
edge clicked twice (added, then taken away: no change, and Finish makes no edit); a
Chamfer; a Fillet in a part that is rolled back to before it; a Fillet that a Mirror or a
pattern repeats; a Fillet whose edge was made by a Hole (its rim); the designer's clevis:
its two Fillet features made one by adding the second one's edge to the first.

Not in this version, and said in the changelog: a Shell's faces changed the same way;
dragging a feature in the tree.

### The demo script and the changelog

13. Steps 5 and 6 of the roadmap's demo for v0.34, in the style of `demos/v0.33.sh`, on a
    part your steps open or make themselves, with the volumes checked. Another engineer
    (a Hole straight on a round face) writes steps 1 to 4 and 7 in `demos/v0.34.sh`.
    Whoever lands second merges `main` and joins the two into the one script
    `demos/v0.34.sh`; until then keep yours as `demos/v0.34.sh` on your branch.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. Tests where the logic lives: the document's rules in `crates/model`, the
window's behaviour in `app`.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on branch `v034edit`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/v034edit
- Three others are at work. One builds a Hole straight on a round face (the Hole's code in
  `app/src/finish/`, `crates/model/src/hole.rs`, the engine's hole and `extrusion_end`
  code). One finishes lasting names of faces through a cut and a mirror (the engine's
  `names.rs`, `exact/names.rs`, `bindings.rs`, `app/src/finish/face_sketch.rs`); it lands
  within the hour: merge `main` again before you hand back. One reviews, read-only. Where
  you must change a file one of them lives in, make the smallest change and name it.
- The window asks the engine and the document what a pick is, and never works it out for
  itself (decision N-089); a test, `app/src/tests/seam.rs`, fails if it does. No kernel
  type appears in `app`, `crates/viewport` or `crates/model`.
- **Change nothing under `vendor/`.** A change to the kernel or its facade is reviewed by
  the architect itself (decision N-085). If something cannot be done without it, stop and
  say what is missing.
- No change of the file format is expected. If you need one, take the next free file
  version when you merge (read how `crates/model/src/file.rs` chooses) and say which.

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
- Commit on `v034edit` only, with plain `git commit` (no identity overrides). Never touch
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
- Timebox: about three hours. Order: Delete (rulings 1 to 6), then the edges (7 to 12), then
  13. When time runs short, cut scope, stop at a clean commit and say exactly which are
  done.

## What to hand back

Your final message, at most 350 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: what "built on" means in the document, in
two sentences; per ruling what is true now and which test or step on the window shows it,
with the volumes; the exact words of the bar and of the Edges status; the table of
volumes' lines that differ, if any; the files you share with others; the demo scripts you
changed, each with its reason; what you did not do.
