# Review Z, seventh read: `close1` at `a24327c1` (decision N-168)

To reviewer Z, resumed in /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at
`a24327c1`. The delta is `git diff 48df4d13..a24327c1` (four files: `relations.rs`,
`close_tests.rs`, 8 lines of `square_tests.rs`, 2 of `trial_tests.rs`). A changelog
commit will follow on top; I will send its hash; read it last. The engineer is making
the whole runs meanwhile. Clean means: no loss of work, no wrong part or number, no
false sentence. You change and commit nothing.

## Read first

**Decision N-168** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : it is my answer
to your sixth read (F1, F2, F3, item 7), and it is what was to be built.

## What is claimed

- **One function, `close_square`**, answers for the cue, the click and Return: square
  already (to `SMALLEST_LENGTH`) is ruling 1's case; otherwise the close is squared
  only by moving the last corner alone along a side before it that is a line, was
  clicked (no typed length), is not parallel, keeps its direction and a length, the
  corner tied to nothing, and the move no more than the closing side's length x tan 2
  degrees; in every other case it is not squared: no direction in the plan, the cue in
  degrees, no corner moves, and a close by Return says "The closing side is N degrees
  off vertical and was not squared".
- **The length that gives way**: of the typed lengths not parallel to the closing
  side, those that run back (against the first of them): the longest, the later of two
  equal. The receipt names it by its line ("The length of Line 3, 52 mm, follows from
  the close and was not added").
- The clicked-close table has the side before the last corner as a list.

## What is asked, in this order

1. **Your F1 chains (a) to (d), and F2's, by your own steps on the hidden window**, by
   a click and by Return: the cue word for word, the receipt, the saved corners. No
   corner but the last differs from where it was put, in any of them; where the close
   is not squared the file holds no direction on the closing side and the cue said
   degrees. The 3-degree chain of the window ((0,0) (30,0) (2,20) (1,40)) is saved at
   (1,40).
2. **The bound, at its edge.** Side before at 90, 72, 60, 45, 20 degrees to the closing
   axis with the close 0.5, 1 and 1.9 degrees off: which are squared, the move said
   and made, against the closing side's length x tan 2 degrees worked out by you. Just
   inside and just outside. A side before that the move would turn round or shrink to
   nothing.
3. **Square already, at its edge.** The L ("52 180", "8 180") and the shaft still take
   ruling 1's path. Then a typed chain that misses the closing axis by a hair more
   than `SMALLEST_LENGTH`: diagonals typed to three decimals (10 at 45 degrees and
   back), a typed length of 30.0001: what the cue says (does it say "vertical" for a
   side it will not make vertical? degrees shown as a whole number that reads as
   square?), what Return's receipt says ("0 degrees off vertical" would be a
   sentence a designer cannot use), and whether the designer's finding (a side that
   tilts at the next edit, with "fully constrained" on the bar) comes back there.
4. **The pick.** The designer's L by their steps: the receipt, then 60 to 70: the hand
   figure worked out by you (is it 8160?), the upright still 8. The shaft still 12 and
   65282.30. A typed rectangle; a U (the inside width gives way?); the L drawn
   upright-first (the inside height?); two equal lengths running back; no typed length
   running back (what is said, and is it true?); a chain with a typed angle, where a
   side's run across the closing axis is not its length; a chain started to the left
   or downward (the sign). For each: what gave way, the receipt's line name against
   the tree's row, the freedom after, and that the trade is still one trial (the count
   of whole edits on your heavy typed close: still 3?).
5. **The table.** The lists as made (side before by close by axis by start), the count
   of cells, that every cell asserts the three of N-160 (the stored corners are the
   cue's; every corner but the last where it was; the relations those the cue named).
   **Each condition of `close_square` out, by you** (typed; parallel; tied; a line;
   keeps direction and length; the bound; square already): failing cells for each. A
   condition whose removal fails nothing is the finding.
6. **Expectations changed** in `square_tests.rs`, `trial_tests.rs` and the earlier
   cells of `close_tests.rs`: each old and new value, and whether the rule requires
   it. `sketch10`'s 1440 cells: none dropped or re-recorded. No test lost by name
   against `48df4d13`.
7. **One step to the side:** the same closes in the Path tool and on a sketch whose
   start is on a line of another outline; a close by a typed length that lands on the
   first corner; Undo after a close that moved the last corner (one step, the corner
   back).
8. **The changelog commit, when I send it:** every sentence of the section against
   what you ran; the window's figure for a heavy typed close against your table; "asked
   22 inspections, then 2".
9. **Runs:** the four sketch tables; the model's two file tests. The engineer's whole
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
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/z7 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers and is slow: one
heavy run at a time, and no whole run of the app's crate (the engineer makes it). If
the permission check refuses a command, do not work round it: list the probe as not run
and say what was refused. If I say "stand still", finish the command you are in and
start no build, test or app until "go on". Times from `date`. Every figure comes from a
command's own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z7-close1.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
8 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
