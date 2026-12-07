# Review Z, sixth read: `close1` at `9d3e3ae6` (decision N-157, rulings 1 and 1b; N-164)

To reviewer Z (you wrote none of this code; you read `solver1` twice, which is why this
is yours), resumed in /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at
`9d3e3ae6`. The change is `git diff main...HEAD` (ten files: `app/src/sketch_tools/
relations.rs`, a new `close_tests.rs`, `trial_tests.rs`, `square_tests.rs`, `next.rs`,
`sketch_tools.rs`, `sketch_ui.rs`, the model's `references.rs` and its test, the
changelog). The head holds `main` with `solver1` and `sketch10`. Clean means: no loss of
work, no wrong part or number, no false sentence. You change and commit nothing.

## Read first

In /Users/edwardtan/git/solid-new/docs/DECISIONS.md : **N-157** (ruling 1: at the close a
direction outranks a typed length), **N-160** (its last paragraph: what was measured at
a clicked close), **N-164** (my reading of the hand-back: what is accepted, what is
ruled, what is left to you). In docs/notes/ : `2026-12-06/close1-brief.md` (what was
asked, with ruling 1b), `2026-12-07/close1-handback.md` (what the engineer says was
done, with my reading), and the designer's finding:
`2026-12-06/by-hand-12/by-hand-12.md`, finding 1 ("SILENTLY A WRONG PART"), with
`shaft12-axis-tilts.solid` and `lbracket-70-slanted.solid` in `by-hand-12/parts/`. The
frozen build the designer used:
/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a .

## What is claimed

- **Ruling 1**: when the closing side's direction would be left out because typed
  lengths hold it, the direction is kept and the last typed length whose side is not
  parallel to the closing side gives way (12 for the shaft, 8 for the L, 20 for a typed
  rectangle), in one trial taken only at the same freedom; the receipt says which ("…
  The last length, 12 mm, follows from the close and was not added"). The shaft after
  Length 1 = 12: square, pi x 20780 = 65282.30 mm3 (`main`: corner at (95, 2), 64884.36).
  The L after 60 to 70: 11360 mm3 (`main`: 9360).
- **Ruling 1b**: a clicked close that is squared moves the last corner alone, to where
  the closing side's axis through the first corner meets the side before it; the
  closing click's cue draws the side from there and says "… A click here closes the
  outline and moves the last corner 1 mm to (-70, 10)"; the cue and the close share
  `squared_last`.
- **Tables**: the trade, 236 cells (162 failure lines with the trade out); clicked
  closes, 32 cells (16 fail with the move out) with the 16 closing-click cues; 4 cells
  through the window's click on review AF's two cases. Changed receipts: the typed
  square chain (9 cells) and the designer's profile; the count of whole edits on a typed
  chain 2 to 3.
- **The cost**: one more whole edit (3 where `solver1` left 2), only on a typed close
  whose lengths hold the closing side; the heavy clicked close stays at 2.
- **Your finding on `solver1`** (`ff5d07b3`): `take_sketch_edit` refuses a copy that
  changed another row or another sketch's ids, or holds more than one step; 3 model
  tests, each failing with the guard out.
- Runs: the app's crate 1039 on the head; the model's crate 828 at `33067d5f` (the merge
  of `main` after it "changed nothing under `crates/`"); the file tests 3 and 7; 34
  demos.
- **Listed as open by the engineer**: a close by Return that moves the last corner does
  not say so; in the table's Held cell the closing side is held by a tie and the receipt
  says "follows from the lengths"; the cue decides whether the last corner is tied from
  the drawing's record of its clicks, the close from the relations. **N-164 rules the
  first two; a commit for them will come on top of this head while you read. I will
  send you its hash; read it last.**

## What is asked, in this order

1. **The designer's two cases by their own steps on the hidden window**, on the frozen
   build and on this head: the shaft (Sketch Front, Line from the origin, typed 10, 30,
   5, 40, 3, 25, 12 with Return, Return to close; then Length 1 from 10 to 12; Revolve)
   and the L (60, 8, "52 180", 32, "8 180", 40 on the first corner; Length 1 from 60 to
   70; Extrude): the receipt word for word, the saved corners, the volume. **Work the
   two hand figures out yourself from the profiles** (mine was wrong once): do you get
   65282.30 and 11360?
2. **Every typed length edited in turn.** On the shaft, the L, a U, a typed rectangle
   and one chain with a typed angle: each typed length +2 mm, one at a time, each from a
   fresh copy: every side the cue called horizontal or vertical is so in the saved file,
   the sketch is fully constrained where it was, and the volume is the hand figure. Then
   **the length that gave way**: the designer typed 12 and no dimension holds it: what
   does the side read after an edit elsewhere (it follows: by how much, and is that what
   a designer would mean by "follows from the close")? Can the designer dimension that
   side afterwards, and what does the window say (redundant? over-constrained?)?
3. **The rule's pick, broken on purpose**: a chain where the last typed length not
   parallel to the closing side is **not** the one whose removal frees the close; a
   chain with an arc; with a tie to another outline; a start on a line; a close by a
   typed length that lands on the first corner; a close by a click on it; twenty steps.
   For each: what gave way, what the receipt says, and whether the trade was taken at
   the same freedom (a trade that leaves the sketch with a freedom more, or drops a
   length without saying, is the finding).
4. **Ruling 1b, the move.** Review AF's two cases on the window (the cue's words, the
   preview, the saved corners: the first corner and every earlier corner where clicked;
   only the last moved). Then **how far can the last corner go**: the side before the
   last at 45, 20, 10 and 3 degrees to the closing axis, the close 1.9 degrees off: the
   distance the cue says and the file holds; is there a bound, and is a move of many
   millimetres still what a designer would take for "square the close"? The side before
   parallel to the closing axis; its length typed (ruling 1 decides: does it?); the last
   corner tied to a point, to an axis, to a line (then not squared, and the cue does not
   say horizontal or vertical: true?).
