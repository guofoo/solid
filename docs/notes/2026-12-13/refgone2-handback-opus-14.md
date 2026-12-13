# `refgone2`, round 10: the hand-back (Opus), 2026-12-13

The engineer's final message, word for word, as it reached the architect at 07:41 (the round
ran from 06:45; head `264cec92`, which holds `main`). The message it answers:
`refgone2-round10-message.md` (decision N-284). What followed: review AL's tenth, narrow
read (`review-al-refgone2-tenth-read-prompt.txt`).

---

refgone2 round 10 is done. Head is 264cec92, the tree is clean, nothing of mine is running. The stronger table found no fault.

0. Merge: `git merge main` made 7a75c50d. The only conflict was the changelog: main's heading kept, main's pieces first, then refgone2's, the order of the architect's trial. Only my old heading was dropped.

1. Seam: `lights_changed` (app/src/edge_edit.rs) now gets the other edge's middle and length from the engine's `Mesh::edge(id)`, the query app/src/finish.rs already uses (61e69ee7). No new engine query; guard list not widened. `tests::seam::the_window_asks_the_engine_for_pick_meaning` passes.

2. Promises table (4be79f14):
- Each lost pick that goes with a lit edge is checked by its stored words, in the receipt's list and noun.
- Each other edge newly lit or gone dark is checked by that edge's own words and its length by hand.
- unnamed.diff: 208 faults. wronglit.diff: 200 (applied as the same string change, because its context line moved).
- A lost pick that is not the first lost and has split is now taken away by two clicks on its first piece. [Rim, Whole] and [Rim, Bottom] are made on both tools.
- 10,282 states: 8,160 made (524 by two clicks), 2,122 not made by one act or two from entry (1,136 / 356 / 352 / 208 / 70). 113,652 promises; 0 faults.

3. Changelog (264cec92): the nine differences are against 13c546de, 49 against v0.34.3; sametwo's older promise listed as known. The other rule-out counts are labelled as round 9's table.

Runs, four threads (real/user/sys):
- Promises: 9 passed; 87.30/238.37/4.33 s.
- App crate minus the three status modules: 1,201 + 0 + 2 + 5 passed, 0 failed, 4 ignored; 2446.01/8658.97/791.30 s.
- Model refgone: 32 passed; 374.58/523.29/1.92 s.

Not run: engine tests (none added), status tables, demos, volumes, windows, round 9's other rule-outs.
