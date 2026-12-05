# Review X: `cpaxis` before its merge (a Circular Pattern never guesses its axis)

To reviewer Q (you reviewed `picks` and replayed it; you know `app/src/visit/` and its
tables). A Codex engineer has repaired the worst finding of the ninth by-hand session
on the branch `cpaxis` and says it can merge after independent review. You are that
review, read-only: you fix nothing and commit nothing.

- The engineer's brief, with the rulings: 
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/cpaxis-brief.md
- Its hand-back, with the architect's reading at the end:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/cpaxis-handback.md
  Its logs and pictures: /private/tmp/claude-501/s/283008210176/scratchpad/cpaxis/
  (take nothing from them on trust).
- The designer's account: line 33 of
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md ; the
  part: `docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid`.
- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA . First
  `git checkout --detach e26b9aa9` there (commits `b2af3f03` and `e26b9aa9`, cut from
  `main` at `1e01e088`), then build (`CARGO_BUILD_JOBS=6 cargo build --release
  --offline -p solid -p solid-remote-client`).
- A build of `main` at `1e01e088` to compare with (it holds `picks`):
  /private/tmp/claude-501/s/283008210176/scratchpad/reviewR/mutant/bin2/main-1e01e088/solid
  (another reviewer's; use your branch's `solid-remote` with it; if it will not start,
  build your own from `git archive main` in your scratch folder).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewX (make
  it). The report goes there as `review-x-cpaxis.md`, probes in `probes/`.

## One thing known before you start

The brief's ruling 2 said a straight edge has no axis and is refused. That was the
architect's error: on `main` a straight edge IS the axis of a Circular Pattern (the
pattern turns about the edge's own line) and a round edge was not one. The branch, as
briefed, refuses a straight edge at the click. It will be corrected in the second
round (a straight edge gives its line; a round face or round edge its axis). Do not
spend time proving it; do say what `main` does with a straight edge picked together
with the seed, and what the branch does with an older document that names one (open,
build, save: the same volume and the same bytes?).

## What to do, in this order

1. **The designer's bushing on the hidden window**, branch beside `main`: Hole 1
   selected, Circular Pattern pressed. The words in the status and in the panel; that
   nothing is built and the saved bytes are unchanged while it waits (Save is allowed
   on a copy that has a path); the bore's round face clicked: the count, the volume
   against 42229.9156 (work it yourself, twice); saved, reopened.
2. **Every way of giving the axis and of not giving it**: a round face and a round
   edge picked with the seed, and clicked after; X, Y, Z from the list; a flat face,
   empty space, a round face of another part, a face of the seed's own copy; Escape
   ("Circular Pattern cancelled", the selection what it was). A cone, a ball (which has
   no one axis), a torus, a fillet's face, an arc that is not a whole circle, an
   ellipse or a spline edge, a round edge on a slant. Two round things picked with the
   seed (which axis?). Each: what is said, what is built, the volume against a hand
   figure where it builds.
3. **Nothing lands silently in a wrong place**: for each seed kind (a whole body; a
   Hole on a flat face; a Hole drilled into a round face, which the brief lets take
   that face's axis by itself; an Extrude Cut; a counterbored Hole; a row of a Linear
   Pattern) on parts drawn on Top, Front, Right and one turned so that its axis is no
   world axis: is there any route by which a pattern is built about an axis nobody
   gave? Preselection, the menus (a row's menu, a face's menu), the keyboard, Redo of
   an undone press, a second press while it waits, the command pressed while the
   exact build is still pending.
4. **The picks rules on the new stage** (your ground): every way of leaving the wait
   (Escape, another tool, a menu command, Delete and its Cancel, Undo, a click on a
   tree row, Return in a Properties field (your R2), a sketch opened): the selection
   never changes at a tool's end, the status says the tool ended (your R1), the
   exhaustive match of your R3. The engineer says the generated exit and menu tables
   passed 2,604 and 2,997 cells: is the new stage in their lists by construction (take
   it out of the list: do the counts fall?) or by hand?
5. **After it is built**: Properties' Axis field names what it turns about and offers
   X, Y, Z and Use Pick; each change is one undo step and loses nothing (picked to X
   and back; Use Pick on another round face; Use Pick refused on a flat face); with
   the history rolled back before the pattern and forward; after the face it names is
   renamed (the second commit), removed (the bore filled: what does the row say?) or
   changed in size.
6. **No file changes its meaning**: every tracked `.solid` that holds a Circular
   Pattern (`grep -l` for the kind under `tools/gate/parts`, `samples`,
   `crates/model/tests/fixtures`, `docs/notes/*/by-hand-*/parts`): opened on both
   builds, the volume, and the bytes after a save with no edit, the same.
7. **Put the repair back** (the default about Y) in a private copy: the engineer says
   112 of 180 cells fail. Then the two smaller repairs of `e26b9aa9` each alone.
8. **The engine's change** (`crates/engine/src/bindings.rs`, `repeat.rs`; another
   engineer is at work in `bindings.rs` on repeated Holes): read it; does anything
   change for a pattern that already existed?
9. **What changed in the demos and the tests** (`git diff main...e26b9aa9 -- demos
   crates/model/tests app/src/patterns/tests.rs app/src/visit/tests`): v0.7, v0.11 and
   v0.26 now press Y, v0.20 has new words: does each check no less than it did? Each
   changed expectation: is it what a ruling asks?
10. **The runs**, once: the app's whole test crate, the model's and the engine's
    tests, `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo.

## What a finding is

A wrong part or number, or work lost, first; then a pattern built about an axis nobody
gave, by any route; then a sentence that is not true; then a habit of `main` taken
away; then the code (`app/src/patterns.rs` grew by 120 lines: is the waiting stage
Mirror's, shared, or a second copy of it?). Each finding CONFIRMED on the window or by
a test, or SUSPECTED by reading, with the steps and the file, and whether `main` does
the same.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; private copies
for repairs taken out. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is
shared by five workers. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> ./target/release/solid --remote <a COPY of a file, in your scratch folder> >
app.log 2>&1 &`, always with a file path, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone); never kill or pkill; never touch a `solid`
process you did not start. The demo scripts and the tests start the app their own way,
and that is allowed. Never press Open, Import STEP, Save As, Export STL or Export STEP
in a window, and never Save a document with no path. A check that a body is exact uses
the display worker's final answer. Times from `date`. Wait for your own runs to end.
Honest reporting: a probe not run is listed as not run.

About an hour and a quarter.

## What to hand back

At most 300 words: first line **"Clean"** (no loss of work, no wrong part or number,
no pattern about an axis nobody gave, no sentence that is not true) or what holds the
merge; the findings worst first, a line each; the bushing beside `main`; the repairs
put back; the runs; the path of the report, which lists every probe not run and why.
Hand back as before; if that way is closed to you, send the same text with SendMessage
to "main".
