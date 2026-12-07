# Review AF, ninth read: `sketch10` at `1ce2d7a4` (N-160)

Reviewer AF. Read-only. 02:31:35 to 02:48 PST, 7 December 2026 (times from `date`).

- **Worktree:** `.worktrees/v017`, detached at 1ce2d7a4; `git status --short` is empty.
- **Mutants:** only in `reviewAF/copy`, refreshed with `git archive HEAD` and restored afterwards (`diff -r` clean).
- **The app:** started only hidden with `--remote`, on new paths in `reviewAF/r9/w-*`. Each was stopped with `quit`; pgrep confirmed.
- **Logs and files:** everything is under `reviewAF/r9`.

## Verdict: **Not clean**

The repair holds. The Line and the Path tool gave one answer for cue, preview, chain and saved file in every probe:
- the opening view, 4x zoom in, 4x zoom out, and Iso;
- landing on nothing, an axis, a sketch line, the part's edge (along and across), a point, the origin and an edge's end.

No test was lost.

It is not clean for one reason, G1: F1's fault is still in the **Centreline** tool, a pre-existing fault the frozen `main` has too. The changelog's sentence is scoped to "A Line click", so the branch's own words stay true. If the class is ruled to be the Line's only, the delta is clean.

## Findings

### G1. A Centreline click near-square onto an axis moves its start and says a length it does not make.

Steps (Sketch Front, Centreline):
1. Click (1, 60).
2. Hover (0, 90). The cue says "Centreline 30.017 mm. The point goes on the Vertical axis, at (0, 90)".
3. Click. The receipt says "Centreline added: 1 vertical, 1 coincident".
4. Saved: (5.65e-14, 60) to (5.65e-14, 90.0000056).

So the start, clicked at (1, 60) and tied to nothing, has moved 1 mm. The cue said 30.017 mm; the line made is 30 mm and vertical. The saved files are the same on head and frozen main (`r9/w-w6-head`, `r9/w-w6-main`; the `sk` dumps are identical).

This is F1's class in a tool that `squares_clicks()` leaves out, while the Vertical is still added when the line is added. Not probed: Arc ends near-square.

### G2 (remote only). The Alt flag on a mouse event with no Alt key event follows the event, not the cue.

| Steps | Cue showing | Stored |
| --- | --- | --- |
| Hover (765,446): squared cue, then down/up with alt=1 and no key event | "Segment 30 mm, horizontal" | free (5,1) to (34.954, 1.216) |
| Hover with alt=1, then down/up without alt | "29.955 mm at 0.413 degrees" | squared (35,1), Horizontal |

With real Alt key events (down or up) between the hover and the click, the cue changes first and the click stores what it says (rows C and B2 below). A real window sends those key events. I list G2 so the architect can rule on it; I do not count it against the verdict.

### G3 (very small). A typed size is stored rounded.

At an edge's end, "14.142135623730951 45" is stored as Length 14.142136, and the solve then moves the start by 2.7e-7 mm, to (9.99999973, -2.7e-7) (`r9/w-edge2`). This is older than the branch.

## Item 1. F1 and the nearer, on this head

**F1:**
- Cue: "Segment 30.017 mm at -1.909 degrees, 1 corner. The point goes on the Horizontal axis, at (35, 0)".
- The preview runs from (5,1) to the pointer on the axis, and the chain is the same after the click (`r9/w-w1-head/z-f1-*.png`).
- Saved: (5,1) to (35,0), with only a point-on-axis tie.
- The vertical twin: (1,5) to (0,35), "30.017 mm at 91.909 degrees".

Each of the four is one answer, and the start stays where it was clicked.

**The nearer at the opening zoom (3.288 px/mm), column x = 765**, each row a fresh chain:

From (5, 1) against the axis:

| Rows | Answer (cue = saved) |
| --- | --- |
| 444–448 (5 px) | "Segment 30 mm, horizontal": (35,1), Horizontal, no tie |
| 449–451 (3 px) | "30.017 mm at -1.909 degrees … Horizontal axis": (35,0), not squared |
| 452 | (35,-1) at -3.814 degrees |

From (4.86, -18.85) (an Alt start, since a grid start 1 mm off snaps onto the line) against a sketch line at y = -20:

| Rows | Answer |
| --- | --- |
| 508–513 | squared, "30.137 mm, horizontal" |
| 514–517 | on Line 1 at (35,-20), "at -2.195 degrees" |

**The part's edge** (Box 40x20x30, Sketch on Face front, 12.69 px/mm), from (-15, 9) against the top edge at y = 10:

