# `smalls2`, the rest: the engineer's third hand-back (Opus), 2026-12-12, head `b2dd2bd4`

Word for word, as it reached the architect at about 20:32. The message it answers: the
`smalls2` section of `after-check-messages.md`, sent at 18:18. What followed: decision
N-256, review AS.

---

smalls2, head `b2dd2bd4`. Tree clean, nothing of mine running.

**Merge:** `f5442d91`. Only CHANGELOG.md conflicted. v0.34.3's entry is kept word for word (diffed against main); my piece is under `## v0.34.4`.

**1. B (`4f37711e`):** `BuildError` now carries the lasting name of the edge beside the narrow face. The model words it from the stock's mesh in history.rs (I touched finish_edges.rs). Nothing under vendor/ changed.
- r11: "...5 mm wide beside Extrude 1 edge (Line 2 / top), which this fillet runs on to from the edge picked." Far pick: "beside this edge, Extrude 1 edge (Line 2 / top)".
- Panel: "1 edge picked: Extrude 1 edge (Line 1 / top). Fillet 1 runs on from it round the edges tangent to it: 4 edges in all".
- Limit: the run is counted only while the part fails, because the app has no stock mesh otherwise.
- Cell: `fillet_runs_on::the_edge_..._named`. With the repair out it fails with the unnamed words and no run.

**2. Bar cap (`cc7f17d6`):** three lines, then a cut after the last whole sentence that fits, plus "There is more: select a marked row in the tree to read it". The receipt is always whole.

**3. Table:** the fit is computed in tests from the bar's font, at 1320 and 640 wide. The app sets no smallest window (1×1 is accepted, and the bar is then off the window). Every status a test writes is checked.
- Longest string (637 chars, 5 lines at 1320): "Selected Sketch 4. The edge Extrude 1 edge (Line 4 / Line 5) no longer ends…". I grabbed no frame of it.
- Frames of real cuts: run7/a9-900x700-cap.png and b5-fillet-r11.png in my report folder.

**4. Cells (`bar_fit`):** a forty-letter caption and the seed1 sentence.
- With the repair out, all three cells fail: 4 lines, 2 lines, height 42.

**5.** D.11 is left, with one changelog line.

**Runs** (real/user/sys seconds):
- model, 19 passed: 130/299/3.3
- engine `--lib`, 144 passed: 4.7/14.7/0.9
- app filter, 282 passed: 5181/29511/2147
- bar_fit, 3 passed: 6.7/3.2/0.9
- v0.11: first FAIL, because my padding moved the status node that 12 demos read at 11,789. Repaired; then PASS: 41.8/26.5/5.4

**Found:** the engine's lib tests did not compile from `52fa1ce6` (fixed in `4dfd0f04`), so the earlier "3 passed" was wrong. r6 on the link shows an approximate body, as main's build does.

**Not run:** the other 11 demos that read the status's place, whole crates, volumes.
