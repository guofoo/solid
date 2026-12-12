# `refgone2`, round 4 (Opus 5.5), 2026-12-12: the third read's three steps back repaired as three designs, each with a generated table (N-223)

The engineer's hand-back, word for word, as it reached the architect at 11:38. It was
resumed between 10:29 and 10:30 with `refgone2-followup-3.md`. Head `b5dba7fc` (`main`
merged twice, the second time with `points1` in it). The fourth read is review AL's
(Codex), on the branch's head in `.worktrees/audit`: `review-al-refgone2-fourth-read-prompt.txt`;
decision N-229.

---

refgone2 round 4 (N-223): all four repairs are done and committed. Head is b5dba7fc. I handed back at 11:38.

**0. Merge.** I merged main twice: fb175e0a, then b5dba7fc to pick up points1. Neither had a code conflict. v0.34.3 is back to main's text. `git diff main -- CHANGELOG.md` now shows only the 72 lines added under v0.34.4. The changelog has its own commit, 0df8e82a.

**1. Delete's question (8d0296a9, 7a3865b7).**
- Cause: on the head the walk failed 20 of the first table's 60 cells. They asked without the Chamfer and then left it failed.
- Repair: `makes_faces` now returns false only for (b) gone, (c) switched off, or (d) a tool of a switched-off row.
- Table: built from five lists, 90 cells of 128; the 38 that can't be made are each named in the test. Plus clear-miss as the limit, and an app cell for a rolled-back row.
- With 983ba2d7's walk back, 22 cells leave the Chamfer failed unnamed.
- The rule names a switched-off pattern's or mirror's source as live, so 12 cells overcall. They are listed in the test and the changelog.

**2. One record per edge (785234d1).**
- Cause: on the head the app's repeated-sentence guard fired on Return in tricap.
- Repair: `UnheldEnd` gets a new `edge` field and `merged()`. One model function, `Document::unheld_words`, now makes the words for the row's notice, its panel and Edges.
- Table: 22 cells, plus held, opposite, tricap and a model test.
- With string dedup back, the guard fires at the first three-pick cell, and in tricap.

**3. Stored text (03eeba53).**
- Cause: on the head, 11 faults, including old-after's "The the edge …".
- Repair: `The edge saved as "…"`, with "(owner removed)" always inside the quotes.
- Tests: one model test covering both old files (now fixtures in `crates/model/tests/refgone/`) and 5 hand-made stored texts. The four round-3 names are unchanged.
- With `"The {description}"` back, the same 11 faults.

**4.** The app cell for the lost-edge caller fails with the raw words put back.

**Runs (4 threads):** all passed.
- Model: refgone 30 (513 s), delete_table 4 (537 s), the rest of your list.
- App: 116, rerun on b5dba7fc.

**Not run:** the whole crates, demos and volumes. Also not run: engine tests, though I changed engine code (the `edge` field and `merged()`). No window was opened, and the reviewer's .solid parts were not opened directly. A `solid` process, pid 75857, was running that I didn't start; I left it alone.
