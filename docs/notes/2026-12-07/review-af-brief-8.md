# Review AF, eighth read: `sketch10` at `db7ff239` (decision N-157, rulings 2 to 5)

To reviewer AF (the same reviewer; you wrote none of this code), resumed in
/Users/edwardtan/git/solid-new/.worktrees/v017 , which is detached at `db7ff239`. Your
seven reads of `sketch9` and `sketch9d` are why this one is yours: you know the tables.
A repair is reviewed on its branch before it merges (N-101); a review is **clean** when
it confirms no loss of work, no wrong part or number and no false sentence. You change
and commit nothing; what you find goes back to the engineer.

## What it is

After your seventh read `sketch9` and `sketch9d` merged, and a designer with ten years of
SolidWorks drew on `main` for the first time
(/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-12/by-hand-12.md : read
its findings 2, 3, 4 and 7 with their steps, and the claims table of its step 6; parts
and pictures are beside it). Every volume was right and nothing was lost, and they gave
"it tells the truth" 17 of 25: the cue said one thing and the click made another in
three places. Decision **N-157** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md
rules on each. Rulings (2) to (5) are this branch; ruling (1), the closing side of a
typed outline, is NOT here (it is in `relations.rs` and goes to another engineer).

Read: N-157; `sketch10-brief.md` in docs/notes/2026-12-06/ (what was asked);
`sketch10-handback.md` in docs/notes/2026-12-07/ (what the engineer says was done, and my
reading with three questions for you); the change: `git diff main...HEAD` in your
worktree (`app/src/actions.rs`, `dimensions.rs`, `sketch_tools.rs`,
`sketch_tools/next.rs`, `sketch_ui.rs`, two test tables, three demos, the changelog).
The engineer's logs: /private/tmp/claude-501/s/283008210176/scratchpad/sketch10/ .

## What is claimed

- **(2)** A squared click stores its corner on the axis through the last corner, where
  the cue drew it, and the start stays. A click that lands off the axis on a point, a
  line, the origin or an edge of the part is not squared (and so gets no Horizontal or
  Vertical: a change of what a receipt counts). Held by
  `a_squared_click_is_saved_where_its_cue_drew_it_and_its_start_stays` (96 cells, each
  on the saved file; 46 fail with the repair out) and two more.
- **(3)** Return reads the Size field wherever the focus is, in the five tools that read
  it (10 of 10 fail with it out).
- **(4)** A click on a point lying at the last corner joins the two and ends the line,
  also when the view snapped to the corner itself; the Coincident tool's second click at
  one place takes the point not yet picked.
- **(5)** The cue says "The typed size closes the outline on its first corner"; near the
  last corner it says "move the pointer farther from the corner, zoom in, or type a
  length", and a typed size follows the pointer once it is 2 px or more away (Line only).
- The 135-cell table's squared row is now exact to 1e-6 where it allowed 1 mm. Demos
  v0.3, v0.7 and v0.8 were changed for the new words. The changelog's known problem
  "drawn at (30,1), added at (30,0)" is removed and N-147's rewritten. Known and left: a
  size typed within 2 px of the last corner goes at 0 degrees; a close within 2 degrees
  of an axis is still squared when the chain is added.
- Runs on `db7ff239`: the app's whole crate 1025 passed; every demo 34; the model's
  `opens_as_main` 3 and `sketch_file_roundtrip` 7.
- Not done: the designer's exact "three different corners" case was not reproduced; "its
  class is covered".

## What is asked, in this order

1. **The designer's own steps on the hidden window**, on the frozen `main`
   (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a ) and on this
   head, word for word with the saved corners: finding 3 (the three clicks; the L by
   clicks: are the sides now what the cues said: 7 / 52 / 31, or what?), finding 2 ("2O",
   a refused click, Return), **finding 4 exactly as the designer did it** (the channel's
   wall deleted, typed "28.10695 260" and Return landing on the other open end, then the
   click, then the Coincident tool on the two ends: the engineer did not reproduce this
   one), finding 7 (the 2 mm step: the words; the typed "2" with the pointer below).
