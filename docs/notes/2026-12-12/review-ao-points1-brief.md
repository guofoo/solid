# Review AO: the branch `points1`, read by an engineer who wrote none of it

From the architect, 2026-12-12. You are a reviewer on a 3D CAD application in Rust (the
project is at /Users/edwardtan/git/solid-new). The branch was written by an engineer of
another kind than you (a Codex agent); you start without its context, and that is the
point. You change nothing in the repository: findings only.

## What the branch is

`points1` repairs what a designer met by hand on the tagged build v0.34.2: a Line whose end
was typed (`36.0555 33.69`) landed on another outline's open end to the eye, was not joined,
and the Coincident tool's second click at that place said "No outline selected", so the
designer found no way to join the two ends. Decision N-188 and the brief gave three rulings:

1. The Coincident tool's second click takes, among the points within the pick's reach of the
   click, the nearest one not yet picked. "No outline selected" is never said of a click
   that is on a point.
2. A typed end that lands within what reads as nothing (0.0005 mm) of an existing point that
   a click there would have joined is joined to it exactly as that click would be; the
   receipt says so and gives the length and angle the side then has. Further off, the end
   stays where it was typed, unjoined, and nothing is said of a join.
3. Two ends made Coincident close the outline. **Not built, as the brief allowed:** the
   engineer handed it back as needing a merge of points. It is a later piece of its own and
   is not a finding against this branch. What you check of it: that nothing of a merge was
   built, and that the changelog says truly what a designer meets today.

