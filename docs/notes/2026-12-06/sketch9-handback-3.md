# `sketch9`: hand-back of round 3 (in hand by 12:38)

From the engineer of `sketch9` (worktree `.worktrees/tester`), after `sketch9-round3.md`
(decision N-140).

**Can this be merged: Yes.** The cue now follows the next act (N-140). The app crate
passes: 952 unit tests plus 0, 2 and 5 integration tests, 0 failed (`app-tests-4.log`).
The 25 sketch demos pass (`demos-3.log`). Commits: `28006a5a` (code and tests),
`e6ddb809` (changelog).

**What was built:** `Drawing::square_by(from, pointer, free, typed)` is now the one
function for the cue and the segment. With the Size field empty, the next act is a click
and the 2-degree rule applies, unchanged. With digits in the field, the next act is
Return and the 8 px reach applies. One more rule: when the pointer is within the reach of
both axes, only the 2 degrees count.

**Table:** 96 cells (act × zoom × steps off × distance × axis). Each asserts the status,
the preview's end, the end made, and the relation. With the act taken out of the cue
(round 2's cue), 10 of 96 fail, plus 3 named cells and the window test.

**Named cells, unit tests:**
- 5 px off at 100 px, clicked: "Segment 30.433 mm at 2.862 degrees, 1 corner"; the line
  ends at the pointer with no relation.
- The same with 50 typed: "Segment 30.395 mm, horizontal, 1 corner"; the line ends at
  (50, 0) with Horizontal.
- 2 mm in 50 by two clicks: "Segment 50.04 mm at 2.291 degrees, 1 corner"; made as
  clicked, no relation.
- 6 px at 45° with a length typed: "at 45 degrees", drawn at 45° with no relation. That
  is right because a pointer that close cannot tell an axis from a slope by the reach.

**Same cells on the window:** the grid snaps the 5 px pointer to (30, 2) mm.
- Clicked: "Segment 30.067 mm at 3.814 degrees, 1 corner"; the line ends at (30, 2) with
  no relation.
- 50 typed: before typing "…at 3.814 degrees", with 50 typed "Segment 30 mm, horizontal,
  1 corner"; the line ends at (50, 0) with Horizontal.
- 2 mm in 50: "Segment 50.04 mm at 2.291 degrees, 1 corner"; no relation.

**Designer's steps:** "3 horizontal, 4 vertical, 7 length…", Fully constrained,
49008.845 mm3.

**Trial cost** (counted solves, CPU time from `/usr/bin/time`): 9 solves, about 0.5 ms
for the designer's profile; 41 solves, about 35 ms for a 40-segment chain. 35 ms still
reads as instant, but it grows with segments × sketch size. The cheaper way (not built):
one solve with every direction, then read which rows are redundant from a single
factorisation. That needs the solver API on `exact2a`.

**Expectations changed:** none this round. The Rectangle's receipt is now one line under
what is known in the changelog.

## The architect's reading (12:38)

- To reviewer AF for a read of rounds 2 and 3 together (`616527a2..e6ddb809`).
- One thing for the reviewer's eye: with "50" typed the status reads "Segment 30 mm,
  horizontal" (the pointer's length) and the line made is 50 mm. The direction is what
  N-140 is about and is right; whether the length said beside a typed length misleads
  is asked of the reviewer on the window.
- The trial's cost (41 solves, 35 ms at 40 segments, on the window's thread) is within
  what a designer sees as instant; the cheaper way waits for `exact2a`'s solver and is
  listed.
