# Review AM, third read of `close2` at `b7aad797` (reviewer on Opus 5.5)

Handed back about 05:27 on 2026-12-12. The reviewer could not write its own report file
(its tool refused the write); its figures are in `review-am-close2-r3-figures.txt` beside
this file, and its last message, whole, is below.

---

**close2 at b7aad797: not clean, on one finding of cost.** On the four correctness tests the read is clean: no work lost, no wrong part or number, nothing said that is false, no true older answer changed. The finding is the one step 5 names: a close that takes seconds on the window's thread. I could not write report-r3.md: the tool refused it ("Subagents should return findings as text"). The figures are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAM/r3-figures.txt.

**Finding 1: a close blocks the window's thread for 33 s.**
- Steps: hidden window, open a Front sketch holding 63 free arcs (reviewAM/w/r3files/arcs63.solid). Press Edit Sketch, then Line. Click a point on an arc, type `30 0`, `40 90`, `30 180`, press Return.
- The receipt is true ("Line 3 … follows from the close"). But the UI thread's CPU goes from 0.158 s to 33.000 s, the clock reads 05:14:35 then 05:15:08, and the last frame is 33.6 s old. e2c44c40 with the same steps: 1.0 s.
- Cause: `length_follows` drags every free point of the whole sketch, four solves each, whenever the chain is tied and the freedom is not 0. Sketches under 64 curves are committed on the window's thread (`dimension_edit::large`).
- With `length_follows` forced to answer true, my grid's counts do not change: only exact contacts depend on the probe.

**Cost (thread CPU of the commit, harness, before on dee04d8d and after on b7aad797):**

| The sketch also holds | dee04d8d | b7aad797 | Solves | Where it runs |
|---|---|---|---|---|
| 63 free arcs | 0.287 s | 34.682 s | 756 | window's thread |
| 21 free arcs | 0.014 s | 0.577 s | 252 | window's thread |
| 63 free lines | 0.008 s | 0.432 s | 504 | window's thread |
| 100 free lines | 0.020 s | 1.628 s | 800 | sketch worker, input held |

An untied chain costs at most 0.037 s, since only the chain's own points are probed.

**Confirmed:**
- **Your finding:** `30 179.9999` by Return and by click, then Length 1 → 32, saves files byte-identical to e2c44c40's. All 272 cells match 89f453d0 at the close and stay rectangles after the edit.
- **Grid:** 32,764 closes, 0 moved unsaid. 3,960 trades; my own finite-change check finds none false. All 1,016 cues have "was not squared" in their receipts.
- **Alt contacts:** AK-3 by Return and click and rows 406/409 are not traded, every length kept, freedom 3, files as in the second read to the digit. The twelve Swing expectations are unchanged, and all twenty window scripts save byte-identical files to e2c44c40's.
- **Rule-outs:** old clause back fails 2,112 angle cells and the free-height test. `length_follows` always true fails the free-neighbour and exact-contact tests.
- **One step to the side:** 540 cases (four axes, both sides, 0.01 mm and 10 m, slanted ties, other outlines, a long lever, hair-off angles on side 2). b7aad797 makes 0 false trades and refuses 0 true ones; e2c44c40 makes 166 false trades.
- **Failing solve:** 96 true trades beside tiny free rounds were all taken; none refused (not proven impossible).
- **Changelog:** every sentence of the close piece is true of b7aad797.

**Runs (four threads):** `sketch_tools::` 181 passed, 147 s. Volume gate: 39 bodies, all as recorded, 05:22–05:26. Grid: 13.5 s.

**Not run:** a sketch on a part's face; a Parallel/Equal shear. The whole crate and the demos were skipped, as the brief said.

**Housekeeping:** reviewAK's and reviewZ's window tools were emptied at 00:01, not by me, so I drove the window with my own driver and rebuilt the twenty scripts from their logs. One app of mine ended when I stopped my own task rather than by the remote's quit. One stray copy I wrote to /tmp/x was removed at once. Worktree clean; no app of mine running.
