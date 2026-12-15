# loftnames1, round 4: the hand-back (Opus engineer, 2026-12-14, 17:37 to 21:12)

The engineer's last message, as received. Branch `loftnames1`, head `7937a914`, in
`.worktrees/reviewB` (the old platform's copy; the branch does not hold the port).

loftnames1 round 4 is done: a grid pattern's copies are now called by row and column. Head is 7937a914; every run below passed.

**Commits:** abe4a25b merge of main (merged clean); bc64ddfe the repair, its tests and the table; 7937a914 changelog.

**As built:**
- `RepeatName` gains `grid`, set for `PatternKind::LinearGrid`, built in `Document::repeat_name` and in `NodeTag.grid` (read in `exact.rs`).
- `copy_label` now says "the copy in row 2, column 2 of Linear Pattern 1". One direction, circular and Mirror keep their words.
- The stride lives only in engine `lib.rs`: `GRID_STRIDE`, read by `grid_slot` (which `Repeat::slot` uses) and `grid_place` (which the panel's `copy_words` in `app/src/patterns.rs` now uses).
- The stored slot and every name are unchanged. `PartDetails::origin_words` now takes the `RepeatName`, so the hover line ("Flat face of …") also says the row and column.

**Table** (`crates/model/tests/gridwords.rs`):
- 555 cells: 8 kinds of repeat × all 37 copies × 5 picks × 3 readings (selection, Properties, stored text after reopen).
- Each is checked against words typed from where the copy stands. Review BE's `grid_words` test is in as written; 0 faults.
- **Put-back:** with the ordinal restored, 285 of 555 cells fail (every grid copy but the original), including the reviewer's test on "copy 201"/"copy 202". Non-grid cells pass.

**Tag's file:** I made one with the v0.34.4 binary, a Hole on the cap of the row 2, column 2 copy; it stores "copy 202".
- Opened on my build, it says only "Opened part.solid", and selecting Hole 1 shows no face words.
- A Save writes "copy 202" again unchanged. This is listed in the changelog's limits.

**Recorded lines changed:** none. No test held a grid ordinal. `finish.rs` gains five new grid cases.

**Hidden windows** (release, each quit and seen gone): side, cap and edge picks all say "row 2, column 2". The saved Chamfer reopens as "1 edge picked: Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2)".

**Runs on 7937a914** (all exit 0):

| Run | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|
| Engine crate | 463 | 0 | 0 | 340 |
| Model crate | 902 | 0 | 4 | 4465 |
| App source guards | 34 | 0 | 0 | 112 |
| App crate | 1355 | 0 | 4 | 6498 |
| `volumes.sh` | 39, all as recorded | | | 133 |
| `demos.sh`, whole | 34 | 0 | | 913 |

The model run includes gridwords 2, loftcopies 3, loftsides 4, loftnames 4, refsay 1, refgone 32, finish_ties 6, and sketch_file_roundtrip 7 (with `every_tracked_part_round_trips`).

**Not run:** the facade crate (`vendor/` did not move) and the ignored tests.

The tree is clean and nothing of mine is running. One other `solid` process (pid 53890, `samples/plate.solid`, started 10:42) is not mine and was left alone.
