# Review Z, sixth read: `close1` at `9d3e3ae6`, then `48df4d13` (N-157 rulings 1 and 1b, N-164)

Reviewer Z, read-only, worktree `.worktrees/reviewB` (detached), started 06:29 by `date`.
Private copies: `z6/hz6` (git archive of 9d3e3ae6 plus my switches and probes) and `z6/hz7`
(archive of 48df4d13 plus probes), targets `z6/target-hz6`, `z6/target-hz7`. Every log named
below is under /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/z6/ .

## Verdict: NOT CLEAN

The two rulings are built as written on the chains the tables hold, and the designer's two
cases are repaired on the window. But ruling 1b's own claim, the changelog's sentence "A clicked
close within 2 degrees of an axis (a click on the first corner, or Return) now moves the last
corner alone", and the closing click's cue are false on two plain chains: where the side
before the close was **typed**, or is **parallel** to the closing axis, the close still hands the
direction to the solver, which moves corners the cue never named, the first corner among them;
the cue says "vertical ... A click here closes the outline" and draws the side from the unmoved
corner (F1). Ruling 1b's move has no bound: 25 mm at 3 degrees, 36 mm at 2.1 degrees (F2). Both stand at
48df4d13, whose two sentences are otherwise true of everything I ran.

## Findings, worst first

**F1 (wrong place, false cue, false changelog sentence; the class this branch repairs; on
`main` too).** Hidden window, head binary of 9d3e3ae6, Sketch Front, Line:

- (a) side before typed: click (-70,-30), (-40,-30), (-40,10); pointer toward (-55,10), type
  31, Return (to (-71,10)); pointer on (-70,-30). Cue: "Segment 40.012 mm, vertical, 4
  corners. A click here closes the outline" (no move said). Click. Receipt "Outline added: 2
  horizontal, 2 vertical, 1 length dimension". Saved (`w-f1-typed-head/doc.solid`):
  (-70.75,-30) (-39.75,-30) (-39.75,10) (-70.75,10): **every corner moved**, the first 0.75 mm,
  the two clicked corners 0.25 mm. Frozen main (9e8ca03a): the same file, cue "Segment 40 mm".
- (b) from the origin, the side before typed: (0,0) (30,0) (30,40), 31 to the left, click on
  the origin: cue "Segment 40.012 mm, vertical ... closes the outline", drawn from (-1,40);
  saved (0,0) (31,0) (31,40) (0,40): the two clicked corners moved 1 mm
  (`w-f1-origin-typed-head`).
- (c) side before parallel to the closing axis: (-70,-30) (-40,-30) (-69,-20) (-69,10), click on
  the first corner: cue "Segment 40.012 mm, vertical ... closes the outline", drawn from
  (-69,10) to (-70,-30); saved **(-69.333,-30)** (-40,-30) (-69.333,-20) (-69.333,10): the
  first corner moved 0.667 mm (`w-f1-parallel-head`). From the origin, (0,0) (30,0) (1,10)
  (1,40) (probe `rz6_item4`): the cue says "vertical" and draws the side as vertical, but the
  close gives it no Vertical (receipt "1 horizontal, 1 vertical") and the saved side runs from
  (1,40) to (0,0), 1.43 degrees off: the cue named a relation the file does not hold.
- (d) a typed end that lands on a fixed point (-1,40): no tie (typed ends are free), cue
  "vertical", saved (0,0) (31,0) (31,40) (0,40): the clicked corners moved 1 mm.

Cause, in `square_the_close` (relations.rs): `if typed { return false; }` and `squared_last`
returning None for a parallel side return **with the closing direction left in the plan**, so
the solver squares the side by moving whatever is free. Its comment says "Where the side before
it is parallel to the closing axis or its length was typed, ruling 1 decides at the trial
(`Relations::trade`)": false, the trade is asked only where the closing direction was left out
as held, and in these chains it is not held. `closing_line` (the cue) returns `line(last,
Some(axis))` in the same two cases: it says the direction and no move. Neither table has a row
with a typed or a parallel side before a clicked close (the 32 clicked cells are four chains,
all with a free clicked side before). The changelog sentence and N-160's invariant ((ii) the
corner a segment starts from stays where it was) are broken by (a) and (c). Not a regression
(main does the same), but it is the class this branch claims to end, in words that are not
true of it.

