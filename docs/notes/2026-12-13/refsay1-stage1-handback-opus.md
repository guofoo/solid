# `refsay1`, stage 1: the hand-back (Opus, a fresh engineer), 2026-12-13

The engineer's report, word for word, as it reached the architect at 12:39 (the stage ran
from 12:09; head `b4802438` on `refsay1`). Its brief: `refsay1-stage1-brief.md`. Its full
inventory and proposal: `refsay1-stage1-detail.txt` beside this file. What followed:
decision N-294 and stage 2 (`refsay1-stage2-message.md`).

---

**refsay1 stage 1: the inventory, the table, the causes, the promises pin and the proposal are done. Nothing is repaired.**

**How the list of kinds was made.** Two lists, meeting in seven kinds:
- From the model: every entry in `Item::pick_names` that names two faces, sorted by the row's kind.
- From the engine: every caller of `edge_match::find`/`find_pieces` and of `index_of_edge*`/`build_edge_index`.

| Kind | Found again by | Unheld ends collected? |
|---|---|---|
| Fillet pick | `finish` → `require_finish_edge` | yes |
| Chamfer pick | the same | yes |
| Hole's two edge distances | `boundary_line` | no |
| Linear Pattern direction | `build_edge_index` | no |
| Circular Pattern axis | `build_edge_index` | no |
| Sketch line on a face | `project_sketch` | yes |
| Sketch line on a free plane | `prepare_plane_projection` | no |

All seven go through the one rule. Even if a Hole or Pattern record were collected, `unheld_end_words` (finish_edges.rs:369) would say nothing for those rows.

**Cells where a number moved in silence.** The table builds each kind on a 100×40×20 block cut by circles or by a Loft, then makes seven everyday edits.
- Fillet, end face without a name: 9.657 → 21.460 mm³ (hand: 100·(1−π/4) = 21.460).
- Chamfer, the same: 22.5 → 50 (hand: 100/2).
- Face sketch, whole edge split: 3600 → 1980 (hand: 55×36, the nearer piece).
- Face sketch, end face without a name: 1620 → 3600 (hand: 100×36).
- Free-plane sketch, longer: 1620 → 3600 (hand: 100×36).
- Free-plane sketch, whole edge split: 3600 → 1980 (hand: 55×36).
- Free-plane sketch, end face without a name: 1620 → 3600 (hand: 100×36).
- Review AL's driven-0: Extrude 5 goes 11700 → 18000 (hand 18000). Its loft-start: Chamfer 1 goes 78228.771 → 76450 (hand 76450).

**Counts of the 49 cells:** said 36, silent and a number moved 7, silent and the same number 6 (Hole and both Patterns, for "longer" and for the Loft). A Hole's lost edge reads "is missing from the part" where every other kind says "is gone".

**The four wordings.** The fifth, the sentence said twice after Return, belongs to smalls2.
- **(a)** edge_match.rs:230-233 drops every candidate that lacks a telling end. Both pieces of a piece cut again lack one, so the answer is "Changed" before the split step at :259 is reached. "Has split" only comes for a name stored with no ends, i.e. an edge picked whole.
- **(b)** edge_edit.rs:607-611 lets a click take a pick's place only among `LostAs::Split` pieces. A "Changed" pick carries no pieces (edge_match.rs:202, bindings.rs:196), so the click falls through to Added.
- **(c)** pick_words.rs:81-82 words an edge by its two faces only, never by its ends, so both pieces read the same.
- **(d)** names.rs:55-56 numbers a copy as slot + 1, counting the seed as copy 1, so a Mirror's one copy is "copy 2".

**Item 4.** The promises table now pins its counts for each of its 24 runs, plus a test that the totals are 10,282 states, 8,160 made, 524 by two clicks and 113,652 promises. With the two-click setup taken out, 7 of its 10 tests fail. The three that still pass are the runs that make no state by two clicks. The tree was restored afterwards.

**Proposal, smallest first:**
1. **Free-plane sketch** (3 cells): `OnPlane` gains the sketch's id, and `prepare_plane_projection` calls `unheld_ends` as `project_sketch` does. The face sketch's sentences are said unchanged. Files: face_plane.rs, bindings/sketch.rs, model projection.rs.
2. **A sketch's whole edge that has split** (2 cells): `find_with` reports when it chose the nearer piece, and a new sentence says so ("has split; the line follows the piece nearer where it was, N mm now").
3. **Hole and Patterns** (6 cells, no number moves): `boundary_line` and `DeferredRepeat` collect unheld ends, and `unheld_end_words` gets a door for each. Whether to say these at all is your ruling.
4. **Cannot be said:** the 7 Loft cells and loft-start. A Loft's side faces have no names, so the stored end holds no face to stand on.
5. **Wordings:** (a) and (b) are one repair (answer Split with the pieces). (c) and (d) are vocabulary in pick_words.rs and names.rs.

No kernel type reaches `app`, and nothing under `vendor/` is touched.

**Runs** (four threads):
- The new table: 1 passed.
- refgone: 32 passed, 12:28–12:34.
- `edge_edit::`: 51 passed, 12:35–12:38.
- promises with the pin: 10 passed; without the two clicks: 7 failed.

**Not run:**
- No whole crate, since only tests were touched.
- No demos.
- No window: the row, panel and status words in the table come from the model functions the app calls (patterns.rs:720-748), not read off a bar.

Head is `b4802438` on `refsay1`. The tree is clean and nothing of mine is running.

Files are in /Users/edwardtan/git/solid-new/.worktrees/audit/crates/model/tests/:
- refsay.rs
- refsay/cells.txt

The full inventory and one-page proposal: /private/tmp/claude-501/s/283008210176/scratchpad/refsay1/refsay1-stage1-detail.txt
