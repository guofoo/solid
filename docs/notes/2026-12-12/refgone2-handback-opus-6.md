# `refgone2`, round 5 (Opus 5.5), second hand-back, 2026-12-12: the four gaps closed; why the saved pick has no ends

The engineer's hand-back, word for word, as it reached the architect at about 15:10.
Resumed at 14:35 on decision N-240. Head `ee72fda7`. What followed: decision N-243
(Part A goes to review AL's fifth read after the release check; Part B is built then).

---

**Stored ends, said first:** this is by design, not a fault of today. When a picked edge is the only edge between its two faces, `Bindings::unique_edge_name` clears its ends, although faces (here Extrude 1's sides) do stand at them. So every pick of a whole edge is saved with no ends, and once a cut splits it, both pieces match it. That is why both `d-edit` pieces are candidates. You may want to rule on it.

**1.** I instrumented the worktree with a log only (and removed it), over `refgone`, the tracked parts' round trip and the app's tables, unheld ones included. A sketch is projected again in one build only as `Place` then `Place`: its support's recipe appears twice in the recipe, as a later row's stock and as a later sketch's support.
- Model: 952 projections, 128 repeats. App: 304 projections, 54 repeats.
- In those repeats no record set differed, nor the edge count or the support's volume.
- Even so, I restored `main`'s rule: records from every projection, kept by owner and name. Nothing can be dropped now; the comment states the counts.
- No cell can fail on records added again: they carry the same edges, and `merged()` joins them. The rule-out (adding every projection's records) passed. The new cell "three lines, both, under a later sketch" says each sentence once.

**2.** Every Edges cell now selects the row under the guard. With the fold out: 14 faults, 2 of them the guard on selection. The A1 cells already selected their sketch.

**3.** Take Away Lost's receipt is now asserted whole. Without the new slot words it fails ("Took away the lost edge, .").

**4.** All pass at four threads:

| Run | Passed | real | user / sys |
|---|---|---|---|
| model: opens_as_main, named_files, sketch_file_roundtrip (round trip included), finish_edges | 3, 4, 7, 5 | 38.6 s | 41.06 / 1.31 |
| app filters, `tests::seam` and `tests::sources` included | 127 | 2:56 | 672.47 / 51.58 |
| engine, on the final rule | 459 | 6:19 | 639.90 / 33.99 |
| model `refgone` | 30 | 8:06 | 675.51 / 2.55 |

`delete_table` was not rerun on the final rule.

Head is `ee72fda7`; the tree is clean and nothing of mine is running.
