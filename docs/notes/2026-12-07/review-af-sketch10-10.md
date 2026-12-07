# Review AF, tenth read: `sketch10` at `e2b68396` (N-161)

Read 04:25 to 04:55 by `date`. Worktree .worktrees/v017, detached at e2b68396. Its `git status --short` was empty at the start and is empty at the end. Nothing was changed in the shared checkout or under docs/notes/.

Evidence is in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/r10/ :
- w-a-{head,main}: item 1 and the Slot whole
- w-b-head: the fallback paths
- w-c-{head,main}: Undo and Redo, G2, F1, F2, F5, the Arc
- w-d-head: the typed Centreline
- tests-*.log

Every app was hidden, started with `--remote` on a new path in my scratch folder with private SOLID_DATA_DIR and SOLID_LOCK_DIR, and stopped with `quit`. `pgrep` confirmed each had gone.

**Verdict: Clean.** I found no loss of work, no wrong part or number and no false sentence on the window. One weakness is latent and not reached on the window (L1). One is in a test (T1). Neither is a fault on the window.

## 1. G1 and its twin, Centreline and Slot (hidden window, Front, 3.288 px/mm)

On head, the cue, the preview and the saved file give one answer for each row. Each start was saved where it was clicked.

| Row | Head: cue | Head: saved | Main: saved |
|---|---|---|---|
| C1 Centreline (1,60) to the axis at (0,90) | "Centreline 30.017 mm. The point goes on the Vertical axis, at (0, 90)" | (1,60)-(0,90), point_on, no Vertical ("1 coincident") | (0,60)-(0,90.000006), Vertical |
| C2 twin (31,60) to (30,90) | "Centreline 30 mm, vertical" | (31,60)-(31,90), Vertical | (30.5,60)-(30.5,90) |
| C3 from 1 mm off the axis, pointer 2 px off it (square nearer) | "30 mm, vertical" | (1,-60)-(1,-90), Vertical, tied to nothing | same |
| C4 against Line 1 (y=-20), Alt start, click on the line | "goes on Line 1" | ends on the line, point_on, no direction | same |
| C5 the same, pointer nearer the square | "29.878 mm, horizontal" | (-59.878,-18.845)-(-30,-18.845), Horizontal, untied | (-30,-20), point_on |
| C6 against a point, (79,-50) to (80,-20) | "goes on Point 2" | (79,-50)-(80,-20), coincident, no Vertical | (80,-50)-(80,-20), Vertical |
| S1 Slot, G1 | "Slot centres 30.017 mm. Click the other centre. The point goes on the Vertical axis" | centres (1,60) and (0,90), point_on, no Vertical | centres moved to x 0, "2 vertical" |
| S2 Slot twin | "Slot centres 30 mm, vertical" | centres (31,60) and (31,90), "2 vertical" | centres at x 30.5 |
| S3 Slot (5,1) to the axis at (35,0), width typed 4 | "goes on the Horizontal axis" | centres (5,1) and (35,0), -1.909 degrees, diameter 4, no Horizontal | centres moved to y 0, "2 horizontal" |
| S4 squared on nothing, width typed 4 | "Slot centres 30 mm, horizontal" | (5,-40)-(35,-40), "2 horizontal" | centres moved by 0.5 mm |
| S5 Slot on a point | "goes on Point 2" | centres (79,-50) and (80,-20), coincident, no Vertical | moved, "2 vertical" |
| S6 Slot against the line, click on the line | "goes on Line 1" | the centre on the line, no direction | same |
| S7 Slot, square nearer | "29.878 mm, horizontal" | squared, "2 horizontal" | on the line |

- Pictures z-c1.png and z-s3.png show the preview drawn slanted to the cue's point.
- In every Slot, the two lines are parallel, there are four tangents, and the lines are offset perpendicular to the centre line by half the width. For S1, the offset (5.4939, 0.1831) is perpendicular to (-1, 30).

## 2. The arm's fallback (`None => square(a, b)`)

No path on the window reached it. Each of these saved the start where it was clicked, with the record's answer:
- a remote click with no move before it: R1a, R1b, and R1c for the Slot;
- Alt changed at the click: R2a to R2d;
- Backspace after a squared second centre, then a click onto the axis: R3 saved (5,1)-(35,0) with no Horizontal, so the record did not go stale;
- Escape between the clicks: R3b;
- a tool change and back: R4;
- Undo after the first click: R5 ("Finish Sketch before undoing earlier steps", then (1,60)-(0,90));
- Undo and Redo of the G1 Centreline: r6a and r6b are the same bytes.

On the code: since N-160, every click runs `place_the_cue`, so `blank_held` is fresh at the click. `decided` is false here only with a size in the field, which the Centreline and the Slot's second centre never read.

**L1 (latent, not reached on the window).**
- `restore_draft` runs `made.retain(i < segments.len())`. A Slot has no segments, so a Slot whose commit is refused wholly keeps both centres and loses its record. The next width click then takes the fallback.
- I tested this in the private copy with a unit probe (tests-probe-restore.log). The Slot was (5,1) to (35,0), held at its own angle:
  - committed directly: "Slot added: 4 tangent, 1 parallel", centres where clicked;
  - restored and clicked again: "Slot added: 2 horizontal, 4 tangent, 1 parallel", both centres moved to y 0.5.
- The only refusals I found that lead there are id exhaustion ("No outline ids left", "No sketch ids left") and a geometry error in every fallback insert. `append_slot`'s own errors are checked before the add.
- I did not reach it on the window.

