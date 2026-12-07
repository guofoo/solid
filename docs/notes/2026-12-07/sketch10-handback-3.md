# `sketch10`: the repair of review AF's ninth read, decision N-161 (hand-back in hand at 04:23; head `e2b68396`)

From the same engineer (`aecaea091ffab9bcf`, `.worktrees/tester`), who stopped once
before building (the Centreline's and the Slot's direction is added in `relations.rs`)
and was given that one arm.

**Can this be merged?** Yes, once a reviewer confirms it. Head is e2b68396 on
`sketch10`, with `main` merged in first (0227cd67).

**Which way:** the first. The Centreline and the Slot now record their line with the
click, as the Line's `made` does, from the same `click_line` result the cue's words come
from. The one arm of `relations.rs` takes its direction from that record and falls back
to the ends only when there is none. The cue now says "Centreline 30 mm, vertical" and
"Slot centres 30 mm, horizontal. Click the other centre". The arm's test passes
unchanged.

**G1 in the window:**
- (1,60) clicked onto the axis at (0,90) now saves (1,60)-(0,90) with a point-on tie and
  no Vertical. Main saved (0,60)-(0,90.000006).
- Beside it, (31,60) to (30,90) saves (31,60)-(31,90) with a Vertical. Main saved it at
  x 30.5.

**The list of tools:** the table runs every tool whose draw goes from one click to the
next. An exhaustive match over `SketchTool` names each tool, plus the Line's arc. The
tools that get a direction are read from the saved files, not written down, and the test
asserts that they are exactly the ones `land_click` squares: Line, Path, Centreline,
Slot. The code says one thing more: the Rectangle and the Centre Rectangle get their
sides' Horizontal and Vertical by construction. Their rows show their corners stay where
they were clicked, as do the Circle's and the arc's (no direction).

**Typed:** the Centreline reads no size; Return refuses "30" and "30 90" and makes
nothing. The Slot reads only its width; typed after its clicked centres, it still gets "2
horizontal".

**Table:** 1440 cells (8 tools × 180). With the Centreline/Slot repair out, 240 cells
fail; without the arm's record, 26 fail; without the click's record, 26; without the
cue's words, 110.

**G2:** fixed in one line: the click's own Alt makes the cue again before it stores. Its
test fails with that line out.

**Runs:** app crate 1027+7 passed, 34 demos passed, file tests 3 and 7 passed. Logs are
in `sketch10/n160/` in the scratchpad.

## The architect's reading (04:24 by the clock)

- The delta from the merge of `main` (`0227cd67`) is six files, 336 lines in and 74
  out. `relations.rs` differs from `main`'s by the one arm, ten lines, which I read: the
  direction is the one the cue showed, kept with the click (`made`, as the Line's arm
  takes it), and `square(a, b)` from the ends only where there is no record. One source
  for the cue's word and the relation, which is what N-161 preferred.
- **The fallback is the question**: a Centreline or a Slot that is added with no record
  and near-square ends is G1 again. Which path makes one without a record (a replay, a
  Return, an Undo and Redo, a click that arrives with no cue), and can the window reach
  it?
- The tool is now a list of the table by an exhaustive match, and the tools that get a
  direction are read from the saved files and asserted to be the ones the click squares:
  the list cannot fall behind the code, as asked. The Rectangle's sides are square by
  construction and its rows show its corners stay.
- The head holds `main` with `solver1`; a trial merge is clean; the merged tree will be
  this head plus notes.
- Review AF's tenth read started at 04:24 at `e2b68396` (`review-af-brief-10.md`).