**F2 (ruling 1b's move is unbounded).** Probe `rz6_item4` (window harness, Line, (0,0) (30,0)
C D, the close 1.9 degrees off vertical, the side before at an angle to it), cue and file agree:

| side before to the closing axis | the last corner moves | closing side |
|---|---|---|
| 45 deg | 1.877 mm | 41.327 mm |
| 20 deg | 3.88 mm | 43.646 |
| 10 deg | 7.642 mm | 47.525 |
| 3 deg | 25.354 mm | 65.319 |
| 2.1 deg | 36.212 mm | 76.188 |

On the hidden window (clicks snapped to the grid: (0,0) (30,0) (2,20) (1,40)): cue "Segment 60
mm, vertical, 4 corners. A click here closes the outline and moves the last corner 20.025 mm to
(0, 60)", saved (0,60) (`w-m3deg-head`); main squared it at (0,40). By Return on 9d3e3ae6 the
same 20 mm move is made with the receipt "Outline added: 1 horizontal, 1 vertical, 1
coincident with the origin" and no word (`w-m3deg-ret-head`). The move is L tan(1.9)/sin(angle)
and grows without limit as the side before nears the 2-degree squaring band. A designer who
closed a 40 mm side and gets a 60 or 76 mm one has not "squared the close": the part is 20 to
36 mm taller. A bound is the architect's call (e.g. move only within some millimetres or
pixels, else leave the close unsquared, as for a tied corner).

**F3 (the rule's pick on the L is not what the designer said they meant).** The ruled
trade drops the L's last typed length 8 (the upright's thickness): after 60 to 70 the top is 18
and the part 11360 mm3. The designer's report (by-hand-12 line 74) says "the inside length 52 is
the one that should have given way" (upright stays 8: 70 x 8 + 8 x 32 = 816 mm2, 8160 mm3).
Built as ruled (N-157 names the 8), so not a fault of the build; listed so that the ruling is
looked at once more against the designer's words. Also: the L's receipt says "The last length,
8 mm" where the designer typed 40 last (the closing side's length is not stored).

**F4 (small, wording, 9d3e3ae6; ruled by N-164, repaired at 48df4d13).** The Held receipt "The closing side follows
from the lengths" where a tie holds it (probe: last corner on a fixed line x=0: "...2 length
dimension, 1 coincident with the origin. The closing side follows from the lengths").
Re-read on 48df4d13 below.

**F5 (small, older than the branch).** The length that gave way cannot be dimensioned back:
on the window, Dimension, Line 7 then empty space: "The driving dimension is redundant.
Conflicts with Length 1 = 10 mm, Length 3 = 5 mm, Length 5 = 3 mm. Sketch 1 is fully
constrained", nothing made (`w-dim2`). True words; no driven (reference) dimension is offered,
where SolidWorks offers to make it driven. The model's own `sketch_constrain` says "Refused: the
constraints cannot all hold" for 12, the value it already has: they can all hold; it is
redundant (`rz6-run1.log`).

## Items

