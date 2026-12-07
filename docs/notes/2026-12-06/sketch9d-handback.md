# `sketch9d`: hand-back (in hand by 19:54; head `d81ef4f2`)

From the engineer of `sketch9c` (`aecaea091ffab9bcf`, `.worktrees/tester`), on
`sketch9d` from `main` (`sketch9d-brief.md`, decision N-153).

**Can this be merged: Yes.** All three are done on `sketch9d` from `main`, and every run
passes.

**Commits:** 1d7cd8e1 (code), d81ef4f2 (changelog only). The runs were on 1d7cd8e1:
- viewport crate 139 passed;
- app crate 1008 passed, 0 failed, 2 ignored;
- demos 34 passed, 0 did not.

**C1.** When the view changes under a still pointer, the view now re-sends a hover, and
the app makes the cue again from it as from a move. The check runs at each draw; the
view's state is compared with what it was at the last hover or click. A turn or pan
reports the pointer where it is released. This touches `crates/viewport`.

List of changes, from the code: resize/layout, Fit (F), standard views, zoom, turn, pan,
plane moved. Perspective changes nothing in a sketch (it applies to the model's view).

The hidden window:

| After (0,0), (20,0) | Cue | Click with no move |
| --- | --- | --- |
| Resize 1100x760 | "Segment 40.262 mm at -14.381 degrees, 2 corners" | made (20,0)-(59,-10) |
| Zoom at the pixel | stay: the corner stays under the pointer | refused |

With the repair out, the viewport's table fails and so does the app's table (resize,
Fit, Isometric, Back).

**T1.** New test on the real path, using the view's own query (laid out and pointed
through new test-only `#[doc(hidden)]` calls on the view, no window). At 3 and 7 px from
the last corner it stays; at 12 px it leaves, and the click lands where the cue measured.
The reviewer's Alt-only mutant fails 2 tests; a 16-px rule fails it at 12 px.

**Tail guard:** taken out. The full app run passes without it.

**Left:** the line in the view's draw that sends the hover is held only by the window
rows; the tests call the same function directly.

## The architect's reading (19:54)

- Read by me, the view's part (`crates/viewport/src/view/sketch.rs`, `drag.rs`,
  `events.rs`): the view keeps a key of what decides the place under a still pointer
  (its rectangle, its camera, the place itself) as it was when that was last told, and
  at each draw, with no press or drag under way, tells it again as a move would when the
  key has changed. So the rule is said by state and not by a list of causes: a cause
  nobody listed is covered if it changes the key. Four calls for the app's tests,
  `#[doc(hidden)]`, named `..._for_test`.
- To reviewer AF for a seventh, short read of `main..d81ef4f2` (8 files, 328 lines).

## Review AF's seventh read (20:07): Clean, two gaps in the tests

`review-af-sketch9-7.md`. C1 is repaired on the window in every change of the view tried
(resize, Fit by button and key, Iso, Back, a zoom elsewhere and at the pointer, a turn,
two pans); a typed size survives a resize; idle draws send no hover (0.58 ms of the
window's thread over 5 s). Two gaps, by "a repair is done when its test fails with the
repair taken out":

- **G1**: T1's test checks one zoom: a leave rule fixed in millimetres (2.433 mm, or
  1 mm) passes all 13 tests and is wrong on the window at another zoom. A row at a
  second zoom.
- **G2**: with the draw's `sketch_rehover` line out (`events.rs:100`) every test is green
  and C1 is back on the window. No test or demo holds that line.

Seen on the older `main` too, noted and not asked: after Undo or Redo under a still
pointer the status shows the edit's own words (as Fit's does); a resize while the button
is held keeps an old cue.

**Back to the engineer for the two tests** (no change of the code under them); the
architect reads that delta and merges.

## The two tests and the merge (20:20)

**Can this be merged: Yes.** Both gaps are closed with tests only, and each fails with its
repair out. The head is 1d8be18f on sketch9d, above d81ef4f2; it changes only the T1 test
file and demos/v0.3.sh.

**G1:** the T1 test now runs at three zooms: as entered, closer (12.9 px/mm), and
Isometric. The Isometric row costs one more layout. With the leave fixed at 2.433 mm it
fails in the closer view: "2 corners. A click here places nothing".

**G2:** new v0.3 step 10: two corners, pointer still 30 points past, window resized,
press, saved length equals the cue's (26.476 mm). With events.rs:100 out it fails: the cue
stays "Segment 5 mm, horizontal, 2 corners". That run used hang-seconds 30, restored
afterwards.

**Runs at 1d8be18f:** v0.3 passed, viewport 139 passed, app sketch tables 136 passed.

Read by the architect: `d81ef4f2..1d8be18f` is two files, the test at three looks and
step 10 of `demos/v0.3.sh` (it waits for the cue's words to change after the resize and
compares the saved segment with what the cue said, in the form of the 49 waits already
in the demos); `tools/gate/hang-seconds` is as on `main` (900), the worktree clean.
Merged (`git merge --no-ff`); the merged tree is the head outside `docs/`. The app's
whole crate (1008) and the 34 demos ran on `1d7cd8e1`; since then only the changelog,
that test file and `v0.3.sh` changed, each run by the engineer at the head.