5. **Two sources for one fact.** The cue decides whether the last corner is tied from
   the drawing's record of its clicks; the close decides from the relations. Find a
   chain where they disagree: a last corner that landed on an axis (a tie the record
   may not count), a typed end that lands on a point, a corner joined after it was
   placed, Alt. A cue that says the corner will move where the close does not move it,
   or the reverse, with the saved file.
6. **A close by Return within two degrees**, on this head: what the status and the
   receipt say and where the corners are saved (the engineer lists it as moving the
   last corner without a word); then again on the commit I will name.
7. **The cost on the window**: the heavy sketch of your `solver1` reads, closed by a
   typed length whose close the lengths hold (three whole edits) and by a click (two):
   process CPU and clock, three runs each, beside your figures for `main` (41 s, 25 s)
   and `solver1` (28 to 30 s, 15 to 16 s). The changelog's figure against yours.
8. **The guard**: the three new model tests with it out; your `rz_side_steps` probe of
   the last read: refused now, with bytes, revision and undo stack unchanged? The
   comparison of every other row at each sketch edit: process CPU of one sketch edit on
   a large document (the enclosure of `docs/notes/2026-12-06/review-ai-parts/` or
   `by-hand-11/parts/`) on `main` and on this head. Can the new sentence "The edit
   changed more than this sketch, and was not made." be reached from the window?
9. **The tables**: each repair out yourself (the trade; the move; the cue): failing
   cells beside 162 lines, 16 and 4. Every expectation of `sketch9`'s, `solver1`'s and
   `sketch10`'s tables that this branch changed (`git diff main...HEAD --
   app/src/sketch_tools/trial_tests.rs app/src/sketch_tools/square_tests.rs`): each old
   and new value, and whether the hand-back lists it. No test lost: names on `main` and
   on this head.
10. **The changelog's sections** this branch wrote or changed, each sentence; the known
    list.
11. **Runs**: the app's sketch tables (`close_tests`, `trial_tests`, `square_tests`,
    `stay_tests`); the model's `take_sketch_edit` and the two file tests; `git diff
    33067d5f HEAD -- crates/` (empty, as claimed?). The engineer's whole app crate,
    whole model crate and 34 demos are relied on: say so.

## Rules that are not negotiable

As in your earlier briefs, all of them: the app is started by hand only as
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
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/z6 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time. If the permission check refuses a command, do not work round it: list the probe
as not run and say what was refused. If I say "stand still", finish the command you are
in and start no build, test or app until "go on". Times from `date`. Every figure comes
from a command's own output; list every probe you did not run.

## What to hand back

About two hours. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z6-close1.md . Your
final message, at most 350 words, leads with **Clean** or **Not clean**, then items 1 to
10 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
