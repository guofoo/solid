# `refsay1`, stage 2: the engineer's hand-back (Opus), 2026-12-13, between 20:22 and 20:31 by the clock (decision N-309's "20:30" was not read from the clock)

Saved by the architect from the engineer's message. The stage's message is
`refsay1-stage2-message.md` (decision N-294). Head `8a24ac29`.

---

refsay1 stage 2 is done and committed. Head is `8a24ac29` on `refsay1` (main merged as `d21f8f7b`). The tree is clean and nothing of mine is running.

**The five rulings**
1. **Free-plane sketch: built.** `OnPlane` now carries the sketch's id, and `prepare_plane_projection` collects unheld ends the same way a face sketch does. Cells that now say it: free-plane "longer" and review AL's `driven-0` (Sketch 5, Extrude 5 goes 11700 to 18000).
2. **Whole edge that split: built, for both kinds of sketch.** The edge choice is unchanged; `find_nearest` only reports that step 5 chose among pieces. The sentence: "...has split; the line follows the piece nearer where it was, 55 mm now". I propose the caption **"edge split"** and the door **"Edit Sketch, click its line, press Replace Reference and click the piece it should follow"**. Held by both "split, picked whole" cells and six new app health-table cells (row, panel and bar).
3. **Hole and pattern stay silent: as ruled.** The six cells stay and assert their figures, and the table's head now has a line saying why. A Hole's lost edge now says "is gone." (Hole/gone cell).
4. **Loft: still listed.** The changelog names the four kinds, with figures.
5. **Mirror: built.** It now says "the copy of Mirror 1", including in a Mirror preview's tag. A pattern's numbering is unchanged.

**Each repair taken out (runs 13:03–13:11)**
- Free-plane collection out: 3 refsay lines fail.
- Split report out: 2 lines fail.
- Hole wording out: 1 line fails.
- Mirror wording out: engine `a_surface_names...` and model `lasting_faces` fail.
- Preview fix out: the first final run on `f24381b4`, which lacked it, failed 9 app pattern tests; with the fix all 68 pattern tests pass.

**Window (hidden, a copy of driven-0)**
- Before the edit, Extrude 5 read 65 x 60 x 3, 11700. I dragged Sketch 2's centre to (20, 0) and pressed Finish.
- The row read "Sketch 5 (ends elsewhere)", and the bar and panel gave the sentence and door. Extrude 5 read 100 x 60 x 3, 18000.
- I followed the door to its end. The receipt said "Reference updated to Extrude 1 edge (Line 1 / end)" (it was stored as start / Line 1). Top and bottom edges project onto the same line, so the click took the top one. Afterwards the row was plain, nothing was said, and Extrude 5 stayed at 18000.
- I quit the app with `quit`, and pgrep showed it had gone.

**Recorded lines changed elsewhere**
- Six "copy 2 of Mirror 1" expectations, in refgone, lasting_faces, measurement, the patterns test and two health tables. Reason: ruling 5.
- refgone: the H1 cell, the h1 door test, and 5 link lines in `cells.txt`. Reason: link's Sketch 2 and Sketch 3 are free-plane sketches and now say what Sketch 4 already says; the 5 lines differ only by those added sentences (checked by script).
- The status oracle accepts "edge split".

**Figures:** refsay has 401 figures, identical. refgone volumes are identical. `volumes.txt` is untouched.

**Runs on 8a24ac29 (4 threads)**
| Run | Result | real / user / sys (s) |
|---|---|---|
| model and engine | 1330 passed, 0 failed | 5287 / 6260 / 85 |
| app, whole crate | 1284 passed, 0 failed | 8198 / 19572 / 535 |
| demos | 34 passed, 0 did not | 1046 / 625 / 80 |
| volumes | 39 bodies, all as recorded | 140 / 300 / 3 |

**Not run**
- The no-sentence-twice check over panel and status for the 49 table cells. The model guards each notice, and the app checks panel and status only for the three cells that changed.
- The door for an "edge split" row on the window.

The record is a new `## v0.34.5 (in work, untagged)` section in the changelog; v0.34.4's and v0.34.3's lists now say what v0.34.5 repairs.