## 3. The Slot whole: see section 1 (S1 to S7, head against main)

- Main moves the centres in S1 to S5.
- Head moves nothing after the add.
- A width typed after clicked centres makes the slot the cue said:
  - S3: diameter 4, at -1.909 degrees, no Horizontal;
  - S4: "2 horizontal".

## 4. Each piece out (private copy, `square_tests` module, 20 tests)

| Mutant | Failing cells of 1440 | Tests failed | Engineer's figure |
|---|---|---|---|
| M1: the repair out (Centreline and Slot not in `squares_clicks`) | 240 (120 Centreline, 120 Slot) | 2 (the table, and the typed test) | 240 |
| M2: the arm's record out (`square(a, b)` always) | 26 (13 and 13) | 1 | 26 |
| M3: the click's record out (no `record_centre_line`) | 26 | 1 | 26 |
| M4: the cue's words out (the old two strings) | 214 (107 and 107) | 2 | 110 |
| M5: the arm back to `direction(0, a, b)` and `direction(2, b, a)` | 26 | 1 | — |
| M7: the G2 line out | 0 | 1: `a_click_whose_alt_differs_from_the_cue_s_stores_by_its_own` | — |

- My M4 takes the direction words out of both tools, which may be why it gives 214 where the engineer gave 110.
- After each mutant the copy was restored and checked with `diff -r` against the head.

## 5. The table's lists

- The tool list is an exhaustive `match` over `SketchTool`, so a new variant does not compile until it is given a decision there. The array the match is run over is written by hand, though: a variant added to the match but left out of the array has no row. This is minor.
- The Line's 180 cells are kept. Its check is the old one, and `by_hand`'s new branch applies only when `squares_clicks()` is false.
- The Arc's ends near-square are a row: 180 cells.
  - It shows its ends stay where they were clicked and no direction is added.
  - On the window, A1 (40,60)-(70,61) and A2 (1,-60) to the axis at (0,-90) saved the same files on head and main.

**T1 (test).** M6 takes the Slot out of `squares_clicks()`:
- 120 Slot cells fail.
- But the list assertion itself still passes, [Line, Path, Centreline] on both sides. A tool whose reference cell fails is read into neither list. M1 and M4 show the same.
- The assertion fails on its own only when every cell passes. M8 (the Rectangle added to `squares_clicks`) made it fail: left [Line, Path, Centreline, Slot], right [..., Rectangle].
- So it can fail on purpose. For the segment tools it adds nothing beyond the cells.

## 6. No test lost

- `cargo test -p solid -- --list` gives 1038 names at e2b68396.
- No name of my 1ce2d7a4 list (1024 unit names) is missing.
- Added:
  - 2 in this delta: `a_click_whose_alt_differs_...` and `a_typed_centreline_or_slot_keeps_...`;
  - 3 `trial_tests` from main's merge 0227cd67;
  - 9 integration names, present at 6819f63f, that my ninth read's list did not include.

## 7. G2 on the window (Line, (5,1) to the pointer at (35,1.5))

- G2a: the cue said "30 mm, horizontal" and the click carried Alt. Saved free: (5,1)-(34.954,1.520), no Horizontal. Main gives the same.
- G2b: Alt on the cue only ("29.959 mm at 0.994 degrees"), plain click. Saved (5,1)-(35,1) with a Horizontal. Main saved (5,1.5)-(35,1.5): its start moved.
- G2c: a real Alt key down, then an Alt click. Saved free, as before.
- G2d: a real Alt key down, then a click whose event carries no Alt (remote only). Stored squared by the click's own Alt, as N-161's rule says.
- The Centreline and the Slot (R2a to R2d) behave the same way.

## 8. The Line and the Path

- F1: "Segment 30.017 mm at -1.909 degrees ... at (35, 0)". Saved (5,1)-(35,0), point_on, no Horizontal. Main saved (5,0)-(35,0) with a Horizontal.
- F2: a typed end on the origin, then a click there. "A click here puts the last corner on the Origin ... and ends the line". One line, coincident, no line of zero length.
- F5: 10 px along and 1 px off. "Segment 3 mm, horizontal", saved (5,-60)-(8,-60), Horizontal.

## 9. The changelog (this delta's sentences)

- The scope sentence (Line, Path, Centreline, Slot) is true by section 1.
- "Centreline 30 mm, vertical" and "Slot centres 30 mm, horizontal. Click the other centre" match the window's words.
- Main's G1: the words and "1 vertical, 1 coincident" are true. Main saved (0,60)-(0,90.000006); the changelog says (0,90), rounded.
- "now saves (1, 60)-(0, 90) ... no Vertical" is true.
- The Rectangle, the Centre Rectangle, the Circle and the arc "as before" is true: the arc by A1 and A2, the others by the table and my ninth read.
- The G2 sentence is true.
- The "Held by: 1440 cells" sentence is true (the test's own line).

## Runs

- `sketch_tools`: 155 passed (tests-sketch-head.log).
- The table alone: 1 passed. "1440 cells; the add gives a direction in [Line, Path, Centreline, Slot]; the click is squared in [Line, Path, Centreline, Slot]".
- Model: `opens_as_main` 3 passed, `sketch_file_roundtrip` 7 passed.
- I relied on the engineer's whole app crate (1027 + 7) and the 34 demos, and did not repeat them.

## Not run

- A window path to L1, a refused Slot commit: none found.
- A click deferred during an asynchronous dimension solve.
- The part's edge for the Centreline and the Slot.
- Zoomed or turned views on this head.
- The whole app crate.
- The demos.

No command was refused.
