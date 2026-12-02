You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, built in small versions that a person can use. You are in a git worktree of the
project, on a branch of your own, `sketchhabits`, cut from today's `main`. Read `AGENTS.md`
first, then the entries of `CHANGELOG.md` from the top down to and including v0.25 (they
say how the sketch tools work for a person), and decisions N-061, N-071, N-074, N-075 and
N-081 in `docs/DECISIONS.md`.

## Why

A designer with ten years of SolidWorks built three parts on Solid today and said: "No: a
SolidWorks user still needs a guide. The first thing that trips them is the sketch." Their
mark for "a SolidWorks user needs no guide" was 11 of 20, and the pass mark for the product
is 90 of 100. What tripped them in the sketch is a short list, and it is yours. The report,
with their steps: `docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md` (findings F6, F8, F10,
F12, F13, the first line of F14, and the list "What I reached for and did not find"). The
parts they saved are in `docs/notes/2026-12-02/by-hand-4/`.

## What must be true (the rulings; they say what, not how)

1. **A Line keeps its chain through typed lengths (F6).** Line, click the start, type
   `60 0`, Return: the segment is placed and the next one starts at its end, exactly as if
   the end had been clicked. Typed and clicked segments mix freely. A chain that comes back
   to its start through a typed length closes the outline (today it stays "open at 2
   points"); Escape or a double-click ends the chain as today. Each typed segment leaves
   its dimensions as it does now.
2. **The origin can be picked, and a point put on it stays on it (F12).** Where a point
   (the origin, an end, a centre) and a curve are both under the pointer, the point is
   picked. A point clicked on the origin gets a relation to the origin that a person can
   see and delete, not a silent "Fix"; a Centre Rectangle whose centre is clicked on the
   origin is tied to it (today it has 2 degrees of freedom left); so is a circle's centre,
   a slot's, and the middle of a line where the tool offers a midpoint.
3. **A Sketch Row or Ring can be edited after it is made, and Return does not make it
   early (F10).** Return in Count moves to Spacing; only Apply, or Return in the last
   field, applies. A row that exists shows its Count and Spacing when one of its copies or
   its seed is selected, and changing either changes the row (more copies appear, fewer are
   removed, with their relations). If it is thin, a Row takes a second direction with its
   own Count and Spacing (a grid), because the designer made a 5 x 4 grid of vents from two
   rows and could not make it 6 x 4. Rows made by older files keep working. With a point
   among the picked items, Apply Row says in words why nothing was made.
4. **While a sketch is being edited, the part cannot be moved by a slip (F13).** A click on
   a sketch axis showed the part's Position fields, and a number typed for a dimension went
   into Position X and moved the whole part 150 mm; a Rib then failed. In a sketch, the
   part's Position, Rotation and Size fields are not shown and take no input.
5. **A slot drawn with Alt keeps its own relations (F14).** Alt switches off snapping to
   other things. The slot's own tangents, equal radii and parallel sides stay.
6. **Extrude Cut from a sketch on a reference plane takes its part by itself (F8).** With
   one part in the document, or with one part that the outline's prism meets, the cut needs
   no Shift-selected Part row. With two candidates it says which to pick.
7. Words a person reads say what to do next. Where one of the above is refused, the status
   says why in a sentence.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too: three reviews found that fixes covered the exact case and not the one beside
it. Tests where the logic lives. A change of the file format takes the next free file
version (read how `crates/model/src/file.rs` chooses versions; another engineer is taking
30 today, so ask for nothing lower than 31 and say which you took), and every older file
opens to the same sketches.

## Where others are

Six engineers are at work in other worktrees. One builds a Hole at the points of a sketch
and adds a Point tool to the sketch (`app/src/sketch_tools*`, `layout.rs`, `actions.rs`,
`commands.rs`, `crates/model/src/hole.rs`): you will meet them in the sketch tools, so keep
your changes to the Line tool, the snaps, the rows and the fields, and name every file you
share. One repairs Up to Next in the engine. One keeps edited profiles and Revolves exact.
One makes patterns of cuts build in time. One repairs tests and the shutdown in `app/`.
`app/src/main.rs` was split today (decision N-079): it holds only the application's entry,
and nothing of yours goes into it but a `mod` line.

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in your report folder:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits
  Tools may write where they normally write: cargo's `target/`, git's metadata for this
  worktree, the app's socket under /tmp/makepad-501. Do not wrap commands in sandbox-exec.
- `../mp/makepad` and `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. The main checkout and the other worktrees under `.worktrees/` belong to other
  engineers: never write there.
- No network requests of any kind. No installs. No external crates.
- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. The first build compiles the platform's crates and
  takes a few minutes.
- Start the app only with its window hidden and folders of your own:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or
  pkill. Never press Open, Import STEP, Save As or an Export button on a real window (they
  open the system's file panel on the owner's screen), and never Save a document that has
  no path. Leave no process behind when you finish.
- Commit on `sketchhabits` only, with plain `git commit` (the configured identity, no
  overrides). Never check out, merge into or commit on `main`. Never push. Never rewrite
  history.
- A test or a demo script waits for something it can observe, up to the seconds in
  `tools/gate/hang-seconds` (the helpers are there: `GATE_WAIT`, `demos/lib/gate.sh`),
  never on a clock of its own.
- The demo scripts read button names, field order, status texts and click places. If you
  change any of those, search `demos/` and change the script in the same commit, with the
  smallest change, and list each in your hand-back.
- The changelog: bullets under the existing heading
  `## v0.30.7: the repairs for review E and the fourth by-hand session (2026-12-02)`, written
  for a person who uses the app. Leave `docs/` and `AGENTS.md` to the architect.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## Before you hand back

On a release build of your branch: `demos/v0.25.sh` and `demos/v0.30.sh` five times each in
a row; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`; the
model's tests once more with `SOLID_SKETCH_COMPARE=1` (it runs the old sketch solver beside
the new one); and on the hidden window, with grabbed frames that you look at: the pillow
block's profile drawn with typed lengths only and closed; a Centre Rectangle on the origin
dragged (it must not leave the origin); the cover's vent grid made 5 x 4 and then changed
to 6 x 4 by editing a Count.

Timebox: about two and a half hours. When time runs short, cut scope, stop at a clean
commit and say what was cut. Do not run long to finish everything. Order: 1, 2, 4, 3, 6, 5.

## What to hand back

Your last message, and a copy in `report.md` in your report folder, at most 350 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then, per ruling: what happens now, shown by which test or which step on the window.
Then: what you cut, the file version you took if any, the files you share with the Hole's
engineer, the demo scripts you changed, and the three things a person trying it by hand
should try first to break it.
