# loftmatch1 round 3 (N-482): the Opus engineer's hand-back

Handed back on 2026-12-19; saved here at once, because the hand-back is the only copy. Kept as it came.

---

loftmatch1 round 3 (N-482), the hand-back. Branch `loftmatch1`, worktree `.worktrees/new/agyB`. Final head `ae492320`, on top of stage 2's `6ac97f5b`. Times are from `date` on 2026-12-19.

**Overall:** five of the six items are repaired and pass their tables. Item 1 meets its go-on condition except for one part: every Chamfer on the 40 × 20 → 20 × 20 corner edge builds 0.008333 mm³ over its hand figure. The cause is in `finish.rs`, not in the carry, and I did not repair it (section A).

## Tables
All four are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r3/`. Each file writes its go-on condition and the result in its header.

**A. `round3_picks.tsv`** (949 rows; go-on held except one part)
- **What it holds:**
  - 938 generated parts, each saved by main itself from a private copy of 4ff31a9e.
  - Stocks: sq10, sq20, rect15, broken, slope, tilt, three, four.
  - Fillet and Chamfer; every side edge chain of main's body, picked where main stores it, plus a diagonal.
  - Rows between: none, a Cut away from the edge, a Hole in an end.
  - Then review CC's ten files.
  - The old joining, the edge from each corner now and the hand figures are worked out independently in Python (`table_a.py`).
- **No pick that cannot be told, and none on another edge.** All 706 built picks (696 generated and 10 files) change the body within 0.62 mm of the edge from their own corner, and at least 19.36 mm from any other corner line.
- **The diagonal is not carried.** Its 44 rows are refused on main and on the branch.
- **No pick that resolves today changes.** A pick on an edge now is kept as it is. Review CC's harness gives identical rows with and without the carry, except for the ten files.
- **Opening changes no byte:** 948 of 948.
- **The corpus tests are unchanged:** see the runs below.
- **What holds its figure:** 612 generated rows hold both the written figure and the doubt, and so do 7 of the ten files.
- **The part not held is "builds there to its hand figure".**
  - Every Chamfer on broken, slope and tilt (bare, with the Cut, with the Hole: 84 rows, plus the three Chamfer files) builds on the right edge, 0.008333 mm³ over its hand figure.
  - It reads "about 14996.643" against 14996.634272, with a doubt of 0.
  - The cause is outside item 1. `finish.rs` `straight_tool` cuts the tool square between the edge's ends, and on this √725 edge, which meets both ends aslant, it leaves an end wedge of 1/120 mm³.
  - A Chamfer picked fresh on the same edge on the triangle route gives the same 14996.642605 (the exact control P40x20_20x20_0 under `mesh_only` on stage 2).
  - The Fillets on that edge hold: 14998.5595 ± 0.0077 against 14998.555417.
  - Neither of your named stop conditions occurred, so I went on. This is reported and listed as still open, not repaired.
- **198 rows main built are refused on the branch.** They are 33 picks on creases of main's old shape in the last pair of the "four" stock (0/10/20/65°), on no old corner edge. They are not carried, like the diagonal, and the row asks for the edge to be picked again. The changelog says so.

**B. `round3_shown.tsv`** (go-on held)
- **The causes:**
  - **tiny and aux:** the 2 × 2 end meets the steep end faces at 22.2°, under CREASE_DEG. `flat_patches` reads its small patch as curved and the display adds 0.258 mm³.
  - **tilt-hole:** the side turned 1e-5° twists by about 1e-6 mm, which is under PLANE_DISTANCE, so no doubt covers it. Two triangles per cell missed 0.0008 mm³. The Hole's correction itself is right.
- **Input used:** `topology::PLANAR`, which the display already reads. Ends and pieces of side between parallel lines are tagged.
- **Lowering change:** a piece twisting less than 1e-5 mm gets an even number of bands with turn-about diagonals. Any other twisted cell becomes 4 triangles round its middle.
- **`digits.rs` and `display.rs` are untouched.**
- **Results:**

| part | stage 2 | round 3 | hand |
|---|---|---|---|
| tiny | 3386.924360 ± 0.015462, "3386.9" | 3386.666667, written 3386.667 | 3386.666667 |
| aux | 3388.924361 ± 0.015462, "3388.9" | 3388.666667 | 3388.666667 |
| tilt-hole | 14998.428405 ± 0.000120, "14998.428" | 14998.429205 ± 0.000120, written 14998.429 | 14998.429204 |

- **The 188 cases:** the written figure holds on 188 of 188, final and preview (stage 2: 187). The doubt holds on 187 of 188; it misses only on circles, on main too. None of the 187 is lost.
- **The reviewer's 237 parts:** none newly fails to build, and the ten finish files now build.

**C. `round3_seam.tsv`** (32 rows; go-on held)
- **Stage 2:** at 45 ± 1e-7° and ± 1e-6°, centred and off centre, the seam fell 5.2e-8 or 5.2e-7 mm from a corner. It was counted as a fifth corner and the pair took the old joining: 22954.95 against 20303.30 (8 rows).
- **Rectangles** put the seam 10 mm from a corner. **The hexagon** at 30° puts it at a side's middle.
- **Round 3:** 4 corners (6 for the hexagon) in every row. Every row is joined corner to corner, and every mesh is the hand figure to 1e-8 relative and inside its doubt.

**D. `round3_chord.tsv`** (13 rows; go-on held)
- **Round 3:** the side's greatest distance from the ruled surface is 0.004917 mm. It needs at most 17 bands (cap 64), and every mesh equals the hand figure.
- **Stage 2:** 0.049378 for 44° over 1 mm (ends 0.016428, middle 0.043724); eight of the thirteen rows were over 0.02.

## Commits (on 6ac97f5b)
- `ac9bf1ec`: item 4, seam.
- `6a4663ea`: item 5, bound.
- `118ebeed`: item 1. New `loft_before.rs` (main's joining copied whole; no body is built from it), plus `finish::carried_picks` and the hook in `mesh_engine.rs`. Patterns and Mirrors are not followed.
- `82c03ffd`: items 2 and 3. Also one line of `crates/model/tests/loftnames/faces.txt`: the three-square Loft's sides are now read as 8 planes instead of 4 curved faces. That is true; they are flat.
- `c5e0a351`: tests.
- `ae492320`: changelog.

## Tests and take-outs
New tests:
- `crates/engine/tests/loft_saved_finishes.rs`:
  - `finishes_saved_on_a_side_edge_of_the_old_joining_build_on_the_edge_from_the_same_corner` (the ten finishes). The aslant Chamfers are held only within the known 1/120.
  - `a_pick_inside_a_twisted_face_is_not_carried`.
- `crates/engine/tests/loft_joining.rs`:
  - `a_seam_point_beside_a_corner_is_no_corner`
  - `a_steep_twist_stays_within_the_chord_over_the_whole_side`
  - `the_thin_loft_and_the_hole_in_a_slightly_turned_side_are_written_in_their_step`

Each repair was taken out in a private copy (`r3/copy/stage2`), never in the worktree. All panic lines are in `r3/takeouts.log`.

| take-out | test that fails | panic line |
|---|---|---|
| item 1 | loft_saved_finishes.rs:130 | `R30_0_20-fillet: refused: The edge is no longer at the stored point. Pick it again.` |
| item 2 | loft_joining.rs:330 | `tiny: shown 3386.924361 +- 0.015462, hand 3386.666667` |
| item 3 | three tests fail | `square 30 to the same turned 44.999999 deg ...: volume 20285.205298133, corner to corner 20303.300951459`; `tiny: shown 3386.666666 +- 0.000000, hand 3386.666667`; `square 30 turned 44 over 0.1: volume 81.508577, ruled 81.580194` |
| item 4 | loft_joining.rs:90 | `square 30 to the same turned 44.999999 deg, off centre [0.0, 0.0]: volume 22954.951209, corner to corner 20303.300951, more than 71.543 apart` |
| item 5 | loft_joining.rs:302 | `square 30 turned 44 over 1: the side stands 0.025583 mm off the ruled surface, more than 0.02` |

## Runs on ae492320
All release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time.

| run | exit | result | time |
|---|---|---|---|
| engine whole crate, `--no-fail-fast` | 0 | 47 binaries, 479 passed, 0 failed, 0 ignored | 01:15:20–01:23:03 (463 s) |
| five model binaries | 0 | loft_grids 3/0/0 (1288.69 s), loftcopies 3 (54.11 s), loftnames 4 (0.91 s), loftsides 4 (2.83 s), sweep_loft_draft 21 (2.27 s); nothing failed or ignored | 01:23:21–01:45:57 |
| corpus tests | 0 | `every_tracked_part_round_trips` 1 passed (14.94 s); `every_part_builds_to_the_recorded_table_of_volumes` 1 passed (342.60 s) | 01:46:13–01:52:13 |
| `tools/gate/volumes.sh` | 0 | "39 bodies compared, 0 not compared, all as recorded", 229.6 s CPU | 01:52:19–01:56:04 |
| seven guards | 0 | 40 passed, 0 failed, 0 ignored (128.02 s) | 01:56:16–01:58:58 |

## Window
A copy of `broken-fillet.solid`, opened hidden with private data and lock folders, each window ended with `solid-remote N quit` and confirmed gone.
- **Before** (stage 2 binary, pid 90393): History shows "Fillet 1 (failed)", "The edge is no longer at the stored point. Pick it again.", Properties "about 15000 mm3".
- **After** (final head binary, pid 67785): Fillet 1 builds, the rounded corner edge is visible, Properties "about 14998.6 mm3". No failure.
- The file's SHA-256 is unchanged both times (1fcf93a6…).
- Frames: `r3/window/before_part.png` and `r3/window/after_part.png`.

## Not run
- The app crate's whole run and the demos (architect's).
- Main's own figures for tilt-shell and the ten Chamfers (only stage 2 was compared).
- A precise hand figure for slope-hole: it reads 14998.448024 ± 0.000104, the same as on stage 2.
- The 938 generated parts, opened in the window.

## Not mine, listed only
- **Circles:** the doubt misses on main and the branch.
- **The 0.1 mm twist and CA0.001:** their doubts now hold on round 3.
- **Found beside the work:**
  - tilt-shell shows 3143.356751 with a doubt of 0 against about 3143.356479. The written figure holds and the doubt does not, the same as stage 2.
  - The Chamfer end wedge above.

Both are listed under Still open in the changelog.

## Rule slip
One check line contained `pkill -0 -f nothing`. Signal 0 delivers nothing and the pattern matches no process, but it is a `pkill`. I stopped one of my own wait loops by its task id (`bzb4nxri9`), whose pattern matched itself. Nothing of mine is left running.

`git status --short`: empty.