1. **The designer's two cases on the hidden window**, by their own steps, one script per
   case, both builds (`win-shaft-*.log`, `win-l-*.log`, saved files `w-shaft-*`, `w-l-*`):
   - Shaft, main 9e8ca03a: "Outline added: 3 horizontal, 4 vertical, 7 length dimension, 1
     coincident with the origin"; Length 1 = 12: "Length 1 = 12 mm. Sketch 1 is fully
     constrained"; saved last corner (95, 2); Revolve about Horizontal axis "95 x 34 x 34 mm,
     volume 64884.36 mm3".
   - Shaft, head: "Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1 coincident
     with the origin. The last length, 12 mm, follows from the close and was not added";
     Length 1 = 12: same status; saved (0,0) (0,12) (30,12) (30,17) (70,17) (70,14) (95,14)
     (95,-3e-16); "volume 65282.295 mm3".
   - L, main: "3 horizontal, 2 vertical, 5 length dimension, 1 coincident with the origin"; 60
     to 70: back from (0,0) to (10,40); "70 x 10 x 40 mm, volume 9360 mm3".
   - L, head: "Outline added: 3 horizontal, 3 vertical, 4 length dimension, 1 coincident with
     the origin. The last length, 8 mm, follows from the close and was not added"; saved
     (0,0) (70,0) (70,8) (18,8) (18,40) (0,40); "volume 11360 mm3".
   - My hand figures: shaft radii 12 over 30, 17 over 40, 14 over 25: pi (144 x 30 + 289 x 40 +
     196 x 25) = pi x 20780 = 65282.295 (python: 65282.2953). The tilted one: pi (20780 - 4 x
     95 / 3) = 64884.360. L: 70 x 8 + 18 x 32 = 1136 mm2, x 10 = 11360. Both agree with the
     window. (See F3 for what the designer said the L should be.)
2. **Every typed length edited in turn.** The engineer's 236-cell table (shaft, L, U, staircase
   of 20, typed angle; three closes; two turns; each kept length +2) passes on my run
   (`tables-plain.log`). My own on the saved file through the window harness (`rz6-run1.log`):
   a typed rectangle 20 x 10 closed by Return, click and typed back: receipt "2 horizontal, 2
   vertical, 2 length dimension, 1 coincident with the origin. The last length, 20 mm, ...";
   20+2 and 10+2 each keep HVHV, freedom 0. Shaft: all six kept lengths +2: VHVHVHVH, freedom
   0, the axis side on y = 0 each time. L by typed 40 and by click: all four +2 keep HVHVHV.
   Typed angle at 91 degrees: "... 1 angle dimension ... The last length, 19.997 mm, ...",
   both edits keep the H and V sides. **The side that gave way** follows exactly: Length 3
   5 to 7 makes it 14, Length 5 3 to 5 makes it 10 (it is 10 + 5 - 3 by the relations), which
   is "follows from the close" in the sense that the axis side holds; a designer who typed 12
   as the end face may not expect it to change. Dimensioning it afterwards: F5.