| Rows | Answer |
| --- | --- |
| 316–329 | on the edge at (15,10), "30.017 mm at 1.909 degrees", point-on tie |
| 330–337 | "Segment 30 mm, horizontal" at (15,9) |

Across the right edge: from (-10,1) to (20,0), the answer is "both": "Segment 30 mm, horizontal … edge (front / right), at (20, 1)", stored (20,1) with the Horizontal.

Every row's cue equals what was saved (`r9/w-w2-head`, `r9/w-edge2/out.txt`).

## Item 2. The cue's answer, taken as it is

`place_the_cue` runs inside the click (actions.rs:319) before `decided` is read. `blank_decided` is reset in `hover`, `finish_gesture`, `choose` and at the start of `place_the_cue`. On the window (`r9/w-w3-head`, `r9/w-w3b-head`):

| Probe | Result |
| --- | --- |
| D: a remote click at another row with no move | stores that row's answer, (35,0) on the axis |
| E: a wheel zoom elsewhere under a still pointer | the cue is remade ("13.038 mm at -85.601 degrees"); a press with no move stores (6,-12), as said |
| C: the Alt key down after the axis cue | "29.971 mm at -1.912 degrees", stored free (34.954, 0) |
| B2: the Alt key up | the cue goes back to "30 mm, horizontal" and stores (35,1) with Horizontal |
| G: Backspace under a still pointer | the cue is remade from the earlier corner; stores (5,-29) to (35,0) as said |
| H: a tool change and back | the chain is gone ("Line: click the corners"); a press starts anew |

No stale answer found, except G2 (Alt with no key event).

## Item 3. Each condition taken out (sketch tests, 150)

| Condition | Mine | `drops.log` |
| --- | --- | --- |
| Nearer, always square | 7/180 cells and `a_click_held_by_a_point_or_a_line` | D7: 7 cells, 2 tests |
| Nearer, always the thing | 9/180 | D8: 9 |
| A point holds | 6/180 | D4: 6 |
| The squared place lies on it too | 36/180, plus `the_designers_shaft…`, `f1_on_the_axis_a_typed_length…`, `where_a_typed_size_sets_aside…` | D6: 10 cells, 1 test |
| The click uses the cue's answer | 7 tests: 41/180, 46/96, 4/135, 3/10 | D9: 41 cells, 6 tests |
| On nothing, squared | 22/180, 30/96, 4/135 | D2: 22 |
| F5 near-axis | 1 test | D11: 1 |

The engineer's run was at 01:49 with 149 tests, against 150 on this head.

The two that were deleted:
- the Alt half of D3 ("other tools and Alt: the thing");
- D5 ("the square place is the thing's").

Alt cannot reach `land_click`'s long branch: with Alt the view reports Free, and `squared_click(…, free)` keeps the place. D5 is a subset of D6: the document is asked at the squared place.

## Item 4. The table's route

The landing table hovers with `App::sketch_hover_at`, the window's hover handler. It clicks with a `ViewportAction::SketchClick` through `handle_actions`, which goes to actions.rs, then `place_the_cue`, then `land_click`. That is the window's route.

With no window, the view's hit is the `reported` fallback. The table's `snap()` stands in for the view: points within REACH, and no grid rounding. The rounding is covered by my window rows above.

## Item 5. No test lost

Names from the engineer's two logs:
- **db7ff239:** 1029 lines, which is 1018 passed, 2 ignored and 5 others plus the rest.
- **6819f63f:** 1033 lines, which is 1022 passed, 2 ignored and the others.

None went. Four are new:
- `landing::a_click_on_the_origin_or_an_edge_end_at_the_last_corner_joins_it_and_ends_the_line`
- `landing::another_tool_s_click_on_a_line_level_with_its_first_corner_goes_on_the_line`
- `landing::every_click_stores_what_its_cue_said_and_its_start_stays`
- `stay_tests::within_reach_of_the_last_corner_a_typed_size_a_pixel_off_an_axis_goes_along_it`

`--list` on this head gives 1024 tests in the app's binary (1022 plus 2 ignored); the only differences are the format of other binaries. The head commit after 6819f63f changes the changelog only.

The test files' diff has no removed lines: additions only (the stay helpers made `pub(super)` were in the eighth read). Cell counts: 135, 216, 15, 96, 233, 96, 10 and 10 as before, plus 180.

## Item 6. The other tools and the Path, head against frozen main

Rectangle (corner on the axis, corner on a line), Circle, Centreline and Arc: the saved files are identical (`r9/w6-*.sk`), and the receipts are the same. G1 is the Centreline.

The Path tool, with Return to finish (`r9/w-w6p-*`):

