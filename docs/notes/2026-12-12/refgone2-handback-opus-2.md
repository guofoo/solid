# `refgone2`: the engineer's second hand-back (Opus 5.5), 2026-12-12, read at 06:39

Word for word as the engineer handed it back, after review AL's findings (N-192,
`docs/notes/2026-12-11/refgone2-followup-1.md`), two merges of `main` and the status
table's cell (N-201). Its head is `e679051c`. The second read goes to review AL's Codex
session (`review-al-refgone2-second-read-prompt.txt` beside this file).

What this hand-back does not say, and the reviewer is asked to show: the failure of each
of the three repairs' cells with the repair taken out (the commit `2d81c3e3` names the
cells; the engineer's runs of them are not in this text).

---

**Can this be merged: yes, after its second read.** The branch head is e679051c.

**Commits since round 2's 2d81c3e3 and 28654040**
- 503b950f: merge of main at 14d94b98 (smalls1).
- 2797011e: merge of main at 9c941d14 (documents only).
- fb4ed822: rename for the seam guard.
- 84661d0c: oracle change (N-201).
- e679051c: changelog sentence, its own commit.

**The three conflicts**
- **CHANGELOG.md:** main had smalls1's piece under v0.34.3 and mine had refgone2's. I kept both under v0.34.3, mine first, then smalls1's, each one piece. Checked by script: no line of main is missing, and v0.34.2 is main's to the byte.
- **health_table.rs:** mine had the UNHELD_FILLETS, UNHELD_CHAMFERS and UNHELD_SKETCHES tables; main had `count_in`. Both kept. The four `not:` guards in my selected-row cells now look for the new first words ("Fillet 1: The edge", "Chamfer 1: The edge", "Sketch 4: The edge"), so they still catch a notice said twice.
- **part_reference.rs:** mine sent `boundary_line` through the edge rule (`edge_match::find`); main gave lost picks a kind (N-166). I kept my rule with main's kinds: gone and changed ends are `stale_pick`, a split is `split_pick`. The edge rule's split in bindings.rs is now `split_pick` too, as smalls1 made the other "has split". Those kinds behave as `General` everywhere today.
- **Also, from the ten auto-merged files:** I read all ten. smalls1's three named cells in notices.rs had no `panel` field, so they did not compile. Each now has `panel: &[]`.

**Found after the merge**
- **`tests::seam` failed on my round-2 method `edge_of`** in app/src/edge_edit.rs, because the guard keeps `.edge_of` for the drawing's membership query. Renamed to `shown_edge` in fb4ed822. Round 2's narrow runs had not run `tests::seam`.
- **The status-table cell you ruled on (N-201)**, in 84661d0c. It touches only app/src/refresh/tests/health_table/notices.rs, so the demos and volumes below stand.
  - The oracle finds an unheld-end row by its tree caption ("ends elsewhere" / "end face gone").
  - It takes the words from the row's panel (`combination_notice`, the source of selection/panel.rs's note) and checks they begin "The edge " and end with the step offered to keep the edge: Return in Edges for a Fillet or Chamfer, Replace Reference for a sketch.
  - Honest limit: the panel's words and the status's are both built by `State::counted` in patterns.rs. The full words are asserted as literals in the named cells.
  - The unheld rows join the one existing loop. Every assertion is kept.
- **The two cells:**
  - `an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order`: the bracket with Extrude 1 reversed. Union 1, Mirror 1 and Sketch 4 are said, then "1 more row has a notice".
  - `an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order`: G1 with two unions apart. Cut 1, Fillet 1 and Union 1 are said, Union 2 is counted.
- **Rule-out (a):** with health.rs made to leave unheld ends out of the count, both cells fail at notices.rs:87, "unexpected notice for Fillet 1 (ends elsewhere)" and "unexpected notice for Union 2".
- **Rule-out (b):** on 2797011e, before the oracle change, the meanings cell failed at notices.rs:68: "2 notices: … 1 more row has a notice", left 1, right 0.

**Whole runs**
- On 2797011e, unlimited (started before N-195):
  - model: 861 passed, 0 failed, 4 ignored; 7536 s.
  - engine: 458 passed; 502 s.
  - app main binary: 1106 passed, 2 failed (the seam guard and the meanings cell, both repaired above); 5660 s wall, 47,930 s CPU (user+sys).
- On 84661d0c, under the four-thread limit:
  - app main binary: 1110 passed, 0 failed, 2 ignored; 9015 s wall, 42,775 s CPU.
  - app integration tests: 7 passed, 2 ignored; 37 s.
  - demos: 34 passed, 0 did not; 1154 s.
  - volumes: 39 bodies, all as recorded; 137 s.
- The machine's load was 40 to 80 throughout. All runs were on the v0.34.2 platform, built after 15:04.

**Not run**
- Model and engine were not rerun on 84661d0c. Nothing under crates/ changed after 2797011e.
- The sketch cells of health_table under the round-1 counted() rule-out.
- The 1,266-part corpus count (review AL's figure is cited).

**Open:** the warning that `row_notes` is never used was there before the merge.

---

Checked by the architect between 06:39 and 06:42 by the clock (`git diff --stat 2797011e e679051c`): after the last
merge of `main` the branch changes `CHANGELOG.md`, `app/src/edge_edit.rs` (6 lines) and
`app/src/refresh/tests/health_table/notices.rs` only, so the model's and the engine's
whole runs on `2797011e` stand for the head. A trial merge of `e679051c` into `main` at
`79081c48` has no conflict (`git merge-tree`).