3. **The rule's pick** (`rz6-run1.log`, window harness): I found no chain where the trade is
   taken at a different freedom or drops a length without saying: every pick is the last
   typed length off the closing axis, and every held closing side in a pure chain is held by
   the last such length (a typed H or slanted length always enters the closing side's
   coordinate). Where a tie holds it (last corner on a fixed line), the trade is refused at
   the trial and the 9d3e3ae6 receipt says "follows from the lengths" (F4). Arc mid-chain:
   no trade (the closing side is not held; freedom 2, the arc free); an arc as the side
   before the close: the close is not squared (1.43 degrees off, as ruled). Start on the
   Horizontal axis at (10,0) or on a fixed or free line y = 0, typed U: "The last length, 30
   mm, ..." and the U slides along the line (freedom 1 or 5) with HVHV kept. A typed close
   onto the first corner and a click on it: the L above. Twenty steps: the engineer's
   staircase rows (passing). A last corner clicked on another outline's point cannot be made
   (the click on the point ends the line, sketch10's ruling 4): not a close.
4. **Ruling 1b, the move.** Review AF's two cases on the window: the engineer's four window
   cells pass in my run; by Return on the window AF's free start saves (-70,-30) (-40,-30)
   (-40,10) (-70,10), the last corner alone moved 1 mm (`w-af-ret-head`). How far: F2 (no
   bound). Side before parallel or typed: F1 (others move, the cue silent). Tied: to a fixed
   line x = -1 or a free line: the cue says "Segment 40.012 mm at -88.568 degrees ... A click
   here closes the outline" (no horizontal/vertical, true) and the file keeps (-1,40), side
   not squared; on the origin, the same at 88.091 degrees; a click on another outline's
   point ends the chain (no close to test).
5. **Two sources for "is the last corner tied".** Ten chains (`rz6_item5`, `rz6_item4`): last
   corner on the Horizontal axis clicked at (6,0) (tied, cue "at 91.909 degrees", file not
   squared), at (6,0.4) (squared, cue "moves the last corner 1 mm to (5, 0)", file (5,0)), at
   (-1,0) (lands on the origin, not squared both), on the origin, on fixed and free lines,
   with Alt, on the Vertical axis: **in every one the cue and the close agree.** I found no
   disagreement on "tied". The disagreement I found is the other one: on a typed or parallel
   side before, both say "not moved" and the solver moves other corners (F1); and a typed end
   that lands exactly on a point gets no tie from either source (typed ends are free).
6. **A close by Return within two degrees, 9d3e3ae6** (hidden window): AF's free start:
   "Outline added: 2 horizontal, 2 vertical", last corner moved 1 mm to (-70,10), no word
   (`w-af-ret-head`); the 3-degree chain: moved 20.025 mm to (0,60), "Outline added: 1
   horizontal, 1 vertical, 1 coincident with the origin", no word (`w-m3deg-ret-head`).
   On 48df4d13: see below.
7. **The cost on the window** (channel.solid Sketch 2, review AF's `stair6.py 20 b` through my
   `stair6z6.sh`, process CPU and UI-thread CPU from `uicounts`, clock by the script):

   | build, close | process CPU s | clock s | UI thread ms |
   |---|---|---|---|
   | head 9d3e3ae6, typed (3 edits) | 34.94, 36.91, 42.69 | 17.7, 17.6, 17.8 | 101, 105, 115 |
   | head with the trade out (my switch, 2 edits) | 31.26, 29.51, 32.57 | 11.7, 11.7, 12.3 | 87, 91, 93 |
   | frozen main 9e8ca03a, typed | 38.28, 40.00, 34.04 | 17.7, 17.7, 17.7 | 105, 102, 83 |
   | head, clicked (2 edits) | 29.66, 31.22, 22.89 | 10.5, 10.5, 11.0 | 63, 63, 61 |

   On a heavy typed close the head is back to `main`'s clock before `solver1` (17.7 s both),
   6 s more than without the trade, which the receipt makes 10 horizontal to 11. The clicked
   close stays at 2 edits (10.5 to 11.0 s today; my 15 s of the fifth read was on a busier
   machine). **The changelog gives no figure** for the typed close (it says "one whole edit
   more" and keeps "asked 22 inspections, then 2" for AF's typed chain, which now asks 3):
   the architect asked for the window's figure; it is not there.
8. **The guard.** With the guard out (my `RZ6_NO_GUARD`), the three new model tests fail and
   the four old pass (`model-noguard.log`); in it, my `rz_side_steps` shows the old faults
   (another sketch's copy taken, true; two edits named "Circle"). With the guard: every side
   step refused with revision, undo name and bytes the same (`model-plain.log`). Cost
   (`rz6_guard_cost`, clock() CPU, 40 takes each): enc.solid (25 items) 0.022 ms per take with
   the comparison, 0.022 without; channel.solid (10 items, 98 curves) 0.032 against 0.025 ms;
   the edit itself 0.17 ms and 2.8 to 3.2 s. Negligible. The sentence "The edit changed more
   than this sketch, and was not made.": I found no window path that reaches it. Its only
   source is `edit_on_part`, whose callers (sketch_ui's drawing on a displayed pose, the part
   snap's commit, dimensions, trim, sketch copies, fields) each edit one sketch; with a print
   on it and on every refused trial take, the whole app crate on my copy printed neither
   (0 and 0, `app-crate-scan.log`). Not reached is not the same as unreachable: I did not
   drive a sketch on a part face by hand.
9. **The tables, each repair out by me** (`tables-RZ6_*.log`, the four sketch tables, 51
   tests): trade out: 8 tests fail, the 236-cell table "162 of 236 cells" (= claimed), the 15
   typed square chain "9 of 15", the designer's profile, the reviewer's grid run, the Held
   cell, the two counts. Move out (the move alone): "8 of 32" and "2 of 4"; the whole
   function out: "16 of 32" (= claimed) and "2 of 4"; cue out: "4 of 4" (= claimed) and the
   32-cell table stops at its first cue. The window table's two cells that pass with the move
   out are AF's from-the-origin case (the solver moves only the last corner there anyway).
   Changed expectations (`git diff main...HEAD`): square_tests typed (2 H, 1 V, 3 lengths) to
   (2, 2, 2) with the 20 mm sentence; the designer's profile receipt and relations 7 to 8;
   the reviewer's grid run receipt; trial_tests: closed typed chains' lengths n to n - 1,
   inspections 2 to 3, every-direction count n + 2 to n + 3, CloseCost before {3,0,2,3,2} to
   {4,0,3,4,2} and now {2,1,2,2,2} to {3,1,3,3,2}. The hand-back lists the 9 cells, the
   profile and "2 to 3"; it does not list the n - 1 lengths, n + 3, the "before" cost, the 7
   to 8 or the grid run receipt (all follow from the trade; none hides a fault). Names: main
   2438, head 2446; one name gone, renamed:
   `a_close_whose_direction_is_dropped_takes_the_trial_without_it` is now
   `a_close_whose_direction_a_typed_length_holds_trades_it_in_one_more_trial`. No test lost.
10. **The changelog** (this branch's lines): true on the chains the tables hold. False: "A
    clicked close within 2 degrees of an axis (a click on the first corner, or Return) now
    moves the last corner alone" (F1); "Known (sketch10): ... A close on the first corner
    within two degrees of an axis moves the last corner alone, as its cue says" (F1: not with
    a typed or parallel side before); "Where the trade does not hold ... the receipt ends 'The
    closing side follows from the lengths'" (true of the words, false of the cause; N-164);
    "Not built: Return's close ... does not say that the last corner moves" (true at
    9d3e3ae6, removed at 48df4d13). Missing: the window figure of a heavy typed close (item
    7); no word that the move can be tens of millimetres (F2).
11. **Runs.** Mine, on my copy hz6 (9d3e3ae6 plus switches off by default): the four sketch
    tables, 51 passed (`tables-plain.log`, 88 s); my probes, 6 (`rz6-run1.log`); the model's
    `take_sketch_edit` 7 passed and my `rz_take` 3 (`model-plain.log`); the app's whole crate
    on hz6: 1031 passed, 1 failed, 2 ignored, 6 filtered (my probes): the one failure is
    `temp_places` catching my own probe file's scratch path (`crates/model/tests/rz_take.rs:94`),
    not the branch (`app-crate-scan.log`, 07:07 to 07:26). The file tests in the worktree at
    9d3e3ae6: `opens_as_main` 3 passed, `sketch_file_roundtrip` 7 passed
    (`model-files-wt-9d3e.log`). `git diff 33067d5f 9d3e3ae6 -- crates/`: empty, as claimed. The two file
    tests (`opens_as_main`, `sketch_file_roundtrip`) and the 34 demos: not run by me; the
    engineer's runs are relied on, as the brief says.

## The N-164 commit, `48df4d13`, read last

Worktree checked out at 48df4d13 (07:27), head binary rebuilt; my copy hz7 (archive of
48df4d13, with two switches: `RZ7_OLD_HELD` puts the old Held sentence back,
`RZ7_NO_MOVE_WORDS` takes the Return sentence out).

- **Item 6 again, hidden window:** AF's free start by Return: "Outline added: 2 horizontal, 2
  vertical. The last corner moved 1 mm to (-70, 10) so that the closing side is vertical",
  saved (-70,-30) (-40,-30) (-40,10) (-70,10): word for word the file. The 3-degree chain by
  Return: "Outline added: 1 horizontal, 1 vertical, 1 coincident with the origin. The last
  corner moved 20.025 mm to (0, 60) so that the closing side is vertical", saved (0,60). Square
  already by Return: "Outline added: 2 horizontal, 2 vertical, 1 coincident with the origin",
  no sentence. The click close is unchanged (cue says the move, receipt not). **F1 stands at
  48df4d13**: the typed side before, closed by Return, "Outline added: 2 horizontal, 2
  vertical, 1 length dimension", every corner moved (first 0.75 mm), no sentence
  (`w-f1-typed-ret-48df`); the parallel case the same (probe, `rz7-run.log`).
- **The untraded close's sentence, three forms** (`rz7-run.log`, window harness):
  - last corner on a fixed line x = 0 (the engineer's Held cell's like): "The closing side
    is already held, its last corner tied to Line 1, and was given no direction": true.
  - start and last corner both on one fixed line x = 0: the same words, Line 1: true.
  - start on a fixed line at x = -5, the last corner on a second fixed line at x = -5: "...
    its last corner tied to Line 2 ...": true of the last corner, though both ties hold the
    side; not false.
  - lengths only: I found no chain that reaches "follows from the lengths" at 48df4d13: with
    only lengths and directions the trade holds (the held side is always held by the last
    such length), so the sentence is said only where a trade failed for another reason. I
    found no chain where it is said and a tie holds.
  - an axis: not reached. On the window, a last corner clicked on the Horizontal axis (cue:
    "The point goes on the Horizontal axis, at (50, 0)") with the closing side along the axis
    from the origin gets the closing Horizontal and **no tie in the file** (receipt "2
    horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin"); the same on
    frozen main and on 9d3e3ae6, so older than this branch (the tie is implied by the side).
    The axis form of the sentence is listed as not run.
- **The change put out:** old Held sentence back: 1 test fails (the Held cell,
  `where_the_trade_does_not_hold_the_receipt_says_what_holds_the_closing_side`, renamed from
  `..._says_the_closing_side_follows`); Return sentence out: "6 of 32 cells" of the clicked
  table, as the changelog says. The four sketch tables at 48df4d13: 51 passed
  (`tables7-PLAIN.log`). The file tests in the worktree at 48df4d13: 3 and 7 passed
  (`model-files-wt-48df.log`); 48df4d13 changes nothing under `crates/`.
- Changelog at 48df4d13: the two new sentences are true of what I ran; the "Not built"
  line is gone, correctly. The sentence "A clicked close within 2 degrees ... (a click on the
  first corner, or Return) now moves the last corner alone" is still false (F1), and the
  heavy typed close's window figure is still missing (item 7).

## Not run, and why

- The 34 demos, the model's whole crate and the app's whole crate at 48df4d13: relied on (the
  engineer's runs), as the brief says. My whole-crate run was on 9d3e3ae6 (hz6).
- The guard's sentence on a sketch on a part face by hand (item 8): not driven.
- The axis form of the Held sentence: not produced by any chain I drew.
- The engineer's "6 click cells with it said on a click too": not reproduced (it needs the
  sentence forced onto a click).
- `solver1`'s own figure for the heavy typed close: no d7dd3ad2 binary kept; I compared the
  same head build with the trade switched out (2 edits) and frozen main instead.
- My own twenty-step probe: dropped; the engineer's staircase rows (in the 236) pass in my
  runs. The U by my own probe: the engineer's U rows pass in my runs.
- Dimensioning the given-way side of the L on the window (done on the shaft only).

## State at the end

No app of mine running (`pgrep`, 07:39). The worktree `.worktrees/reviewB` is detached at
48df4d13, `git status --short` empty. Nothing changed in the shared checkout or under
`docs/notes/`. No command was refused.
