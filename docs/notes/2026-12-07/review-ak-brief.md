# Review AK: `close1` at `b5d4f334` (decisions N-172, N-173), read by a Fable 5.2 reviewer

To reviewer AK: a reviewer on Fable 5.2 (the owner's instruction of 2026-12-07,
decision N-174: the review of the most important branch is read on that model), who has
written none of this code and has seen none of its authors' reasoning. You work
read-only in the git worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB ,
detached at `b5d4f334`, the head of the branch `close1`. Clean means: **no loss of
work, no wrong part or number, no false sentence.** You change and commit nothing.

## What this is

Solid is a 3D CAD application in Rust on Makepad
(/Users/edwardtan/git/solid-new/AGENTS.md: read it first; its rules bind you, and its
"Checking the running app" says how the app is driven hidden through `solid-remote`).
In a sketch the Line tool and the Path tool draw a chain of sides, closed by a click on
its first corner or, in the Line tool, by Return or by a typed length that lands there.
`close1` decides what the **closing side** gets when it lies within 2 degrees of the
sketch's horizontal or vertical (the squaring band): a direction (Horizontal or
Vertical) or none; which corner moves to make that true; which typed length gives way
so that the sketch is not held twice over; and what the cue (the status line while the
pointer is over the first corner) and the receipt (the status after the close) say.

It is the most important branch of the release in work, v0.34.2: without it, on
`main`, a chain typed length by length and closed on its start can turn into another
shape at its first edit. It has been read three times by another reviewer (Z) and was
not clean each time, each time at a new edge of the rule; two of the last round's
faults were in the architect's rule. After the third round the branch went to a fresh
engineer, who built the last commit of code, `55ecdec1`, to decisions N-172 and N-173.
`b5d4f334` on top is its changelog.

## Read first (about twenty minutes)

1. Decisions **N-157, N-160, N-164, N-168, N-169, N-170, N-172 and N-173** in
   /Users/edwardtan/git/solid-new/docs/DECISIONS.md (the copy on `main`). N-172 and
   N-173 are the rule as it stands; where an earlier row disagrees, they hold.
   **N-172 (3) states four claims and one limit accepted in the open**: a last corner
   tied to a fixed line that slants to the closing axis, with a first corner that
   cannot move and a hair that reads as nothing, slides along its line by the hair
   over the sine of the slant (0.001 mm at 30 degrees, more below). That limit is not
   a finding; a counter-example **beyond** it is.
2. Reviewer Z's three reports in /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/ :
   `review-z8-close1.md` (the findings this round repairs: F1, F1b, F2, F3), then
   `review-z7-close1.md` and `review-z6-close1.md` (what was found before and must stay
   repaired).
3. The delta: `git diff 38709520..55ecdec1` (four files: `app/src/sketch_tools/
   relations.rs` 71 lines, `next.rs` 37, `sketch_tools.rs` 9, `close_tests.rs` 593),
   and around it `close_square`, `moved_alone`, `unsquared_words`, `square_the_close`,
   `trade`, `CloseNote`, `CloseMade` in `relations.rs`; the cue in `next.rs`
   (`next_line`, `click_closes_at`, `closing_line`) and `app/src/sketch_ui.rs`
   (`on_curve_status`).
4. Reviewer Z's tools, which you may read and copy into your own folder (read a script
   before you run it): /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/tools/
   (`z8run.sh`, `z6win.py`: the hidden window played from `.act` scripts), its window
   scripts and logs in .../reviewZ/z8/ (`path2.act`, `rect-20.001-ret.act`, ...), and
   its harness probes .../reviewZ/z6/hz8/app/src/sketch_tools/rz9_tests.rs
   (`rz9_held_hairs`, `rz9_rounding_edge`), which the engineer was asked to take in as
   tests.

## What is claimed

- `close_square` (c): where the last corner cannot be moved alone, the close is square
  already only where the last corner's distance from the closing axis reads as nothing
  (0 mm at the three decimals the words use); no answer of the band reads an angle.
- One function, `unsquared_words`, makes the words of a close left unsquared for the
  cue and for Return's receipt: the receipt in degrees where they read as more than
  nothing, otherwise the distance ("0.008 mm off vertical"); the cue the side's own
  angle, except where that angle reads as an axis's (0, 90, -90, 180, -180): there the
  distance.
- The cue and the click ask one test whether a click closes (N-173): a straight Path
  of two corners does not, and its cue is as at `3f7afaa3`; an arc and two corners
  does.
- Cells: a held last corner 0.0003 mm and 0.008 mm off on sides of 40 and 1000 mm (a
  fixed point, a fixed line, a D, an arc as the last side, on an axis with the start
  free, from the origin; a click and Return); one check over every cell from the saved
  document; one cell recording the accepted limit at 30 and at 5 degrees. The close
  tests are 12 (they were 7).

## What is asked, in this order

1. **Reviewer Z's F1, F1b, F2 and F3, by its steps and probes**: for each, the cue
   word for word, the receipt, the saved corners and relations. F1 (a last corner held
   0.008 mm off a side of a metre): not squared, no corner moved, said in millimetres
   by the cue and by Return? F1b from the origin the same? At 0.0003 mm: square
   already, and what moved reads as nothing?
