# `refgone2`, round 5 (a fresh Opus 5.5 engineer), first hand-back, 2026-12-12: Part A committed, Part B diagnosed

The engineer's hand-back, word for word, as it reached the architect at 14:33. Started at
13:50 on `refgone2-round5-brief.md`. Head `835aa928`. What followed: decision N-240 (four
gaps back to the same engineer before 15:30, the first of them a change of behaviour with
no cell: a sketch's records taken from its first projection only).

---

**refgone2 round 5: Part A is committed and Part B's diagnosis is written. Part B's code is not started.** Head is `835aa928` (`main` merged twice; the second merge took in N-238 and N-239). The tree is clean and nothing of mine is running. I stopped at 14:33 by `date`. No window was opened.

**A1** (`part_reference/solve.rs`, `bindings/sketch.rs`): each record of a sketch's line now carries the edge it is found as. The edge is its index in the sketch's one projection list, which holds every source's edges side by side. Another sketch is another owner. A build now keeps a sketch's records from its first projection only, so all of them index one list. Cell: `a_sketchs_lines_found_as_one_edge_say_each_sentence_once_in_every_place` (`app/src/edge_edit/tests/unheld.rs`). It is a table of 1, 2 or 3 lines × ends elsewhere, face gone, both, plus `sk-same`. Each cell checks the row's notice, the panel and the status on selection, word for word, and the volume by hand. Rule-out (`edge: None`): 21 faults, every cell of 2 or 3 lines, in all three places. The first-projection-only rule has no cell of its own.

**A2** (`Document::unheld_words`): exact words, `<sentence>. The same is true of 1 more edge that reads the same`, or `… of 2 more edges that read the same`. Counts stay by edge. Cells:
- `two_edges_that_read_alike_are_said_once_with_how_many_more` (app): the outer pair alike, and a 50 mm and a 40 mm edge each said once. Fillet 79195.284 and Chamfer 79169.585, with Return and reopening.
- `words_alike_of_different_edges_are_said_once_with_how_many_more` (`crates/model/tests/finish_edges.rs`): 1, 2 and 3 alike. The three-alike case uses hand-made records; I could not build three distinct alike edges in one row, because N-151 refuses a middle piece with one gone end.
- Rule-outs: with the fold out, 12 app faults and the model test fails; with the number left off, the same. These are failures on the words; the status guard did not fire, because the cell does not select the row.

**A3** (`finish_edges.rs`, `document.rs`):
- The emptiness of what was saved is now tested before `describe_pick` adds anything.
- An edge saved empty whose words cannot be made now is "the edge saved with no description (owner removed)", in the failure, Edges and Take Away Lost's words.
- Cell: `a_pick_saved_with_no_description_is_said_so_on_open_on_selection_and_in_edges` (old-after with the description emptied, saved, opened).
- Rule-outs: the old order fails on Edges' quote; without the new words the failure reads "Chamfer 1:  (owner removed) is gone."
- Take Away Lost's words for such a pick are not held by a cell.

**A4 (i):** `a_rims_end_made_by_a_row_itself_switched_off_holds_nothing` (`delete_table.rs`), a named cell: the table's lists cannot carry it. With (c) out it asks "…Chamfer 1? Box 1 goes with them".

**A4 (ii):** they differ on an end at a Loft's side, whose curve is still in its section. The old suffix test says "along a curve no longer in its sketch". Cell: `a_face_along_a_curve_still_in_its_sketch_is_never_said_gone_by_its_words`; it fails with `curve-all.diff` applied.

**A5:** the changelog piece is rewritten as the brief asks, and the cells are listed. `row_notes` is now `#[cfg(test)]`, so the build has no warning.

**Part B diagnosis** (written to the report folder as `partB-diagnosis.txt`): the saved pick has no stored ends (`ends=[]`). So both pieces, 9 (15 mm) and 13 (14 mm), pass as `literal`; none of `kept`'s other conditions applies. Alone, nothing is taken, so the pick is "has split". Edges passes the click to `Mesh::stored_edges` as one of the other picks. The click claims its piece by its own ends, so the saved pick is found as the other piece (point 5). The premise of ruling 2 holds. `engine` does not tell the app a lost pick's candidates: `LostAs::Split` carries no list.

**Runs** (four threads; the rule-outs ran in the worktree with nothing else running, each restored with `git checkout`):

| Run | Result | real | user | sys |
|---|---|---|---|---|
| engine, whole crate | 459 passed | 6:48 | 730.68 s | 45.38 s |
| app filters | 119 passed | 3:44 | 766.45 s | 64.35 s |
| model delete_table / refgone / finish_edges | 5 / 30 / 5 passed | 15:46 | 1276.77 s | 4.89 s |

**Not run:** the whole app and model crates, the demos, volumes, the tracked parts' round trip, and the reviewer's own `guardproj`/`guardouter` files (my cells rebuild those cases in code).

Report folder: /private/tmp/claude-501/s/283008210176/scratchpad/refgone3/
