# `port1`, the round after review AQ: the engineer's hand-back (Opus), 2026-12-13, head `cdf09fb0`

Word for word, as it reached the architect shortly before 00:24. The brief it answers:
`docs/notes/2026-12-12/port1-round-after-review-aq-brief.md` (decisions N-245, N-248, N-249,
N-251). Its table of the tests made at the sketch's zero and at a literal tolerance:
`port1-zero-class-table.txt`. What followed: decision N-266, review AQ's second read.

---

port1, round after review AQ: done. Head `cdf09fb0` (merge of main `1fc636d0`); makepad 57c69fb07. **The whole suite on the merged head is green**, so there is no failure table to bring.

**A1 (118e6820).** Overlap and "three different corners" are now judged at the sketch's zero.
- Cells: engine `a_paths_corners_are_different_only_beyond_the_sketchs_zero`; model `a_part_whose_sides_lie_on_each_other_within_zero...`.
- With A1 out, both fail ("the shape has no area"; overlap_reason None).
- On the old platform f1c gets the tag's verdict and the corner cell passes. The model cell's stored-pose assertion fails there: the old solver opens f1c solved, so the fallback is never reached.

**A2 (acf637bc).** The fallback at open is the sketch as it was read. With A2 out, the cell's case at offset 1e-10, centre -20 fails (the through-point is lost).

**A3: refused, as you accepted (N-249).**
- With the zero in the crossing test, A3's file opens on the head, and all nine rows of your table give the same verdict on head and tag.
- But neither the head's save of A3 nor its save of f1c opens on the tag ("three different corners").
- The diff is `/private/tmp/claude-501/s/283008210176/scratchpad/port1/a3-crossing.diff`. I did not attempt the family that builds.

**B (ab7df7aa, N-251).**
- Each path holds its relations within its own promise.
- The two answers agree within the sum of the two allowances: 168 differ, the largest 5.59e-9 against 1.72e-8 (a factor of 3.08).
- Opens store equal bits: all 11,545.
- An edit's two settled poses agree within 2·FLOOR·extent, derived from the settle's floor (FLOOR = 1e-15, so 9 machine epsilons times the extent): 10 of 3,440 differ, the largest 4.26e-14 against 1.32e-13. With the bound at an eighth, fully_fixed_edits fails.
- Every edit, opened again, keeps its bits, including 15.000000000000002, 39.99999999999999 and -4.0e-18.
- Which path is stored: production always takes the fast path, unless `SOLID_SKETCH_REFERENCE` is set. Where its exact shortcuts (`try_size`, `cartesian::solve`) decline, the fast path runs the reference path's own general solve, with the same bits. So for one sketch, a shortcut can store at one time and the general solve at another (for example, an edit through `try_size`, then an open). The reopen check covers that case.

**The six radii** store as typed on both paths: 19.25, 15.75, 22.0 and 18.0.

**C (f9d0ad50).** All seven corrections, the records commit's three logic changes, and its 919 rows. `MAIN_12_MINUS` is removed. D and A3 are listed as known, in N-249's terms. In the merge the piece went under main's v0.34.4; v0.34.3's entry is word for word.

**The merge.** It did not compile: arc1's new `Purpose::Probe`. Fixed in cdf09fb0 (it stores nothing).

**Runs** (four threads; real / user / sys in seconds):

| Run | Head | Result | Times |
| --- | --- | --- | --- |
| Engine | 2182a8be | 454 passed | 341 / 586 / 33 |
| Model | before merge | 834 passed, 4 ignored | 4816 / 5424 / 74 |
| App filters | before merge | 333 passed | 117 / 244 / 14 |
| Strict tests | before merge | 40 passed | 28 / 27 / 0 |
| Volumes | before merge | 39 as recorded | 130 / 296 / 2 |
| Round trip | before merge | 1,266 parts | 14 / 10 / 1 |
| Whole suite | merged | 2648 passed, 0 failed, 8 ignored | 12509 / 41073 / 4021 |
| Volumes | merged | 39 as recorded | — |
| Demos | merged | 34 / 34 | — |

arc1's sweep (`tangent_tests::sweep::limits`) passed: no line differs.

**Not run:**
- The full model crate in compare mode.
- A rule-out of the reopen check.
- A2's fallback on the old platform (no file reaches it there).
- The narrow runs again on the merged head (the whole suite covers them).

**The class table** for `zero1` is `/private/tmp/claude-501/s/283008210176/scratchpad/port1/class-table.txt`.
- At the zero: the corners, overlap and lobe-overlap checks (A1), and a line's ends (row 4).
- Literal: the lobe split's crossing (`contact.rs:521`), and the platform's `self_intersects` (`sketch.rs:294`, 636-670) — both A3's.
- Also literal: `clean_loop` at 1e-9 absolute; arc and area cuts at 1e-12 absolute (engine `sketch.rs:143`, 243; platform `circumcenter`); `revolve.rs:132` exact; the model's parallel tests in fillet, ties, intersections, offset and trim.
