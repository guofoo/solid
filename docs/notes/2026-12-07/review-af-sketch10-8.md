# Review AF, eighth read: `sketch10` at `db7ff239` (N-157, rulings 2 to 5)

Reviewer AF. Read-only. 00:49:56 to 01:06 PST, 7 December 2026 (times from `date`).

Where things were:
- **Worktree:** `.worktrees/v017`, detached at db7ff239. `git status --short` is empty at the end.
- **Mutants:** only in the private copy `reviewAF/copy`, refreshed with `git archive HEAD`. After the runs it was restored (`diff -r` against the worktree is clean).
- **The app:** started only hidden with `--remote`, on new paths or copies in `reviewAF/r8/w-*`. Each was stopped with `quit`, and pgrep confirmed it had gone.
- **Builds:** the head build is in the worktree's `target/`. The frozen main build is `main-bin-9e8ca03a`.

## Verdict: **Not clean**

The four designer findings are repaired on the window. They now read word for word as the cues say, and the saved files match. All five repairs fail their tests when taken out.

It is not clean because of F1. Ruling (2) and the changelog's new sentence ("that corner does not move") are false when the squared click lands on an **axis**:
- the corner it started from is moved silently;
- the cue draws one segment, the chain shows a second and the file saves a third;
- no table has a row where the click lands on an axis.

## Findings, worst first

### F1. A near-square click that lands on an axis moves the corner it started from. Main does the same; the branch's sentence makes it false.

Steps (Sketch Front, Line):
1. Click (5, 1).
2. Hover (35, 0), which is on the Horizontal axis, 1.9 degrees off square. The cue says "Segment 30 mm, horizontal, 1 corner. The point goes on the Horizontal axis, at (35, 0)".
3. The preview draws (5,1) to (35,1), level, 1 mm above the pointer (`r8/w-axg-head/z-ax-cue.png`).
4. Click. The chain shows (5,1) to (35,0), slanted (`z-ax-after.png`).
5. Escape. Saved: **(5, 0) to (35, 0)**, Horizontal plus a point-on-axis tie. The start, clicked at (5,1) and tied to nothing, has moved 1 mm.

The vertical-axis twin gives the same result: (1,5) then a click on (0,35) saves (0,5) to (0,35).

| | Head | Frozen main |
| --- | --- | --- |
| Saved files | `r8/w-ax-head/t.solid`, `r8/w-axg-head/t.solid` | `r8/w-ax-main/t.solid` |
| Result | the same as main | the same as head |

Why it happens:
- `blank_held` leaves out axis ties.
- So the cue squares the segment.
- The click's `keeps` sees that the squared point would leave the axis, and stores the click unsquared.
- `place_landed` still gives the segment its Horizontal, so the solver moves the start.

The 96-cell table has no "lands on an axis" row: its ends are at (-70,-30) plus 30 mm and never on an axis.

Two changelog texts are untrue for this case:
- the new "and that corner does not move";
- the removal of the known problem "the chain being drawn shows that corner where it was clicked until the chain is added".

### F2. A typed end that lands on the origin: the click makes and saves a 0 mm line. Main does the same.

This is finding 4's class with the origin as the landing point. Ruling (4) joins only a sketch point.

Steps:
1. Line, click (30, 40).
2. Hover (0, 0).
3. Type "50 233.13010235415598" and press Return. The cue says "Segment 0 mm, horizontal, 2 corners. The point goes on the Origin, at (0, 0); hold Alt to place it free".
4. Click. The status says "3 corners. A click here places nothing...".
5. Escape. Saved: line 2 runs from (-1.2e-7, 9.3e-8) to (0, 0), a zero-length line, and the typed end has moved 1.5e-7.

The cue said "0 mm" and a 0 mm line was made. That is true, but a degenerate curve is now in the file. Files: `r8/w-o2-head/t.solid` and `r8/w-o2-main/t.solid`.

### F3. The Coincident tool now adds the relation at one place, but the outline stays open.

Finding 4's own workaround now gets "Coincident added", but it does not do what the designer wanted (a closed outline):
1. On the designer's channel (a copy), delete the wall.
2. Type "28.10695 260" and press Return, then Escape.
3. Use Coincident on Point 7 twice. The status says "Coincident added. Sketch 1 is fully constrained".
4. Finish Sketch says "Sketch 1: 1 path, no closed outline", and Properties says "Fully constrained. The outline is open at 2 points", "0 closed outlines".

The words are true, but a SolidWorks user expects a closed contour. File: `r8/w-f4d-head/`.

### F4. The five conditions after `squared_click` in `actions.rs` are held by no sketch table (item 2).

