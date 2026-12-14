# `approx1`, stage 2: the engineer's hand-back (Opus), 2026-12-13, 20:16

Saved by the architect from the engineer's message. Its detail is
`approx1-stage2-detail.txt`. The stage's message is `approx1-stage2-message.md` (decision
N-303). Head `fb9e4389`.

---

approx1, stage 2: done. Head `fb9e4389` on branch `approx1`, worktree reviewA, after `git merge main` (d2363d31). It is one local commit and the tree is clean. Nothing of mine is still running: every window I started was stopped with `quit`, and pgrep confirmed each pid gone.

**The repair.** The line at `app/src/replies.rs:378` now also skips a non-final answer for a body whose recipe is finalized.
- Both doors read one named check, `BuildList::takes_preview(id)` in `app/src/combine.rs`, which is `!finalized.contains(id)`.
- `publish_replacement` uses it in place of `finalized.contains(&id)`. It is the same test, so its behaviour does not change.
- Nothing else in `replies.rs` changed, `refresh_document` is untouched, and nothing under `vendor/` changed.
- The changelog piece is under `## v0.34.5 (in work, untagged)`.

**The two reproduction tests turn.**
- Typing 5.5 now gives the same line as opening the saved file: `current exact 20318.584; failure Some(..5 mm..)`.
- In the stepped test, the failure stands through every display answer after the final one.

**The table.** It now asserts the rule: every cell equals its document's Open cell. The Open cell is checked against `cells.txt`, which stays as the record of the figures, and `DISAGREE` is gone. Each document sends a different set of routes:

| Documents | Routes | Cells |
|---|---|---|
| The link at 5.5 and at 6, the link with a chamfer after Fillet 1, the link inside a Union with a box | all 16 | 64 |
| Bracket fillet at 50, enclosure shell at 20, shaft pattern at 5 (cut to save time) | Open and three others | 12 |
| Eight fillets and chamfers typed 0.5 mm over the width their failure names | Open and typed | 16 |

- **Totals:** 16 routes, 15 documents, 92 cells. The approx1 module ran 30 tests in 303.31 s at four threads.
- **New routes:** Recover, Reload, Delete then Undo, Rebuild from the row's menu, and the two orders typed while answers are held in the gate.
  - The two held orders are made repeatable by waiting until all of a value's display answers are in the gate before the next step.
  - The gate keeps one queue per kind, so "in the order it came" means display answers first, then nested, then histories, one message at a time.
- **The eight width documents:**
  - Twofail fillets 1 and 2 at 2.5, enclosure fillet at 35.5, enclosure chamfer at 13, bracket fillet at 11.2, bracket chamfer at 10.5, flange fillet at 8, cap chamfer 2 at 8.5.
  - At the display worker, each fails with its width sentence and sends no preview, so none is of the class.
  - Shaft chamfer 1 and cap's fillet 1 and chamfer 1 fail without naming a width (for example "could not verify…"), so the rule could not place them and they are not in the table.
- **The link's two steps to the side:** both send a preview of the refused recipe at the worker, so both are in the table by every route.

**Rule-out.** With the line taken out, 8 of the 30 tests fail.
- The failures are both reproduction tests and 10 cells.
- The cells are the link at 5.5 and at 6, each by typed from near, Undo back, Redo, and both held orders.
- Each of those cells read "approximate, about 19000 mm3", with no failure.
- With the line in, nothing fails.
- The chamfered link and the link in a Union agree with Open by every route even with the line out. So the nested door showed no disagreeing cell, and there is no second repair. I did not observe whether the nested worker sends a preview after its final answer.

**Hidden window, repair in.** The bar's words match on both routes after their first word:
- Typed: "Radius 5.5 mm. Fillet 1 failed. The face of Extrude 1 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm. Showing Mirror 1"
- Saved: "Saved <path>. Fillet 1 failed. …needs 5.5 mm. Showing Mirror 1", and the file holds `"radius": 5.5`.
- Opened: "Opened s2c-link-5.5.solid. Fillet 1 failed. …needs 5.5 mm. Showing Mirror 1"
- Opened, then Fillet 1 selected: "Selected Fillet 1. …needs 5.5 mm. Type a smaller radius"
- The row reads "Fillet 1 (failed)" and the panel reads "94 x 10 x 24 mm, volume 20318.584 mm3" on both routes. The run at 6 gives the same with 6.

Two transient states before rest, neither a disagreement:
- For about a second after the failure, before the repair preview arrives, the panel shows only the words and no size line.
- "Showing Mirror 1" is likewise added to the bar when the repair preview arrives.

**Runs**, each at four threads:

| Run | Result |
|---|---|
| App crate without the status modules | 1237 + 7 passed, 0 failed |
| The three status modules | 72 passed, 6346.10 s; none leaned on a late preview |
| Model's whole test crate | 871 passed, 0 failed |
| Demos | 34 passed, 0 did not |

**Not run or not covered:** the volume table, and these routes: Import STEP, Recent, Edit Edges, dragging a value in the view, and sketches, holes, patterns or mirrors as the refused feature. The width probes ran at the display worker only and are not committed; they are kept in my scratch folder.
