# Review AF, second read: `sketch9` at `e6ddb809` (rounds 2 and 3, `616527a2..e6ddb809`)

Reviewer: the same fresh Claude engineer as the first read. I read and ran the branch and changed
and committed nothing (worktree /Users/edwardtan/git/solid-new/.worktrees/v017 at e6ddb809,
`git status --short` empty). Started 12:39 by `date`. Scratch folder:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/r2 . I started every app in the
briefed form: hidden, with private SOLID_DATA_DIR and SOLID_LOCK_DIR, and `--remote` on a copy
or a new path in scratch. I stopped each with `solid-remote N quit` and checked with pgrep that
it had gone. I used TaskStop once, on a shell loop of my own (a `for` loop that zsh did not
split). That loop was waiting on a wrong process id. No app was touched.

## Verdict: **Not clean**

The branch gives a false cue: with a length *and an angle* in the Size field, the cue says
"horizontal" and draws the preview on the axis, but Return makes the typed angle (finding 1).
I found no lost work and no wrong number from the branch itself. Findings A and B of the first
read are repaired and hold.

## 1. Finding A, replayed (hidden window, `w1/`)

- **My round-1 run** (screen scale 3.333 px/mm, the true one is about 3.29): before, this gave
  "4 horizontal, 2 vertical", 1 freedom and an area of 1200.003. Now: "Outline added: 3
  horizontal, 4 vertical, 7 length dimension, 1 coincident with the origin", "Fully
  constrained", "1 closed outline, area 1200 mm2" (`w1/runA.txt`).
  - Before each typed length, while the Size field is empty, the hover reads "Segment 18.028
    mm at -86.82 degrees" at the two ends that were off. That is the click's rule, and it is
    true for a click.
  - With the digits typed, the cue switches to the typed segment's reach. The segment is made
    vertical.
- **The designer's seven typed lengths at the true scale:** the same receipt, "Fully
  constrained", area 1200. Revolve about the Horizontal axis: "Created Revolve 1 about
  Horizontal axis", "95 x 30 x 30 mm, volume 49008.845 mm3" (`w1/designer.txt`).

## 2. Finding B, replayed, and each repair taken out (private copy at e6ddb809, logs `r2/out-*.log`)

**The conflict fallback.** I made the fallback drop the snapped joints (`Shared`) and ran the
sketch_tools tests: 89 passed, 1 failed. The failing test is
`path_tests::a_tangency_that_conflicts_between_fixed_ends_keeps_the_path_on_its_four_joints`,
which reports "Path added without automatic relations: ..." (`out-jointsmutant.log`). The
fallback is now guarded.

**"The redundant list is empty."** It is no longer asserted (square_tests.rs:7-8). Each cell
now asserts its freedom count against a hand count. With the trial taken out, that count
fails (below). Repaired.

