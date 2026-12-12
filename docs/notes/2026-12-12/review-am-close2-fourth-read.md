# Review AM of `close2`, fourth read, both steps (Opus 5.5), 2026-12-12, 09:12 to 09:44: clean; one step back, in time on the window's thread

The reviewer's final message, word for word, read at 09:45. It read and ran the trial
merge `bc60bf1e` (`main` at `ddfe7e13` and `close2` at `6d67e980`). Its figures are
`review-am-close2-fourth-read-figures.txt` beside this file (its `r5-figures.txt` without
the per-case lines of the grid, the angle cells and the side cases, which are 552 lines
identical to its earlier records). Step 1 of this read on the earlier head `e6ac7fb8` is
`review-am-close2-fourth-read-step1.md`. The merge and the ruling on the cost are
decision N-220.

---

**Clean.** In what I ran I found no loss of work, no wrong part or number, no false sentence, and no step back from `main` in parts or numbers. The one step back is time, below. Times 09:12–09:44; figures in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAM/r5-figures.txt.

**Step 1 (my instrument, private copy):**
- All 216 direct cases are refused, and the truth is "can change" in every one.
- `e6ac7fb8`'s 33 direct and 8 staircase false trades are all refused.
- Identical to `b7aad797`:
  - the reversed layout (72) and the staircase (48);
  - all 540 side-case lines and the 96 tiny rounds;
  - the grid: 0 of 32,764 lines differ;
  - the angle cells: 272 of 272, and 1,360 of 1,912 rectangles.

**The UI thread on Return, head against the v0.34.2 tag binaries** (same act, same file, two or four runs each):

| Case | Head | v0.34.2 |
|---|---|---|
| Arc 32 beside 63 arcs | 1.096 / 1.098 / 1.202 / 1.192 s | 0.681 / 0.729 / 0.733 / 0.913 s |
| Worst case the budget allows on the window's thread: Arc 32 Equal-linked to 8 more arcs, 31 connected points, 62 drags | 3.135 / 3.118 s | 0.732 / 0.795 s |

- A 32-point polyline beside the 63 arcs has 90 curves, so it commits on the worker: UI thread 0.015 s, worker CPU 3.26 s against 0.44 s on the tag.
- The changelog says nothing about time. That is not a false sentence; the ruling is yours.

**Budget, on the hidden window:**
- 32 connected points: the trade is taken and the saved file is byte-identical to the tag's.
- 33 points: "…was not squared", Length 30 kept. The only difference from the tag is that one relation (Length kept, no Vertical); points and outline are identical.
- So a true trade that `main` made is declined, as N-213 and the changelog say.

**Rule-outs:** all nine fail on content.
- Engineer's seven:
  - old loop: 4 tests;
  - pose: 7 tests, plus my 33 + 8;
  - anchors joined: 3;
  - Parallel left out: 1;
  - budget removed: 1;
  - always true: 8;
  - diagnostics back in the probe: the engine test.
- Mine: drag along x only fails 4 tests plus 138 false trades of mine.
- Mine: drag only the chain's own points fails count cells only. My three side cases make false trades under it (circle radius, construction link, Parallel/Equal arm), so no truth cell holds the walk. That is a gap to note, not a wrong answer.

**Walk:** the match over relation kinds has no wildcard. Every case one step to the side is right. A drag the engine refuses (a point near the ±1e8 mm limit) declines, keeps the length and says so; I did not check that the refused drag itself caused the decline.

**Runs:**
- `sketch_tools::`, `sketch_ui::`, `tests::seam`, `tests::sources`: 214 passed.
- Model's two tests: 3 + 7 passed.
- Engine's whole crate: 459 passed in 359 s.
- `demos/v0.34.sh` (its three scripts): PASS.
- Merge: 6798 + 53 + 21 = 6872 tests, nothing dropped.

**Engine:** the inspection path is untouched this round. **Changelog:** all three sentences true.

**Item 9:** AO's list is right. It misses:
- a join to a free point brings that point's mechanism into the component, so more declines;
- the exact count cells will move with any added trial;
- both checks assume the chain's sides are the appended curves in drawing order.

**Not run:** the app's whole crate, the status tables, the volume gate, other demos, a real face sketch (emulated with fixed lines), a shearing Parallel/Equal mechanism.
