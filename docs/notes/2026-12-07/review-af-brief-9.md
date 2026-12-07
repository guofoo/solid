# Review AF, ninth read: `sketch10` at `1ce2d7a4`, the repair of your eighth read (decision N-160)

To reviewer AF, resumed in /Users/edwardtan/git/solid-new/.worktrees/v017 , detached at
`1ce2d7a4`. The delta is `git diff db7ff239..HEAD` (seven files: `actions.rs`,
`sketch_tools.rs`, `sketch_tools/next.rs`, `sketch_ui.rs`, two test files, the
changelog). Decision **N-160** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md is my
ruling on your findings; the engineer's hand-back with my reading and four questions for
you is `sketch10-handback-2.md` in docs/notes/2026-12-07/ ; its logs are in
/private/tmp/claude-501/s/283008210176/scratchpad/sketch10/n160/ (`drops.log` for the
conditions). Clean means: no loss of work, no wrong part or number, no false sentence.
You change and commit nothing.

## What is claimed

- **One function, `land_click` (`sketch_ui.rs`), decides where a click with the field
  empty lands**; the cue stores its answer (`blank_at`, `blank_on`, `blank_held`,
  `blank_decided`) and the click in `actions.rs` uses it as it is. The five conditions
  you dropped are deleted.
- **The rule taken is "the nearer"**: on nothing, squared within two degrees; on
  something point-like (a point, the origin, an end or the centre of the part's edge, a
  crossing), there and not squared; on something long (an axis, a curve of the sketch,
  the part's edge), both where the squared place lies on it too, otherwise whichever is
  nearer the pointer's own place: the squared line (squared, tied to nothing) or the
  thing (on it, not squared).
- **F1**: head's cue says "30.017 mm at -1.909 degrees … goes on the Horizontal axis"
  and the file holds (5,1)-(35,0); the vertical twin the same.
- **The table** `landing::every_click_stores_what_its_cue_said_and_its_start_stays`: 180
  cells (10 landings x 3 segments x 3 starts x H/V), each checking, on the saved file,
  the stored corner against the cue, the start, and the relations against the cue's
  words. Each condition of `land_click` removed alone fails cells or a named test
  (`drops.log`); two that failed nothing were deleted.
- **F2**: a click at the last corner on the origin or an edge's end ties the corner and
  ends the line; no line of no length. **F5**: within the corner's 8 px a pointer less
  than 1 px off an axis goes along it ("Segment 2 mm, vertical" at (23,-72)). **F3, F6**:
  listed as known.
- Runs on the head: the app's crate "1022 unit tests plus the others, 0 failed"; 34
  demos; the file tests 3 and 7. Not run by the engineer: a part's edge across the
  segment at a slant; clicks of the Path tool.

## What is asked, in this order

1. **F1 and its twin on the hidden window, on this head**: the cue's words, the drawn
   preview (a picture), the chain after the click (a picture), the saved file: one
   answer in all four, and the start where it was clicked. Then **the nearer, both
   ways, from a start 1 mm off the axis**: a pointer place that gets the level side (not
   tied) and one that lands on the axis (not squared): the words of each, and whether a
   designer can get each at the opening zoom (how many pixels wide is each answer?).
   The same against a line of the sketch and against an edge of the part.
2. **The cue's answer taken as it is.** The click now stores what the cue remembered.
   Again, harder: a remote `click` with no move before it (is the cue made first, or is
   `blank_decided` false, and then what is stored?); **Alt pressed or released between
   the hover and the click** with the pointer still; Backspace, Undo, Escape, a typed
   Return, a tool change and back, a zoom or a turn of the view under a still pointer.
   A click whose stored corner or relations differ from the cue showing at that moment
   is a finding, with the saved file.
3. **Each condition out, yourself** (private copy): at least the two "nearer" ones, "a
   point holds", "the squared place lies on the thing too", "the click uses the cue's
   answer"; the counts beside `drops.log`. Then the two the engineer deleted: what each
   guarded (`git diff db7ff239..HEAD -- app/src/actions.rs`), and whether that case can
   be reached on the window.
4. **The table through the window's path**, as at the eighth read: does the table call
   `land_click` by the same route the window's hover and click do, or a test-only twin?
5. **No test lost.** The engineer's count is "1022 unit tests plus the others"; the last
   hand-back said 1025. The names of the app's tests at `db7ff239` and at this head
   (`--list` on each, or the engineer's two logs): every name that went, with what
   replaced it. Each sketch table's cell count before and after; `sketch9`'s tables
   unchanged as claimed (the diff of the test files: additions only, or what else).
6. **The other tools.** `squares_clicks()` is false outside the Line and the Path's
   straight stage: a Rectangle's, a Circle's, an Arc's and a Centreline's click on an
   axis, on a line and on an edge, on this head against the frozen `main`
   (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a ): the saved
   files the same, or what changed. **The Path tool's clicks**, which the engineer did
   not run: its straight stage near-square on nothing, on an axis, on a point.
7. **What neither of you has run**: a part's edge as the landing, across the segment
   square and at a slant; **F1 at a zoomed view (4x in, 4x out) and in a turned view**
   (the nearer is measured in millimetres, the reach in pixels: is the answer still one
   answer?); Return in a dimension's Value field and in the Hole's fields while a chain
   is open; Return reading the Size field in the four other tools, on the window.
8. **F2, F5 on the window** as you found them, and one step to the side (F2 with an
   edge's end; F5 with the pointer 1 px and 2 px off the axis, each side: the words and
   what is made). **F3 and F6**: the changelog's known problems as written, each
   replayed and true.
9. **The changelog's section**, each sentence this delta changed, on this head; the
   sentence that replaced "that corner does not move" above all.
10. **Runs**: the sketch tables; the model's two file tests. The engineer's whole app
    crate and 34 demos on this head are relied on: say so.

## Rules that are not negotiable

As in your eighth brief, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY or a new path in your scratch folder> > app.log 2>&1 &` and stopped with
`solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No
network requests, no installs. `../mp/makepad`, `../mp/relax`, `../solid` are read-only.
Nothing is changed in the shared checkout or under `docs/notes/`; your worktree's `git
status --short` is empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/r9 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers and is heavily
loaded. If the permission check refuses a command, do not work round it: list the probe
as not run and say what was refused. If I say "stand still", finish the command you are
in and start no build, test or app until "go on". Times from `date`. Every figure comes
from a command's own output; list every probe you did not run.

## What to hand back

About seventy-five minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/review-af-sketch10-9.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
9 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
