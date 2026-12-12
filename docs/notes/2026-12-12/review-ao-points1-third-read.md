# Review AO of `points1`, third read (Opus 5.5), 2026-12-12, 09:44 to 10:07: no loss of work, no wrong part or number; one finding, a note said again of a chain the act did not commit

The reviewer's final message, word for word, read at 10:08. It read and ran the trial
merge `75d73f7c` (`main` at `9a1367ed`, before `close2` was merged, and `points1` at
`49ecc15d`). Its working notes are `review-ao-points1-third-read-working-notes.md` beside
this file. The rulings are decision N-222; the follow-up to the engineer is
`points1-codex-followup-3.txt`.

---

**Not clean.** The verdict turns on one false statement in the window (Finding C). Nothing I ran shows a loss of work, a wrong part or number, or a step back from `main`. Report: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAO/report-3.md

**Finding C: an earlier chain's note is said again, on an act that committed no chain.**
- Steps (hidden window): legs `30 0`, `20 90`, Escape. Line from (-60,-40), `36.0555 33.69` Return (the note is said, correctly). With Line still on, click (20,20), then press Rib → "Dropped the line because it had no complete segment. The length and angle follow from the join and were not added". Hole and Sweep do the same.
- With Undo between the join and the click, the undone chain's note is said. The cause: `Drawing::join_note` is not cleared when it is said, and sketch_inputs.rs:18 and :51 take it whether or not anything was committed. "Dropped the line…" while the line stays in work is `main`'s own sentence.

**A and B on the window, by Return and by click:**
- **A:** "…The angle follows from the join and was not added". The saved file holds no angle. Length 1 = 35 gives a 1515.544 mm³ volume, equal to the hand figure 35·√75/2·10.
- **B:** "…Closed outline. The length and angle could not be held with the join and were not added". The middle point is held by the first half's sizes. After 35/25 the outline is a quadrilateral, so the hand figure is 425 mm² by shoelace: volume 4250 = 425 × 10.

**Rule-outs:** without A, 40 of 124 cells fail, all at join_tests.rs:119 on the receipt's words. Without B, all six named tests fail, on content and as the engineer said.

**Items 3 and 5–9:**
- **Item 3:** Undo, Extrude, Revolve, Loft, Save, Pattern and Arc keep the chain in work. Dimension, the relations, Pick, Point, Fillet and Copy discard it, as `main` does for any chain, so no note is owed.
- **Item 5:** a refused size beside a kept one is said. Both refused at the origin and at a part corner is said. A refused join leaves the end exactly where typed, with no promise in the cue. In a large sketch, "Will try to join…" holds input, nothing is committed during the hold, and both answers are true.
- **Item 6:** the order is said in each case I ran.
- **Item 7:** the earlier records are unchanged except A's and B's rows.
- **Item 8:** every changelog sentence is true.
- **Item 9:** your reading is right. The tables never commit a typed join, so the note stays empty.

**Runs:** `sketch_tools::`, `sketch_ui::` and `tests::seam`: 199 passed. Model file tests: 3 + 7. My probes all passed.

**Not run:** the app's whole crate, the three table modules, demos, the volume gate, Coincident `36.0655`, the New/Open/tree-click exits, and the large-sketch rows on the window (unit level only).

The worktree is clean at 75d73f7c and no app of mine is left running.
