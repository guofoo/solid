# Review AF, sixth read of `sketch9` at 9c843b31

Reviewer: Review AF (Claude, Opus 5.5). Read-only; nothing committed; `git status --short` in
.worktrees/v017 is empty. Started 18:45:40 (by `date`). Logs are in `reviewAF/r6/`, parts in
`reviewAF/parts6/`.

`main` is my own private build of `1a6a9598`: `git archive` into `reviewAF/main6` with its own
target (`r6/build-main.log`).

## Verdict: Clean, with three things that are not

E1a, E1b, E2 and E3 are repaired on the window. (a), (b) and Alt hold. Everything I replayed
from the earlier reads holds after the merge, and the designer's volume is 49008.845 mm3. I
found no loss of work and no wrong part. I found one place where the cue and a click disagree
(C1); `main` has the same fault there, worded differently.

1. **P1, cost (open; not a cleanliness fault).** Closing a 20-segment chain in the channel's
   Sketch 2 costs about 18 s more CPU on this head than on `main` for the same document, and
   2.7 times the wall time. Details in item 8.
2. **C1, the cue not remade when the view moves under a still pointer.** This is `main`'s
   fault, which the branch rewords.
   - Steps: Line, click (0,0) and (20,0); resize the window to 1100 x 760 without moving the
     pointer.
   - The status still says "2 corners. A click here places nothing: move the pointer to the
     next corner".
   - A press and release at the same pixel, with no move, makes (20,0)-(59,-10). Saved:
     `parts6/resize-then-press.solid`.
   - On `main` the status in that state is "Segment 0 mm, 2 corners", also false. Any move
     remakes the cue (a move to the same pixel gave "Segment 40.262 mm at -14.381 degrees").
   - Pressing Fit replaces the cue with "Fit to view" until the next move. In my Fit probe the
     place under the pointer stayed within reach, so the click was refused, as said.
3. **T1, a test gap.** The rule as the window applies it ("has left", 8 px through the view)
   is held by none of the 11 stay tests.
   - Without a window the table runs the fallback, which compares the last report exactly.
   - I changed the window path to "leaves only under Alt" (`sketch_ui.rs:447`,
     `snap != Free`): all 11 stay tests passed (`r6/out-windowleave.log`).
   - A gross fault there would stop the demos' chains. A narrow one (16 px for 8) would not be
     seen.

## 1. E1 to E3 on the window (`r6/w1/rows1.out`)

- **E1a**:
  - after the two clicks: "2 corners. A click here places nothing: move the pointer to the next
    corner";
  - with 50 typed: "Segment 50 mm at 0 degrees, 2 corners", with no sentence about emptying;
  - after Escape: the same stay words;
  - a slow click there: the same words, and nothing made.
- **E1b**: "1 corner. A click here places nothing..."; with 50 typed, "Segment 50 mm at 0
  degrees, 1 corner"; after Escape and a slow click, nothing made.
- **E2**:
  - hover on (30,2): "...The point goes on Point 1, at (30, 2), and the line ends there; hold
    Alt to place it free";
  - with 50 typed: "...The typed size is used; empty the Size field to place the point on Point
    1, at (30, 2), and end the line";
  - the typed click makes (0,0)-(50,0) and says "2 corners. A click here places nothing";
  - a slow click there is refused.
- **E3**: the second slow click says "3 corners. A click here places nothing...". The saved
  lines are (0,0)-(20,0) and (20,0)-(20,50) only.

## 2. The state hunt (`rows1.out`, `rows2.out`, `r6/w2/h.out`)

Each row gives the words shown, then what the click did.

| Case | The words | The click |
| --- | --- | --- |
| Plain click, slow click there | stay words | refused |
| 1 px off | stay words | — |
| 4 mm off | "Segment 4 mm, vertical" | — |
| First click of a chain | "1 corner. ..." | refused |
| Click that closed an outline | — | a slow click there begins a new chain (one corner; Escape cancels it), as a click on `main` does |
| Perspective, 2 px off | stays | refused |
| Zoom about the pointer | — | refused (stays) |
| Pointer out of the window and back to the same pixel | stays | refused |
| Backspace (retract a corner) | "Segment 2 mm, vertical, 2 corners" | the click there places the corner again |
| Undo button in a chain | it undoes a document edit, as on `main` | the stay state remains |
| Another tool and back | the chain ended | a click begins a new chain |
| 30 typed, Return without moving | the pointer is on what is now a middle corner: "That corner is already in this chain" | refused |
| Resize, Fit | see C1 | |

## 3. The words

The stay words are true for 1, 2, 3 and 21 corners: refused clicks were seen at each count, and
the channel run shows "21 corners. A click here places nothing" after each click.

The demos v0.3, v0.7 and v0.8 waited for "Segment 0 mm, N corners", the old cue after a click
with the pointer resting on the corner. That cue drew nothing, and its click was refused with
"Choose a different corner". The new line is the click's own refusal, which is now what a click
there says.

## 4. (a), (b) and Alt (`rows1.out`)

- (a) middle corner: "That corner is already in this chain", refused.
- (b) first corner with two corners: "A line outline needs at least three corners", refused.
- First corner with three: "...A click here closes the outline"; it closed ("Outline added").
- Alt: after a free click at (20,3), a second free click there says "2 corners. A click here
  places nothing", refused; saved (0,0)-(20.061,3.04).
