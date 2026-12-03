`sketch4` is on `main` as v0.33.4 (merge `917d8453`), with file version 36 as you took it:
your "No" had one reason, two branches wanting the same number, and landing order settles
that (the names branch took 37). A designer is using it now. Two things came up since that
are yours, because both are in the sketch and its solver. You are in the same worktree on
a new branch, `sketch5`, cut from today's `main`.

## 1. A file that is opened and saved is the same file (review H, finding 6)

A reviewer who wrote none of last night's code opened and saved all 97 `.solid` files in
the repository. 96 come back byte for byte. One does not:
`docs/notes/2026-12-02/by-hand-5/channel.solid` (file version 31). Open, save; open that,
save: the two texts differ, and a third differs again. Only the coordinates of sketch
points change, by about 9e-9 mm per cycle (-9.000000067506 to -9.000000058782); every
volume is unchanged. On v0.32.2 the first re-save of this file was stable and the second
drifted; on `54451ebb` (before your `sketch4`) the first already drifts. The reviewer
suspects the solver changes of v0.33.1. The review:
docs/notes/2026-12-03/review-h-v0.33-batch.md (finding 6); its probe:
docs/notes/2026-12-03/review-h-probes/zz_review_h_files.rs .

What must be true:

1. **Find the cause first**, on today's `main` (your `sketch4` changed how a sketch is
   solved from where it was: it may have changed this too), and write it in two
   sentences: what moves the points of a sketch that nobody edited, and why in this file
   and not in the other 96.
2. **Opening a file changes nothing in it.** A document that is opened and saved, with no
   edit between, is written byte for byte as it was read, for every file version that is
   written back at its own version, and after the first save for one that is brought up
   to a newer version. A sketch whose stored points already satisfy what holds them, to
   the solver's tolerance, is not moved by being solved again: not at open, not when a
   feature below it is rebuilt, not when another sketch is edited.
3. **What the window shows is what the file holds** (decision N-086): if a stored sketch
   does not satisfy its relations to tolerance (an older file, a file edited by hand), it
   is solved once, the document is marked as changed, and a person is told in the status
   that the sketch was brought into agreement, by how much at most; it is never moved
   silently at each open.
4. The reviewer's test stays, as a test of every tracked `.solid` file (samples, fixtures,
   the by-hand parts under `docs/notes/`): open, save, open, save: the same bytes and the
   same tree. And three cycles more for the files with sketches, to catch a drift that
   starts late.
5. The neighbours: a sketch on a face of a part (its support is rebuilt at open); a sketch
   with a Ring or a Row; one with a typed chain; one that is under-constrained (your
   `sketch4` rule: it stays where a person left it); a sketch with a dimension across a
   centreline; an Undo and a Redo that bring the same bytes back.

## 2. A dimension to a round edge of the part

The designer of last night dimensioned a keyway's depth from the centre of the bore and
then had to change it by hand when the bore grew, because "a support edge can only be
straight, so I could not dimension it from the bore's edge". In SolidWorks a dimension to
a circle goes to its centre, and its panel offers the nearest and the farthest side
(first and second arc condition: Center, Min, Max).

6. **With Dimension, a sketch point or a line and then a round edge of the part** (a
   circle or an arc whose plane is the sketch's plane or parallel to it; also the rim of a
   bore seen end on) gives a distance to the edge's **centre**; the dimension's panel has
   **Measure to: Centre, Nearest side, Farthest side**, beside your **Measure as**. The
   keyway's bottom line dimensioned to the bore's edge with Nearest side stays 2.8 from the
   bore when the bore goes from 20 to 25.
7. It follows the edge as the part changes, by the edge's lasting name (the names of faces
   and rims were made to last through cuts and mirrors last night: v0.33.5, in the
   engine's `names.rs`), and says so in the dimension's words ("to the rim of Revolve 1's
   bore"); when the edge is gone the dimension says what it lost and the sketch stays
   where it was, as a lost straight support edge does today.
8. Two round edges of the part give a reference dimension between their centres, as two
   straight support edges give one today.
9. A round edge that is not in a plane parallel to the sketch (a rim seen from the side,
   which is a line there; an ellipse) is refused in words that say what would work.
10. If the file format changes, take the next free file version when you merge (37 is
    taken; another engineer may take 38 today for a Hole on a round face: read how
    `crates/model/src/file.rs` chooses, and say which you took). Older files open as
    they were.

The neighbours: an arc of a fillet's edge; a hole's rim on the far side of the part; a
rim of a mirrored copy; the designer's hub (`docs/notes/2026-12-03/by-hand-6/hub.solid`):
the keyway re-dimensioned from the bore's edge, then the bore changed; Undo and Redo; the
part rolled back to before the bore exists.

If time is left after both: the thing you cut from `sketch4`, a profile typed as a chain
beside a centreline keeping diameters. Only if it is thin; otherwise leave it and say so.

## Where others are

- One builds a Hole straight on a round face (the Hole's code in `app/src/finish/`,
  `crates/model/src/hole.rs`, the engine's hole and `extrusion_end` code).
- One builds Delete with what is built on it and an Edges mode on a Fillet's panel.
- One repairs review H's other findings (`app/src/commands/picking.rs`,
  `app/src/patterns/attached.rs`, `crates/engine/src/repeat.rs`, the guard tests in
  `app/src/tests/`).
- One changes how tests name their folders in the temporary directory (one line per test,
  in many test files): expect small merges there.
- A designer is trying v0.33.5 by hand; findings in the sketch will come to you next.
Where you must change a file one of them lives in, make the smallest change and name it.
Change nothing under `vendor/`. The window asks the engine and the document what a pick
is (decision N-089); a test, `app/src/tests/seam.rs`, fails if the window works it out
for itself.

## The rules, as before (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `sketch5` only; never `main`; never push; never
rewrite history. A test waits for a fact, never on a clock of its own. The demo scripts
read button names, field order, status texts and click places: if you change any of those,
change the script in the same commit with the smallest change, and list each with its
reason; a script must still check what it checked before. The changelog: a new heading at
the very top of `CHANGELOG.md`, `## v0.33.7: a file that is opened and saved is the same
file (2026-12-03)` (the architect gives it its number at the merge; if another engineer's
heading is above it when you merge, yours goes above theirs). Leave `docs/` and
`AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included (`cargo test --release --offline --no-run`); `demos/v0.22.sh`, `demos/v0.25.sh`,
`demos/v0.30.sh` and `demos/v0.33.sh` three times each; every other `demos/*.sh` once;
`cargo test --release --offline --no-fail-fast`; the model's tests with
`SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; and on the hidden window, with frames
you look at: the hub's keyway dimensioned from the bore's edge and the bore changed.
Timebox: about two and a half hours. Order: part 1 whole (it alone is worth handing
back), then part 2. When time runs short, cut scope, stop at a clean commit and say what
was cut.

## What to hand back

Your last message, and a copy in `report-sketch5.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: the cause of the drift in two sentences and since which change; per
ruling what happens now, shown by which test or which step on the window; how many files
the round-trip test reads; the words of the three choices and of a lost round edge; the
file version if you took one; the demo scripts you changed, each with its reason; what
you cut.
