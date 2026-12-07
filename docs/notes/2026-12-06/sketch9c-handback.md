# `sketch9c`: hand-back (in hand by 18:45; head `9c843b31`, which holds `main`)

From the fresh engineer of `sketch9`'s fourth round (`aecaea091ffab9bcf`,
`.worktrees/tester`), started 16:40 from `sketch9c-brief.md` (decisions N-149, N-150).

**Can this be merged: Yes.** All 34 demos and the app's whole test crate pass on the
merged head, and the designer's volume did not change. One figure is open: closing the
channel sketch now takes 24.4 s of CPU, against 14.5 s measured on 6dc6890d (the head
before my work, not my own pre-merge head). I did not build `main` to compare.

**Commits.** cdbb0568 (viewport: one snap function, read-only `sketch_pointer_hit`).
d3ae0746 (app: rules 1 to 3, the 135-cell table). e0daef0a (changelog). ff2e39d6: the stay
words now follow the corner count, "2 corners. A click here places nothing: move the
pointer to the next corner"; v0.3, v0.7 and v0.8 waited for the old "Segment 0 mm, N
corners" (my first 25-demo run hung in v0.3), and their expectations are updated.
9c843b31 is `git merge main`, clean with no conflicts.

**Reach and tie.** Rule 1's state is `Drawing::last_click`/`near_last_click`, measured
through the view's own 8 px snap. The tie is made in `place_the_cue` from that same view
query, for both cue and click. I chose the view query over an app copy because the copy
could disagree: the view measures window pixels under perspective, the app plane
millimetres.

**Table.** 28 of 135 cells fail on d491db9b. Cells failing with one piece out:

| Piece out | Cells failing |
| --- | --- |
| near | 9 |
| cue | 12 |
| leave | 135 |
| words | 6 |

Taking out "anew" fails E2 and the Alt tie; taking out "corners" fails (a) and (b). No
cell answer changed with the merge.

**Window rows** (on d3ae0746, before the count wording):
- E1a and E1b: refused, as STAY.
- E3: refused, as STAY.
- E2: STAY; away and back gives a joined line, saved.
- (a): "That corner is already in this chain".
- (b): "A line outline needs at least three corners".
- Alt: STAY.

**Runs on 9c843b31 (merged):**
- Model `opens_as_main` 3/3, `sketch_file_roundtrip` 7/7; no file moved.
- App crate 1006 passed, 0 failed, 2 ignored (plus 0/1-ignored, 2/1-ignored, 5 passed).
- Demos 34 passed, 0 did not.
- Designer: 49008.845 mm3, unchanged.
- Channel close (probe, not committed): 24.39 s CPU.

**Before the merge:** 25 sketching demos passed on ff2e39d6. Viewport 137 passed on
d3ae0746.

**Left:** (c) and Alt very-short segments, listed as known; the `main` comparison for
the channel, not run.

## The architect's reading (18:45)

- Built as ruled, and the one function is the view's: `sketch_hit_among` takes the list
  of points, and the hover, the click, the drag and the window's query all go through
  it (read by me: 23 lines in `crates/viewport/src/view/sketch.rs`, a test beside it).
  The engineer's own delta is 14 files, 786 lines, 492 of them the table.
- Open: **the channel's closing cost, 24.4 s of CPU on the merged head.** The figures of
  the rounds before were 16 to 17 s on the branch and 8 s on `main`, both before
  `exact2a`; nobody has measured the new `main`. So what `exact2a`'s settle costs under
  the trial of N-144 is not known. To the reviewer, like for like, with the thread it is
  spent on.
- "leave out: 135 of 135" wants a word: a piece whose removal fails every cell says
  either that every cell passes through it or that the table's own steps rest on it.
- To reviewer AF for a sixth read of the delta `d491db9b..9c843b31`
  (`review-af-brief-6.md`).
