# Review AF, seventh read: `sketch9d` at `d81ef4f2`

Reviewer AF. This read ran from 19:55 to 20:09 PST on 2026-12-06 (times from `date`). It is
read-only. The worktree `.worktrees/v017` is detached at d81ef4f2, and `git status --short`
there is empty at the end. Mutants were tried only in the private copy
`reviewAF/copy`, refreshed from `git archive HEAD`, and the copy was restored afterwards
(`diff -r` against the worktree is empty). The app was started only hidden with `--remote` on
files in my scratch folder, and stopped with `quit`; pgrep confirmed each one had gone.

## Verdict: **Clean**

C1 is repaired on the real window. In every way of changing the view that I tried, the cue
and a press with no move agree. Nothing I found loses work or makes a wrong part or number.

There are two gaps in the tests (G1, G2) and two small observations (O1, O2). None of them
blocks the merge.

## 1. C1 by my own steps (hidden window, head build)

Each row starts the chain with clicks at (0,0) and (20,0), with the pointer resting on
(716,450). The press with no move comes 1.5 s after the last click, so it is not taken as a
double click. Output is in `r7/w1/c1.out` and `c1b.out`.

| Change | Status after the change (word for word) | Press with no move |
| --- | --- | --- |
| Resize to 1100x760 | "Segment 40.262 mm at -14.381 degrees, 2 corners" | made (20,0)-(59,-10) |
| Fit button | "Fit to view" (the framing comes back to the corner) | nothing made; "2 corners. A click here places nothing..." |
| Iso | "Segment 16.125 mm at 60.255 degrees, 2 corners" | made (20,0)-(28,14) |
| Back | "Segment 40 mm, horizontal, 2 corners. The point goes on the Horizontal axis, at (-20, 0); ..." | made (20,0)-(-20,0) |
| Wheel zoom at (900,300) | "Segment 41.231 mm at -140.906 degrees, 2 corners" | made (20,0)-(-12,-26) |
| Wheel zoom at the pointer | stay words (the corner is still under the pointer) | nothing made |
| F key | "Fit to view" | nothing made |
| Middle drag, pointer moved back to the pixel | stay words | nothing made |
| Middle drag, press where it was let go | "Segment 32.527 mm at -45 degrees, 2 corners" | made (21,-2)-(44,-25), which is 32.53 mm at -45 degrees |
| Primary drag (turn), press where it was let go | "Segment 20 mm at -36.87 degrees, 2 corners" | made (20,0)-(36,-12), which is 20 mm |
| Right-button drag (pan) | stay words: the pan carries the corner with the pointer | nothing made |

Notes on the table:
- "Fit to view" is Fit's own receipt. In both Fit rows the corner is back under the pointer,
  and the press refuses, as the earlier stay cue said.
- On the older main build (1a6a9598), the right-button drag says "Panned view", and a press
  then gives "Choose a different corner". So the head's stay words are the same act, now said
  as a cue.

## 2. The rule said by state: the hunt

These probes changed what is under the pointer, or the view, and recorded what the status
said and what a press then did. Output is in `r7/w1/c2.out` and `c4.out` to `c6.out`.

- **Typed size, then a resize.** The field keeps "50" and its focus. The cue goes from
  "Segment 50 mm at -16.699 degrees" to "Segment 50 mm at -16.074 degrees". The press with
  no move made (0,0)-(48.045,-13.844), which is 50.000 mm at 16.07 degrees, as the new cue
  said.
- **Idle draws.** After a resize with the Line tool active, 5 s idle cost 0.58 ms of UI-thread
  CPU and 5.8 ms of process CPU. With no tool, 3 s idle cost 0.31 ms. No loop and no repeated
  hover. The view's own test also asserts "told once" and "told twice is none".
- **No tool.** A resize under the pointer leaves "Pick: click an outline to edit it"
  unchanged.
- **O1: Undo or Redo under a resting pointer.** The key does not hold the sketch's points, so
  nothing is told again.
  - Redo case:
    - With the pointer on (30,2) and no point there, the cue was "Segment 30.067 mm at
      3.814 degrees, 1 corner".
    - Redo brought Point 57 back under the pointer. The status said "Redo edit to Sketch 1.
      Selected Sketch 1", and no cue followed.
    - The press then ended the line on Point 57 ("Kept as an open path").
    - A 1 px resize did bring the right cue: "...The point goes on Point 57, at (30, 2), and
      the line ends there".
  - The Undo case is the mirror image.
  - The status shows a receipt, not a false cue, and what was made is what is really under
    the pointer, so I do not count this as a wrong number. But after an Undo or Redo the
    status does not say the next act until the pointer moves. Old main has the same, so it
    does not come from this branch.
