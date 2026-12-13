# Review AP's fourth read of `arc1` (Opus), 2026-12-12, at `4fbdcba5`: clean in what it ran

The reviewer's hand-back, word for word, as it reached the architect at about 18:38. The
prompt was the architect's message of 18:26 (decision N-248). What followed: `arc1` merged
into `main` as `a8d0d7cd` (decision N-250).

---

**Clean** in what I ran, at 4fbdcba5.

**The two cells** (each change made in a private copy, never in the worktree):
- With "required" forced off, only `required_tangent` fails, of 246 tests in `sketch_tools::` and `sketch_ui::`. It fails on content: the path is saved without its Tangents and the document's revision moves. One step to the side: Escape after an end tied to a fixed line, not a point. The build refuses the whole edit; with the change, the chain is saved without its Tangents.
- With `take_arc_receipt` copying, only `arc_receipt_once` fails: the next click shows "Arc radius 10 mm…" again. To the side: a typed line and Backspace after the arc also show the arc's words again with the change, and correct words without it.

**The merge:** the v0.34.3 entry is word for word the tag's; the changelog diff only adds lines above it. No test name of either parent is missing.

**The three sentences:** all true.
- 7.99 m radius: 0.0250287 mm off by hand.
- 654 and 438 stand. The largest factor is 5,296 (typed 0.3 mm at 37°, free start, three-point arc before); 298 is the largest without 37°. My 298 was wrong. Nothing in the piece is made false by it.
- The 2 m known problem is said as my probe found it.

**Runs:** the four filters together, 256 passed in 89.65 s.

**Not run:** the whole crates, the status tables, the demos, the volumes, the window.
