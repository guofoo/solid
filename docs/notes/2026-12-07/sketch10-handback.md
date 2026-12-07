# `sketch10`: hand-back (in hand by 00:48; head `db7ff239`)

From the engineer of `sketch9c` and `sketch9d` (`aecaea091ffab9bcf`, `.worktrees/tester`,
branch `sketch10` from `main`), started 21:06 on the 6th from `sketch10-brief.md`
(decision N-157, rulings 2 to 5).

**Can this be merged: Yes.** Head db7ff239 on `sketch10`. It changes no forbidden file
and does not touch the viewport.

**Rulings** (all held against the code):
- **(2)** A squared click now stores the corner on the axis, where the cue drew it, and
  the start stays put. A click that lands off the axis on a point, line, origin or edge
  is not squared.
- **(3)** Return reads the Size field wherever the focus is, in all five tools that read
  it.
- **(4)** A click on a point lying at the last corner joins the two and ends the line,
  including when the view snapped to the corner itself. Coincident's second click at one
  place takes the point not yet picked.
- **(5a)** The cue says "The typed size closes the outline on its first corner".
- **(5b)** Near the last corner the cue says "move the pointer farther from the corner,
  zoom in, or type a length", and a typed size follows the pointer once it is 2 px or
  more away (Line only).

**Tests, each failing with its repair out** (log: `sketch10/repairs-out.log` in the
scratchpad):
- **(2)** `a_squared_click_is_saved_where_its_cue_drew_it_and_its_start_stays`: 96 cells,
  each checked on the saved file. With the repair out 46 fail, for example "no saved side
  [0,0]-[30,0]".
- **(2)** The designer's three clicks and
  `a_click_held_by_a_point_or_a_line_is_not_squared` also fail with it out.
- **(3)** `return_answers_…`: 10 of 10 fail, for example "from the view ("Outline
  added…")".
- **(4)** `every_cue_that_ends_or_closes_is_what_its_click_does`: 10 cells, 2 to 4 fail.
- **(4)** `a_point_under_the_last_corner_…` fails with "4 corners. A click here places
  nothing…". `coincident_s_second_click…` fails at stay_tests.rs:702.
- **(5)** The 5a and 5b tests fail on the old words, and on "at 0 degrees" / "at -33.69
  degrees".

**Re-recorded cell:** the squared row of the 135-cell table now has to be exact to 1e-6.
It used to allow 1 mm.

**Receipt count changes:** a near-square click on a point or line now gets no Horizontal
or Vertical.

**In the hidden window, before (frozen main) → after:**
- **(2)** The designer's clicks saved (-70,-29.5)/(-40,-29.5) before; now
  (-70,-30)/(-40,-30).
- **(3)** "2O" then Return: "Outline added" before; now "'2O': O is not a unit", and
  nothing is made.
- **(4)** Before: "places nothing" and nothing made, or a closed outline with a 0 mm
  fourth side. Now: "puts the last corner on Point 2 …", and the click joins.
- **(4)** Coincident: "No outline selected" before; now "Coincident added".
- **(5a)** The close is now said.
- **(5b)** It made (22,-20) before; now (20,-22).

**Changelog:** I removed the known problem "drawn at (30,1), added at (30,0)" and rewrote
the N-147 known problem. Known and left: a size typed within 2 px of the last corner
still goes at 0°. A close within 2° of an axis is still squared when the chain is added.

**Runs:**
- App crate: 1025 passed.
- Demos: 34/34. v0.3, v0.7 and v0.8 were updated for the new words.
- Model: `opens_as_main` 3, `sketch_file_roundtrip` 7.
- Logs are in `sketch10/` in the scratchpad. The earlier logs there marked `-1-` and
  `-mixed` are superseded.

**Not done:** I did not reproduce the designer's exact "three different corners" case.
Its class is covered.

## The architect's reading (00:50)

- Four commits, eleven files, none of the forbidden ones (`relations.rs`,
  `trial_tests.rs`, the model's `references.rs`, the health); `main` moved only in notes
  and decisions since the branch was cut, so its head is the merged tree for code. A
  trial merge is clean.
- I read `actions.rs`, `sketch_tools.rs` and `dimensions.rs` of the change. Three
  questions go to the reviewer by name:
  1. **The squared decision is made in two places**: the window's handler in
     `actions.rs` (with five conditions after `squared_click`) and the test-only
     `Drawing::click`. A table that drives the second does not hold the first: the
     repair is put out in `actions.rs` alone to see which tests fail.
  2. **The click reads what the cue remembered** (`blank_joins`, `blank_held`: "as the
     cue found it, just now"): a click that arrives with that memory stale (no hover
     before it, after Backspace, Undo, a typed Return, a view change) would join or
     square by an old answer.
  3. **Return now answers for the Size field wherever the focus is**: with a chain open,
     a Return typed into another field (a dimension's value, a rename box) must still do
     that field's work and make nothing in the sketch.
- **A change of behaviour to weigh**: a near-square click that lands on a point, a line,
  the origin or an edge is no longer squared and gets no Horizontal or Vertical. True to
  where the thing is; whether a habit is lost by it (an L drawn by clicks on existing
  corners) is asked of the reviewer.
- **Left, and it is finding 3 again at the close**: "a close within 2° of an axis is
  still squared when the chain is added": the closing side's two ends are corners that
  exist, so the solver moves them. It is in `relations.rs` and goes with ruling 1
  (`close1`): the reviewer measures its size.
- The designer's finding 4 exactly as they did it was not replayed by the engineer: the
  reviewer does.
- Review AF's eighth read started at 00:52 on `db7ff239` (`review-af-brief-8.md`).