- A middle corner under Alt: "Segment 20 mm at -89.826 degrees". The free point is not on the
  corner, so a segment is made; true.
- A corner of another outline: "...The point goes on Point 1, at (30, 2), and the line ends
  there"; the click joined it and ended the chain.

## 5. One function

The view's snap is decided by `sketch_hit_among` for the hover (`view.rs:269`), the click and
the drag (`drag.rs:311,373`), and for the window (`sketch_pointer_hit`). The curve tie after the
snap is the document's `on_curve_at`, asked by the hover, the click and the cue with the view's
point.

With a size typed, the view is given no points (`view_snap_points`). The cue asks the view with
`blank_snap_points`, which is the list a blank click gets.

The dragged-point skip compares indexes in the list given. `sketch_pointer_hit` is asked only
from `place_the_cue`, while a chain is in work. I found no way to drag during a chain, so the
mismatched index looks unreachable (read, not probed).

Seen on the window: cue against click straight after a click (stays), in perspective, with a
size typed (E2), and under Alt. They disagreed only after a view change with no move (C1).

The viewport crate's tests on this head: **137 passed**.

## 6. The 135 cells (`r6/out-*.log`)

The table does go through the app's real handlers. It runs with no window, so the view's snap
is replaced by the last report.

Its oracle is the cue: `said()` reads the status words and the drawn end. That is checked
against what the document holds, and against `stay(corners)` for the second slow click. So the
table proves that cue and click agree. It does not prove that both are right; the named E and
(a)/(b) tests carry hand figures.

| Piece out | Engineer | Mine |
| --- | --- | --- |
| near | 9 | 9 of 135 (4 tests) |
| cue | 12 | 12 of 135 (9 tests) |
| leave | 135 | 135 of 135 |
| corners | (a), (b) | (a) and (b) only |
| anew | E2, Alt tie | the Alt tie test only (I kept the old tie but filtered it) |
| words | 6 | not comparable, see below |

On "words":
- Taking out ", and the line ends there" fails 3 of 135, plus E2.
- Taking out the tail guard at `sketch_ui.rs:485` fails nothing. It is redundant, because
  `place_the_cue` already filters the tie.

**"leave" out fails all 135 because every cell's setup rests on it.** `set_up` clicks A, B and
C in turn; without leaving, the second click is refused and no chain is built. It says nothing
about each cell's own check. A narrower fault in the window's leave rule is not seen (T1).

## 7. After the merge (`r6/w2/replay.out`, `n145.out`, `r6/w3/designer.out`)

- "20 45": cue "Segment 20 mm at 45 degrees"; made (14.1421,14.1421), length and angle.
- F3: made (0,0)-(50,0), horizontal, 50; the field emptied.
- D1: two lines, the chain ended, the field empty.
- D3: Escape emptied the field and kept the chain; the next click made (20,0)-(30,5).
- N-145 (fixed lines, arc, line to (0,10)): no Horizontal on Line 4, Tangent kept, Point-on the
  Vertical axis, Fully constrained (`parts6/n145-after-merge.solid`).
- Designer: "Outline added: 3 horizontal, 4 vertical, 7 length dimension, 1 coincident with the
  origin", Fully constrained, **49008.845 mm3** (`parts6/designer-after-merge.solid`).

## 8. The channel's closing cost

The same probe was run on both builds: `py/stair6.py`, channel Sketch 2, 20 segments, then
Return. CPU is from `uicounts` (process and UI thread) between the Return and the answer. While
solving, the window answered a status read and a `grab` every half second; the slowest took
0.07 s.

| Build, act | Process CPU | UI thread | Wall | Receipt |
| --- | --- | --- | --- | --- |
| head, typed | 41.6 s / 38.4 s (two runs) | 0.14 s | 21.8 / 21.3 s | 10 H, 10 V, 20 lengths; freedom 2 |
| `main` 1a6a9598, typed | 24.8 s | 0.09 s | 8.0 s | 1 H, 20 lengths; freedom 21 (`main` squares no typed segment: not the same document) |
| **head, clicked** | **42.9 s** | 0.13 s | 20.1 s | 11 H, 10 V; freedom 21 |
| **`main`, clicked** | **24.2 s** | 0.06 s | 7.3 s | 11 H, 10 V; freedom 21 (the same document) |

Opening and editing the head's finished staircase costs about 0.6 s CPU on either build
(`r6/open-cost.txt`). So the document's own solve is cheap, and the extra 18 s is in the
close's commit path on this head, on worker threads. My reading, not measured by thread: it is
the two trial inspections of N-144's rule 2, each paying `exact2a`'s settle.

The frozen v0.34.1 build: not run.

## 9. Runs

- Build of the head and of `main`: ok.
- App tables (stay, square, held, path, typed_line, next, trial, shape, typed_click,
  sketch_tools::tests): **93 passed, 0 failed** (`r6/tests-head.log`).
- Viewport crate: **137 passed**.
- Model `opens_as_main` **3/3**, `sketch_file_roundtrip` **7/7**.
- Eight put-backs, as above.

## Not run

- The app's whole crate and the demos (relied on, 1006 and 34). They were not run with the T1
  put-back either.
- The GPU window; a keyboard-driven view change (the real route to C1).
- A drag during a chain.
- The v0.34.1 build.
- A per-thread CPU split inside the worker.
- Frames for the C1 state; the h2 frames were taken but not read.
