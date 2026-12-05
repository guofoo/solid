# trim2: the hand-back

By a Claude engineer (Opus), 23:26 on 2026-12-04 to 00:29 on 2026-12-05. The brief is
`../2026-12-04/trim2-brief.md`. The architect's record of the engineer's message.

**Can this be merged: Yes.** The lever, slot, belt and 127-cell table pass, and each fault put back fails them. The model suite was only partly run (below).

- **Commit:** `84127167` on `trim2` (main merged at `70253d33`).
- **What a meeting is now:** a crossing; a touch (`Span::intersections` no longer drops a single touch); another curve's end on the curve; two ends at one place. A Tangent, point-on or coincident relation also counts (`Sketch::meetings`, `trim.rs`). An end cut short is tied where it was cut, in `trim`/`replace_pieces`: it is the cutter's end, or a split point of the cutter, or a point on a whole circle.
- **Solver** (`engine/src/sketch/solver.rs`): a Tangent with a point tied to both curves now uses `TangentAt`, or that point on the line of centres. Without it, 26 table cells reported redundant relations.
- **Table:** 127 cells, 0 fail. With "a touch is not a meeting" put back, 50 cells fail (every Touch cell), plus slot, belt and one sketch_more test. The lever still trims because its line ends lie on the circles. With "drops relations" put back, 72 cells fail on the diameter. Slot and belt areas go wrong after the size change (1580.75 vs 857.64; 8532.53 vs 3460.13). The lever fails, and so does the new touch-point-cut-away test.
- **Areas against the closed form, before / after:** lever 2514.4163 / 3474.9824 (Ø36, 100 apart), volume 34749.824; slot 593.097 / 857.640; belt 2442.563 / 3460.133. On the hidden window, on the designer's file: 2514.416, 2917.227, 3474.982, then 34749.824 mm3.
- **Lever receipt:** "Trimmed Circle 1 between Line 3 and Line 2. Removed Point on: Point 6, Circle 1 (Point 6 is now an end of the piece it lay on, which holds it there); Point on: Point 8, Circle 1 (...)". Circle 2 reads the same with Points 7 and 9.
- **Tests and demos run:** 22 sketch test files, engine tests, app trim and sketch tests, the comparison on 5 files, the 4 demos that trim (4 of 4 pass), and `--no-run` built every target. The rest of the model suite (delete_table among them) was not run.
- **File format:** unchanged.
- **Left:** crossed neighbours are still split, and pieces lose their line ties if the kept piece goes later; both are in the changelog.

## The architect's reading

The engineer changed the sketch's solver (a Tangent whose point is tied to both curves),
which the brief allowed with the whole solver comparison; it ran the comparison on five
files. The reviewer runs all of it, and compares every saved sketch's solution on
`main` and on the branch.
