# Review AF, tenth read: `sketch10` at `e2b68396`, the repair of your ninth read (decision N-161)

To reviewer AF, resumed in /Users/edwardtan/git/solid-new/.worktrees/v017 , detached at
`e2b68396`. The delta is `git diff 0227cd67..HEAD` (six files; `0227cd67` is a merge of
`main` into the branch, which brought another branch's change to `relations.rs` and
`trial_tests.rs`: not yours to review). Decision **N-161** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is my ruling on your G1 to G3; the
engineer's hand-back with my reading is `sketch10-handback-3.md` in
docs/notes/2026-12-07/ ; its logs are in
/private/tmp/claude-501/s/283008210176/scratchpad/sketch10/n160/ . Clean means: no loss
of work, no wrong part or number, no false sentence. You change and commit nothing.

## What is claimed

- **The Centreline and the Slot** record their line with the click, from the same
  `click_line` result the cue's words come from, as the Line's `made` does; their click
  is answered by `land_click`. The one arm of `relations.rs` (`Effect::Centreline |
  Effect::Slot`) takes its direction from that record and falls back to the ends
  (`square(a, b)`) only when there is none. The cue says "Centreline 30 mm, vertical"
  and "Slot centres 30 mm, horizontal. Click the other centre".
- **G1 on the window**: (1,60) clicked onto the axis at (0,90) saves (1,60)-(0,90) with
  a point-on tie and no Vertical (`main`: (0,60)-(0,90.000006)); (31,60) to (30,90)
  saves (31,60)-(31,90) with a Vertical (`main`: x 30.5).
- **The table** is 1440 cells: 8 tools x the 180 of your last read. The tools come from
  an exhaustive match over `SketchTool` (plus the Line's arc); the tools that get a
  direction are read from the saved files and asserted to be exactly those `land_click`
  squares (Line, Path, Centreline, Slot). The Rectangle and the Centre Rectangle get
  their sides' directions by construction; their rows, the Circle's and the arc's show
  their corners stay where clicked.
- With the Centreline/Slot repair out 240 cells fail; without the arm's record 26;
  without the click's record 26; without the cue's words 110.
- **Typed**: the Centreline reads no size (Return refuses "30" and "30 90" and makes
  nothing); the Slot reads only its width, and typed after its clicked centres still
  gets "2 horizontal".
- **G2**: one line: a click whose Alt differs from the cue's makes the cue again before
  it stores; a test fails with the line out.
- Runs: the app's crate 1027 + 7 passed; 34 demos; the file tests 3 and 7.

## What is asked, in this order

1. **G1 and its twin on the hidden window, for the Centreline and for the Slot**: the
   cue's words, the preview (a picture), the saved file: one answer, the start where it
   was clicked. Both answers of "the nearer" for each tool from a start 1 mm off the
   axis (the squared one, tied to nothing; the one on the axis, not squared), and
   against a line of the sketch and a point.
2. **The arm's fallback.** `None => square(*a, *b)`: find a Centreline or a Slot that is
   added with **no record** and near-square ends: a remote click with no move before
   it; Alt changed at the click; Escape or Backspace between the clicks; a tool change
   and back after the first click; Undo of the first click and a new one; Undo and Redo
   of the finished Centreline (must give back the same file); the replay of recorded
   input if the tests have one. If the window can reach the fallback within two degrees
   and not exactly square, that is G1 again: the steps and the saved file.
3. **The Slot whole.** A Slot is two lines and two arcs. Its centres near-square on
   nothing, on an axis (not squared: the Slot at 1.9 degrees), on a point: the saved
   file's four curves and their relations: are the two lines parallel and the arcs
   tangent in each, is anything moved after the add (the centres where clicked), and
   does the width typed after still make the slot the cue said? Against the frozen
   `main` (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a ).
4. **Each piece out, yourself**: the Centreline/Slot repair, the arm's record, the
   click's record, the cue's words: failing cells beside 240, 26, 26, 110. Then put the
   arm back to `direction(0, *a, *b)` alone.
5. **The table's lists**: the eight tools and how the list is made (can a tool be added
   to `SketchTool` without a row?); the assertion that the tools given a direction are
   those the click squares: make it fail on purpose (take the Slot out of
   `squares_clicks()`); the Arc's ends near-square, which N-161 asked for as a row: is
   it there, and what does it show? No cell of your last read's 180 lost for the Line.
6. **No test lost**: names at `1ce2d7a4` and at this head (the engineer's count is
   1027 + 7 against your 1022 + 7).
7. **G2 on the window** through the remote control, both ways (Alt on the event and not
   on the cue; on the cue and not on the event): the stored corner equals the cue made
   again. A real Alt key event between hover and click: as before.
8. **The Line and the Path once more**, since `next.rs` and `sketch_tools.rs` changed
   again: your F1, F2 and F5 on this head, each one line.
9. **The changelog**: each sentence this delta changed.
10. **Runs**: the sketch tables; the model's two file tests. The engineer's whole app
    crate and 34 demos on this head are relied on: say so.

## Rules that are not negotiable

As in your ninth brief, all of them: the app is started by hand only as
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
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/r10 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers and is heavily
loaded (a load of about 45 on 18 cores): one heavy run at a time. If the permission
check refuses a command, do not work round it: list the probe as not run and say what
was refused. If I say "stand still", finish the command you are in and start no build,
test or app until "go on". Times from `date`. Every figure comes from a command's own
output; list every probe you did not run.

## What to hand back

About fifty minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/review-af-sketch10-10.md .
Your final message, at most 250 words, leads with **Clean** or **Not clean**, then items
1 to 9 each in a line, findings worst first with steps and the saved file, the runs with
counts, what you did not run.
