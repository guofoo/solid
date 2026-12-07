# Review AF, fourth read of `sketch9` at bcbab7e7

Reviewer: Review AF (Claude, Opus 5.5). Read-only; nothing committed; `git status --short` in
.worktrees/v017 is empty. Started 15:34:52, report about 15:44 (by `date`). Logs and frames are
under `reviewAF/r4/`.

## Verdict: Not clean

F1, F2 and F3 are repaired on the window, and all five put-backs give the engineer's counts.
One thing is new in this branch and worse than `main`:

- **D1 (wrong part, this branch's): a double click with a size typed makes the typed segment,
  then folds a second segment back over it, and the chain stays open.**
  Steps: Sketch Front; Line; click (0,0), click (20,0); type 50; hover (20,30) (status "Segment
  50 mm, vertical, 2 corners"); double click at (20,30). The status says "Segment 0 mm, 4
  corners". The saved curves are (0,0)-(20,0), (20,0)-(20,50) and **(20,50)-(20,30)**: a 20 mm
  line lying on top of the 50 mm one, held Vertical. The chain does not end; Escape then gives
  "Kept as an open path". Saved: `r4/double-click-with-size-typed.solid`; frames
  `r4/w1/b-before.png`, `b-after.png`.
  Why: the double click's first click is a typed click. It makes the 50 and empties the field.
  The second click (`double`) goes to `double_click_line` (`actions.rs` ~307). That ends the
  chain only within the reach of the last corner, which is now (20,50), 20 mm away. So it falls
  through to a plain click at (20,30).
  Without a size the same double click ends the chain at (20,30) (row b0). On `main` (shared
  checkout's binary, 06:27) with "50" in the field, the double click ends the chain at (20,30):
  two curves, (0,0)-(20,0) and (20,0)-(20,30) (`r4/w4/main-dbl.out`). No test covers a double
  click with a size typed.

Smaller, not false but worth a line:

- **D2 (it works without a guide, by N-147's design): a click on the chain's first corner with
  a size typed does not close the outline.** It makes the typed segment past it: with "50" and
  the pointer on (0,0) after (20,0),(20,20), the status said "Segment 50 mm at -135 degrees,
  3 corners" and the click made (20,20)-(-15.355,-15.355), Length only. The cue said so. A
  SolidWorks user clicks the start point to close.
- **D3 (usability): with a text that cannot be read, a click only repeats "Enter a positive
  length, or a length and angle from the horizontal axis, such as 20 45".** The status does not
  say that clicks are held until the field is cleared. After the click, Escape goes to the view:
  - it ends the chain ("Outline cancelled" with one corner, "Kept as an open path" with
    segments);
  - the text stays in the field, through Undo too;
  - the next chain's first click is taken, and its second is refused in the same words.
  Only Escape inside the field, or a change of tool, empties it.

## 1. My F rows on the hidden window (`r4/w1/f.out`, `b.out`)

- **F3.** "Segment 50 mm, horizontal, 1 corner"; the click at (30,2) made (0,0)-(50,0)
  Horizontal, Length 50, Coincident with the origin. The field is empty after. The next cue at
  (30,30) is "Segment 36.056 mm at 123.69 degrees, 2 corners". Agrees.
- **F1, on a point (30,2).**
  - 50 typed: the status has no tail ("Segment 50 mm, horizontal, 1 corner"). The frame shows a
    black cross and the line is not lit (`c-f1-point-50.png`). Made (50,0), not tied.
  - Blank: the tail is "The point goes on Point 4, at (30, 2)", with a green cross and the line
    lit (`c-f1-point-blank.png`). The click joins Point 4 and ends the chain ("Kept as an open
    path").
- **F1, on the axis.** From (-20,10), pointer at (-20,0):
  - 50 typed: no tail; made (-20,-40) Vertical, Length 50, no Point-on.
  - Blank: the tail is "The point goes on the Horizontal axis, at (-20, 0)"; "Point on: Point 14,
    Horizontal axis".
- **F1, on a line.** From (0,6), pointer at (35,6) on Line 1:
  - 50 typed: no tail, no lit line; made (50,6), not tied.
  - Blank: the tail is "The point goes on Line 1, at (35, 6)"; "Point on: Point 22, Line 1".
- **F2.** Each says its size, draws it and makes it, by Return and by a click:
  - Rectangle: "Rectangle 60 x 40 mm", made Length 60, Length 40, area 2400 mm2.
  - Centre Rectangle: "Centre Rectangle 60 x 40 mm", made the same, with its Midpoint.
- **Is any row left where the screen and the line differ?** Only D1's second click, and the
  known one: Alt held on the Return alone cannot be shown before it.

## 2. What a click does now (`r4/w1/click.out`, `click2.out`, `stale.out`)

- On the first corner with 50 typed: makes 50 at -135°, does not close; the cue said so (D2).
  Blank: closes ("Outline added ..."), as before.
- Double click with 50 typed: D1. Blank: ends the chain, as before.
- On a snap target with 50 typed: untied, and the cue had no tail and a black cross (F1).
- With Alt: "Segment 50 mm at 9.181 degrees"; made (49.3595, 7.9773), Length only. Agrees.
- Far, at (100,3), and near, at (5,1): each "Segment 50 mm, horizontal"; each made (50,0)
  Horizontal.
- Text before the first click of Line: the first click is a corner; the next cue is "Segment
  50 mm"; the next click made 50. Said.
- Changing tool clears the field. Line with "50" then Rectangle: empty; a click-made 10 x 10.
  Rectangle with "60 40" then Line: empty; made (30,2).
- Escape with focus in the field: clears the field and keeps the chain. A second Escape
  cancels.
- After a refused Return ("-10"): the click is refused in the same words; the text stays.
- Centreline and Path with "50": a click is a click. The text stays until the tool changes.
- Line, "50" typed in the arc stage: "Arc: click the end" (the arc ignores it). After the arc,
  the cue is "Segment 50 mm at -45 degrees" and the next click makes 50. Said, but typed for
  something else.
- A text the designer did not just type: only by staying in the same tool. "abc" or "60" left
  after Escape in the view, or "50" typed in an arc stage or in Centreline/Path. Each time the
  status says what the next click makes or refuses, before the click.

## 3. "abc"

The status is "Enter a positive length, or a length and angle from the horizontal axis, such
as 20 45", before and after the click; the text stays. Key focus after the click is in the
view: Escape ended the chain rather than clearing the field. See D3.

## 4. The tools of B (`r4/w1/b.out`)

- Rectangle "30 20" in each quadrant from (-40,0): the made bounds follow the pointer's
  quadrant. The status said "Rectangle 30 x 20 mm" in each; frames `q-*.png`.
  - NE: [-40,0]-[-10,20]
  - NW: [-70,0]-[-40,20]
  - SW: [-70,-20]-[-40,0]
  - SE: [-40,-20]-[-10,0]
- Rectangle "60" (one number), "-10 20" and "0 20": "Enter two positive rectangle sizes, such as
  40 x 20" by click and by Return; nothing made; the text stays.
- Rectangle "30x20": 30 x 20.
- Circle "30": "Circle diameter 30 mm"; Diameter 30, area 706.858, by click and by Return.
  Circle "0": "Enter a positive circle diameter", refused.
- Slot "6": "Slot width 6 mm"; Diameter 6, area 148.274, by click and by Return. With "6"
  typed before the second centre, the status stayed "Slot: click the other centre" until that
  click. Then it said "Slot width 6 mm", and the next click made width 6.
- Centreline, Path and Point with "50": a click is a click.
- `typed_with` reads `typed_line` for Line and `typed_shape` for Rectangle, Centre Rectangle,
  Circle and Slot. Every other tool says "Size applies to Line, Rectangle, Circle and Slot".
  There is no Polygon tool: the `SketchTool` enum is Line, Rectangle, Circle, Centreline, Slot,
  Path, Pick, Dimension, CentreRectangle, Trim and Point. `reads_field` covers the same five,
  so the list is whole.

## 5. The oracles and the put-backs (`r4/out-*.log`)

The Line table's oracle builds the words from the committed document's end and its relation,
and the hand figures give the end. The shape table's oracle builds them from the made outline's
bounds, with `by_hand` from the first click, the quadrant and the typed size. Neither asks
`next_line`, `next_shape` or `shape_words`. Both tables also check the field after the act. The
Return act empties the field in the test, standing in for the window.

| Put-back | Failing |
| --- | --- |
| typed click never taken | **336 of 720** (also 63 of 144 shapes), 9 tests |
| field left full | **288 of 720**, 2 tests |
| tail and lit place unfiltered | **3 F1 named** + the rectangle's tie (4 tests) |
| view's cross kept | **3** |
| B out | **126 of 144**, 4 tests |

All match the engineer. No test fails for D1 (nothing covers it).

## 6. Nothing else moved

- **My section-3 rows** (`r4/w1/rows.out`): every made segment and every status on typing is the
  same as in the third read, except row 17. There a click with "50" typed now makes (50,0)
  Horizontal, Length 50 (F3).
- **The designer's seven lengths** (10, 30, 5, 40, 3, 25, 12, then Return), on the window:
  - receipt "Outline added: 3 horizontal, 4 vertical, 7 length dimension, 1 coincident with the
    origin";
  - "Fully constrained", area 1200 mm2;
  - Revolve about the Horizontal axis: "95 x 30 x 30 mm, volume 49008.845 mm3" (the worker's
    final answer).
- **Channel case** (`r4/w3/b-head.txt`):
  - **16 s** to leave "Solving sketch" (17 s at 16472f76, 150 s at e6ddb809, 8 s on main);
  - process CPU 39.3 s after the Return;
  - receipt "Outline added: 10 horizontal, 10 vertical, 20 length dimension", freedom 2.

## 7. Runs

- Build of bcbab7e7: ok.
- The app's tests, filtered to the sketch tables (square, held, path, typed_line, next, trial,
  shape, typed_click, sketch_tools::tests): **77 passed, 0 failed**.
- solid-model `opens_as_main` **3 passed**; `sketch_file_roundtrip` **6 passed**.
- Five put-backs, as above.

## Not run

- The app's whole crate and the 25 demos (relied on).
- The real GPU window (hidden only).
- `main` compared on the shared checkout's 06:27 binary, not rebuilt at c5128699.
- A double click with a size typed in Rectangle, Circle or Slot.
- A size typed with a click on a part edge (Sketch on Face).
- The zoomed-out rows and the after-move statuses of rows 4 and 16 (their made ends match).
- Rows 18 and 19 of the third read were not repeated; F1 replaced them.
- Key focus read directly: the remote shows no focused widget, so I inferred it from what
  Escape did.

## The architect's reading (15:44)

- F1, F2 and F3 are repaired; the oracles are written from what was made; the reviewer's
  counts with each change out match the engineer's (336 and 288 of 720, 3 and 3, 126 of
  144); nothing else moved (the designer's seven lengths, the channel case 16 s).
- **D1 is this branch's and a wrong part**: N-147 changed where a click's corner lands,
  and the double click's second click measures from that corner. Mine to have asked.
  **Decision N-148**: the second click of a double click ends the chain and makes nothing.
- **D3**: Escape takes back the field's text before it ends the chain, wherever the key
  focus is (N-148).
- **D2** stays by design; the status says that the typed size is used and how to place
  the point on what is under the pointer (N-148).
- Back to `sketch9b`'s engineer (its third round, about an hour), then the reviewer's
  read of that delta. The saved part is in `review-af-4-parts/` beside this.
