# Review AP (Opus 5.5), third read of `arc1`, 2026-12-12: clean in what it ran

The reviewer's hand-back, word for word, as it reached the architect at 13:53. Resumed at
13:27 on the trial merge `1adb4b3e` (`main` `c5f17a8c` and `arc1` `5ca7f45c`) in
`.worktrees/v019`. Its figures are `review-ap-arc1-third-read-figures.txt` beside this
note. What followed: decision N-239.

---

**Item 0:** `sketch_tools::` passes on 1adb4b3e: 230 passed, 0 failed. `joins::corners::{joined_span, tangent_refuses_join, tangent_refuses_only_length}` and every `joins::*` test pass. They still test what their names say. At line 91 Arc is pressed before any side, so it falls to `three_point_arc` and the arc is still a near-tangent three-point arc.

**Clean** in what I ran.

**The figure (item 3):** the engineer is right. At 37°, 30 mm, 20 mm along, every relation is kept down to about 5e-4 mm, but the freedom rises above the reference (2→3 from the origin, 4→5 from a free start). On the rows and freedom together, the build's limit is 0.0054 mm from the origin (equal to the first allowed end) and 0.0048 mm from a free start (×1.1). My second read compared the relations only.

**Rule-outs:** each of the six cells fails when its fault is put back. RANK_CUT ×10 looser fails as "unsafe" at 0.00017783 mm, with the Horizontal dropped. ×10 tighter is caught by the agreement check. Two lines are held by no test (242 passed in each): forcing a refusal when the solve of a chain with a tangent arc fails, and taking (rather than copying) the arc's receipt.

**Window and probes** agree with every sentence of the changelog: 25068.583 closed by click and by Return and after reopening, and 21323.893. v0.34.3 is untouched. The new cue words "(three-point arc)" go unmentioned.

**For the known problems, not a fault of arc1:** after a typed 37° side and a tangent arc of R ≥ 2 m (200 mm span, 10 mm off), any edit of that side's length is refused. The same arc drawn as three points with a Tangent added by hand is refused the same.

**Hole and the tables (reading):** `refresh::tests::{health_table,orders,meanings}` cannot change. They press Hole with no open sketch, which never reaches arc1's code.

**Not run:** the whole crates, the demos, the volumes, the three table modules, the 70/12 edits by hand in the window (done by probe). Stopped at 13:53, worktree clean at 1adb4b3e, nothing of mine running.

Figures: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAP/r3/figures.txt
