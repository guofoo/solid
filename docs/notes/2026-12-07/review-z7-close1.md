# Review Z, seventh read: `close1` at `a24327c1` (N-168), changelog `3f7afaa3`

Not clean. Read-only. Worktree .worktrees/reviewB detached at a24327c1, `git status --short` empty at 08:53.
Times from `date` (08:17 to 08:53). Private copy: reviewZ/z6/hz8 (archive of a24327c1, my probes and
switches), target reviewZ/z6/target-hz8. Window runs: worktree release binary built at a24327c1
(build 08:18); frozen main: scratchpad/main-bin-9e8ca03a. Every app started hidden with private data and lock
folders on a new path under reviewZ/z7/w-*/doc.solid, stopped with quit; `pgrep` empty at the end.

## Findings, worst first

**F1. A one-arc outline (a D) closed by Return is squared by the solver, every corner moved, no
sentence; the click in the same place leaves it as drawn.** Steps on the window: Sketch Front, Line,
click (-70,-30), press Arc, click (-69,10), click (-64,-10), Return. Receipt "Outline added: 1
vertical"; saved (-69.492965,-29.707948) (-69.492965,10.268554), arc centre (-103.150434,-9.719697): the
first corner moved 0.59 mm (file reviewZ/z7/w-d-arc-ret/doc.solid). The same chain closed by a click on
(-70,-30): cue "Segment 40.012 mm at -91.432 degrees, 2 corners. A click here closes the outline",
"Added closed outline", corners as drawn (w-d-arc/doc.solid). From the origin (harness): Return moves the last corner
(1,40) to (0,39.575), no sentence. Cause: `square_the_close` returns at `n < 2` before `close_square`, leaving the closing
direction in the plan, while `closing_line` gives `close_square(.., None)` = Not. main moves the
corners on the click too. This breaks N-168 (1) "one function answers for the cue, the click and
Return" and the changelog's "Where ... the side before it is an arc, the close is not squared either".

**F2. The Path tool's closing click is outside the rule.** Path, AF's (-70,-30) (-40,-30) (-40,10)
(-71,10), click (-70,-30): cue "Segment 40 mm, vertical, 4 corners" (no move, no "closes"), "Path
added: 2 horizontal, 2 vertical", first and last saved at x = -70.5 (w-path-af/doc.solid); main
identical (w-path-af-main). The class N-160/N-168 say is ended. Its source: `next_line` uses
`closing_line` only for `SketchTool::Line`, and `square_the_close` handles only
`Effect::Add(Outline::Path)`. The changelog does not limit its sentence to the Line tool.

**F3. Square already at its edge: "0 degrees off", a cue that reads square, and the designer's tilt
back.** The threshold is 0.000001 mm; the words round to 0.001 degree.
- Rectangle typed 20, 10, 20.00001, Return: "The closing side is 0 degrees off vertical and was not
  squared". By click the cue is "Segment 10 mm at -90 degrees ... closes the outline". No Vertical
  is saved, and the bar says "Sketch 1 is fully constrained". Length 1 20 -> 22 saves (1.99999,10) to (0,0), 11.3 degrees
  (w-rect-20.00001-ret, -click).
- The shaft with its last step typed 12.0001: "0 degrees off horizontal and was not squared", then
  10 -> 12 tilts the axis side to (95,2)-(0,0) at freedom 0.
- Diagonals 14.142@45, 20, 14.1421@-45: "0 degrees off horizontal"; the click cue says "Segment 40 mm at
  180 degrees".
- 20.0001 gives "0.001 degrees" and "-89.999"; 20.0000009 is square already (Line 3 gives way).
- The geometry keeps the typed number, so no part is wrong. But "0 degrees off ... and was not
  squared" is a sentence a designer cannot use.

Minor: "1 degrees off vertical" (show_number(1) = "1").

## Items

1. On the window, both by click and by Return, the corners are saved as clicked.
   - (a) Typed 31 from a free start: the click cue is "Segment 40.012 mm at -88.568 degrees, 4
     corners. A click here closes the outline". The receipt is "2 horizontal, 1 vertical, 1
     length dimension". Saved (-70,-30) (-40,-30) (-40,10) (-71,10).
   - (b) Parallel: "-91.432 degrees". Saved (-69,-20) (-69,10).
   - (c) Typed from the origin: "-88.568 degrees". Saved (-1,40).
   - (d) Parallel from the origin: "-91.432". Saved (1,10) (1,40).
   - F2 (0,0) (30,0) (2,20) (1,40): "-91.432". Saved at (1,40).
   - Every Return adds ". The closing side is 1.432 degrees off vertical and was not squared"
     (atan(1/40) = 1.4321). None of these files holds a direction on the closing side.
   - AF's by click: "moves the last corner 1 mm to (-70, 10)". By Return: "The last corner moved
     1 mm to (-70, 10)". Saved at (-70,10).
