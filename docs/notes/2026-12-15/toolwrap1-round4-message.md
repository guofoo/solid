# toolwrap1, round 4 (message to the same Opus engineer), 2026-12-15

Review BM read `d4835c00`. Everything you measured holds: your ten figures by its own
measurement at every whole width, the hold in both orders, your take-outs, the lists, the
runs. It is **not clean** all the same, by three findings, and the ruling restates the
claim so that this is the last round on it. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`): decision **N-383** (the last row of
`docs/DECISIONS.md`) and the read,
`docs/notes/2026-12-15/review-bm-toolwrap1-second-read.md` (its evidence is in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/`).

## The findings

1. **A Delete question with three answers.** A private copy of
   `docs/notes/2026-12-04/by-hand-9/parts/bushing-built.solid`, Section on, Cut 1
   selected, 300 wide, Delete: "Delete 4", "Delete Cut 1 only" and "Cancel" have no
   size. Whole from 315 with Section, from 304 without. `main` shows all three at 300.
   Your table had the two-answer question.
2. **Two strips the stacks did not list** (`recent_files` and `recovery_offer` in
   `app/src/layout.rs`): with either standing above a sketch on a face with Section on,
   Section's chooser is gone at 300 (with ten recent files up to 340, back at 400).
3. **The hold.** `MouseDown` of a button already counted replaces the whole record
   (`layout.rs`, `hold_toolbar_rows`): left held, right held, left's release not seen,
   left pressed again: the rows are let go with right still down. And after a release
   that is never seen, other buttons' clicks leave the rows held: narrowed to 300, 31
   controls have no size until that button is clicked again. The changelog does not say
   the second.

## What to build (N-383, a to d)

**(a) The claim starts where the view starts.** `LEAST` becomes the width from which
the view is shown (about 480: state it exactly from the layout, and say how you found
it). The table asserts from there; it may go on measuring and printing below, as it
does. No layout work below that width.

**(b) The stacks come from the layout.** A test reads the children of the column that
stands above the view, from the layout's own definition, and each is either a bar of the
table or named there with its reason for not being one. `recent_files` and
`recovery_offer` join the stacks, in every mode they can stand in.

**(c) Content of the document's length, at a named content.** Fixtures: the three-answer
Delete question of finding 1 (build the part in the test or load a copy of it through
`TempPlace`); the recovery offer with the reviewer's file name
(`machined-cover-plate-revision-two.solid`); the Recent list with ten entries. Then:
- where every control of the stack is whole with these from `LEAST`, assert it;
- where a strip of the moment still pushes a row off at `LEAST` or wider, do not fight
  it: assert that the strip's **own** controls (a question's answers, the offer's two
  buttons, the list's entries) are whole and can be pressed, print what it pushes off,
  assert that what it pushed off is whole again when the strip goes, and list it in the
  changelog.
Say which of the two each strip came to, with the figures.

**(d) The hold.** A repeated press of a button leaves the other held buttons counted.
The reviewer's sequence is a row of the hold's table, red first. The platform's move
events carry no record of the buttons down (I looked: `MouseMoveEvent` has none), so a
release the window never sees can only end as it does now; say in the changelog's "Still
open" what a person sees then (the bars keep their rows until that button is clicked
again or the window loses the focus; made narrower meanwhile, buttons can be cut).

**The changelog.** The first paragraph's sentence takes the new figure and says what the
figure covers (the toolbars, each with Section on or off, the questions, the recovery
offer and the Recent list, at the contents tested). "Still open" keeps your figures
below it, and says plainly that between 300 and the figure a question's answers or
Section's chooser can be off the window where the single row had them.

**Not to build:** toolbars that scroll, a question moved above the toolbars, answers
aligned to the top of their row, shorter captions. If one of them looks like a few
lines to you, say so in the hand-back; do not make it.

## Done means

- Red first for each of the three findings, on `d4835c00`'s code: the three-answer
  question and the two strips fail in the table at your old figure; the hold's new row
  fails.
- Take-outs at the final head, each alone, failing on content: the figure lowered by
  20; a strip removed from the stacks (the layout test names it); the repeated press
  put back to replacing the record.
- The buttons' rectangles at 1,320 and above are `main`'s, as before (N-370): say that
  the round moved none.

## Runs, at your final head

`git merge main` first. Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as
tasks you can stop, each waited for before you hand back: the build; the guards with
`tests::toolbar_wrap::`; `sketch_ui:: sketch_tools:: sketch_copies:: edit_gate::`; the
bar's tables; `working_files::` and `delete` (whatever module holds the Delete
question's tests: name it); `tools/gate/demos.sh`. **Not yours: the app's whole crate**
(the architect runs it at your final head on another machine).

## Hand back

Your last message is the report, in full: the head and commits; the figure and how it
was found; the layout test and what it names; each strip with which of (c)'s two forms
it came to and its figures; the hold's row; the changelog's sentences verbatim; each red
first and each take-out; each run's command, passed, failed, ignored, seconds; what you
saw and did not change; the tree clean, every hidden window ended with `quit` and seen
gone, nothing of yours running. The rules of your brief hold
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`).
