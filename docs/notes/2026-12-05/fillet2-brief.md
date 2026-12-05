# fillet2: the lever's fillet that fails after a change of size

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a diagnosis first and a repair second, of one finding of a
designer's session last night. You work alone, in a worktree and on a branch of your
own, and a reviewer of the other kind reads and runs your work before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first; then the designer's own steps for the
lever, lines 55 to 65 of
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md ; the
parts are in /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/
(`lever-built.solid` before the change, `lever-changed.solid` after it).

## Why this matters

The designer finished a lever (a web between two bosses, bored, slotted, with an R3
fillet where the large boss meets the web) and then changed its sizes, as designers do
every day. Everything followed and every volume matched the hand figure, except the
fillet: it failed with "The edge is no longer at the stored point. Pick it again.", the
edges it had were called lost, and picked again it was refused with "A 3 mm fillet does
not fit. The distance to the next edge across the face is 0.002 mm", on a step that had
grown from 3 mm to 4. The part ended with a failed row that could not be made good, and
the designer took marks off for it ("it does what it says" and "it tells the truth").
Before the change, the small boss's junction had been refused with "0.004 mm" where the
true obstacle is that the boss stands 1 mm above the web. Three things in that account
may be three faults or one, and nobody has looked.

## What to find out first (about forty-five minutes; write it down before you repair)

Repeat the designer's steps on the hidden window and in a test, from `lever-built.solid`
(the change: the centres' distance 80 to 100 and Radius 15 to 18 in the web's sketch,
the diameter 30 to 36 in the boss's sketch, the web's Depth 10 to 8). Then answer, with
numbers measured on the exact body and in the saved sketches, not reasoned:

1. **What is 0.002 mm (and 0.004 mm) the distance between?** Name the two edges and the
   face. Is it a real gap in the body (a sliver face between the boss's wall and the
   web's rounded end, which the designer drew flush: the same radius about the same
   centre), a distance the check computes wrongly, or the true distance to something
   else? If it is a real gap: where does it come from, to the digit: the sketch's solved
   values as saved (print the centres and radii of the web's arc and the boss's circle
   to 1e-12), the snap that put the boss's circle on the arc's centre, the tolerance the
   solver stops at, or the body's build?
2. **Why was the edge "no longer at the stored point"?** Was Fillet 1's edge kept by a
   lasting name or by a point? If by name, why did the name not find the edge after the
   change, when an edge between the same two faces is there? If by a point, why was it
   not named when it was picked (the status had named it: "Extrude 1 edge (Arc 1 /
   top)")?
3. **Why did the same fillet build before the change and not after**, on the large
   boss, with the same flush geometry?
4. Is the designer's account right in each particular? Say what really happens where it
   differs.

## The rulings, for whichever of these turn out to be faults

- **Sizes the designer made equal are equal in the body.** Two circles of the same typed
  radius about one snapped centre make one flush wall, not a sliver. If the sketch
  leaves them a thousandth apart, the fault is there, and the repair is there, not in a
  tolerance added to the fillet.
- **An edge that is still there keeps its name through a change of size.** One answer to
  "is this named edge found": the build's, on the exact current body (the ruling of
  2026-12-03 for Edges).
- **A fillet is built where it fits, and a refusal says the true obstacle in a figure a
  designer can use**: "the boss stands 1 mm above the web: a 3 mm fillet needs 3" and not
  a distance of 0.004 mm to an edge the designer cannot see. An edge that ends where its
  two faces become flush is an edge a fillet can run along to its end, if the kernel can
  build it; if it cannot, say so in the hand-back with the smallest case, and the
  refusal says that.
- Nothing under `vendor/` changes. If the cause is in the kernel, the hand-back says
  where, with the smallest case, and what the engine can do instead.

If the repair is more than about an hour and a half beyond the diagnosis, hand back the
diagnosis with "No" and what the repair would be.

## Done means (decision N-103)

- The lever as a real document in a test: built, changed as the designer changed it,
  the fillet built or refused in true words; its volume against a hand figure if it
  builds (the designer did not work one out: you do, and check it twice).
- The class, by a table generated from lists, as far as your finding reaches: for
  "equal sizes are equal", pairs of sketch shapes given the same typed size about a
  snapped centre (circle and arc, arc and arc, circle and circle in two sketches) by the
  ways a centre is snapped (the origin, a rim's centre, a point), built and measured for
  a sliver; for "an edge keeps its name", the kinds of junction edge by the changes of
  size that keep it.
- With the repair taken out the tests fail, shown in the hand-back.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/audit , on a new
  branch `fillet2` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/fillet2
- Other engineers are at work tonight in: the sketch's Trim (`crates/model/src/document/
  sketch/trim*`), repeated Holes (`crates/engine/src/bindings.rs`, `hole_copies.rs`), the
  measure of a body (`crates/engine/src/digits.rs`, `exact/` measure), and almost every
  file of `app/src` (how tools hold their picks). Keep out of those files where you
  can, and say in the hand-back where you could not.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- A saved file opens and saves as the same bytes. No file version changes for this
  without saying so and a test that an older file opens.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <a COPY of the file, in your scratch folder> > app.log 2>&1 &` , always with a file
  path; it prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote
  N <command>` (`help` lists them; the demo scripts under `demos/` and `demos/lib/` show
  how fields are typed and edges picked). Never start it by hand any other way: without
  `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The demo scripts
  and the tests start it their own way (command-line exports and crash checks included),
  and that is allowed: run `tools/gate/demos.sh` against `./target/release/solid` itself,
  wrapped in nothing.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five workers. Run the tests of what you touch, the solver
  comparison if you touch the solver (`SOLID_SKETCH_COMPARE=1 cargo test --release
  --offline -p solid-model`), `tools/gate/volumes.sh`, and `tools/gate/demos.sh` on
  EVERY demo once at the end if you changed anything a demo can see.
- Changelog: add a piece under the existing heading `## v0.34.1: repairs only` at the
  top of CHANGELOG.md, before its one list of known problems (a bold line naming the
  piece, then bullets saying what a user can now rely on; what is left goes in that one
  list). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the four answers, each with its measured figures; which were faults
and where each was repaired (the commit); the lever, built and changed, with the
fillet's volume against your hand figure or the refusal's words; the table's cells and
the cells that fail with the repair taken out; tests, volumes and demos run; what is
left, and anything that is the kernel's with its smallest case.
