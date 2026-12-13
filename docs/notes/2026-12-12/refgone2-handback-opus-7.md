# `refgone2`, round 5, Part B (the split edge): the engineer's hand-back (Opus), 2026-12-12, head `8c67a43c`

Word for word, as it reached the architect at about 19:08. The message it answers:
`after-check-messages.md` (its first section), sent at 18:18. What followed: decision N-252.

---

**refgone2 Part B is built and committed on top of `ee72fda7` (head `8c67a43c`, tree clean, nothing of mine running).** Nothing at or before `ee72fda7` was rewritten; `main` merged as `bdf2eb80`, v0.34.3's entry kept word for word.

**The condition** (`edge_match::find`, the "taken" filter): `cx.others.iter().filter(|o| !name.ends.is_empty() && ***o != *name)`. Its comment says why: a name saved without ends was the whole of what its two faces shared, so another pick on those faces was made after the split, on a piece of it.

**Step 2, run with the condition only:**
- `refgone`: 30 passed, so the 104-line table is unchanged.
- `every_tracked_part_round_trips`: passed.
- Volumes script: 39 bodies compared, all as recorded. It ran after the pieces code was added; nothing on the build path changed by then except a refactor of `find`.
- Count over 1,268 tracked files: 1,638 picks without ends in rows of two or more picks, **0** beside another pick on the same two faces.

**The table:** 100 cells (`app/src/edge_edit/tests/split.rs`), beside a "click elsewhere" cell and a "pick without ends beside a piece" cell. `LostAs::Split(Vec<u32>)` now carries the pieces.
- Rule 3 out: 470 faults; the pick stays lost beside the piece ("2 edges, 1 lost").
- Rule 1 out: the 100 cells still pass, because rule 3 takes the lost pick out before anything is matched. Only the "beside" cell fails: the row builds both pieces (77624.488 mm³) where it should have split.

**The window, on the reviewer's saved split state of `d-edit` (hidden):**

| State | Volume (mm³) |
|---|---|
| Row failed | 36161.814 |
| Lower piece alone, after Return | 36132.843 |
| Both pieces | 36105.889 |

Undo brought back 36161.814 and Redo the result. The click read "It takes the place of the edge that had split in Fillet 1. Fillet 1: 1 edge."

**Runs (four threads):**

| Run | Passed | real | user / sys (s) |
|---|---|---|---|
| engine whole crate | 459 | 7:10 | 729.33 / 46.47 |
| `delete_table` + `refgone` | 5 + 30 | 19:53 | 1570.22 / 6.67 |
| app `edge_edit::` | 37 | 3:33 | 304.22 / 53.62 |

The engine's own unit test of N-135 point 5 on a name without ends now expects "has split", as N-243 rules.

**Not run:** whole app/model crates, demos, Chamfer in the window.