- With `let point = squared;` (all five conditions dropped), all 146 sketch tests pass.
- Each condition dropped alone also passes 146 of 146: `blank_held`, `existing`, `at_origin`, `part`, `ties.all(keeps)`.
- Only taking the squaring out entirely fails: 3 tests (46 of 96 cells, 4 of 135, and the designer's test).
- Most of the conditions repeat `blank_held` inside `squared_click`. `ties.all(keeps)` (the axis) is the one that decides anything, and F1 is that case.

### F5 (small). A size typed within the last corner's 8 px takes the pointer's raw direction, and a pixel moves that direction a lot.

- At the opening zoom, the corner at (23,-70) with the pointer 2 mm below gives the cue "Segment 2 mm at -87.18 degrees", which is not squared.
- It made (23,-70) to (23.098,-71.998), as the cue said.
- The changelog's own example, (20,-20) to (20,-22) "vertical", depends on landing on a lucky pixel.

### F6 (small). A double click on a point at the last corner: the second click starts a new chain at that point.

- The first click joins and ends the line.
- The second click begins "1 corner"; Escape cancels it ("Outline cancelled").
- Nothing is lost. The changelog's known problem covers only "a double click whose first click closes".

## 1. The designer's steps, main (9e8ca03a) and then head

**Finding 3, the L by clicks** at (0,0), (60,1), (60,8), (8,9), (9,40), (0,40.6), closed on (0,0):

| | Cues | Saved corners |
| --- | --- | --- |
| Main | 60 / **7** / 52 / **31** / 9 / 40 | (0,0) (60,0) (60,8.5) (8.5,8.5) (8.5,40) (0,40) |
| Head | 60 / **8** / 52 / **32** / 8 / 40 | (0,0) (60,0) (60,8) (8,8) (8,40) (0,40): every side as its cue said |

**Finding 3, the minimal repeat** (-70,-30), (-40,-29), (-39,-10), Escape:

| | Saved | Cues |
| --- | --- | --- |
| Main | (-70,-29.5) (-40,-29.5) (-39,-10) | |
| Head | (-70,-30) (-40,-30) (-39,-10) | "Segment 30 mm, horizontal"; "Segment 20.025 mm at 87.138 degrees" |

**Finding 2** (three corners; "2O"; a refused click; Return):
- **Main:** "Outline added: 1 horizontal, 1 vertical", a triangle closed, "2O" still in the field.
- **Head:** "'2O': O is not a unit". Nothing is made and the field keeps "2O". Escape empties the field, then a second Escape gives "Kept as an open path".

**Finding 4, exactly as the designer did it**, on a copy of `by-hand-12/parts/channel.solid`: Edit Sketch, Pick Line 13, Delete, Line from Point 6, hover Point 7, type "28.10695 260", Return.

| | Main (`r8/w-f4-main`) | Head (`r8/w-f4-head`) |
| --- | --- | --- |
| Cue after Return | "Segment 0 mm at 14.036 degrees, 2 corners. The point goes on Point 7, at (59.119, 8.32), and the line ends there" | "2 corners. A click here puts the last corner on Point 7, at (59.119, 8.32), and ends the line" |
| The click | "Outline 1: A path needs at least three different corners" | "Closed outline" |
| Then | Escape saves a 0 mm segment as well; Coincident's second click says "No outline selected." (word for word as the designer saw it) | The saved line uses Points 6 and 7, keeps Length 28.10695 and Angle 260, and makes one closed outline |

The Coincident route on head is F3.

**Finding 7** (the 2 mm step):
- **Words:** "2 corners. A click here places nothing: move the pointer farther from the corner, zoom in, or type a length" on head, against "... move the pointer to the next corner" on main.
- **"2" typed, the pointer 2 mm below:** head made (23,-70) to (23.098,-71.998) at -87.18 degrees, which is F5; main gave "Segment 2 mm at 0 degrees".

## 2. Which path the tables drive

`square_tests::squared_clicks` and the stay tables press through the window's handler (`stay_tests::press`, then `handle_actions`). With the repair taken out of `actions.rs` alone (`let point = point;`), three tests fail:
- the 96-cell table, 46 of 96 cells;
- the 135-cell table, 4 of 135 cells;
- the designer's squared clicks.

The conditions are F4.

## 3. The cue's memory at the click

`place_the_cue` runs inside the click handler (actions.rs:319) before the click reads `blank_joins` or `blank_held`. `finish_gesture` and `choose` reset both, and `hover` resets `blank_joins`.

On the window I found no stale case:

| Probe | Result |
| --- | --- |
| Join cue, then a press at another pixel with no move | made a segment to the press, no join |
| Join cue, resize and back, press with no move | joined, as the cue said again |
| Backspace after the landing | the cue goes back to "... and the line ends there", and the click ends it there |
| Alt down and up | the cue changes each time; the click is squared, saved (-70,-30) to (-40,-30) |

Not run on the window: Undo, a tool change and back, a turned view before the click. For these I rely on the code reading that the cue is remade at every click.

## 4. Return, one step to the side

`main.rs:328` calls `sketch_key` only when the focus does not take text.

| Case | Result |
| --- | --- |
| A Line chain with "20" typed, Return in the Name field | "Renamed to Sketch Q"; nothing made in the sketch; "20" kept |
| Focus on the view | Return made 20 mm |
| Field empty | Return closed the outline ("Outline added: 1 horizontal, 1 vertical, 1 length dimension, 1 coincident with the origin") |

Not run: a dimension's Value field, the Hole's fields, a row's rename box. The four other tools on the window were not run either; I relied on the engineer's 10 cells.

## 5. Ruling (2), one step to the side

- **Several squared clicks in a row:** in the L, every corner is exactly on its axis.
- **100 mm at 1.72 degrees:**
  - the preview draws the corner at (50,-30), 10 px below the pointer, before the click (`r8/w-long-head/c-long-cue.png`);
  - saved (-50,-30) to (50,-30);
  - a typed 15 and Backspace keep the corner at (50,-30); Undo removes the path.
- **Alt:** the click is free.
- **The new exception, against main:**

| Case | Head | Main |
| --- | --- | --- |
| Rectangle side deleted and redrawn on its corners | Horizontal kept (exact) | same |
| Two other paths' points 1 mm off square, joined by clicks | "Segment 30.017 mm at 1.909 degrees", no Horizontal, nothing else moves | squared, and **both other paths' ends moved 0.5 mm** |
| To the origin, 1.9 degrees off | no Vertical, the start stays at (1,-30) | moved it to (0,-30) |

  Nothing a designer relied on is lost; main moved geometry nobody touched. Files: `r8/w-hab-*`.
- **Not run:** an edge of the part, a start on another outline's point, after a zoom or a turned view.

**The close within 2 degrees, for its size** (`r8/w-close-*`, head equal to main):

| Chain | Closing side | What moved |
| --- | --- | --- |
| (-70,-30) (-40,-30) (-40,10) (-71,10), closed on (-70,-30) | 40 mm, 1 mm off | The first corner (clicked on the grid) and the last both move to x = -70.5, 0.5 mm each. Cues said 30 and 31; saved 30.5 and 30.5 |
| From the origin: (0,0) (30,0) (30,40) (-1,40), closed | 40 mm, 1 mm off | The last corner moves the full 1.0 mm to (0,40). The cue said 31, saved 30 |

In general, a corner moves by up to L·tan2° (when one end is tied), or by half of that at each end (when both are free).

## 6. Ruling (4), one step to the side (`r8/w-j-head`, `w-j3-head`, `w-o-head`)

| Case | Result |
| --- | --- |
| Another outline's point | joins, "Kept as an open path" |
| The chain's own first corner by a typed size | "The typed size closes the outline on its first corner", and Return closes |
| A middle corner by a typed size | "That corner is already in this chain. Choose a different length or angle", and the click the same |
| Three points at one place | the cue names "Point 10 and Point 13"; the click joins Point 10 |
| Coincident with three points at one place | the second click adds 10 and 13; the fourth click says "The relation is redundant" |
| Origin under a point | Coincident takes the point, then the origin |
| Undo after a join | "Undo Line" removes it in one step |
| Double click | F6 |
| A part's edge | not run |

## 7. Each repair taken out (sketch tests, 146)

| Repair taken out | Tests failing | Cells failing | Engineer's count |
| --- | --- | --- | --- |
| (2) squaring, in `actions.rs` | 3 | 46/96, 4/135 | 46 |
| (3) Return | 1 | 10/10 | 10/10 |
| (4) the click's join | 2 | 3/10 | 2 to 4 |
| (4) the cue's join | 2 | 4/10 | |
| (4) Coincident | 1 | | |
| (5a) | 2 | 2/10 | |
| (5b) | 1 | | |
| `clicked_at(clicked)` | 1 | | |

## 8. Tables

| Table | Main | Head |
| --- | --- | --- |
| stay (cells) | 135 | 135, plus 10 (Return) and 10 (promises) |
| square (cells) | 216 / 15 / 96 / 233 | the same, plus 96 (squared clicks) |
| `#[test]` in square | 12 | 15 |
| `#[test]` in stay | 11 | 18 |

- No cell was dropped.
- The one tolerance change is as claimed: the squared row's slack goes from 1 mm to 1e-6.
- The demos v0.3, v0.7 and v0.8 change only the STAY words, and the new words are what the window shows.

## 9. Changelog

| Sentence | Verdict |
| --- | --- |
| The typed close | true on the window |
| The 2 mm example | true for its pixel; see F5 |
| N-147's rewrite ("a click on that point then ties the end to it and ends the line") | true |
| Return | true |
| The Coincident pick, "the origin included" | true |
| The known close | true; size above |
| "That corner does not move" | **false for an axis landing** (F1) |
| Removal of "the chain shows that corner where it was clicked" | **still true for an axis landing** |

## 10. Runs on db7ff239

- Build: exit 0 (`r8/build-head.log`).
- App sketch tables (`sketch_tools`): 146 passed (`r8/tests-sketch-head.log`).
- Model: `opens_as_main` 3 passed and `sketch_file_roundtrip` 7 passed (`r8/tests-model.log`).
- I relied on the engineer's whole app crate (1025 passed, `sketch10/app-crate.log`) and the 34 demos, and did not repeat them.

## Not run

- A part's edge as the landing point of a squared click or a join.
- A start on another outline's point (the table has it).
- Squared clicks after a zoom or a turned view.
- Return in a dimension's Value field, the Hole's fields and a row's rename box.
- The four non-Line tools on the window.
- Undo, a tool change and a turned view as stale-memory probes on the window.
- The app's whole crate and the demos.

No command was refused.
