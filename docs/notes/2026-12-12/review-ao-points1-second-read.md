# Review AO of `points1`, second read (Opus 5.5), 2026-12-12, 08:41 to 08:56: no loss of work, no wrong part or number; two findings

The reviewer's final message, word for word, read at 08:57. It read and ran the trial
merge `bbc78556` (`main` at `f54e593e` and `points1` at `c5812de4`). Its working notes are
`review-ao-points1-second-read-working-notes.md` beside this file (its section 7 is what
the engineers of `close2` and `arc1` must know when they meet this branch in
`relations.rs`). The rulings are decision N-217; the follow-up to the engineer is
`points1-codex-followup-2.txt`.

---

**Not clean.** I found no loss of work and no wrong part or number. The verdict turns on one false changelog sentence (Finding A). Report: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAO/report-2.md

**Finding A: the dropped size goes unsaid after a click close.** This makes the changelog's "The receipt says which sizes were left out" false.
- Steps: Line, click (-30,-20), `36.0555 33.69` Return (joins the origin), `30 180` Return, click (-30,-20). The receipt is "Outline added: 1 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin". The angle is not stored and not said.
- With the start fixed, both sizes are dropped and neither is said. It is the same at a part corner. The cause is that `commit_outline` adds the note only for `Effect::Path`, and a click close commits `Effect::Add`.

**Finding B: a size the solver refuses refuses the whole side.**
- Steps: legs typed `30 0`, `20 90`. Then from (-60,-40) type half the diagonal, then `18.02775 33.69`, which joins collinear.
- Result: "Refused: the constraints cannot all hold…". Escape repeats the refusal; Backspace then Escape keeps the half. `choose_sizes` stops at the first refused trial. This dates from round 1, not from this repair.

**What passed:**
- **Item 1 (window):** the exact receipt words. The file holds only H, V, 30 and 20. Length 1 = 35 gives 40.311289; Length 2 = 25 gives 43.011626. Extrude is 4375 = 35×25/2×10, measured after both edits rather than at 3500. Undo restores the file except for its id counters; Redo's file is byte-identical.
- **Rule-out:** 18 of 24 and 4 of 8 cells fail, all on content: stored set, receipt words, and the old Fix/Angle guide.
- **The four cases:** I built my own table of 5 holds × 3 targets × Return/click. No size takes no freedom and is stored, and none that takes one is dropped. Every stored size can be edited.
- **"Converted corner":** a Distance dimension to a part corner turns it into a sketch point, which is what a designer would make, so it is covered. An unconverted angle-only corner was probed and is correct.
- **Order:** length is kept before direction. A held axis is dropped and said.
- **Designer's clicked file:** byte-identical to the first read; 3000 mm³.
- **First-read probes:** only the typed-legs rows changed, as intended.
- **Changelog:** sentence 5 is false (A). Nit: a gap of exactly 0.0005 mm joins, so "at most" is right, not "less than".
- **close2/arc1:** both conflict in relations.rs. The merge must thread swing/holds/`Trial.freedom` through `choose_sizes`. Join sizes are decided after close2's trade/holds. arc1's early receipt return would skip the note.

**Runs, all passing:** `sketch_tools::`, `sketch_ui::` and `tests::seam`: 192 passed. File tests: 3 + 7. My probes all passed.

**Not run:** the app's whole crate, demos, the volume gate, the Coincident `36.0655` replay, close2/arc1 builds, and Findings A and B on the window.

The worktree is clean at bbc78556 and none of my processes are left running.
