# `refgone2`, round 7 (review AL's sixth read; the root rule withdrawn): the engineer's hand-back (Opus), 2026-12-12, head `43281e5b`

Word for word, as it reached the architect at about 23:27. The message it answers:
`refgone2-round7-message.md` (decision N-259). What followed: decision N-263 (one false
length in a hint goes back before the seventh read).

---

refgone2 round 7 (N-259) is done. Head `43281e5b`, tree clean. Every final run passed; nothing of mine is running (pgrep finds only the owner's 75857).

**1. The root rule is withdrawn.** Against v0.34.3, `edge_match.rs` differs only by `find_pieces`/`find_with`, the piece lists they return, and one mirror assert: `Found(0)` beside `b`.

**2. The table by callers and states.** The callers that pass the row's other references are the sketch's on a face and on a free plane (both by `find_edge_ends`) and Fillet/Chamfer through `bindings.rs`. Hole edges and patterns pass none.
- Model, `refgone.rs`, 12 cells (2 supports × 6 states). Extrude 3 is 1260, 540, 1620 (tie), 1980 (control), 180 and 180, as the hand figures.
- App, `split.rs`, 10 cells, files written and reopened. Nothing is lost and every volume is the hand figure; three pieces with one held has split, as on the tag.
- With the condition put back: the model gives 12 faults (1980, 2700, "has split" at the tie, 2340, 2340); the app gives 8 (each row fails "has split").

**Window (hidden):**
- `pp-far` 540 and `pp-true-3` 1260, both "Opened part.solid".
- `tag42` opens with 2 edges, none lost, 36105.889.
- Lower taken away: "1 edge, 1 lost … has split; a click on one of its pieces takes its place".
- A click on the upper: "It takes the place …"; Return gives 36134.86.
- A click on the lower again: "Added … 2 edges"; Return gives 36105.889.
- Take Away Lost on the last edge: "A Fillet needs an edge, so Fillet 1 keeps this one". Edges had not named that button. Return then fails: 36161.814.
- One false line: after upper then lower again, the hint still reads "14 mm" (the upper's); the lower is 15 mm. It comes from the selection's hint, outside this brief, and is not repaired.

**3. What Edges says before a click** is item 2 of the brief. With the old wording back, the 100-cell table gives 100 faults, and the click-elsewhere and put-back cells fail too.

**4. The predicate** has four new rows (30 cells). Without it, 36 faults (U+200B, U+200B before the mark, punctuation); the no-break space is caught anyway.

**5. One reading block** in `refgone.rs`, with a source check. The reviewer's doubled sentence stops at the guard; one read moved outside the block makes the check fail.

**6. The kind of loss is typed:** `BuildError.lost`; `LostAs::of` is removed. Typing was contained, so no generated cell. Without it, 4 app tests fail (584 faults).

**Runs (zsh `time`: elapsed, user s, sys s):**
- Engine: 459 passed; 6:55, 750, 41.
- Model `refgone` (32), `delete_table` (5), `finish_edges` (4): 41 passed; 18:27, 1483, 6.
- `every_tracked_part_round_trips`: 1 passed; 19 s, 15, 0.5.
- App `edge_edit::`, `tests::seam`, `tests::sources`: 51 passed; 3:46, 390, 57.
- `volumes.sh`: 39 bodies, all as recorded; 2:58, 299, 3.

**Not run:** the rule-outs for items 3, 4 and 6 in the model or engine, the whole app and model crates, and the demos.
