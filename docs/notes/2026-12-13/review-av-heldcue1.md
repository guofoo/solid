# Review AV, read of `heldcue1` at `74adcff5` (Opus): clean by N-101, 2026-12-13

The reviewer's hand-back, word for word, as it reached the architect at 07:50 (the read ran
from 07:44). The message it answers: `review-av-heldcue1-message.md`. What followed:
`heldcue1` merged into `main` as `d7832fc1` for v0.34.4 (decision N-288).

---

**Clean by N-101.** No work is lost, no part or number is wrong, and no test is red. I found nothing worse to list; there are two remarks at the end.

**Items**
1. **The finding, on the window against the tag.** I pressed Save with a Path in progress, then F, plain and with Shift, on arcs63-row-pt and comp32-row-pt. All four runs end "Path added: 1 horizontal, 1 vertical, 1 coincident. Saved <file>. Path: click the corners… The point goes on Point 179, at (248, 114); hold Alt to place it free". The tag ends "Saved <file>. Path added…". All saved files are identical to the tag's. The Fit button behind Save gives the same as F.
2. **Fault put back.** With `90b9bbbc` reversed, `held_exits::` ran 21 passed and 2 failed. The table reported "70 cells, 30 failed", and the Save, F, W text cell failed. Restored.
3. **One step to the side.**
   - (a) Pointer moved while held: "…Saved <file>. Fit to view" stays. A second move to an empty spot also leaves it, because nothing is under the pointer there.
   - (b) Pointer off the drawing, over the tree or the toolbar: "Fit to view" stays after the receipt.
   - (c) F then W behind Save: receipt, then the cue, then "Finish the sketch first". F then a row press: receipt, "Fit to view", "Sketch 1: 64 paths, no closed outline. Selected Sketch 2". Every answer is there, in order.
   - (d) Escape then the Top button: "Kept as an open path… Top view", as on the tag.
4. **Everyday hover, nothing held.** I ran 13 moves in a live Line and a live Path: onto a point, onto a curve, off it, and near each again. The head's words match the tag's at every step. Reading the code: with `view_answer` `None`, `cue_status` falls through to `self.status`, which is the old call. `hover_sketch` and `show_on_curve` only pass the value on.
5. **Toolbar list.** `git diff -w --color-moved` shows no entry changed or reordered. The Fit, Top and Save presses worked on the window.
6. **Changelog.** v0.34.5 is new and matches what I saw. v0.34.4, including its "Still open" item, is untouched.
7. **The engineer's counts.** `whole.txt` shows 1,179 + 2 + 5 = 1,186 passed, 4 ignored, 72 filtered, real 2085.92 s. It does not name the head, but it started at 07:03, after the head was committed at 06:55. The demos log shows v0.34 and v0.33 passed. Modules: 319 passed.

**Remarks, not faults**
- Behind a held Save, the F's own "Fit to view" is replaced by the cue, as the repair intends.
- The table's moved case replaces the whole bar with the cue. On the window, a move during the hold kept the receipt.

**Runs**
- Build: 9.11 s.
- Window: 15 head/tag pairs, all exit 0, plus one head-only run.
- `held_exits::views`: 2 passed (34.81 / 66.12 / 2.54 s).
- Rule-out: 21 passed, 2 failed (144.89 / 253.84 / 18.11 s).

**Not run:** demos; the touched modules; the whole crate; the status tables; volumes; the other five acts with a view button on the window (only Save and Escape); Shift on comp32 with the Fit button.

**Worktree:** clean, detached at 74adcff5. Nothing of mine is running.