Commits (`git log --oneline main..points1`): `5e0f9a18` (ruling 1), `f0cbc93a` (ruling 2,
and the typed draft kept when Coincident is chosen), `2402487e` (changelog under v0.34.4),
`41c66f46` (the finishing click restored; a test's file name).

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md: the rules, and what a reviewer does ("A
   reviewer replays the known faults, puts each back to see the tests fail, goes one step to
   the side, and lists every probe it did not run"; "A review is clean when it confirms no
   loss of work and no wrong part or number").
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-11/points1-brief.md (what the engineer
   built from) and `by-hand-13-report.md` beside it, finding 2 (the designer's own steps).
3. /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/points1-handback-codex.md (the
   engineer's word: every claim in it is to be checked, none believed).
4. /private/tmp/claude-501/s/283008210176/scratchpad/codex/common-rules.md: **the rules that
   are not negotiable. They bind you as written, with three changes for a reviewer:** you
   commit nothing; "your worktree" and "your report folder" are the two named below; where
   it says the whole runs are made once on the final head, yours are listed below.

## Where you work

- **Your worktree: /Users/edwardtan/git/solid-new/.worktrees/tester , detached at
  `ab2a9d43`**: a trial merge of `points1` (`41c66f46`) into `main` (`db134a42`), on no
  branch. It merged without a conflict. This is the tree that would land, so every run and
  every rule-out is made on it. `git diff main...points1` is the branch's own change.
  Before your first build run `cargo clean --release` there (the folder holds another
  build's leftovers). You may add probe tests and take repairs out there while you work;
  **before you end it is as you found it (`git status --short` empty, HEAD `ab2a9d43`), and
  you commit nothing.**
- **Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAO/** (probe
  sources, private copies, logs, the app's data and lock folders, parts, pictures, your
  report).
- A frozen build of v0.34.2 as tagged, to see what the tagged build does:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.2/ (`solid`,
  `solid-remote`). The same rules for starting and stopping it.
- Your share of the machine is four threads: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
  before every cargo command and before the demo and volume scripts.

## What to do

1. **The designer's steps, on the hidden window of your build:** the brief's three steps as
   the designer made them, then Extrude 10 mm. Expected by hand: a right triangle with legs
   30 and 20 mm, area 300 mm2, volume 3,000 mm3. Read the receipt, the sketch's count of
   open points, the saved file (how many points; which relations), and the volume. Then the
   same steps on the frozen v0.34.2 build, to see the fault as it was.
2. **Each repair put back.** Take each of the three pieces out (the nearest-point pick; the
   join of a typed end; the typed draft kept when Coincident is chosen) and see the
   engineer's cells fail on what they assert, by a run. The engineer's counts: 28 of 40, 24
   of 40, 28 of 40. Say what the 40 cells are (which tools, which gaps, which targets) and
   whether they assert on the saved file as the brief asked.
3. **One step to the side.** At least these; add your own:
   - *The limit of ruling 2.* The ruling says 0.0005 mm; the changelog says "when the gap
     rounds to zero in millimetres". What does the code compare, in which unit, at which
     precision? Probe 0.00049, 0.0005, 0.00051 mm. Is there a setting (units, digits shown)
     that moves the limit, and should it?
   - *Which point.* A typed end within the limit of two points: which is joined? A typed
     end within the limit of a point a click there would **not** have joined (a point of a
     hidden or other sketch, a construction point, a corner of the part, the origin): what
     happens, and is it what a click does? A typed end that lands back on the line's own
     start (`0` length, or a second side that returns on the first): no line of no length,
     nothing joined to itself.
   - *What is stored.* After a join, is the typed length kept as a dimension? If so, is its
     value the typed one or the joined side's, does the sketch stay consistent (no red, no
     conflict), and does the first edit of another length move anything it should not?
     The receipt's length and angle against the saved file's coordinates, to the digits
     shown.
   - *The other tools.* The brief said "each tool that draws from a typed length and
     angle". Which tools take typed sizes (Line, Centreline, Arc, Slot, Rectangle, Circle
     radius, ...)? For each, a typed end onto an existing point: joined, left, or something
     worse? The engineer's table is Line only by its changelog; say whether that is all
     there is.
   - *Alt.* With Alt held the typed end is placed freely (N-168's meaning of Alt): by Return
     and by a click.
   - *Undo, Redo, Save, reopen.* One Undo takes the joined side away whole and the file is
     byte for byte what it was; Redo brings it back joined; a saved and reopened file reads
     the same count of open points.
   - *The chain.* After a typed end joins a point, does the Line tool go on or stop, as it
     does after a click on that point? (Commit `41c66f46` "restored the finishing click":
     find what `f0cbc93a` broke, which two tests showed it, and whether the restoration is
     whole.)
   - *Ruling 1's reach.* Three points within reach, one already picked; the first pick far
     from the click but within reach; the origin; a point and a curve both within reach.
     Scan the tests' and the code's every use of "No outline selected": is one left that a
     click on a point can reach?
   - *The draft kept.* The typed draft kept when Coincident is chosen: what else now keeps a
     draft that used to discard it (another relation tool, a dimension tool, Escape)? Is
     anything committed that the designer did not ask for?
4. **What it must not have touched.** `app/src/sketch_tools/relations.rs` is also changed by
   another branch in review (`close2`, the close of a chain). Confirm by the diff that this
   branch's lines there are outside the close's functions (`add_only_what_holds`,
   `close_square` and what they call), and that every test in `close_tests.rs` passes
   unchanged. Report what `git merge-tree --write-tree --name-only ab2a9d43 close2` lists
   (read-only; the other branch is still moving).
5. **Ruling 3 as left.** With `36.0655 33.69` in the designer's example and two clicks of
   Coincident at (-30,-20): what the window says at each step, the count of open points,
   Extrude's words. Is the changelog's "Still open" paragraph true to the letter?
6. **The runs, on your tree:** the app's whole crate once (`cargo test --release --offline
   -p solid`), with `/usr/bin/time -p` in front: **report its wall time and its user and sys
   CPU time**, they are a measurement the owner is owed; the model's two file tests
   (`every_tracked_part_round_trips` and its neighbour; the engineer reports 10 file tests:
   say which they are); the 34 demos (`tools/gate/demos.sh`); the volumes
   (`tools/gate/volumes.sh`). The engine's and the model's whole suites are not asked: the
   branch touches only `app/`; confirm that by the diff's file list.

## Hand back

Write your report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAO/report.md as you go (a run that
is cut short still leaves what it found). Your final message, at most 400 words: **clean or
not** first (clean: no loss of work, no wrong part or number, nothing said that is false);
the findings with steps and figures, worst first; what you confirmed, ruling by ruling; the
runs with counts, times and the head; every probe you did not run.
