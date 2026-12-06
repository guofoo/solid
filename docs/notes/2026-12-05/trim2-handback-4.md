# trim2, fourth round: the fresh engineer's hand-back (Claude, 12:16 to 15:18)

Received 15:18. Head `2511f9cd`, worktree `.worktrees/fixhist`, clean. The brief: `trim2-round4-brief.md`.

## The hand-back, as sent

Can this be merged: Yes. Each ruling is now true because of how the code is built, not because a check watches for it. Each is held by a generated table that fails when its repair is taken out. Every run passed on the final head, 2511f9cd. Two caveats follow under rulings 1 and 5.

**Commits after 64ba9e22:** adb3fb6b (merge), 07655469 engine, dc6b70d9 model, b77355b8 app, e9a1ae64 changelog, 9e8737b1 lever figures, e0233ca7 weld expectations, 2511f9cd (merge main, brings in kernel2).

**Ruling 1.**
- Equations: the direction (line–round: the line is perpendicular to the radius at p; round–round: the second centre lies on the line from the first centre through p). Then PointOnLine or PointOnCircle(p, k) for each curve k, unless p is k's own end, or a PointOn, ArcContact, FilletCorner or earlier TangentAt already names (p, k), by ids.
- Engine table: 30 cells, all regular, with full rank. 26/30 fail with the own point-on equations taken out.
- Deleted: holds.rs, the conversion to plain Tangent and the reader's repair pass. Trim and the Tangent command write only the TangentAt.
- Model table: 447 cells, 420 saved true, 27 refused with the old bytes. 68 fail with the own equations out.
- Caveat: the reference edge is held only by replace-2 and replace-8 (both refused, old bytes), not as a column. The table has Midpoint as its sixth hold. zero-input and joint-input are cells and hold.

**Ruling 2.**
- Between the pieces of one cut: line pieces get a Point on onto the kept piece (or the same Horizontal/Vertical plus one Point on); round pieces get the shared centre plus Equal or a shared end; a Diameter stays.
- Deleted: heir(), the same-line test, the transfer, hand_on.
- Invariant over all 611 trims in trim_meetings. With an heir put back, 6 tests fail, including 34/44 neighbour cells and angle-triangle.
- A designer loses any dimension or relation of a curve that goes whole: it is not moved to a sibling or collinear line, and the receipt names it.

**Ruling 3:** weld removed. Putting it back fails 3 tests.
**Ruling 4:** with points left out of the ranking, 8/30 cells fail, plus the loose-point cell.
**Ruling 5:** a generated sketch table (240 cells), not inside visit/tests.rs, which tests feature visits. With the repair out, 8 cells fail.
- Caveat: the repair names Trim and Tangent only, as the brief scoped it.
- Not repaired, 86 cells: Delete and Edit Sketch for every other tool; the Undo/Redo status for 9 drawing tools.
**Ruling 6:** dropping one kind fails the list test. The fate table is 189 cells.

**Findings:** (1) Replace Reference refused, old bytes. (2) The 60° goes and is named; base 10 mm; 125 mm³. (3) Refused, nothing cut. (4) Three free lines. (5) The Tangent keeps its point; nothing redundant. (6) Freedom equals the Coincident control. (7) Delete ends Trim and says so.

**Ruling A:** 537 files and 288 cells match; the reviewer's parts moved out of the corpus folder. The lever's 2514.416, 3013.634 and 3474.982 mm² and 34,749.824 mm³ are now asserted.

**Changed expectations:**
- 44 neighbour cells: relations were handed on, now nothing is.
- Two review_t tests: a weld and a hand-on, now the relation stays or goes, named.
- Holds table: release to plain Tangent, now kept or refused.
- Replace Reference: accepted with a gap, now refused.
- sketch_more and part_references: ends welded, now each keeps its own.

**Runs** (all also before the final merge): build: all targets, OK; model: 745 passed, 0 failed; engine: 443 passed; app: 907 passed; volumes: 39 as recorded; demos: 34 passed.

**Left:** a cut that lands on another curve's end gets no extra Point on to the other cutters there. The 86 cells above.

## The architect's reading

- The design is the one asked for: two rules taken away, not a watcher added. What the
  reviewer must settle is whether "refused" is honest where it now appears (27 of 447
  cells; Replace Reference in the two cases that left a Tangent across air): an edit a
  designer would expect to go through, refused because the solver did not find the pose,
  is a new fault of its own.
- The skip "unless another row already names (p, k)" is worked out at each solve from
  ids, so deleting that other row brings the Tangent's own equation back: to be shown on
  a saved document, not taken from the description.
- Files written by this branch's first three rounds (version 43 with the hook's
  conversions) are read without the repair pass now. No released build wrote one; the
  reviewers' parts did.
- The 86 exit cells not repaired are other tools' and were scoped out: to be confirmed
  as `main`'s own, then listed in the changelog and given to the next batch.
- `trim2` merges into `main` (`1cd5f780`) without conflict; it meets `exact2` in
  `crates/engine/src/sketch/solver.rs`, which is `exact2`'s to resolve (its brief says so).
