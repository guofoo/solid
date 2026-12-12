# `smalls2` (Opus 5.5), first hand-back, 2026-12-12: today's slice

The engineer's hand-back, word for word, as it reached the architect at about 14:40.
Started at 13:55 on `smalls2-brief.md`. Head `e9de24af`. What followed: decision N-241
(rulings on B and D.11; resumed until 15:30).

---

**Can this be merged: no.** Today's slice is committed on `smalls2`, head `e9de24af`, tree clean, none of my processes running (14:39). A and B are not finished, and no whole run has been done.

**A's cause** (run and frames, before any change; notes in `/private/tmp/claude-501/s/283008210176/scratchpad/smalls2/a-cause.txt`):
- **Bar:** `status` has no width, so it is laid out as one line of its natural width. The window edge cuts it and pushes the hint off screen. About 218 characters fit at 1320.
- **Panel:** `note_row` was fixed at 42, which shows two lines.
- **Tree:** the caption sits in a horizontal scroll view at the column's fixed 230, cut with no sign. The column cannot be resized.
- The platform's label wraps once given a width, and offers `max_lines` with an ellipsis.

**A as built, layout files only, held by frames and no cells yet:**
- The panel shows the notice whole (`a4-panel-fit.png`).
- Captions end with "…" at a word (`a5-tree-ellipsis.png`).
- The bar wraps and the hint stays (`a7-bar-wrap.png`).
- Not built: the three-line cap with closing words, the table, and the longest string.

**Repaired.** Each cell failed with its repair taken out. C was shown on the tree before its repair; D.1–D.10 together in a private copy (D.10 alone after).
- **C**, fillet panel names the part: 4 of 16 cells failed ("Picked: Hole 1").
- **D.1**, rename says only the rename: notices cell failed ("…Corner holes. 4 of 4…").
- **D.2**, patterns say "2 copies of": failed.
- **D.3**, typed circle says "1 diameter dimension": failed.
- **D.4**, delete-plane clause only when true: failed with the session's own words.
- **D.5**, full stop before the Select Other tip: failed.
- **D.9**, projected edge is named "Line N": failed.
- **D.10**, field receipts use the field's number: failed with "Depth 20 mm".

Expectations I changed (D.2/D.3, all in the changelog): pattern tests (8 lines), `source_timing`, `demos/v0.11.sh` (2 lines), `demo_tests`, `square_tests`.

**Left:**
- **B:** naming the far edge needs edge names in the engine's width check, or a point passed through the seam. Not started.
- **D.6** cause: from the second side on, the tool stores a corner angle (89°) where the typed angle is from the horizontal (91). Not a side choice, so reported and left.
- **D.7** dropped; **D.8** listed.
- **D.11:** the refusal check needs only the stock body, so Sketch on Face could refuse first. That touches the Sketch on Face command (`app/src/commands.rs`) and the model's attach path.

**Runs (s real/user/sys):**
- Picking: 23 passed (9.6/19.5/2.2).
- Notices: 1 passed (622/1047/93).
- Model delete tests: 26 passed (53/109/1.8).
- Touched modules: 375 passed, 3 failed (194/717/43). The three were the D.2/D.3 expectations, updated and rerun: 12 passed (87/84/8.9).
- Fields: 32 passed (13/14/1.4).
- Object list: 1 passed.

**Not run:** the app's whole crate, model and engine whole crates, 34 demos, 39 volumes, smallest window. No `main` merge yet. Unchecked risks: the bar change moves layout, and D.10 touches every field receipt.
