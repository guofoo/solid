# `refgone2`: the engineer's hand-back (Opus 5.5), 2026-12-11 about 21:45

Word for word as the engineer handed it back. Its head is `899ff6dd` (code `97a3513f`,
changelog `3ae30b6e`, two merges of `main` that brought only documents). Review AL
(Codex) read the earlier head `bde1c82d`, with the four items below left out on
purpose; its report is beside this file when its run ends.

---

**Can this be merged: yes**, on the v0.34.2 platform. When port1 lands, the whole runs need doing once more.

Commits on refgone2:
- 97a3513f: the code and the cells.
- 3ae30b6e: the changelog, on its own.
- 899ff6dd: a merge of `main`, which brought only docs and notes. `git diff main -- CHANGELOG.md` removes nothing.

The four items:
1. At 264fca97 the bar said the notice twice on entering Edges. I kept the repair: Edges' receipt sets `receipt_holds.notice`. With it out, `edges_counts_each_kind_of_unheld_end_by_edge` fails.
2. (a) The kept() test now checks the stored name as soon as the answer is taken. With kept() swapped for set(), it fails at that assertion, not on a timeout. (b) A refused answer now ends Edges. With that out, its own cell fails.
3. status1's table has 11 new cells: a Fillet, a Chamfer and a sketch, each kind, after a rename and after selecting the row, and the panel is read after each. One cell is not buildable: a row with both a count and an end. All 11 pass.
   - `short` off: 22 + 22 faults.
   - Notice left out of `counted()`: 88 + 66 faults. The sketch cells were not run under this rule-out.
4. N-180's rule-outs, each fails:
   - A, the clause put back: F1, H1, the notches, the engine test, the second-kind door, two Chamfer cells.
   - B, the second kind's words out: those plus Edges' count, the hole deleted, four cells.
   - C, F2's words out: the failed Fillet's Edges test.
   - Hidden window: G1, the hole deleted and H1 each say the notice once after a rename, after selecting, in the panel and in Edges.

Whole runs on 899ff6dd (no code change since 97a3513f):
- model: 857 passed, 0 failed, including opens_as_main and sketch_file_roundtrip;
- engine: 458 passed;
- app: 1090 passed;
- demos: 34 passed, 0 did not;
- volumes: 39 bodies, all as recorded.

Not run: the 851-part corpus count (my change does not touch the model crate).

Open: nothing.

Every run was on the v0.34.2 platform (makepad 15cf31c3a). Every build was after 15:04.
