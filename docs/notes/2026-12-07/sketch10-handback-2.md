# `sketch10`: the repair of review AF's eighth read, decision N-160 (hand-back in hand at 02:30; head `1ce2d7a4`)

From the same engineer (`aecaea091ffab9bcf`, `.worktrees/tester`, branch `sketch10`), sent
back at 01:07 with N-160.

**Can this be merged?** Yes, once a reviewer confirms it. The branch is `sketch10`, head
1ce2d7a4. Code commit 6819f63f; the head commit only changes the changelog.

**Rule taken for (2): "the nearer".** It could be built: the pointer's own place is
available to both the cue and the click, and no sketch9 table changed.
- `land_click` (sketch_ui.rs) is now the only place that decides where a blank click
  lands.
- The cue stores the answer (`blank_on`, `blank_at`, `blank_held`), and the click in
  actions.rs uses it as is. The five old conditions are deleted.

**F1:**
- Main: the cue said "30 mm, horizontal", and the file got (5,0)-(35,0).
- Head: the cue says "30.017 mm at -1.909 degrees … goes on the Horizontal axis", and the
  file gets (5,1)-(35,0).
- The vertical twin behaves the same way.

**The table:** `landing::every_click_stores_what_its_cue_said_and_its_start_stays` has
180 cells (10 landings × 3 segments × 3 starts × H/V). Each cell checks (i), (ii) and
(iii) against the saved file.

**Each condition, removed alone, makes something fail:**
- Corner branch: `a_point_under_the_last_corner…` and the origin/edge-end join test.
- Squaring on nothing: 22 cells (Nothing WithinTwo …).
- Other tools take the thing: `another_tool_s_click_on_a_line…` (a Centreline end).
- A point holds: 6 cells (Point, Origin and EdgeEnd, Square MmOff).
- The squared place also lies on the thing: 10 cells (Axis/Line/EdgeAcross WithinTwo On).
- Nearer, always squared: 7 cells (AxisAlong WithinTwo MmOff …).
- Nearer, always the thing: 9 cells (LineAcross Square MmOff …).
- The click uses the cue's answer: 41 cells plus 6 tests.
- The join: 3 tests.
- F5 axis snap: the new F5 test.
- Two conditions failed nothing when removed, so I deleted them; one could never be
  reached.

**Other rulings:**
- **(3):** a click at the last corner on the origin or an edge end now ties the corner to
  it and ends the line. Window replay of F2: main saved a 0 mm line; head saves one side
  ending at (0,0).
- **(4):** within the corner's 8 px, a pointer less than 1 px off an axis now goes along
  it. Replay at (23,-72): "Segment 2 mm, vertical". Main made it at 0 degrees, and review
  AF's eighth read measured -87.18 degrees.
- **(5) F3:** not fixed; listed as known. A fix needs a model operation that merges two
  points into one.
- **(6) F6:** listed as known.

**Changelog:** the "corner does not move" sentence is replaced and every sentence checked
against the table.

**Runs** (logs in `sketch10/n160/` in the scratchpad):
- App crate: 1022 unit tests plus the others, 0 failed.
- Demos: 34 passed, 0 did not.
- Two file tests: 3 and 7 passed.
- Condition removals: `drops.log`.

**Not run:** a part edge across the segment at a slant, and Path-tool clicks.

## The architect's reading (02:35)

- The delta from `db7ff239` is seven files, 578 lines in and 83 out, all under
  `app/src` and the changelog; a trial merge with `main` is clean. I read `land_click`
  whole. It is the shape N-160 asked for: one function, called by the cue, whose answer
  (where, on what, held or not) the click stores as it is; the five conditions in the
  handler are gone. On nothing: squared. On something point-like (a point, the origin,
  an end or the centre of an edge, a crossing of two curves): there, not squared. On
  something long: both where the squared place lies on it too; otherwise the nearer to
  the pointer's own place, measured as the pointer's distance across to the squared line
  against its distance to the thing's place.
- **What that makes of F1**: the pointer on the axis lands on the axis and the segment
  is not squared ("30.017 mm at -1.909 degrees"); the pointer nearer the level line gets
  the level side and no tie. A designer chooses by where the pointer is, and the cue
  says which before the click.
- **Questions for the reviewer:**
  1. *The click now takes the cue's answer as it is*, so the cue's memory matters more
     than at the eighth read (`blank_decided`): a click with no cue before it, or with
     Alt changed between the hover and the click, is asked again.
  2. *The count of the app's tests* is given as 1022 "plus the others" where the last
     hand-back said 1025: the names before and after are compared; a test that went is
     named with its reason.
  3. *The nearer is measured in millimetres of the sketch*, the reach in pixels: at a
     zoomed view and in a turned view the same pointer place answers how?
  4. *Two conditions were deleted because nothing failed without them*: which, and is
     what they guarded reachable on the window?
- F3 (two ends made Coincident leave the outline open) is listed as known: it needs a
  model operation that merges two points; that is a piece of its own after the tag, not
  a few lines. Accepted.
- Review AF's ninth read started 02:37 at `1ce2d7a4` (`review-af-brief-9.md`).