- **O2: a view change during a held press.** There is no hover during a press, by design. If
  the window is resized while the button is held, the cue stays at "places nothing". The
  release then made (12,0)-(17,-1). This is rare and low.
- **Not run:**
  - the sketch plane moved by an edit of the part while sketching;
  - a hover during a dragged sketch point;
  - perspective on the window (the view's test covers it).

## 3. T1: the new test against the window's rule put wrong three ways

These mutants were in `place_the_cue`. The filter `view_change_tests stay_tests` runs 13
tests. Logs are in `r7/tests-mut-*.log`.

| Mutant | Result |
| --- | --- |
| Leave only under Alt | 11 of 13 fail, including both new tests |
| 16 px for 8 (2 x reach in mm, measured at the pointer) | the T1 test fails at view_change_tests.rs:139 (12 px) |
| A fixed reach of 2.433 mm (the reach at the test's own zoom of 3.288 px/mm) | **13 of 13 pass** |
| A fixed reach of 1.0 mm | 13 of 13 pass |
| A fixed reach of 5.0 mm | the T1 test fails |

**G1.** The T1 test lays out one zoom only. A reach fixed in millimetres survives it if it is
smaller than 12 px at that zoom. Within 8 px, the `at == last` check hides it.

I ran the 2.433 mm mutant on the window at 12.5 px/mm, against the head build. Output is in
`r7/w-copy/c9.out` and `r7/w-v017/c9.out`.

| Pointer past the corner | Mutant says | Head says |
| --- | --- | --- |
| +12 px | "2 corners. A click here places nothing" | "Segment 1 mm, horizontal, ... at (9, 0)" |
| +20 px | "2 corners. A click here places nothing" | "Segment 1 mm, horizontal, ... at (9, 0)" |

So a wrong rule ships green. A row at a second zoom (zoom in, then 12 px) would hold it.

## 4. The four `..._for_test` calls

- They are called only from `app/src/sketch_tools/view_change_tests.rs`, which is behind
  `#[cfg(test)]`.
- `hover_for_test` is `sketch_hover`, the window's move path (events.rs:149).
- `click_for_test` is `pointer_tap_down` plus `pointer_up`, as at events.rs:184 and 196, but
  with the tap count fixed at false.
- `lay_out_for_test` is not the draw's own code. It sets the rectangle and fits on the
  sketch's first layout, then asks `sketch_rehover`. The draw instead goes through
  `should_frame_layout` and `refresh_hover`. Its last step is the same call.

**G2 (the engineer's "Left", confirmed).** I took the line out of events.rs:100
(`sketch_rehover` in the draw) in the private copy:
- the app's `view_change_tests` passed, 2 of 2;
- the viewport crate passed, 139 of 139;
- on the hidden window, C1 came back. After the resize the status said "2 corners. A click
  here places nothing" and the press made (20,0)-(59,-10). After Back the status said
  "Back view" and the press made (20,0)-(-20,0).

So that one line is held by no test and no demo that I know of.

## 5. The tail guard taken out

- The head passes the stay tests with the guard out, run alongside the new view-change tests
  (13 of 13). Within those 13, the E2 test and the test of Alt over a point (which takes the
  tie away and brings it back) both pass.
- On the window, I made the last click on Line 1 at (14,0) and rested there. The status said
  "2 corners. A click here places nothing: move the pointer to the next corner", with no tie
  and no tail. It said the same with Alt held, after Alt was let go, and after a resize. A
  press made nothing.

## 6. Runs on d81ef4f2 (release, offline, 6 jobs)

| Run | Result | Log |
| --- | --- | --- |
| Build of `solid` and `solid-remote` | exit 0 | `r7/build-head.log` |
| The app's sketch tables (stay, view_change, next, typed, shape and others) | 95 passed | `r7/tests-head.log` |
| solid-viewport | 139 passed | `r7/tests-viewport.log` |
| solid-model `opens_as_main` | 3 of 3 passed | `r7/tests-model.log` |
| solid-model `sketch_file_roundtrip` | 7 of 7 passed | `r7/tests-model.log` |

Not run: the app's whole crate and the demos. I relied on the engineer's runs on 1d7cd8e1
(1008 passed; 34 demos), as the brief allows.
