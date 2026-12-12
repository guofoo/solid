# `refgone2`, round 3 (Opus 5.5), 2026-12-12: the four findings of review AL's second read repaired; narrow runs only

The engineer's final message, word for word, read at 09:08. It was resumed at 08:39 with
decision N-214's four rulings and told to stop before its whole runs. Head `983ba2d7`
(`ff946ad1` the code and cells, `983ba2d7` the changelog), on `main` at `f54e593e`. The
third read is review AL's (Codex): `review-al-refgone2-third-read-prompt.txt`; decision
N-218.

---

refgone2, round 3 (N-214): all four findings reproduced on f54e593e and are repaired. I stopped before any whole run, as you asked. The head is 983ba2d7: code and cells in ff946ad1, the changelog in its own commit 983ba2d7.

1. **Delete names a Chamfer "only" would leave whole.** On the head, with Cut 1 deleted alone or switched off, Delete on Cut 2 asks "Delete Cut 2 and what is built on it: Chamfer 1?…", and Delete 3 gives 25132.741. The plan's rim test only asked whether the maker rows were among the rows of this deletion. Repair: a maker that makes no face of the build (missing from the document, switched off, or under a switched-off row that passes only its stock) counts as gone. Rollback is not in the document, so the plan does not read it. Cell `a_rim_whose_other_divider_no_longer_makes_a_face_is_whole_after_the_answer`: it asks "Delete Cut 2 together with Box 2?", and the Chamfer is rebuilt at 25070.957 against the hand figure. With the repair out it fails: 6 faults.
2. **Edges drops one of two kinds.** It kept the first pick's notice per edge, so it counted "1 edge, 1 whose end face is gone" or "1 ending elsewhere" depending on order, and left one sentence out. Repair: every pick's unheld end is kept with its edge; the count is by edge, by the row's precedence. Cell `an_edge_found_from_two_picks_carries_both_kinds_of_end_in_either_order`: Fillet and Chamfer, both orders, Edges' words equal to the row's notice, volumes by hand. With the repair out it fails: 8 faults.
3. **A row named "the edge".** The sentence's start was decided by stripping "edge at " or "the edge " from the description. Repair: `edge_subject` decides from the pick name's faces, or from a point when there is no name. Edges' lost sentence now uses `FinishEdges::lost_words`. Cell `a_row_named_the_edge_is_said_as_written_in_the_notice_and_in_edges`: "the edge", "The edge", "the edge beam", "edge at home", each whole sentence, in the notice and in Edges. With the repair out it fails: 6 faults.
4. **The sixth rim cell** now asserts 25015.016 (12.4344005 bevel by Simpson). With 1000 mm³ added it fails: 2 faults.

**Narrow runs** (four threads):
- model refgone 28, delete_table 3, silent_ends 4: all pass.
- app (edge_edit, patterns, seam, notices): 105 pass.

**Not run:**
- the whole model and app crates, the status tables beyond notices (including the unheld-end health cells), the 34 demos and the volumes;
- no window check;
- the through-Hole rim, which stays listed as a limit.