2. The bound: 66 harness cells.
   - Side before at 90/72/60/45/20 degrees, close 0.5/1/1.9 off, the side lengthened and
     shortened, by click and by Return. Every one agrees with my hand figures, move = gap/sin(theta)
     against |D| tan 2. Examples: 72/1.9 moves 1.395224 <= 1.397599 and is squared; 60/1.9
     (1.532214) and 45/1.9 (1.876572) are not.
   - At the edges: 72 at 1.90314 is squared (1.397528 <= 1.397602) and at 1.90334 it is not. 45 at
     1.41483 / 1.41503 and 20 at 0.68423 / 0.68443 behave the same way.
   - At 90 degrees the bound never bites inside the band (edge 2.0011 degrees).
   - A side before 0.5 mm long, or exactly as long as the move (0.698), is not squared; one 0.75
     long is moved.
3. The L and the shaft take ruling 1. For the hair-off cases, see F3.
4. The pick.
   - The L by the designer's steps: "The length of Line 3, 52 mm". After 60 -> 70: (0,0) (70,0)
     (70,8) (8,8) (8,40) (0,40), 8160 mm3, by hand 10 x (560+256).
   - The shaft: Line 7, 12 mm. After 10 -> 12: 65282.295 mm3.
   - Typed rectangle: Line 3. U: Line 5, 30 (the inside width). L drawn upright-first: Line 3, 32
     (the inside height). Two equal running back: Line 5, the later one. Started leftward: Line 5,
     30. Started downward: Line 3, 32. 3-4-5 with a typed angle: Line 2, 50.
   - A 40@120 slant against a 20 top (runs equal): the slant gives way, by length, as written.
   - All of these at freedom 0. Each receipt names the right line.
   - Nothing running back: start and last corner on two fixed lines at x=-5. The receipt is "already
     held, its last corner tied to Line 2". That is true; freedom 1.
   - Heavy typed close (AF's channel, typed): 3 edits, 1 taken, 3 inspections ("Line 70, 36 mm").
5. The table has 11 sides before x 2 closes x 2 axes x 2 starts = 88 cells, and the window table 12.
   - Assertion (iii) checks only the closing side's direction.
   - Two cells of the old table are gone: "a slanted side before" (now unsquared by the bound) and
     square already with a tied corner.
   - Each condition out, failing cells of the 88:
     - typed 8 (and 4 of 12 on the window);
     - parallel (my switch: Not becomes kept) 8, plus 2 of 12;
     - tied 8;
     - a line 8;
     - keeps direction and length 8;
     - the bound 24, plus 2 of 12;
     - square already 4, plus 112 of 236, 9 of 15 and 6 more tests.
   - `squared_last`'s two parallel checks out: 0 of 51 tests fail. My Alt-placed exactly parallel
     chain gives the same file and words with or without them, because the bound catches the
     infinite move and the kept-direction check catches the zero dot product. No chain reaches the
     0/0 case before square already. So the check is redundant, not wrong; I found no chain only
     it catches.
   - The old pick put back fails 42 of 236 (18 L, 24 U) and the L's 8160.
6. Expectations changed. square_tests: three receipts now give the line name instead of "The last
   length" (same side). trial_tests: the receipt only; CloseCost {3,1,3,3,2} is unchanged.
   close_tests: L 8 -> 52, corners 18 -> 8, 11360 -> 8160, and U 10 -> 30, all as N-168 (3) requires.
   Tests: 2462 by name at both heads, one rename. sketch10's 180 x tools table (square_tests:1327)
   is untouched.
7. One step to the side:
   - Path: F2.
   - Start on another outline's line: as cued.
   - A typed 40 toward the first corner makes a fifth corner, not a close.
   - One Undo removes the outline; Redo gives the moved corner.
8. Changelog (diff --stat: CHANGELOG.md only). Every quoted cue, receipt, corner and volume matches
   my runs, and the counts match mine. False of the build: "the side before it is an arc ... not
   squared" (F1), and the unqualified squaring sentence (F2).
   - "22 inspections, then 2, and 3 with the trade": 3 is confirmed.
   - The window figure (17.6 to 17.8 s) is my sixth read at 9d3e3ae6. Today, under load, a24327c1
     took 18.2/18.9/19.4/18.2/24.7 s (CPU 43.8 to 52.4 s), main 19.0/24.8, trade out 16.3/14.6.
     The same order.
9. Runs:
   - The four sketch tables: 51/51 on my copy of a24327c1.
   - Model file tests in the worktree: 3 and 7 passed.
   - The engineer's whole crate (1039 passed) and 34 demos on 3f7afaa3: relied on, not run.

Not run: the whole app crate, the demos, the heavy close on 3f7afaa3 itself (changelog only), F1 and
F2 with a turned axis, F1 with more than one arc.
