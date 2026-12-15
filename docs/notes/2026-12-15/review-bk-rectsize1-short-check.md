# Review BK's short check of rectsize1 at `b4f9f20c` (the same Opus reviewer; 2026-12-15, started 00:53, about two minutes)

The reviewer's last message, as received.

Clean by N-101

**Review BK's short check of `rectsize1` at `b4f9f20c`** (trial `trial/rectsize1-port`, /Users/edwardtan/git/solid-new/.worktrees/new/reviewP). Finding 3 now has its test: the 32 new cells hold the crossed-rectangle block, and cut I fails 18 of them on content. The three new "Still open" lines are true and say enough. No window was needed.

**1. The commit touches no production file, and the new cells are hand figures entered at the field's Return.**
- `git -C <trial> diff --stat 3953a760 b4f9f20c` lists only `CHANGELOG.md` (15 lines), `app/src/fields/tests/size.rs` (88) and `app/src/fields/tests/size/documents.rs` (20).
- The new cells are `Hold::Point1 { corner, fixed }`: four corners × free or fixed × Width, Height, Centre u and Centre v, so 32 cells. The grid is now 216, and the asserted outcome counts are [119 reach, 19 centre moved, 5 became a path, 73 refused]. 19 + 5 is the 24 reaches with a sentence.
- **Expected figures are typed by hand**, none computed by the code under test:
  - the bounds table: free Width [0,10,60,30], free Height [10,0,50,40], Centre u [20,10,60,30], Centre v [10,20,50,40]; fixed Width [10,10,70,30] or [-10,10,50,30]; fixed Height [10,10,50,50] or [10,-10,50,30];
  - the point order per corner in `Corner::points`;
  - the moved centres (20,20) and (30,10), and the cause "Fix: Point 1".
- I checked them by hand: a fixed right corner with Width 60 gives a centre of 50 − 30 = 20, and a fixed top corner with Height 40 gives 30 − 20 = 10.
- **Entry:** the cells run through the same `Case::run` and `type_value`, which set the text and send `TextInputAction::Returned` through `commit_fields`.
- **Fixture:** it draws the rectangle and crosses it with the model's `sketch_move_point` (point 1 dragged across neither, one or both axes of point 3). That is setup behind the window, as for the rest of the grid, not the entry under test.
- **Extra checks:** the starting pose, the perpendicular Length and the Fix are asserted before typing. Reached cells also check that one Undo restores the document byte for byte.

**2. The grid passes on the clean trial.**
- Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- fields::tests::size:: dimension_edit::tests::large_outline_and_point_fields_use_the_sketch_worker`
- Result: 7 passed, 0 failed, 0 ignored. 26 s wall time, including the incremental build; the tests took 9.28 s.

**3. Cut I again: the `if ordered && seed.rectangle {` block out alone, applied in the trial while nothing was running.**
- The same command gives 6 passed and 1 failed (`typed_values_by_hold`), 0 ignored, 18 s.
- **18 cells fail:**
  - Width and Height × {BottomRight, TopLeft, TopRight} × {free, fixed}: 12 cells;
  - Centre u and Centre v × {BottomRight, TopLeft, TopRight}, free: 6 cells.
- **Passing cells are the expected ones:**
  - BottomLeft passes, as it should, because it is not crossed.
  - The fixed Centre cells pass, because they are refused either way.
- **The failures are on content, with figures** (pairing each panic to the bar of the same cell, which prints after it):
  - Free Width, BottomRight: point 1 lands at (0, 10); expected (60, 10).
  - Free Width, TopLeft: point 1 at (0, 10); expected (0, 30).
  - Free Width, TopRight: point 1 at (0, 10); expected (60, 30).
  - **Fixed Width, TopRight:** this is a wrong place reached with a sentence. The bar says "Width 60 mm. The centre moved to (80, 40) mm. Held by Length 1 = 20 mm, Fix: Point 1." Point 2 lands at (110, 30); expected (−10, 30).
  - Fixed Width, TopLeft: refused with "Width stays 40 mm … Line 4 needs two different endpoints", where a reach was expected.
  - Height cells fail the same way: point 1 at (10, 0) for (50, 0) or (10, 40). Fixed TopRight gives "centre moved to (30, 50)" with point 3 at (10, 70) for (10, −10). Fixed BottomRight and TopLeft are refused.
  - Free Centre u cells: point 1 at (20, 10); expected (60, 10), (20, 30) or (60, 30).
  - Free Centre v cells: point 1 at (10, 20); expected (50, 20), (10, 40) or (50, 40).
- **Restore:** the file was put back with `git checkout -- crates/model/src/document/sketch/loops.rs` (with the script's other listed files). `git status --short` printed nothing afterwards.
- The cut's diff and output are kept at /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/cuts/cut-I.diff and /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/cuts/cut-I-b4f9.out.

**4. The three new "Still open" lines in the v0.34.6 `rectsize1` piece are true and say enough.**
- **Finding 1:** "'Related constraints' can omit the constraint that prevents the edit and name one that does not. The bar lists Horizontal and Vertical ties only when it has no other constraint to name."
  - This is true and matches what I saw: Corners with Opposite or Along named Length or Point on, while the blocker was Vertical: Line 4.
  - It also covers the `m1` case (Length 2 on Line 5 not named) and the out-of-range values that list the origin Coincident.
  - It says enough. It would be complete if it added that the value given after "stays" is right; that is optional.
- **Finding 2:** "For a slot drawn with the Slot tool, Corners refuses every typed change. To lengthen the slot, place a Distance between its arc centres. Setting that Distance to 60 mm can give the same shape that Corners refused."
  - This is true: I saw it refuse longer, wider, a shift and one arc, and a Distance of 60 gave 0,-6; 60,-6; 66,0 ~ … with nothing lost.
  - It says enough for a user. It does not say the cause is untraced, but that belongs to the decision, not the changelog.
- **Finding 4:** "When a sketch outline follows a part edge, a refusal gives the shape drawn on screen while Properties shows the stored points. The bar can say a corner stays at 115 mm while Properties reads 100 mm."
  - This is true and matches the `a2-width115` Sketch 2 figures. It says enough.
- The fourth line, on Equal partners, is the earlier text kept.

**State at the end**
- The trial's tree is clean (`git status --short` empty).
- I started no windows in this check.
- The only `solid` processes running are the owner's 53890 and 16938, which is another agent's demo gate in `.worktrees/new/trialB`.
- Nothing of mine is running.
