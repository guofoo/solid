# `sketch10`: what a designer met drawing on `main` (decision N-157, rulings 2 to 5)

To the engineer of `sketch9c` and `sketch9d` (your worktree
/Users/edwardtan/git/solid-new/.worktrees/tester ; both of your branches are in `main`).
Make a new branch there: `git checkout -b sketch10 main`.

## Why

A designer with ten years of SolidWorks drew on `main` this evening, the first person to
use `sketch9` as a user. Their report is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-12/by-hand-12.md (read all
of it: the steps are exact), their parts are in `by-hand-12/parts/` beside it, their
pictures in `by-hand-12/pics/`. Every volume was their hand figure for what the sketch
held and nothing was lost, and they still gave "it tells the truth" 17 of 25: the cue said
one thing and the click made another in three places, and one sentence of the changelog
is false. Decision **N-157** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md rules on
each finding. Rulings (2) to (5) are yours. Ruling (1) (the closing side of a typed
outline keeps its direction) is NOT yours: it is in `relations.rs`, where `solver1` is at
work, and goes to that engineer.

## What is ruled (yours)

**(2) A squared click lands on the axis the cue drew, and the corner it started from does
not move** (the report's finding 3). Line, click (-70,-30), click (-40,-29) (cue "Segment
30 mm, horizontal"), click (-39,-10), Escape: saved (-70, -29.5), (-40, -29.5). The first
corner, clicked on the grid, moved, because the corner is stored where it was clicked and
the Horizontal is added after, so the solver moves both ends to their mean. In the
clicked L the cues said 7, 52 and 31 mm and the sides made are 8.5, 51.5 and 31.5. The
stored corner is the cue's point: the end on the axis through the start, at the length the
cue said. The next cue measures from it. This must end the known problem the changelog
lists ("after a two-degree-squared click the drawn chain shows the corner at the clicked
place"), not reword it. Parts: `lclick-halfmm-repro.solid`, `lclick.solid`,
`channel.solid` (a corner clicked at (48,36) stored at 35.999997).

**(3) Return answers for the Size field wherever the key focus is**, as Escape already
does (finding 2). Line, three corners, type "2O", click (refused, "'2O': O is not a
unit"), Return: "Outline added: 1 vertical, 1 coincident", a triangle closed with "2O"
still in the field. The changelog says that with text the field cannot read neither
Return nor a click makes anything. Every tool that reads the Size field.
`confuse-2O-return-closes.solid`.

**(4) What the cue promises, the click does** (finding 4). A typed end that lands exactly
on another point is not tied to it (known, N-147: stays). But then the cue reads "Segment
0 mm ... The point goes on Point 7 ... and the line ends there", and the click answers
"Outline 1: A path needs at least three different corners" and the chain carries on with
"3 corners". A click on another point that lies where the chain's last corner is joins the
two (the tie the cue names) and ends the line, or closes the outline if that point is the
chain's first corner. And in the Coincident tool, a second click at a place where two
points lie takes the one that is not already picked (today: "No outline selected").

**(5) Small, with these.**
- With a size typed and the pointer on the chain's first corner, the cue said only
  "Segment 40 mm, vertical, 6 corners": the changelog claims the tail "... to close the
  outline on its first corner". Make the claim true.
- Within the 8 pixels of the last corner (they stand, N-150) the words say how to go on
  (move the pointer farther, zoom in, or type a length), not "move the pointer to the next
  corner" to a designer whose pointer is on it; and a size typed there goes in the
  pointer's own direction from the corner (today it goes at 0 degrees whatever is pointed
  at) wherever the pointer's place differs from the corner's.

## Check the rulings against the code before you build

Three rulings of mine on this code were wrong when first written (N-135, N-149, N-153).
If every ruling above holds as written, build. If one does not hold against the code, or a
repair cannot be made without one of the files below, stop and hand back at most 200
words: which, why, and what you would do instead.

## Not yours, do not touch

`app/src/sketch_tools/relations.rs`, `trial_tests.rs` and
`crates/model/src/document/sketch/references.rs` (`solver1`); the health and the status's
making (`app/src/health.rs`, `combine/`: `status1`, in review); the edge names
(`refgone`). The receipt's counts are made in `relations.rs`: if (2) changes what a
receipt counts, say so and leave the counting.

## Done means (AGENTS.md, "Done means")

- Each repair has a test that fails with the repair taken out; show each in the
  hand-back (the test's name and its failing line).
- (2) is a class: a table generated from its lists, on real documents, asserting on the
  **saved file**: starts (on the origin, free, on a corner of the same chain, on a point of
  another outline) by directions (horizontal, vertical) by how the click missed (one
  degree either way, within the snap reach of the axis, exactly on it) by what follows (a
  click, a typed length, the close): the saved corner is the cue's point to the last
  digit the cue shows and the start is where it was; the next cue's length is the made
  side's. Extend the tables you have (`square_tests.rs`, `stay_tests.rs`) rather than
  writing beside them, and no cell of `sketch9`'s tables is dropped or re-recorded
  without its old and new value in the hand-back.
- (4) is a class too: every place a cue ends "... and the line ends there" or "closes the
  outline" against what the click then does, after a clicked and after a typed corner.
- The changelog's section "Lines drawn square stay square, typed or clicked, and a
  Dimension click on nothing says so": every claim true on your head, the known problems
  that this ends removed, and what the designer found and you did not repair listed in
  words that are true.
- On the hidden window, by the designer's own steps: findings 2, 3, 4 and the two of (5),
  each before (the frozen build
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a ) and after, word
  for word with the saved corners.

## Runs (one at a time, in the foreground of your own turn)

The app's whole crate; the viewport's if you touch it; every demo (`tools/gate/demos.sh`:
the sketch tools are on most of their paths); the model's `opens_as_main` and
`sketch_file_roundtrip`. Each log whole, with the commit at its top, in
/private/tmp/claude-501/s/283008210176/scratchpad/sketch10/ .

## Rules that are not negotiable

The app is started by hand only as `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of
yours> SOLID_LOCK_DIR=<a folder of yours> <binary> --remote <a copy of a file, or a new
path, in the scratchpad> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep). **It has no `--help`: `solid --help`, a bare `solid` or any unknown
flag opens a real window on the owner's screen. Never start it in any other form.** Never
kill or pkill an app; never touch a `solid` process you did not start. Never press Open,
Import STEP, Save As, Export STL or Export STEP in a window; never Save a document with no
path. **Never type `patch`** (an alias that fetches from the network: `git apply` /
`git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No network, no installs, no
new crate. `../mp/makepad`, `../mp/relax`, `../solid` are read-only; nothing under
`docs/notes/` or in the shared checkout is changed. Offline builds, `CARGO_BUILD_JOBS=6`.
No test waits on the clock (N-078); a test's temporary folder comes from `TempPlace`. If
the permission check refuses a command, do not work round it: say what was not run. If I
say "stand still", finish the command you are in and start no build, test or app until
"go on". Commit on `sketch10` only; never rewrite history. Times from `date`.

## Hand back

At most 300 words, leading with **Can this be merged: Yes or No**: each ruling in a line
(built as ruled, or what differs and why); each repair's test and its failing line with
the repair out; the tables' sizes and any cell re-recorded with both values; the window's
before and after for each finding; the changelog's claims and known problems changed; the
runs with counts; the head; what you did not do.