| Taken out | My count | Engineer's |
| --- | --- | --- |
| Reach (sketch_tools.rs:217, reach set to 0) | 10 of 96, plus 3 named tests | 10 of 48 (round 2's table) |
| Cue (shown_square set to None) | **34 of 96**, plus 3 named tests | 22 of 48 |
| Typed rule (path.rs:40, square set to None) | 22 of 96; 72 of 216; 9 of 15; plus 6 named tests | 22 of 48, 72 of 216, 9 of 15 |
| Trial (add_only_what_holds returns at once) | 9 of 15, plus 5 named tests | 9 of 15 plus 5 named |
| The next act out of the cue (cue always as if typed) | 10 of 96, plus 3 named tests | 10 of 96 plus 3 named |
| Receipt of a chain closed by typing (typed_close set to false) | 3 of 15, plus the knob test | 3 of 15 |

Round 3 doubled the 48-cell table to 96, so the engineer's round-2 counts are of 48 and mine
are of 96. Every repair fails its table when taken out.

## 3. N-140 on the window (head, `w2/`; scale 3.288 px/mm, so 8 px is about 2.43 mm)

In each case the line starts at the origin and the pointer is at (30, 2) mm: 3.8 degrees off,
inside the 8 px reach. The relation column is what the saved file holds on that line.

| Case | Status before the act | Preview | Made | Relation |
| --- | --- | --- | --- | --- |
| Clicked | "Segment 30.067 mm at 3.814 degrees, 1 corner" | to the pointer, tilted (`p1-click-hover.png`) | (30, 2) | none |
| "50" typed | "Segment 30 mm, horizontal, 1 corner" | on the axis, 30 mm long (`p2-typed-hover.png`) | (50, 0) | horizontal, length |
| "5" typed then deleted | back to "... at 3.814 degrees" | tilted (`p3-deleted.png`) | click: (30, 2) | none |
| "50" typed, pointer moved to (30, 5) | "Segment 30.414 mm at 9.462 degrees" | tilted (`p4-moved-out.png`) | (49.32, 8.22) | length |
| Alt held while hovering, "50" typed | "Segment 30.166 mm at 4.044 degrees" | tilted (`p5a-alt-hover.png`) | (49.88, 3.53) | length |
| "50" typed (cue "horizontal"), Return with Alt | "Segment 30 mm, horizontal" | on the axis | (49.89, 3.33) | length |
| Pointer (2, 1): in reach of both axes, and it snaps onto the start | "Segment 0 mm, 1 corner" | none | "20" typed: (20, 0) | length only |
| Zoomed out (100 px = 248 mm), pointer 300 mm along and about 15 mm up | "... at 2.862 degrees" empty; "Segment 300 mm, horizontal" with "50" | on the axis (`zo-300-15.png`) | (50, 0) | horizontal |
| Zoomed out, pointer 50 mm along and 15 mm up (16.7 degrees) | "... at 16.699 degrees" empty; "Segment 50 mm, horizontal" with "50" | on the axis (`zo-50-15.png`) | (50, 0) | horizontal |
| **"20 45" typed** | **"Segment 30 mm, horizontal, 1 corner"** | **on the axis (`p7-angle-typed.png`)** | **(14.142, 14.142)** | length, angle 45 |
| **"20 3" typed** | **"Segment 30 mm, horizontal, 1 corner"** | **on the axis (`p7b-3deg.png`)** | **(19.973, 1.047)** | length, angle 3, no horizontal |

Notes on the table:
- Zoomed out, a slope the designer points at becomes level once a length is typed, and the cue
  says so. The designer can keep the slope only with Alt, with a typed angle (and then the cue
  is wrong: finding 1), or with two clicks.
- Zoomed far in (100 px = 3 mm), the 1 mm grid snap pulls the pointer onto the axis before the
  reach matters. I could not place the pointer between 2 degrees and 8 px there.
- **Where the cue and the line differ:**
  1. A typed angle (finding 1).
  2. Alt pressed only at the Return. The modifier comes with the act itself, so the cue cannot
     know it beforehand; this is small.
  3. The pointer snapped onto the start. The cue says only "Segment 0 mm", and the typed length
     is drawn along +x with no relation. Main's code does the same (heading atan2(0, 0) = 0).

## 4. The pointer's length beside a typed length (the architect's question)

With "50" typed, the status reads "Segment 30 mm, horizontal, 1 corner", and the preview is the
30 mm the pointer shows, drawn on the axis (zoomed, `w2/z2.png`). Return makes 50 mm.
- **No wrong part comes of it.** The typed value is what is made, and it gets its Length
  dimension.
- **It is misleading.** Once the field holds a length, "Segment 30 mm" reads as the segment
  that will be made, and the preview stops short of where the corner will land. The next hover
  then measures from a corner the designer did not see coming.
- **What I would have it say:** while the field holds a valid length, the status gives the
  length that will be made, and the preview is drawn to it: "Segment 50 mm, horizontal, 1
  corner" with the preview 50 mm long. With an angle in the field, it gives the angle that will
  be made: "Segment 20 mm at 45 degrees". That second form is the repair for finding 1.

## 5. The trial solve

**What the "implied axis tie" rule is** (read). A direction is kept when the freedom count does
not drop but the document dropped one PointOn tie because of it. Example: a line drawn on an
axis keeps its Horizontal, and one of its two point-on-axis ties is left out instead.
- The relation count and the freedom are the same either way, so the kept set is not
  redundant.
- If the trial without the directions is refused, nothing is left out. The document's own
  answer and the fallback stand, and the fallback is now guarded.

**My round-1 redundant Horizontal (three lines on the axis): gone.** Line 4 gets no Horizontal,
and the freedom stays at 4 (`w3/three.txt`). The hover cue said "Segment 10 mm, horizontal"; the
line is level, held by its ends.

**Drawing alone:**
- A typed 40 x 20 rectangle closed by typing reads "Outline added: 2 horizontal, 1 vertical, 3
  length dimension, 1 coincident with the origin". The typed-close receipt works.
- A second chain sharing its top edge, closed by a click on the corner: "Fully constrained.
  Lines branch at a point". The closing side gets no Vertical, and nothing is redundant. Saved
  as `r2/second-chain-shared-edge.solid`.
- Not tried this round: a chain between two fixed points, and a chain closed by Return onto a
  held line. The new held_tests cover partly held ends.

**Cost: finding 2.** The sketch is the largest among the tracked parts:
`docs/notes/2026-12-02/by-hand-5/channel.solid`, Sketch 2, with 98 curves and 291 constraints.
I typed a chain of 20 segments (9 up/right pairs, then right and down) and closed it with
Return. This sketch's commit runs on the sketch worker, and the status reads "Solving sketch".

| | Head e6ddb809 | Frozen main 5309ecaf |
| --- | --- | --- |
| Wall time after Return | **150 s** | 8 s |
| Process CPU | about 4 min 25 s (0:08.64 to 4:33.77) | about 28 s, drawing included |
| UI-thread CPU across the Return | 8.0 ms | 7.1 ms |
| Receipt | "Outline added: 10 horizontal, 10 vertical, 20 length dimension" | "Outline added: 1 vertical, 20 length dimension" |

- The window thread is not blocked. But for 2.5 minutes every act in the sketch (Line, a click,
  Escape) answered only "Solving sketch".
- I could not count the solves from outside. The code does k + 1 trials for k directions (here
  21), and each trial clones the document (`build_snapshot`), inserts the chain and inspects
  the sketch.
- Saved as `r2/channel-chain20-head.solid`.
- The engineer's figures (41 solves, 35 ms at 40 segments) are for a nearly empty sketch.

**Observed on the way, not this branch's fault.** I first used a staircase whose closing
diagonal passes through its own corners, and the two builds disagreed:
- **Main** refused it on channel ("The outline crosses itself").
- **Head** accepted it after about 3.5 min of CPU. Three features downstream then failed:
  "Sketch 3 and 2 other features failed. Showing Hole 1". Saved as
  `r2/channel-head-stair-touching.solid`.
- **On a plain Front sketch**, main and head both accept the same touching staircase (area 40).
  So accepting a self-touching outline is older than this branch. Head's exact corners only
  make it reachable where main's rounding refused it.

## 6. The changed expectations

All four are true:
- **`demos/v0.10.sh:524`:** from (30, 10) to the pointer (26, 2), the length is √80 = 8.944
  and the angle is atan2(-8, -4) = -116.565 degrees.
- **The status tests at `sketch_tools.rs:621` and `path_tests.rs:275`:** (5, 5) to (8, 9) gives
  5 mm at 53.13 degrees.
- **The knob's receipt:** six typed directions (3 H, 3 V) and four lengths made, the other two
  implied. The receipt now counts what was made (`summary_of_made` with Length and Angle
  added).

## 7. Nothing stored changes

- Model `opens_as_main`: 3 passed, 0 failed. `sketch_file_roundtrip`: 6 passed, 0 failed
  (`tests-model.log`). The branch does not touch `crates/`.
- A copy of `by-hand-11/parts/shaft-a.solid` opened on head, Sketch 1 and Sketch 3 each
  through Edit Sketch and Finish Sketch, then Save: every item is equal to the original
  (`whole items equal True`).

## 8. Runs (each log has its commit at the top)

| Log | What | Counts |
| --- | --- | --- |
| `build-head.log` | release build at e6ddb809 | exit 0 |
| `tests-head.log` | square_tests, held_tests, path_tests, typed_line_tests | 38 passed, 0 failed |
| `out-reach.log` ... `out-typedclose.log` | each repair taken out (section 2) | failing as listed |
| `out-jointsmutant.log` | sketch_tools tests, fallback drops the joints | 89 passed, 1 failed |
| `tests-model.log` | model opens_as_main, sketch_file_roundtrip | 3 passed; 6 passed |

I relied on the engineer's runs for the app's whole crate (952 tests, 0 failed, plus 0, 2 and 5
integration tests) and the 25 sketch demos at this head. I did not repeat them.

## Findings, worst first

1. **A false cue with a typed angle (N-140).**
   - Steps: Sketch Front, Line, click the origin, hover (30, 2) mm, then type "20 45" in Size.
     Do not press Return yet.
   - The status reads "Segment 30 mm, horizontal, 1 corner", and the preview lies on the axis.
   - Return makes a line to (14.142, 14.142) with Angle 45. "20 3" gives (19.973, 1.047) with
     no Horizontal, after the screen said "horizontal".
   - Files: `r2/angle-typed-45-cue-horizontal.solid`, `r2/angle-typed-3-cue-horizontal.solid`;
     pictures `w2/p7-angle-typed.png`, `w2/p7b-3deg.png`.
   - Cause (read): `show_drawing_cue` treats any digit in the field as "a length typed" and
     applies the reach. `typed_line` takes a typed angle before the pointer. The cue should
     show the typed angle, and the length as in section 4.
2. **The trial's cost in a large sketch.** A 20-segment typed chain closed in channel Sketch 2
   takes 150 s on head against 8 s on main. The sketch answers "Solving sketch" to every act
   meanwhile. Steps in section 5; file `r2/channel-chain20-head.solid`.
3. **Small items.**
   - With a length typed, the status and the preview give the pointer's length, not the one
     that will be made (section 4).
   - With the pointer snapped onto the start, a typed length is drawn along +x with no word
     (the same on main).
   - Alt pressed only at the Return makes a slope after a "horizontal" cue.

## Not run

- A chain between two fixed points; a chain closed by Return onto a held line; a chain between
  reference points of a part.
- A solve count for the trial (only wall time and CPU were measured).
- The trial's cost for the designer's profile and for 40 segments in an empty sketch (the
  engineer's figures).
- The sketch on a face of a rotated part. Channel's Sketch 2 lies on a side face, where moving
  right on the screen is the sketch's vertical; the cue said "vertical" there, in sketch terms.
- Zoomed far in, between 2 degrees and 8 px: the grid snap prevented it.
- The app's whole crate and the 25 demos (the engineer's runs).
- Drag, trim and mirror by hand.
