You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. This is review BE:
one piece, `loftnames1`, written by another engineer (a Claude agent) in two stages and a
closing round. You wrote none of it and you start without its author's context. You read
it and run it; you change nothing for good and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/audit   (branch `trial/loftnames1` at `22d6405d`: today's `main` with `loftnames1` merged into it, no conflict)
    evidence folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/

The trial merge is what would land. Against `main` it is 11 files:
`git diff main..22d6405d` (run in the worktree).

Read first: the rules of the house (the block after `---` at the end of this brief; every
line binds you); in the main checkout `/Users/edwardtan/git/solid-new/` (which you read
and never build in or edit) `docs/DECISIONS.md` rows N-284, N-294, N-315, N-319, N-322
and N-329; then in `docs/notes/2026-12-13/` and `docs/notes/2026-12-14/`:
`loftnames1-stage1-handback-opus.md` (the inventory), `loftnames1-stage2-message.md` (what
stage 2 was asked), `loftnames1-stage2-handback-opus.md` (what it says it did, with its
detail file appended), `loftnames1-closing-message.md` and
`loftnames1-closing-handback-opus.md`. The engineer's logs are in
`/private/tmp/claude-501/s/283008210176/scratchpad/loftnames/`.

## The piece

Before it, only the two caps of an exact Loft had names; a reference that ended at a
Loft's side (a Sketch on Face, a Hole's edges, a pattern's direction, a Fillet's or a
Chamfer's pick, a Measure) was held by position and could not say when the side moved.

- **Facade** (`vendor/csg_brep_model/src/names.rs`, 53 lines): a side face has the role of
  curve i of the Loft's first section only where an edge of that face lies on that one
  curve, every sample within 1e-3 mm; none, or more than one, and it has no role. **The
  architect has read and accepted this commit; you need not judge its kernel calls, but
  what it names is yours to test.**
- **Engine** (`crates/engine/src/exact/names.rs`, `edge_match.rs`): a Loft's `Side(i)` is
  "side" along the first section's curve i; "section cap" is a cap the one rule takes as a
  side's neighbour.
- **Model** (`crates/model/src/document.rs`): the words of a Loft's side name its curve
  from the first section's sketch ("Line 2", not "Curve 2").
- **Tables**: `crates/model/tests/loftnames.rs` with `loftnames/faces.txt`; `refsay`'s
  table, in which twelve Loft cells that moved a number in silence now say so, and four on
  bodies of triangles stay silent and are held as such.

## What a review is here

- **Your first line** is "Clean by N-101" or "Not clean" and which fault (N-284). A review
  is clean when it confirms no loss of work and no wrong part or number. **The worst
  thing this piece can do is give a face another face's name**: a reference then follows
  the name to the wrong face in silence, and a feature lands in a wrong place.
- **You judge the branch** (N-322). A fault that is `main`'s by a route this branch does
  not touch is reported apart and does not decide the first line.
- **Replay the known faults, put each repair back out to see its tests fail, go one step
  to the side, and list every probe you did not run.**

## 1. Replay and put-backs

- The two long thin Lofts (a 100 by 4 rectangle to a 2 by 2, and the reverse), where the
  first rule tried named 2 of 4 and 3 of 4 sides by the wrong curve: on a hidden window
  of a release build, each side picked, and Measure's words ("the side of Loft 1 along
  Line N") against where that line of the first section really is.
- Each repair out alone, nothing else running in the worktree, put back and `git status`
  empty before the next: the facade's rule (expect 3 `loftnames` tests, 8 `refsay` faults
  and 2 engine tests to fail); the engine's side arm (3, 12, 2); the model's label (13
  `refsay` lines differ); "section cap" out of the stops (the cell "has changed its
  ends" fails). Say what you got.

## 2. The hand figures

Stage 2's "what the names make possible": a Sketch on Face on a sloping side, extruded
(48); a Hole from two edges (lands at (-3, -2)); a Fillet and a Chamfer of 1 stored with
names (4.292 and 10); Measure's area of a side (309.233); a Fillet on a piece of a split
edge that follows the whole edge when the cut moves off it (1969.142 to 1937.854). Make
each again by your own arithmetic and say whether the test's expected value is
independent of the code under test.

## 3. One step to the side. These are the ones I most want answered.

a. **Other Lofts.** For each of these, every side face: is its name the curve an edge of
   it lies on, or none, and never another curve's? Count named and unnamed. A rectangle to
   a circle; a triangle to a rectangle; a rounded rectangle (lines and arcs) to a
   rectangle; the second section turned 45 and 90 degrees about the Loft's axis; three
   sections; the first section the smaller and the larger; a Loft on an offset plane; a
   Loft cut by another feature so that a side is split in two (both pieces: the same
   name? what tells them apart?).
b. **The first section edited after a reference is made.** A Sketch on Face on a side and
   a Fillet on a side's edge; then, in the first section's sketch: a line moved; a line
   deleted and drawn again; a line added before the others; the outline drawn again in
   another order. The name is an index into the first section's curves: does a reference
   then follow the same face, or say that it changed, or land on another face in silence?
   The last is the fault that would make this review not clean. Undo and Redo of each.
c. **Files of the tag.** Parts saved by v0.34.4 (its binary is kept at
   `/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`) with a reference to
   a Loft's cap and with a Fillet on a Loft's side edge: each opens and builds the same
   volume here; saved again, what changed in the file. The model's
   `every_tracked_part_round_trips` passes.
d. **Each kind of reference on a named side through a save, a reopen, Undo and Redo.**
e. **Bodies of triangles** (a Loft that falls back to triangles): no name is given, and
   the window says nothing false about it.

## 4. Runs (serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

- the engine's whole crate (`-p solid-engine`; about 400 s);
- the facade's crate by package (`-p makepad-csg-brep-model`: about 40 minutes; start it
  as a background task of yours while you read, and let it finish);
- the model's `loftnames`, `refsay`, `refgone`, `chamferend`, `release_reference`,
  `part_references` and the test `every_tracked_part_round_trips`;
- the app's `edge_edit::tests::promises` and `combine` (`-p solid -- <filter>`);
- `tools/gate/volumes.sh`; `tools/gate/demos.sh` with every demo script that uses Loft
  or Sweep, and `demos/v0.34.sh`.

Not the model's or the app's whole crate: the architect runs everything once on the
merged tree.

## 5. The changelog

The piece "A Loft's sides have names" and its "Still open (Loft and Sweep names)" match
what you saw, in words a user of the app would read.

## Practical

- The app has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real
  window on the owner's screen. Start it only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
  a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. Never press Open, Import
  STEP, Save As, Export STL or Export STEP; never Save a pathless document. End every
  window with the remote client's `quit` and see it gone. Never `kill` or `pkill`
  anything; other `solid` processes and other agents' runs on this machine are not yours.
- The export forms take the output first (`--export-step out.step in.solid`). Tests of a
  vendored crate run by package (`-p <name>`), not by manifest path.
- A temporary probe (a test file, a log line, a repair taken out) is in the worktree only
  while nothing else of yours runs there and is taken out straight after; `git status` is
  empty at the end.

## Hand-back

`report.md` in your evidence folder and your last message (at most 500 words): the first
line as above; the replay; the put-backs' counts; the hand figures; each side step with
what it read (3a as a table of Lofts by named and unnamed sides, 3b by edit and outcome);
the runs with counts and seconds; what is `main`'s, apart; every probe you did not run;
`git status` empty and nothing of yours running.
