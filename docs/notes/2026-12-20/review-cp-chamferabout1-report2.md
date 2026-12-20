# Review CP, second read of chamferabout1 round 3 (`657968e6`) on trial `557916ce`: not clean (the reviewer's hand-back, the only copy), 2026-12-20

Saved by the architect from the reviewer's hand-back (Opus, 01:16 to 01:50), which is its only copy.
The reviewer's folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/second/`.
The brief: `review-cp-chamferabout1-second-read-message.md` (decision N-597).

---

Not clean — the cutter check refuses right Fillets and Chamfers of ordinary size (0.005 and 0.01 mm) on a body that sits far from the origin on all three axes. The bar reads "The 0.01 mm chamfer cutter did not form a valid solid.", which is untrue: `main` shows the right body. The round-3 repair itself holds: item 1 is identical word for word, the take-out goes red, 20 of 20 sampled cells are as before.

The fault is not in round 3. The first read's trial (1987cb48, head 6df5f7f8) refuses the same rows, so it has been there since round 1, and I missed it in my first read because I never placed a part away from the origin. Its cause is a separate check: the cutter-volume check in `crates/engine/src/mesh_engine.rs` around line 808 (`if !v.is_finite() || v <= 0.` on `mesh_volume` of each tool).

Review CP second read of `chamferabout1` round 3 (657968e6), on trial `trial/chamferabout1-main2` = 557916ce against `main` c9d6dfb7. Work is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/second/`. I started at 01:16 and finished at 01:50:55 (times from `date`).

## The finding
- **Case:** a 20 mm box centred at (100000, 100000, 100000), one edge picked at (100000, 100010, 100010).
  - **Hand figures for Chamfer 0.01:** volume 8000 − 20·0.01²/2 = 7999.999; the picked point should sit 0.01·sin45° = 0.0070711 from the surface. For Fillet 0.01 the set-back is s(√2−1) = 0.0041421.
  - **`main`, through the engine:** a closed body, 7999.999000000, pick at 7.0711e-3 (Fillet: 4.1507e-3). The exact kernel says "could not verify this shape", so the triangles are the final answer.
  - **`main`, hidden window:** "about 20 x 20 x 20 mm, about 8000 mm3", "approximate: the exact kernel could not verify this shape".
  - **Trial, hidden window:** "Chamfer 2 (failed)", bar "Selected Chamfer 2. Showing Box 1. The 0.01 mm chamfer cutter did not form a valid solid." Fillet 0.01 reads the same way.
  - **Same at 50,000 on all three axes:** Chamfer 0.005 fails in the window with the cutter sentence.
  - **Saved bytes** are identical across builds (663, 663 and 658 bytes), and the failed row stays in the file.
- **How widespread** (100 boxes: 20 mm at 1,000 / 10,000 / 20,000 / 50,000 / 100,000 on the diagonal and on the x axis, sizes 0.005 to 0.1):
  - Refused on the trial, right on `main`: diagonal 100,000 at 0.005 and 0.01 (both tools); diagonal 50,000 at 0.005 (both tools).
  - Every box on the x axis, and every diagonal box up to 20,000, is identical to `main`.
- **Cause:** a cutter of 0.001 mm³ placed at coordinates of 1e5. My reading is that the signed-volume sum loses the tool's volume to rounding; I did not measure it.
- **Same check at tiny sizes:** it still refuses right rows that `main` shows. In the first read's trial these failed instead with "did not change":
  - box20 at the origin: Chamfer 1e-9, 2e-9 and 1e-8. `main`'s pick distance equals the size exactly here, because the picked edge runs along a single axis.
  - box20 at 50,000 or 100,000: Chamfer and Fillet 1e-7 and 1e-6.
  - 100,000 mm box: Fillet 5e-6, 1e-5 and 5e-5; Chamfer 5e-5.
  - The engineer's table stops at 1e-7 mm on bodies at the origin, so it does not reach these.

## 1. Your finding again (8 documents, hidden windows on both builds)
- Box Chamfer and Fillet at 0.00001 and 0.000001, and the three-section loft Chamfer and Fillet at the same two sizes: 8 of 8 read word for word as on `main`, and the saved bytes match.
  - Box: "about 8000 mm3", "approximate: the exact kernel could not verify this shape".
  - Loft: "about 7300 mm3".
- Picked point, measured on the full-precision triangles:

| Case | Measured | Hand figure |
| --- | --- | --- |
| Box Chamfer 1e-5 | 7.0711e-6 | s·sin45° = 7.0711e-6 |
| Box Chamfer 1e-6 | 7.0711e-7 | 7.0711e-7 |
| Box Fillet 1e-5 | 4.1507e-6 | s(√2−1) = 4.1421e-6 (facets, ratio 1.002) |
| Box Fillet 1e-6 | 4.1507e-7 | 4.1421e-7 |
| Loft Chamfer 1e-5 | 6.5872e-6 | s·sin41.2° (top edge, bend 82.4°) |
| Loft Fillet 1e-5 | 3.3000e-6 | s(1/cos41.2° − 1) = 3.297e-6 |

## 2. Take-out (`50b12de0` reversed in a private copy)
- **Red**, 01:46:52 to 01:50:17, exit 101, 2 passed and 1 failed. The panic line: `thread 'tiny_finishes_build_to_hand_setback_and_unchanged_edges_still_fail' panicked at crates/engine/tests/chamferabout1.rs:714:5: 66 tiny-size faults: prism_60deg_bend Chamfer s=1e-7 [app]: refused right body: The 0.0000001 mm chamfer did not change one of the selected edges.`
- **Restored** (the file is identical to the trial's), 01:50:22 to 01:50:32, exit 0, 3 passed.

## 3. One step to the side
- **(a) Silent band.**
  - Loft Chamfer 1e-10 and 2e-10: the picked point stays on the triangles on `main`, and the trial shows the row as `main` does. The window for 2e-10 is identical.
  - Ball r10 rim Fillet 1e-9: the triangles are identical to the stock, and the row is shown as on `main` (window identical).
  - Box20 Chamfer 1e-10, 2e-10, 5e-10 and 5e-9: right bodies, identical on both builds.
  - Inside the band nothing is worse than `main`, except the sporadic cutter refusals listed under the finding.
- **(b) Large parts.**
  - Changed edges are shown as on `main`: box 2000 at 0.001, 0.01 and 0.05; box 100,000 at 0.001 to 0.05 (window for box 2000 Chamfer 0.01 identical).
  - Unchanged edges are still refused: ball r1000 Fillet 0.001 (triangles identical to stock; window shows "The 0.001 mm fillet did not change one of the selected edges.").
  - Ball r1000 and r100,000 Chamfers and Fillets are refused, but `main` removed only about 2% of the true volume there (for example 0.0073 of 0.314 mm³). So the refusal is right.
  - Bent Sweeps scaled ×100 and ×2500: the unchanged edges are still refused. Two of the four scaled documents gave "no longer at the stored point" on both builds; I scaled their picks badly.
- **(c) Far from the origin.**
  - At 50,000 on the x axis: box Chamfer 0.01 shown as on `main` (window identical). Ball r10 at 50,000, Fillet 0.001 with triangles unchanged on `main`: refused on the trial (window).
  - On the diagonal: the finding above.

## 4. The other side
- **20 bent Sweep cells** sampled by seed from my 1,398 documents (8 unchanged on `main`, 4 barely changed, 8 shown or failing otherwise): 20 of 20 read exactly as on the first trial. The 12 refusals are still refused with "did not change", and the rest are identical.
- **My first-read families rerun on the new trial:** fault 64, boss 30 and side2 96 rows, 0 differences.
- **40-copy Pattern (from N-585):** with Chamfer 1, `main`'s triangles are open (38 open edges) and hold 319943.26 mm³, which is more than the unchamfered stock (40 × 7995.708 = 319828.3). The trial's "could not be closed" is therefore right. With Chamfer 0.5 the body is closed and shown on both builds, pick 0.35355 = 0.5·sin45°.

## 5. Changelog
- "about 8000 mm3" now matches what `main`'s window shows.
- "cylinder of radius 20 mm" is right.
- The parenthesis on the set-back is true of what I saw, though it only implies that an edge that may be unchanged is still shown below that size.
- Not true of the trial: "Solid now shows the part only if the result closes …, stays inside the Boolean volume check, and changes every picked edge. Otherwise the feature fails". A part that is closed, changed and right fails too when the cutter's volume reads as zero, as in the finding. Nothing in the entry or under "Still open" says so.

## Windows and runs
- **Windows:** 34 hidden windows (17 documents on each build). Each ended with the remote `quit`, exit code 0, process confirmed gone (`second/quits.txt`). No `kill` or `timeout` was used, and no `solid` process was left at 01:50:55.
- **Runs** (four threads, one at a time):
  - two release builds, both exit 0;
  - my probe through the engine on both builds and on the first trial;
  - the take-out test, red and then green.
- **Load** 17 to 23 throughout.

## Probes not run
- No whole crate, as the brief allowed.
- No window for the tiny-size cutter refusals or the large balls; those are engine only.
- The engineer's 252-cell table was not sampled cell by cell; it passes inside the green test, and I sampled my own cells instead.
- I did not find the smallest offset, or the smallest edge length, at which the cutter refusal begins.
- I did not measure the cutter's volume to prove the rounding cause, and did not try a check made relative to a local origin.
- The first fault was not replayed in windows again, as the brief said.
