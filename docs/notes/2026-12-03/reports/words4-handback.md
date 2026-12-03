# The status while a part is checked: hand-back of branch `words4` (2026-12-03, about 06:32), and its merge round

By the Claude engineer of `words3`. The architect's record of the engineer's message.
The follow-up it answers is `../rulings/words4-followup.md`.

**Can this be merged: Yes** (head `d9402c83`, holding `main` as of `3b641fbc`).

Cause: a part's features are built side by side and answer in no fixed order, so Hole 1
and Fillet 1, whose builds hold the 15 mm chamfer, failed before Chamfer 1 answered. With
no failed input found yet, the window took each failure as the feature's own, and a
feature waiting on one read "(waiting)" or "waits for it" in the middle of the round.

Now, on the hidden window with the designer's bracket (frames in the engineer's scratch
folder, `words3/win/run2`):
1. "Size 15 mm. Chamfer 1 could not be built: ...does not fit..."; the rows Chamfer 1,
   Hole 1, Cut 1, Extrude 3, Sketch 4 and Fillet 1 all "(checking)" (Mirror 1 still being
   rebuilt).
2. The same status; Chamfer 1 "(failed)", the rest "(checking)".
3. "Chamfer 1 failed and is left out. Every other feature of Part 1 is built"; only
   Chamfer 1 "(failed)".

Tests in `app/src/refresh/tests.rs`: the bracket's case, the last feature, two failures
in one round, an Undo in the middle of a round, two values typed quickly, rolled back, a
Mirror after a failing first feature. Three fail without the repair. At `d9402c83`: 34
of 34 demo scripts, 1,891 tests passed and none failed, the table of volumes all as
recorded. Not done: an approximate feature in the middle of a round is untested. Changed
outside `refresh.rs`: `app/src/combine.rs` (the rows, the status summary).

**The merge round.** The architect's merge conflicted in one hunk of `app/src/combine.rs`:
`sketch5` (commit `eac6c04e`) had changed the same condition, "is this part's round
still running", for a stale "checking" status. A conflict with substance, so it went back
to this engineer at 06:32 with the other side described: one definition, both sides' tests
passing, the approximate case added, the heading `v0.33.8` under v0.34's entry.
