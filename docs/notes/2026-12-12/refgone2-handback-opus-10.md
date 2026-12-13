# `refgone2`, the hint's length (decision N-263): the engineer's hand-back (Opus), 2026-12-12, head `bf17cb52`

Word for word, as it reached the architect at about 23:41. The message it answers: the
architect's of 23:28 (N-263). What followed: review AL's seventh read.

---

N-263 is repaired; head `bf17cb52`. Nothing of mine is running.

**Cause:** the hint described the selection's last part. In Edges that list is the edge set in its own order, not the order of the clicks, so an edge that is put back gets the length of the edge after it in the set.

**Tag:** your steps differ there: the upper is added and the lower click takes away. Left edge added, lower out and in again: the v0.34.3 hint reads 30 mm (the left edge) for the 15 mm piece.

**Repair:** `Selection::last_part()` takes the last part to arrive, in the order the selection keeps, and `picked_hint` uses it. Changed: `selection.rs`, `parts.rs`, and the access check in `tests/selection_access.rs`, nothing in `refresh.rs` or `status.rs`.

**Cells:** 28 in `split.rs` (55, 35 and 20 mm edges), covering all five outcomes. Each checks the hint's edge and length on the mesh. With the repair out, the 4 put-back cells fail.

**Runs:** app filters, 52 passed (2:39 elapsed; 326 s user, 21 s sys). Window: hints 15/14/15 on your steps, 30/15 on the tag's; now true.
