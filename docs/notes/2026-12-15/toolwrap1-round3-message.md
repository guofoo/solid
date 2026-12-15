# toolwrap1, round 3: a least width that is true, a hold that lasts (message to the same Opus engineer), 2026-12-15

Review BM read your branch at `999069f9` and is not clean, by two classes. Nothing wrong
was done by any press it made, and the repair of finding 8 and N-370's law both held in
its hands. Read first, in the main checkout (`/Users/edwardtan/git/solid-new`):
decision **N-376** (the last row of `docs/DECISIONS.md`) and the report,
`docs/notes/2026-12-15/review-bm-toolwrap1.md` with `review-bm-evidence/`.

This round is small. Do these and nothing else.

## 1. The least width is one true figure, and the table holds it

The changelog says every button is whole from 240 points wide in a sketch on a face and
from 200 otherwise, at 820 high. The reviewer found it false in two ways: with Section
on (cut or gone at 201 to 204 in a part, 200 to 209 in a sketch, 240 to 261 in a sketch
on a face; `range-*.txt`), and on a real window, whose title bar takes 32 of the 820
points (your table draws the body alone; `edge.out`, `edgesketch200.png`).

The platform's least window is 200 by 120 (`MIN_WINDOW_SIZE`, which the app cannot set),
so no layout holds N-357's law at every size. The law is read as: **from a stated least
width, at the height the window opens with (820, its title bar counted), every control
of every stack of bars that can stand together is whole and can be pressed.** So:
- list the stacks from the layout, not from memory: each mode's bars, with Section on,
  with each question (Mirror, Plane, Delete), and whichever of these can stand at once;
- draw at the height a real window's body has, and say how you took it;
- find the least width for each stack at every whole width near it (a step of 20
  missed 201 to 204), and state **one figure** for the changelog, with what is true
  below it. If one figure with a small margin serves every stack, use it;
- the table tests every whole width from that figure up to where your 59 widths take
  over, and those, in every stack;
- the changelog's "Still open" says what happens below the figure, and names the one
  thing that is worse than `main` there: in a sketch with Section on at 200 points the
  plane chooser cannot be reached, where `main`'s single row had it on the window.
No layout work is asked for below the figure. If you see a change of a few lines that
makes the figure lower or removes the chooser's loss, say so in the hand-back; do not
make it.

## 2. The hold lasts until the last button is up

`hold_toolbar_rows` (`app/src/layout.rs`) lets go at any `MouseUp`. With the left button
down on Box, a right press and release elsewhere frees the rows under the held pointer
(`held.out`, `side.out`). The hold runs from the first press to the release of the last
button that is down. Say in the hand-back what ends a hold whose release never comes
(the window loses the pointer or the focus with a button down): the rows must not stay
held for good, and a later press and release must put them right. Red first: a row of
the table for two buttons, failing on content on `999069f9`'s code.

## 3. The table's lists are the program's

The reviewer read the lists of `tests/toolbar_wrap.rs` as written by hand: a tool added
tomorrow would not join the law's table, and nothing asserts its 2,950 cells.
- the sketch's tools and the part's come from the program's own closed lists (an `ALL`,
  or a match with no default arm that fails to compile for a new one);
- the table asserts its size;
- Section stands in each mode, not only in a part;
- the cell `CircleSelected(Line)` logged `picked []` in both modes: it reaches the state
  its name says, by the window's own route, or it goes and the hand-back says why.

## Runs, at your final head

`main` has moved by notes and decisions only; merge it first (`git merge main`). Each
run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as a task you can stop, and
**wait for each to end before you hand back**:
- the build; your tables and the guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`);
- `cargo test --release --offline -p solid -- sketch_ui:: sketch_tools:: sketch_copies::`
  and `-- bar_answers:: bar_fit:: bar_history:: finish::reach_table::`;
- `tools/gate/demos.sh` (all; `git diff main -- demos` stays empty);
- each new take-out, failing on content: the hold back to any `MouseUp`; the least
  width's figure lowered by ten.
**Not yours this round:** the app's whole crate (the architect runs it at your final
head on another machine, decisions N-342 and N-374) and `tools/gate/volumes.sh` (nothing
of the model or the engine changes).

## Hand back

Your last message is the report, in full: the head and commits; the stacks you listed
and the least width of each; the one figure and the changelog's words, verbatim; what
ends a hold that gets no release; the lists' sources and the table's size; red first
for each; each run's command, passed, failed, ignored, seconds; what you did not run;
the tree clean, every hidden window ended with `quit` and seen gone, nothing of yours
running. The rules of your brief hold.
