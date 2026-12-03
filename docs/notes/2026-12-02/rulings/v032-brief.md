# v0.32 "Holes where a designer puts them" (decision N-083)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, built in small versions that a person can use. Read
/Users/edwardtan/git/solid-new/AGENTS.md , docs/ARCHITECTURE.md , the entry for v0.32 in
docs/ROADMAP.md (its demo script is your target), the entry for v0.31 at the top of
CHANGELOG.md (it says how a Hole at the points of a sketch works for a person), and
decisions N-050, N-065, N-074, N-080, N-082 and N-083 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid today. The first two
things they reached for and did not find, each of which stopped them:

- **"A Hole on a curved face."** An oil hole from the top of a round boss into its bore.
  Hole said "Pick a flat face for the hole on a part of its own". They made a plane, a
  sketch with a circle, a cut, and a Blind depth of 13 worked out by hand; when the boss
  was raised, the cut no longer reached the bore.
- **"Hole From two edges on the edges I wanted."** A plate with a rim joined round its
  edge; four countersunk holes 8 mm in from both edges at the corners. From two edges
  refused every edge: "Pick a named straight edge of the input face." They placed the
  holes by X and Y, and when the plate grew the holes stayed where they were: 23 mm from
  the ends.

The report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md
(findings F5, F7 and F11). The parts: /Users/edwardtan/git/solid-new/tools/gate/parts/
(`pillow-v1.solid`, `cover-v1.solid`).

## What is there to build on

- **v0.31** (on `main`): a Hole at the free-standing points of a sketch; the sketch may lie
  on a flat face or on a reference plane; a point off the part fails the feature and names
  the point; each hole is named by its point (`crates/model/tests/sketch_holes.rs`,
  `app/src/finish/hole_points.rs`, the engine's `hole_shape.rs` and `exact/recipe.rs`).
- **Up to Next along the tool's own profile** (decision N-082) was built today by another
  engineer and is in its merge round; it will be on `main` within the hour, and I will tell
  you when. It finds, for a cut, the gap after the first wall the tool enters, with round
  faces worked out by formula (`crates/engine/src/extrusion_end/{first_wall,cylinder,cap}.rs`
  on branch `upto`). A Hole's "Up to Next" is the same question for a round tool: use
  theirs, do not write a second one.

## What must be true (the rulings; they say what, not how)

1. **A Hole whose point is on a plane away from the part drills to the part.** Its axis is
   the line through the point, square to the plane. The hole starts where that line first
   meets the part, coming from the plane's side, on a flat face or a round one, and its
   depth is measured from there. Where the plane lies does not matter: over the part,
   touching it, or inside it after the part has grown (the designer's boss raised above
   its plane): the hole still starts on the outside of the part. Reverse Direction drills
   from the other side. A point whose axis misses the part fails the feature and names the
   point, as in v0.31.
2. **A Hole has three depths, chosen from a list** (decision N-077): Blind, a length from
   where the hole starts; Through All; and **Up to Next**, through the wall the hole first
   enters and no further (N-082): the oil hole ends in the bore, and follows when the boss
   is raised or the bore is made larger. Today's typed word "through" still works from a
   script and from an older file.
3. **On a round entry** a simple and a tapped hole are made. A counterbore or a countersink
   wants a flat face to seat on and says so in words that name the face.
4. **From two edges takes any straight edge of the part that is parallel to the hole's
   face**, not only the edges of that face: the outer edges of the plate under a joined
   rim, an edge on the far side of a step. The distance is measured in the plane of the
   hole's face, to the edge's projection. An edge that is not parallel to the face, or two
   edges that are parallel to each other, are refused in words that say what would work.
   The hole follows both edges when the part is resized, and a Mirror or a pattern of it
   repeats it as before.
5. **While the edges are picked, the hole is drawn** (F11): the view shows the part with
   the new hole where it is now, not the Hole's input alone, so that nobody thinks the hole
   was not made.
6. **A person who clicks a round face and presses Hole is told the way**: a sentence in
   the status that says a hole on a round face is drilled from a point on a plane over it,
   and which buttons do that (Plane, Sketch, Point, Hole). Hole does not make the plane
   itself in this version: list that under what was left out.
7. Every acceptance check of the exact path stays; a body is never called exact that was
   not verified. The exact volumes are checked against formulas you work out (a round hole
   that enters a cylinder square to its axis has a closed form for both ends: say which
   you used). No kernel type appears in `app`, `crates/viewport` or `crates/model`.
8. Every older file opens to the same part. A change of the file format takes the next
   free file version (30 and 31 are taken today, and another engineer may take 32 for
   countersink sizes: read how `crates/model/src/file.rs` chooses, take the next free one
   when you merge, and say which).

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too: the oil hole off the boss's centre line, so that it enters and leaves at a
slant; a point over the edge of the boss, so that half the drill misses; a plane below the
part with Reverse Direction; two points in one sketch that meet walls of different
thickness; Up to Next where there is no void (a solid block: refused in words, with what
would work); From two edges with one edge of the face and one of the part; the same while
rolled back; Undo and Redo through each; a Mirror of each.

## Two phases

**Phase 1, now:** rulings 1, 3, 4, 5, 6, and ruling 2 for Blind and Through All, with the
list in the panel. Hand back when it is done and checked.

**Phase 2, when I tell you that Up to Next has landed** (I will resume you with a message;
you keep your context): merge `main`, ruling 2's Up to Next on top of their code, the demo
script `demos/v0.32.sh` in the style of `demos/v0.31.sh`, the changelog entry
`## v0.32 "Holes where a designer puts them" (2026-12-02)` at the very top of
`CHANGELOG.md` (what a person can now do, how, and the known problems), and the few README
lines the version makes untrue.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v015 , on branch `v032`, cut from
  `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/v032
- Four other engineers are at work. One repairs small true-ups, among them the countersink
  column of the table in `crates/model/src/hole.rs`, the words of a failed mirrored Hole
  ("does not land on the part") and how a patterned copy of a hole is named: leave those
  to them. One makes patterns of cuts build in time (the grouping of copies in
  `crates/engine/src/exact.rs`, the kernel's mass integral). One merges Up to Next (the
  engine's `extrusion_end*`). One merges sketch habits (the Line tool, the origin, sketch
  rows, a Point clicked on the origin). Where you must change a file one of them lives in,
  make the smallest change and name it.
- **Change nothing under `vendor/`.** A change to the kernel or its facade is reviewed by
  the architect itself (decision N-085). If something cannot be done without it, stop and
  say what is missing.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds.
- Commit on `v032` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where
  a change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- Leave `docs/` and `AGENTS.md` to the architect: say in the hand-back what should change.
- Before each hand-back, on a release build of the branch: every `demos/*.sh` once,
  `cargo test --release --offline --no-fail-fast`, and `tools/gate/volumes.sh` (a recorded
  table of the volume of every part we have: every line that differs is explained; do not
  write the table anew); and for phase 2 your own demo script five times in a row. Report
  honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about two hours for phase 1. When time runs short, cut scope, stop at a clean
  commit and say what was cut.

## What to hand back after phase 1

Your final message, at most 300 words, leading with "Phase 1 can be built on: Yes" or "No"
(and if No, exactly what stands in the way). Then: per ruling, what is true now and which
test shows it, with the volumes and the formulas' names; what you cut; the files you share
with the other engineers; the demo scripts you changed; the checks you ran and their
results; what phase 2 needs from the Up to Next code.
