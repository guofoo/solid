# `smalls2`, round 5: the engineer's hand-back (Opus), 2026-12-13, 17:03

Saved by the architect from the engineer's message. The round's message is
`smalls2-round5-message.md` (decision N-301).

smalls2 round 5 (N-301) is done. Head is f7f8bcae; the tree is clean and none of my apps or runs are still going. Merge 5864b8dc: my changelog piece sits under v0.34.5, and v0.34.4's entry is exactly as main has it (0 lines removed).

**1. says_failure.** It now leaves out only the failure the receipt said, and keeps the rest of the part's sentence. Both Returns on s9-lostplus4 end "...Undo takes the edit back. Showing Mirror 1", which the cell asserts whole: failure once, Showing once.
- A second cell adds a row after the Fillet: a Mirror 2 gives "Every other feature of Part 1 is built"; a Chamfer 1 gives "Fillet 1 and Chamfer 1 failed. Showing Mirror 1".
- I could not make a row from that part that waits behind the failure, so the waiting count has no cell.
- Rule-out (round 4's says_failure back): both cells fail on the missing words.
- Side effect: Edges refused on a Fillet whose Intersect did not build now ends "...as it was. Nothing of Part 1 is shown". I changed that test's expectation; the changelog says so.

**Changelog.** "...a rename of 300 words shows the first three lines of "Renamed to ..." ending in "…" on the bar, and the name's field holds all of it". The rename item also now says a click on another row leaves only "Selected ..." on the bar. The six "Known, not repaired" items are added.

**Rename ended by a click on another row:** v0.34.4's build says only "Selected Box 2" too, by the tree's press and by a real click. So it is listed, not repaired.

**For the next engineer:**
- `fit_hint` measures `status.text()`, the cut text, not `status_said.0`.
- `refit_status` only refits when the label's width changes, and it uses the rectangle from the layout before.
- `part_hover` keeps `status_said.0` as its base and puts it back through `show_status` with no pieces, so the pieces are lost.

**Runs** (real/user/sys s):
- edge_edit+bar_fit+notices+seed_off: 102 passed, 1 failed (the refusal above, fixed; on its own it now passes) (764/2148/144).
- App whole crate: 1301 passed, 0 failed, 4 already-#[ignore]d (7277/19559/586).
- All 34 demos, which include the 13 that read the status: 34 passed (1083/666/76).

**Not run:** the model and engine crates, the volumes, and new frames.
