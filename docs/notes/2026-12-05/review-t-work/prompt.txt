# Review T: the branch `trim2` before it merges

You are reviewing one branch of "Solid", a SolidWorks-class 3D CAD application in Rust
on the Makepad framework. You wrote none of it; its author is an engineer of another
kind (a Claude agent), and you start without its context, which is the point. This is a
read-only review: you find faults by reading and by running; you fix nothing and commit
nothing. Read /Users/edwardtan/git/solid-new/AGENTS.md first; then the brief the engineer
was given, /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/trim2-brief.md (its
five-point ruling is what the branch is held to); then its hand-back,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/trim2-handback.md .

## Why this matters

A designer could not make the most ordinary outline in mechanical design (two circles
joined by two tangent lines, trimmed to one closed outline) the ordinary way: Trim
refused to cut at a tangent point, and where it did cut it dropped the Tangent relations.
This branch is the repair, and it is the first thing the next designer's visit will try.
It rewrites Trim (`crates/model/src/document/sketch/trim.rs`, 322 lines changed) and it
**changes the sketch's solver** (`crates/engine/src/sketch/solver.rs`, 46 lines: a
Tangent whose point is tied to both curves is solved differently). Every saved sketch
in every part goes through that solver each time a file is opened. The author ran the
solver comparison on five files. A sketch that solves a hair differently is a part
whose volume changes without a word, in files that are already saved. Last night a
reviewer of your kind found nine faults in work that six reviewers of the authors' kind
had passed; that is why you have this.

## What you have

- A git worktree of your own, detached at the branch's head, commit `84127167`:
  /Users/edwardtan/git/solid-new/.worktrees/reviewB . `git diff main...HEAD` is the
  change. Edit nothing there except throw-away tests and scripts, which you remove before
  you finish; the worktree ends clean (`git status --short` prints nothing). Build first:
  `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`.
- OUT_DIR, your scratch folder:
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT . Write your report
  there as `review-t.md`, as you go; probes under `probes/`.
- A binary of `main`, already built, read-only (do not build there):
  /Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid (and `solid-remote`
  beside it). To run `main`'s tests, make an archive of `main` in OUT_DIR
  (`git archive main | tar -x -C ...`) with a target folder of its own.
- The designer's parts: /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/
  parts/ (`lever-trim-refused.solid`: the sketch at the refusal; `lever-built.solid`: the
  part made the long way round), and the designer's steps in `notes-running.md` beside
  that folder (lines 55 to 57).

## What I want, in this order (about sixty minutes by the clock; use them)

**1. The known fault, replayed by you, on the hidden window.** From
`lever-trim-refused.solid` (a copy): Trim the two inner arcs. One closed outline? Every
Tangent still in the saved file? The area against the closed form (work it out
yourself, twice: two circles of diameter 30 and 20, 80 apart, joined by their outer
tangents). Then the designer's change (the distance 80 to 100, the diameter 30 to 36):
still one closed outline, still tangent, the area against your closed form; Extrude 10
and read the volume. What the status said at each Trim, word for word: is every word
true, and is everything that went named? Then the same from a blank sketch, drawn as a
designer would: Circle, Circle, two Lines snapped to the circles, Tangent four times,
Trim twice.

**2. The solver, which is where a silent change would be.**
- The whole comparison: `SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release
  --offline -p solid-model --no-fail-fast` (about twenty minutes; start it early, in the
  background, and probe meanwhile). Passed and failed.
- Every saved part, on `main` and on the branch: for every `.solid` file under
  `crates/model/tests/fixtures/`, `tools/gate/parts/`, `samples/`,
  docs/notes/2026-12-03/by-hand-8/parts/ and docs/notes/2026-12-04/by-hand-9/parts/ ,
  every sketch's solved points (to 1e-9), its count of what still holds it free, and
  what it says is redundant; and every visible body's volume. A line per file that
  differs; the count that do not. A file that opens and is saved without an edit is the
  same bytes on the branch as on `main`.
- Read the 46 lines. When exactly does a Tangent take the new path, and what did those
  sketches do before? Build three sketches that take it and were valid before (a line
  tangent to a circle with its end on the circle; an arc tangent to a line at their
  shared end, as Sketch Fillet makes; a tangent arc chain) and compare `main` and the
  branch: the same solution, the same degrees of freedom, the same redundancy?
  `tools/gate/volumes.sh` on the branch: every line as recorded?

