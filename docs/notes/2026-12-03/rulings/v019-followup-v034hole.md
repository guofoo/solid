Your Up to Next is in daily use: a designer drilled a tapped hole through a hub's wall into
its bore with it last night, from a plane, and the volume matched a hand figure to the last
digit (one side of four was refused falsely; that is repaired and on `main` as v0.33.3, in
`first_wall.rs` and `first_wall/band.rs`: read that commit, `e68c249f`, it is in your
code). You are back for the next version, and the first thing in it is yours. You are in
the same worktree, on a new branch `v034hole`, cut from today's `main`.

## What changed since you were here (read the changelog from the top down to v0.32.1)

- v0.33 "Command first" (decision N-087): press the command, then pick; a command applies
  as soon as it has what it needs. v0.33.2: the window asks the engine and the document
  what a pick is and never works it out for itself (decision N-089, `PickedSurface`,
  `docs/ARCHITECTURE.md` "What the window asks"); a test, `app/src/tests/seam.rs`, fails
  when it does. v0.33.3: the status names what is under the pointer before a click; Plane
  pressed with nothing selected asks and waits. v0.33.4: sketch changes; file version 36.
- A Hole can be repeated where it stands with features after it
  (`Document::repeats_in_place`, v0.33.2).
- A clicked value is stored rounded to 0.000001 mm, and what the window shows is what the
  file holds (decision N-086). Time never decides whether a feature exists; nothing is
  chosen silently (N-088).
- After `git merge main`, build every target, tests included
  (`cargo test --release --offline --no-run`).

## The work: a Hole straight on a round face (v0.34, decision N-091)

Read the entry for v0.34 in `docs/ROADMAP.md` (steps 1 to 4 and 7 of its demo script are
yours) and decisions N-080, N-082, N-083 and N-091. Three by-hand sessions in a row
reached for this: a designer clicks the round outside of a hub, presses Hole, and is told
to make a plane, a sketch and a point first (v0.32). Four commands for one hole.

What must be true:

1. **Hole on a cylinder's face drills at the point clicked**, square to the cylinder's
   axis and through it. With the round face selected and Hole pressed, or Hole pressed
   first and the round face clicked then (N-087). The hole is drawn at once, where it is,
   on the part (as From two edges draws it).
2. **Two numbers hold it, and a person can read and change both**: **From end**, the
   distance along the cylinder's axis from an end of the round face, and **Angle**, about
   the axis. The click gives their first values (N-086); typing moves the hole. The panel
   says in words from which end the distance is measured, by the name of what is there
   ("from the top of Revolve 1"), and from what direction the angle; a button takes the
   other end. Say how you chose the zero of the angle so that a person can predict it,
   and show it in the view.