2. **Which path the tables drive.** The squared decision is made twice: in the window's
   handler (`actions.rs`: `squared_click` and then the conditions `!blank_held &&
   existing.is_none() && !at_origin && part.is_empty() && ties.iter().all(keeps)`) and
   in the test-only `Drawing::click`. Put the repair out **in `actions.rs` alone** (a
   private copy) and say which tests fail: a table that does not go through the
   window's handler does not hold those conditions.
3. **The cue's memory at the click.** The click now reads `blank_joins` and `blank_held`
   "as the cue found it, just now". Find a click that arrives with that memory stale: a
   remote `click` with no move before it; after Backspace, Undo, Escape, a typed Return,
   Alt pressed or released, a tool change and back, a view change under a still pointer
   (`sketch9d`'s hover): in each, is the cue made again before the click reads it? A
   click that joins what the pointer is no longer on, or squares off a point it now lies
   on, is a finding with its saved file.
4. **Return, one step to the side.** Return now answers for the Size field wherever the
   focus is. With a Line chain open: Return typed in a dimension's Value field, in a
   panel's field, in a row's rename box, in the Hole's fields: does each still do its own
   work, and is nothing made in the sketch by it? Return with the field empty and the
   focus elsewhere (it closed or ended the chain before: still?); with a good size and the
   focus on the view; in each of the five tools.
5. **(2), one step to the side.** Several squared clicks in a row (every corner exactly
   on its axis in the saved file; no error carried); a start that is a point of another
   outline; Alt (not squared: free); a long segment (300 mm, 1.9 degrees off: the corner
   is stored 10 mm from the pointer: does the drawn preview show it there before the
   click? a picture); after a zoom and after a turned view; then Backspace, Undo, a typed
   length after it. **The new exception**: a click near-square that lands on a point, on
   a line, on the origin, on an edge of the part: what the cue says, what is stored, what
   the receipt counts, against the frozen `main`: is anything a designer relied on lost
   (`habit_tests.rs`; the L drawn by clicks on existing corners)?
   **The close** within 2 degrees of an axis ("still squared when the chain is added"):
   which corners move, by how much, and against what the cue said: report it with a
   saved file; it is not this branch's to repair (it goes with ruling 1), but I need its
   size.
6. **(4), one step to the side.** The join by a click at the last corner: on another
   outline's point; on the chain's own first corner (does it close?); on a middle corner
   of the same chain ("already in this chain": still?); on the end of a part's edge; with
   three points at one place; a double click there (what does the second click do now:
   N-150's "places nothing", or a join nobody asked for?); Undo after the join; the
   receipt's words. The Coincident tool's second click with three points at one place and
   with the origin under a point.
7. **Each repair out** (the engineer's `repairs-out.log` lists them): redo (2), (3) and
   (4) yourself in a private copy; the counts beside the engineer's.
8. **The tables.** Every sketch table on this head against `main`: the cells' count
   before and after per table, no cell dropped, the one re-recorded tolerance as claimed.
   The three demos' changed lines, old and new: each true.
9. **The changelog's section** "Lines drawn square stay square, typed or clicked, and a
   Dimension click on nothing says so": each sentence that this branch changed, on this
   head; each known problem true as written.
10. **Runs**: the app's sketch tables, and the model's two file tests. The engineer's
    whole app crate and the 34 demos on this head are relied on: say so; repeat them only
    if a finding needs it.

## Rules that are not negotiable

The app is started by hand only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a
file, or a new path, in your scratch folder> > app.log 2>&1 &`, and stopped with
`solid-remote N quit` (confirm with pgrep that it has gone). **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop a
running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path. **Never type `patch`** (an alias that fetches from the network: `git apply` /
`git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No network requests, no
installs. `../mp/makepad`, `../mp/relax` and `../solid` are read-only. Nothing is changed
in the shared checkout or under `docs/notes/`; your worktree's `git status --short` is
empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers. If the permission
check refuses a command, do not work round it: list the probe as not run and say what
was refused. If I say "stand still", finish the command you are in and start no build,
test or app until "go on". Times from `date`. Every figure comes from a command's own
output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/review-af-sketch10-8.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then: the
designer's four findings before and after, each in a line; items 2 to 6 each in a line or
two; the repairs out with counts; the tables' counts; the changelog; findings worst
first, each with steps an engineer can repeat and the saved file; the close's size (item
5); the runs with counts; what you did not run.