**3. The faults put back, by your own hand** (in a copy of the branch in OUT_DIR, its
own target folder): "a tangent touch is not a meeting"; "a trim drops the curve's
relations"; "a new end is not tied where it was cut"; and the solver's change reverted.
For each, the tests that fail and how many of the table's 127 cells.

**4. One step to the side of the table** (read
`crates/model/tests/trim_meetings/trim_table.rs` and say what it does not walk; then walk
it, by a throw-away test or on the window):
- an arc tangent to an arc, inside and outside; a line tangent to an arc exactly at the
  arc's end; three curves through one point; a circle with one meeting only (what does
  the refusal say?); a click exactly on a meeting;
- a Trim next to a Sketch Fillet's corner; of one side of a rectangle (its Horizontal,
  Vertical and equal-length ties); of a Slot's arc; of a curve that carries a dimension
  to its end, to its middle, its length, its diameter (does a diameter stay a
  diameter?);
- a Trim of a linked copy (Sketch Mirror, Row, Ring, Offset) and of its source; of a
  centreline, and by a centreline as the cutter; of a projection of the part's edge, and
  by one as the cutter (a reference must not be cut: what is said?);
- in a sketch on a face of a part, with a point tied to the part;
- Trim, then Undo, Redo, Undo: the saved bytes each time; Trim, Save, reopen: the same
  outline, relations and degrees of freedom; a Trim while the part rebuilds;
- the two things the author lists as left ("crossed neighbours are still split, and
  pieces lose their line ties if the kept piece goes later"): what does a designer see,
  and does the window say it?
- after any of these: is the count of what holds the sketch free true (drag-free means
  fully fixed: compare with relations added by hand), and is anything added that a later
  Tangent or Coincident by the designer is then called redundant against?

**5. What changed for older work**: `demos/v0.25.sh` and `demos/v0.33.sh` each change a
line, `crates/model/tests/sketch_more.rs` twelve, `app/src/sketch_ui/picking/tests.rs`
five: list each old and new expectation and say whether the new one is right by the
ruling. Run `tools/gate/demos.sh` on EVERY demo (about twelve minutes; it is the
sanctioned way to run them: each in a folder of its own, command-line exports and crash
checks included, against `./target/release/solid` itself, wrapped in nothing) and the
app's test crate (`CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid
--no-fail-fast`).

## Rules that are not negotiable

- Read-only for the product code: change no file under `app/`, `crates/`, `vendor/`,
  `demos/`, `tools/` or `docs/` in the worktree, and commit nothing. Faults are put back
  only in your copy under OUT_DIR. `../mp/makepad`, `../mp/relax` and `../solid` are
  read-only. No network requests, no installs, no external crates.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared with four other
  workers.
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=<OUT_DIR>/data SOLID_LOCK_DIR=<OUT_DIR>/locks <path to>/solid --remote
  <a COPY of the file, in OUT_DIR> > app.log 2>&1 &` , always with a file path; it prints
  `[makepad-remote] pid=N`. Drive it with the `solid-remote` beside it: `solid-remote N
  <command>` (`help` lists them; `demos/v0.25.sh`, `demos/v0.33.sh` and `demos/lib/` show
  how a sketch is drawn, related and trimmed on the window). Never start it by hand any
  other way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's
  screen. The demo scripts and the tests start it their own way, and that is allowed.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path. Open copies, never the repository's own files.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`) and takes its
  temporary folder from `TempPlace`.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What I want back

OUT_DIR/review-t.md, written as you go. **Its first line says whether `trim2` can merge:
"Clean" if you confirmed no loss of work, no wrong part or number and no saved sketch
that solves differently, or what holds it.** Then: findings worst first, each with file
and line, a scenario an engineer can repeat, CONFIRMED or SUSPECTED, and its severity
(loss of work, wrong geometry or numbers, wrong behaviour, cosmetic); parts 1 to 5 in
the order above; every probe you did not run. Keep a copy of each throw-away test under
OUT_DIR/probes and remove it from the worktree.

Your final message is a digest of at most 300 words: the first line as above, the
findings in a line each with their severity, the lever's figures, the solver comparison
and the count of saved files compared, the two clock times read with `date` at the
start and the end, and the full path of your report.