2. **The four claims of N-172 (3)**, tried against every chain you draw: (i) a corner
   moved by a close by more than reads as nothing is the last corner moved alone and
   said, or a corner that follows a typed length the receipt names; (ii) a close that
   is square already asks the solver for less than 0.0005 mm across the axis; (iii)
   wherever the cue names an axis the saved closing side reads on that axis, and the
   file holds its direction or the receipt says it is already held; (iv) no sentence
   states a difference that reads as nothing. One counter-example beyond the stated
   limit is the finding.
3. **The limit itself**: is it as stated (the slide is the hair over the sine of the
   slant, the corner stays on its line, the side is square)? Is there another way than
   a slanted tie for a hair that reads as nothing to move something by an amount that
   shows: a typed side before at a slant with nothing to give way; an arc before, of a
   small or a large radius; a tangent arc; a D whose arc is held; a last corner on a
   circle? For each: what moved, by how much, by the saved file.
4. **The words.** `unsquared_words` at its edges: the cue's own angle reading as an
   axis's while the receipt's angle off the axis reads as more than nothing, and the
   other way round (Z's F3 positions): are both sentences true, and does neither read
   as square or as nothing? A side of 57.3 mm, of a metre, of 0.5 mm. "1 degree", not
   "1 degrees". The typed pair of N-172: 20, 10, 20.001 and 1000, 500, 1000.001, each
   by Return and by a click on the hidden window: the cue, the receipt, the corners,
   and **the edit after** (a length changed: is the result the part a designer would
   expect, by the saved file?).
5. **F2 and N-173.** The Path with two straight corners (cue as at `3f7afaa3`; the
   click refuses; the path goes on); an arc and two corners (the cue promises, the
   click closes, the D reaches `close_square`: in the band, squared or said by the
   same rule); three corners. **Is it one test?** Read what the cue asks and what the
   click asks; try to make them part (a path whose third corner is on the first; two
   corners at one place; an arc of nothing; a Line of two corners; the Line's Return).
   The Path's cues for clicks that do not close: unchanged against `3f7afaa3`.
6. **Nothing of the earlier rounds undone** (the reports say what each was): the D by
   Return; review AF's chain in the Path tool; the rectangle typed 20, 10 and 20.00001
   or 20.0001 (square, "The length of Line 3, ... follows from the close"); the
   stepped shaft 10, 30, 5, 40, 3, 25, 12 (65282.30 mm3 revolved after Length 1 goes
   10 to 12; with 12.0001 the same to three decimals); the L (the length that gives
   way is Line 3, 52); the diagonals; a move of 0.0004 mm made and not said, 0.001
   said.
7. **Each rule out, by you, in a private copy**: (c) back to "the angle or the
   distance"; the cue's distance words out; the receipt's; the click test back to two
   corners for the Path; and the check over every cell: does it fail when a first
   corner is moved 0.008 mm behind its back (put F1 back)? One whose removal fails no
   cell is a finding.
8. **Expectations changed** against `38709520` in the close tests and elsewhere: each
   old and new value and whether N-172 or N-173 requires it. No test lost by name
   (`cargo test ... -- --list` on both heads). The 236-cell table of the typed trade
   and `sketch10`'s tables untouched. **A fresh engineer's hazards**: anything
   rewritten that did not need to be; a helper duplicated; a cell that asserts what
   the code does and not what the rule says.
9. **The changelog** (`git diff 55ecdec1..b5d4f334`, and the whole `close1` part of the
   v0.34.2 entry on the head): every sentence against what you ran: the rule by the
   distance; 1000, 500, 1000.001 beside 20, 10, 20.001; the limit said; no "taken up
   by the length the receipt names" where none is named; the Path "where that click
   closes the path". A quoted sentence or number you could not reproduce is a finding.
10. **What a ninth pair of eyes on a new model sees that three reads did not.** You
    are not bound to the list above: where the rule or the code looks wrong to you in
    a way nobody asked about (a door a close can come through that no cell covers, a
    sentence that is true and misleading, an edit after a close that gives a part a
    designer would not expect), try it and say so. Say also, in two lines, whether the
    rule as it now stands is one a designer can predict.
11. **Runs:** the close tests and the sketch module's tables
    (`cargo test --release --offline -p solid close` and the four sketch tables named
    in Z's reports); the model's two file tests (`-p solid-model --test
    sketch_file_roundtrip --test opens_as_main`). The engineer's whole app crate and
    34 demos on the final head are relied on: say so.

## Rules that are not negotiable

All of them, without exception. The app is started by hand only as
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
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers and is slow: one
heavy run at a time, and no whole run of the app's crate (the engineer makes it). If
the permission check refuses a command, do not work round it: list the probe as not run
and say what was refused. If I say "stand still", finish the command you are in and
start no build, test or app until "go on". Times from `date`. Every figure comes from a
command's own output; list every probe you did not run.

Your shell may start in another folder: begin every command with
`cd /Users/edwardtan/git/solid-new/.worktrees/reviewB &&` or use absolute paths and
`git -C`. A private copy for the rule-outs has a target folder of its own under your
scratch folder (a first build takes about ten minutes today).

## What to hand back

About an hour. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/review-ak-close1.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
10 each in a line or two, findings worst first with steps an engineer can repeat and
the saved file, the runs with counts, what you did not run.
