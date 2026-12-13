# `refgone2`, round 6 (review AL's fifth read): the engineer's hand-back (Opus), 2026-12-12, head `62905860`

Word for word, as it reached the architect shortly before 20:53. The message it answers: the
architect's of 19:48 (decision N-254). What followed: decision N-257, review AL's sixth read
(Part B and this round together).

---

Round 6 of refgone2 (N-254) is done and committed on top of `8c67a43c`. The head is `62905860`, the tree is clean and nothing of mine is still running. The final runs all passed.

**1. A sentence said twice.** `Document::unheld_words` now groups the records by the sentence itself. Each distinct sentence is said once, and the number of edges goes inside it as a clause:
- "The edge Extrude 1 edge (Line 1 / end) and 1 more edge that reads the same ended at … where they were picked, and that face is gone; each is rounded from end to end, 45 mm now"
- "The edge Box 1 edge (top / front) and 2 more edges that read the same no longer end at the right of Box 1 …; each is rounded …, 45 mm"
- On a sketch: "… and 1 more edge that reads the same ended at …; each edge is 45 mm now"

The counts stay one per edge. The reviewer's `groups`, `groups-c` and `groups-sk` are now cells built from ordinary names, with volumes 78390.568, 78339.170 and 78177.876.

`partial` cannot be built from ordinary names. An edge with an end elsewhere is only found when it is the one edge between its two faces, so the second edge that reads alike has to sit on another row with the same name. That cell therefore renames two rows through the model, as the reviewer did (157078.407).

The guard now runs over 166 app cells (746 texts). In the model it reads 194 `refgone` texts and 1132 Delete texts.

With round 5's whole-record fold put back:
- the two-alike test fails with 14 faults;
- the groups test stops at the app's guard ("The same is true of 1 more edge…");
- the model test has 8 faults.

**2. Stored text.** One model function, `Document::saved_pick`, gives two facts: the visible text, and whether an owner is removed (read from the document). Every caller builds its words from those two. I removed `PickName::saved_words` from the engine and the `is_empty` and suffix tests from the model.

The table has 22 cells (11 stored texts × Fillet/Chamfer, each file written by the test) × 6 places. With the stored text taken as it is, it fails with 120 faults. The "notice" place goes through the model's function on the opened file's pick: no real file can reach a notice with saved text, because such a pick is never found.

**3. Loft.** I took the cell out and left one line in its place citing `loft5.txt`: no document the app can make tells the curve test from the suffix test.

**4.** Both older silences are listed under v0.34.4 with the reviewer's figures. I did not repair either.

**5.** Recounted from runs:
- With the sketch record's edge index removed: 24 faults (8 cells × 3 places). The changelog now says 24.
- Repeated projections: 985 projections with references, 3 records added again from a repeated projection, none different. The comment in `bindings/sketch.rs` now says that.

**Runs on `62905860`:**

| Run | Result | real | user / sys (s) |
|---|---|---|---|
| Engine, whole crate | 459 passed | 5:27 | 571 / 34 |
| App filters | 123 passed (the 3 known caught pattern panics) | 3:48 | 992 / 125 |
| Model: `refgone` 30, `delete_table` 5, `finish_edges` 4, `opens_as_main` 3, `named_files` 4, `sketch_file_roundtrip` 7 | all passed | 19:37 | 1514 / 6 |

**Not run:** the whole app and model crates, the demos, the volumes gate, the window.
