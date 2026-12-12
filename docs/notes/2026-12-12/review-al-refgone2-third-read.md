# Review AL of `refgone2`, third read (Codex, `gpt-6.3-astra`), 2026-12-12, 09:10 to 10:26: not clean; three steps back from `main`, no loss of work, no wrong part or number

The reviewer's final message, word for word, as its run ended at 10:26. It read and ran
`983ba2d7` (`main` at `f54e593e` and the engineer's third round). Its full report is
`review-al-refgone2-third-read-report.md` beside this file; its parts and probes are
under `read3/` in the reviewer's folder. Nothing of this round is merged: `main` keeps the
second read's state, with the three findings listed as left in v0.34.3's entry. The
rulings are decision N-223.

---

**Not clean at `983ba2d7`.**

**Loss of work or wrong part or number:** none found.  
**Steps back from `f54e593e`:** findings 1–3.

1. **Delete misses a dependent Chamfer.** In `stock.solid`, with Cut 3 suppressed, delete Cut 1. The question omits Chamfer 1, which then fails at 25080.096 mm³.  
   `read_stock` and `stockui.py` reproduce it. The suppressed parent still passes its stock through.

2. **Edges repeats both sentences.** In `trikind.solid`, open Fillet 1 → Edges. Three picks find one edge. Each warning appears twice.  
   `read_triples` also reproduces this with reversed picks and Chamfer in `trireverse.solid`.

3. **An older file says “The the edge between…”** Open Chamfer 1 → Edges in `old-after.solid`, written by the actual version-13 model after removing Hole 1.  
   `read_legacy_subject` passes on the previous code and fails here.

4. **Test gap.** Revert only the app’s lost-edge caller. All 100 selected app tests pass.  
   `raw-probe.sh` catches the missing sentence opening on `prefix-lost.solid`.

**Rollback behaved correctly.** Both answers show 25132.741 while rolled back and 25080.096 after rolling forward. Only the answer retaining Chamfer 1 reports its failure.

**Rule-outs:** the rim, two-pick, sentence-subject and sixth-volume tests failed on content with 6, 8, 6 and 2 faults respectively.

184 model tests, 115 app tests, 39 volumes and 1,266 tracked parts checked. All 36 save sequences matched. All 138 windows closed. Worktree clean.

Whole crates, demos and unrequested status tables were not run.

[Full report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-3.md)