3. **It follows the face.** The hole keeps its two numbers when the cylinder is made
   longer, wider or moved (the face's lasting name). When the face is gone the Hole fails
   with its reason and passes the body on (N-050), and Replace Reference takes another
   round face.
4. **Depth: Blind**, from where the axis meets the face; **Up to Next**, through the wall
   it first enters and no further (into a bore, into a keyway's slot); **Through All**,
   out of the far side. The same list as every Hole.
5. **Simple and tapped holes.** A counterbore or a countersink wants a flat seat and says
   so, in the words of v0.32. A cone, a ball or a torus is refused in words that name the
   way that works (Plane, Sketch, Point, Hole). The inside of a bore (a hole from the
   inside out): make it work if it is the same code, otherwise refuse it in words.
6. **It repeats like any Hole**: a Circular Pattern about the cylinder's own axis (four
   holes round the hub) is the designer's next click; Linear Pattern along the axis;
   Mirror; each with features after it.
7. **Exact, with volumes from formulas** you work out and name (the round hole square
   into a cylinder: the closed form you used for v0.32's oil hole, both ends). Every
   acceptance check of the exact path stays; a body is never called exact that was not
   verified. The table of volumes reads as recorded.
8. The window asks the engine what the clicked face is and where (N-089); no kernel type
   in `app`, `crates/viewport` or `crates/model`. Everything a person does goes through
   the input queue.
9. Every older file opens to the same part. What is stored for such a hole takes the next
   free file version when you merge (36 is taken; another engineer takes 37 today for
   names of faces: read how `crates/model/src/file.rs` chooses, and say which you took).

The neighbours, each tested: a point near the end of the cylinder, so that half the drill
misses (refused or built, with words); the round face of a Fillet (a quarter cylinder);
a cylinder that a keyway or a seam has split into two faces, with the hole across the
split; a cylinder lying along X, along Z and at a slant; two such holes that meet inside;
the hub made higher and its bore larger; Roll Back, Undo and Redo; a file saved and
opened; the Hole's row edited (From end, Angle, the size, the depth).

The demo script: `demos/v0.34.sh` in the style of `demos/v0.32.sh`, steps 1 to 4 and 7,
on a hub your script opens or makes itself, with volumes against hand figures. Another
engineer writes steps 5 and 6 (a Fillet's edges changed; Delete with what is built on it)
on a part of their own; whoever lands second merges `main` and joins the two into the one
script. The same for the changelog: the heading
`## v0.34 "Straight on the part" (2026-12-03)` at the very top of `CHANGELOG.md`, your
bullets under it (what a person can now do, how, and what is left out: a spot face, a Hole
on a cone, picking another face to measure From end from).

## Where others are

- One engineer finishes lasting names of faces through a cut and a mirror (the engine's
  `names.rs`, `exact/names.rs`, `bindings.rs`, `app/src/finish/face_sketch.rs`); it lands
  within the hour: merge `main` again before you hand back.
- One builds the rest of v0.34: Delete with what is built on it, and a Fillet's or a
  Chamfer's edges changed after it is made (the document's delete and fillet code,
  `app/src/tree_menu.rs`, the Fillet's panel).
- A reviewer reads v0.33 to v0.33.2, read-only.
Where you must change a file one of them lives in, make the smallest change and name it.

## The rules, as before (read them again)

- Edit files only in this worktree and in your report folder
  (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019 ).
  Tools may write where they normally write. `../mp/makepad`, `../mp/relax` and `../solid`
  are read-only; the main checkout and the other worktrees belong to others.
- No network requests of any kind. No installs. No external crates. Builds are offline, with
  `CARGO_BUILD_JOBS=6`.
- Start the app only with its window hidden and folders of your own
  (`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks`).
  Stop every app you start with `./target/release/solid-remote N quit` and confirm that it
  has gone. Never use kill or pkill. Never press Open, Import STEP, Save As or an Export
  button on a window, and never Save a document that has no path. The demo scripts start
  and stop their own windows.
- Commit on `v034hole` only, with plain `git commit`. Never check out, merge into or commit
  on `main`. Never push. Never rewrite history.
- **Prefer a repair outside the kernel.** A change under `vendor/` is a commit of its own
  that touches nothing else, with what it changes and why, and the facade's tests' totals
  before and after (`cargo test --release --offline -p makepad-csg-brep-model -- --test-threads=1`);
  the architect reads it before the merge (decision N-085).
- A test or a demo script waits for something it can observe, up to the seconds in
  `tools/gate/hang-seconds`, never on a clock of its own.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where
  a change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- Leave `docs/` and `AGENTS.md` to the architect: say in the hand-back what should change.
- Before you hand back, on a release build: `git merge main`, build every target, tests
  included; your demo script five times in a row; `demos/v0.26.sh`, `demos/v0.31.sh` and
  `demos/v0.32.sh` three times each; every other `demos/*.sh` once;
  `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`.
- Timebox: about three hours. Order: 1 to 4 on a hub (this alone is worth handing back),
  then 6, 5, the neighbours. When time runs short, cut scope, stop at a clean commit and
  say what was cut.

## What to hand back

Your last message, and a copy in `report-v034hole.md` in your report folder, at most 350
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: per ruling what is true now and which test or step on the window shows
it, with the volumes and the formulas' names; from which end and from what direction the
two numbers are measured, in the window's words; the file version; any change under
`vendor/` by its hash; the demo scripts you changed, each with its reason; what you cut.
