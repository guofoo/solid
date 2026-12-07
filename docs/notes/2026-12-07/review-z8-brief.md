# Review Z, eighth read: `close1` at `5de03919` (decisions N-169, N-170)

To reviewer Z, resumed in /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at
`5de03919`. The delta is `git diff 3f7afaa3..5de03919` (five files: `relations.rs`,
`close_tests.rs`, `next.rs`, `sketch_ui.rs`, one line of `sketch_tools.rs`; 429 lines in
and 127 out). A changelog commit will follow on top; I will send its hash; read it
last. The engineer is making the rule-outs, the window runs and the whole runs
meanwhile. Clean means: no loss of work, no wrong part or number, no false sentence. You
change and commit nothing.

## Read first

**Decisions N-169 and N-170** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my
answer to your seventh read, and the order (a), (b), (c) that the engineer's question
before building made me state exactly. N-170 supersedes N-169's example: a rectangle
typed 20, 10, 20.0001 is now inside the band (its last corner reads 0 mm off the axis);
the example outside it is 20.001.

## What is claimed

- **Every close reaches `close_square`**: the D (one arc and its closing line) by Return
  as by its click, and the Path tool's closing click and Return as the Line's.
- **The order**: (a) on the axis to the smallest length: square already; (b) where the
  last corner can be moved alone (N-168 (1)'s conditions) it is moved, always, and the
  move is said only where it reads as more than nothing; (c) where it cannot, square
  already if the angle off the axis or the last corner's distance from the axis reads
  as nothing, else not squared and said in degrees. The band and the words come from
  one rounding (`show_number`, through `reads_as_nothing`).
- The receipt names the length that gave way with every digit typed ("The length of
  Line 3, 20.00001 mm, …", by `fields::full_number`); "1 degree".
- The close tests: 188, 18 and 10 cells.

## What is asked, in this order

1. **Your F1, F2 and F3 by your own steps on the hidden window**: the D by Return and
   by a click, free and from the origin; review AF's chain in the Path tool by a click
   and by Return, and the Path tool with a typed side before and a parallel one; the
   rectangle typed 20, 10 and 20.00001, 20.0001, 20.001; the shaft with 12.0001; the
   diagonals (14.142 at 45, 20, 14.1421 at -45). For each: the cue word for word, the
   receipt, the saved corners and relations, and **the edit after** (20 to 22; Length 1
   of the shaft 10 to 12): is the closing side still square by the saved file wherever
   the cue named an axis?
2. **N-170's order at its edges.** (b): a clicked side before with a move that reads
   0 mm (made and not said: does the cue then say only the axis, and the file hold the
   corner moved?) and one that reads 0.001 mm (made and said), on a short closing side
   and on one over 57 mm; a long closing side whose angle reads 0 while the move reads
   more (moved alone and said, not left to the solver). (c): a typed side before whose
   angle reads 0.001 while the distance reads 0 mm (square already); the rounding's own
   edge (0.0005 of a degree and of a millimetre: on which side does each fall, and do
   the band and the words fall on the same side, always?).
3. **The three things N-170 says hold**, tried against every chain you draw: whenever
   the cue names an axis the file holds that direction; no sentence states a
   difference that reads as nothing ("0 degrees", "0 mm"); a move that shows at the
   cue's digits is made by the last corner alone and said. One counter-example to any
   of them is the finding.
4. **Square already under (c) with something holding the last corner**: the corner
   tied to a point, to a line, to an axis; an arc before it; a parallel side before it;
   each with the closing side a hair off. The direction is kept: what moves, by how
   much (the saved file against the clicks), and is any of it more than reads as
   nothing on a short side? On a side of a metre? What does the receipt say?
5. **Every door.** Each tool that can close a chain on its first corner (read how the
   table's list of tools is made from the code: could a tool that learns to close be
   left out of it?) by a click on the first corner, Return, a typed length that lands
   on the first corner; with one side, two, many; an arc first, last, in the middle;
   the Path tool closed by an arc onto its first corner (no closing side); a Path of
   two segments. The Path tool's cue for a click that does **not** close: unchanged
   against `3f7afaa3` (the delta touches `next.rs` and `sketch_ui.rs`)?
6. **Each rule out, by you**: the early return put back (the D); the Path tool taken
   out of the rule; the band by the smallest length only; "moved always" back to
   "square already where it reads as nothing"; the move said even where it reads as
   nothing. Failing cells for each; one whose removal fails no cell is a finding.
7. **Expectations changed** since `3f7afaa3` in the close tests and elsewhere: each old
   and new value, and whether N-169 or N-170 requires it. No test lost by name;
   `sketch10`'s 1440 cells untouched; the 236-cell trade table as at your last read.
8. **`full_number`**: what it prints for 52, 12, 20.5, 20.00001, a length that is the
   sum of typed parts (no "19.999999999"), a length typed with an angle.
9. **The changelog commit, when I send it**: every sentence of the section against what
   you ran: the arc, which tools, the band as N-170 states it (with 20.001 as the close
   left unsquared), and that it does not say that what moves under (c) is below what
   the cue shows (on a long side it is not).
10. **Runs:** the four sketch tables; the model's two file tests. The engineer's whole
    app crate and 34 demos on the final head are relied on: say so.

## Rules that are not negotiable

As in every brief before, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`,
`nrb`, `nrd`, `myip`, `myip2`. No network requests, no installs. `../mp/makepad`,
`../mp/relax`, `../solid` are read-only. Nothing is changed in the shared checkout or
under `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is
empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/z8 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers and is slow: one
heavy run at a time, and no whole run of the app's crate (the engineer makes it). If
the permission check refuses a command, do not work round it: list the probe as not run
and say what was refused. If I say "stand still", finish the command you are in and
start no build, test or app until "go on". Times from `date`. Every figure comes from a
command's own output; list every probe you did not run.

## What to hand back

About an hour. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z8-close1.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
9 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
