# edges2: the Edges tool's length, its figures and its lost edges

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a repair of two findings of a designer's session last night
in the Edges tool (the tool that changes which edges a Fillet or a Chamfer has). You
work alone, in a worktree and on a branch of your own, and a reviewer of the other kind
reads and runs your work before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first; then the designer's steps: lines 23 to
25 and 62 to 64 of
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md ; the
parts are in /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/ and
its `old/` folder (`old/clamp-built.solid`, `lever-built.solid`, `lever-changed.solid`).

## Why this matters

A designer trusts a CAD program by its numbers, and checks each one. On a clamp whose
bore had been made larger, the Edges panel said "Picked: 2 edges, 73.396 mm in all" for
two rims that are 73.396 mm each (146.792 together), while the pointer resting on one
rim read "55.548 mm" and, after one was taken out, "17.848 mm": three figures for one
thing, and the sum wrong. That is a wrong number on the screen, which this project
counts against "it tells the truth". On the lever, after a change of size, the same
panel said "The edge through 10.983270187058348, 5, -10.216054815733694 and 1 more are
gone": a machine's number where the designer needed a name. And Take Away Lost was
refused ("A Fillet needs an edge, so Fillet 1 keeps this one") until a new edge had
been added, without saying that was the order.

## First, say what really happens (about twenty minutes; write it down)

Repeat the designer's steps on the hidden window. For the clamp: what are the "2
edges": two rims, or two pieces of one rim? What are 55.548 and 17.848 (they sum to
73.396)? Which function wrote each of the three figures, and from which body (the
display's triangles, the exact body, a stored figure)? A designer's account has been
wrong before in a way that shaped a ruling: if this one is, say so and apply the ruling
to what is true.

## The ruling

1. **One function gives what an edge is and how long it is**, from the exact body, and
   the pointer's line, the panel's "Picked: ..." and the row's caption all read it. What
   a click picks is one edge; what the panel counts is what clicks picked; the length
   said for N edges is the sum of the N lengths the pointer says for each. While the
   exact body is not there yet, the figure is said to be approximate in the words the
   window already has, or not said.
2. **Every figure the window shows goes through the window's number writer**
   (`crate::show_within`, `crates/engine/src/digits.rs`): no raw `{}` of a float reaches
   the status, the panel or a caption. Hold it by a test that walks the window's
   messages for an unformatted float (`tests::sources` walks the sources for other
   seams: a walk of the same kind for `format!` of an `f64` without the writer, with the
   exemptions listed and reasoned, or a table of the messages built from real
   documents: your choice, say which and what it does not reach).
3. **A lost edge is named as the designer knew it**: by the name it had when it was
   picked ("the edge between Extrude 1 and Extrude 3"), and by a place only when it has
   none, in three decimals.
4. **A command about lost edges is there whenever one is lost, and a refusal says the
   order**: when taking the lost away would leave the Fillet none, the words say what
   to do first ("pick the edge to keep, then Take Away Lost"), before the press and
   not only after it.

## Done means (decision N-103)

- The clamp as a real document in a test: bore 20 to 24, Edges on Chamfer 1, and the
  panel's words against a hand figure (each rim is the circle of diameter 24 less the
  arc a 2 mm slit takes: 24 pi - 24 asin(1/12) = 73.396, and two are 146.792; work it
  out yourself and say if the part differs).
- A table generated from lists: kinds of edge (a line; a whole circle; a rim cut by a
  slit into pieces; an ellipse where a bore meets a slope; a spline) by how many are
  picked (1, 2, several of mixed kinds) by where the figure is read (pointer, panel,
  caption): each cell a built document, the three figures equal and equal to a hand
  figure.
- The lever after its change: the panel's words for the lost edges, with no raw figure.
- With each repair taken out the tests fail, shown in the hand-back.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/<WORKTREE> , on
  a new branch `edges2` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/edges2
- Where to look: `app/src/parts.rs:205` (`picked_note`), `app/src/edge_edit.rs`,
  `crates/model/src/document/finish_edges.rs:121`, and the engine's edge names.
- **Another engineer is rewriting how the window's tools hold their picks**, in almost
  every file of `app/src` (its first stage is on `main`: commands read their inputs
  through `State::inputs()`). Put the logic in `engine` and keep your change in the
  window to the calls; another engineer is diagnosing the lever's Fillet itself (why
  the edge was lost): the loss is not yours, the words are.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch. If
  the work cannot be done without it, that is a hand-back of "No" saying what is needed.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- A saved file opens and saves as the same bytes. No file version changes for this.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <a COPY of the file, in your scratch folder> > app.log 2>&1 &` , always with a file
  path; it prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote
  N <command>` (`help` lists them; the demo scripts under `demos/` and `demos/lib/` show
  how rows are pressed, fields typed and edges picked). Never start it by hand any other
  way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The
  demo scripts and the tests start it their own way (command-line exports and crash
  checks included), and that is allowed: run `tools/gate/demos.sh` against
  `./target/release/solid` itself, wrapped in nothing.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five workers. Run the tests of the crates you touch, the
  app's whole test crate, and `tools/gate/demos.sh` on EVERY demo once at the end (about
  twelve minutes).
- Changelog: add a piece under the existing heading `## v0.34.1: repairs only` at the
  top of CHANGELOG.md, before its one list of known problems (a bold line naming the
  piece, then bullets saying what a user can now rely on; what is left goes in that one
  list). Every demo or test whose expectation changes is listed in the hand-back with
  its old and new words. Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commit; what really happens on the clamp (the three figures and
where each came from); the one function; the clamp's words against the hand figure;
the table's cells and the cells that fail with each repair taken out; how the "no raw
figure" rule is held and what it does not reach; the lever's words; tests and demos
(N of 34); every changed expectation, old and new; what is left. Timebox: about two
hours.