| Case | Head | Main |
| --- | --- | --- |
| On nothing, near-square | (5,-40) to (35,-40), "Path added: 1 horizontal" | (5,-39.5) to (35,-39.5) |
| Onto a point | (79,-50) to (80,-20), "1 coincident", no Vertical, start stays | moved the start to x = 80 |
| Onto the axis | (5,1) to (35,0), no Horizontal | (5,0) to (35,0) |

On head each cue equals what was saved.

## Item 7. What neither of us had run

- **The part's edge as the landing:** above. Not run: an edge at a slant (a box face has none).
- **F1 at 4x zoom in (12.5 px/mm)**, start (5.41,0.95):
  - rows 440–444: squared, "29.594 mm, horizontal";
  - rows 446–450: the axis, "29.609 mm at -1.83 degrees", point-on.
- **F1 at 4x zoom out (0.855 px/mm)**, start (4.47,1.17):
  - rows 448–449: squared;
  - row 450: the axis, at -2.199 degrees.
- **Iso (turned view)**, column x = 732:
  - rows 492–496: squared, "30 mm, horizontal";
  - row 498: the axis, "30.017 mm at -1.909 degrees";
  - the rows past it: grid.

  Every row has one answer: cue equals saved.
- **Return in a dimension's Value field with a chain open:** pressing the "Length 1 = 30 mm" row (this ends a one-corner chain) shows the field. "35" and Return gives "Length 1 = 35 mm. Sketch 1 is fully constrained". Nothing is made in the sketch, and the Size field keeps "20".
- **The Hole's fields:** not reachable while a sketch is open; not run.
- **Return reading the Size field in the four other tools**, focus on the view:

| Tool and text | Result |
| --- | --- |
| Rectangle "20 10" | "Outline added: 2 horizontal, 2 vertical" |
| Centre Rectangle "20 10" | "Added Centre Rectangle" |
| Circle "8" | "Added closed outline" |
| Slot "6" after one centre | "Slot: click the other centre" (it waits for the second centre) |

## Item 8. F2, F5, F3 and F6

- **F2:** a typed end on the origin, then the click. "puts the last corner on the Origin … ends the line", then "Kept as an open path". Saved (30,40) to (0,0), Coincident to the origin, no line of 0 mm.
- **F2 on an edge's end (20,10):** joined: "Kept as an open path … Snapped to the part", Coincident to the edge's end point.
- **F5:** corner (23,-70) at pixel (725.6, 680.2), "2" typed:

| Pointer | Cue | Made |
| --- | --- | --- |
| (+0, +7) and (-1, +7), under 1 px off | "Segment 2 mm, vertical" | (23,-72) |
| (+1, +7), 1.38 px off | "at -78.772 degrees" | (23.389, -71.962) |
| (-2, +7) | "at -103.996 degrees" | (22.516, -71.941) |
| (+2, +7) | "at -70.824 degrees" | (23.657, -71.889) |
| (+7, 0) and (+7, +1) | "horizontal" | |
| (+7, -1) | "at 10.057 degrees" | |
| (+7, +2) | "at -13.057 degrees" | |

  Each cue equals what was made.
- **F6:** as the known problem says: the double click joins, the second click begins "1 corner", Escape gives "Outline cancelled".
- **F3:** the known text is true, as replayed at the eighth read ("1 path, no closed outline"); not re-run.

## Item 9. Changelog

| Sentence | Verdict |
| --- | --- |
| "A Line click with the field empty is stored where its cue drew it … the corner it starts from stays where it was" | True for the Line and for the Path in every probe |
| The F1 before and after | True |
| The rule, sentence by sentence | Matches the window rows |
| "on the origin or a corner of the part, the click added a side of 0 mm" (main) | True: the eighth read's F2 |
| The F5 sentence ("within a pixel … a fraction of a pixel to the side") | True |
| The known problems for F3 and F6 | True |

The section does not mention that a Centreline still moves its start (G1).

## Item 10. Runs on 1ce2d7a4

- Build: exit 0.
- Sketch tables (`sketch_tools`): 150 passed (`r9/tests-sketch-head.log`).
- Model: `opens_as_main` 3 passed and `sketch_file_roundtrip` 7 passed.
- I relied on the engineer's whole app crate (1022 passed, 2 ignored, plus the others) and the 34 demos, and did not repeat them.

## Not run

- An edge at a slant.
- The Hole's fields with a chain open (not reachable).
- An Arc's ends near-square.
- Undo as a stale probe.
- The whole app crate and the demos.
- F3 replayed again.

No command was refused.
