<!-- loftmatch1 round 4 (N-499): the Opus engineer's hand-back, its only copy, saved by the architect 2026-12-19 on arrival. -->

loftmatch1, round 4 (N-499): my report. Done 2026-12-19, 13:29 PST.

**Item 1 is stopped with its table, as the go-on rule requires.** The repair works on all 94 rows of (a). But one row of (c) holds on main's code and fails with the repair: two leaning edges meeting at one top corner, chamfered in two features. Nothing for item 1 is committed. The repair is saved uncommitted at `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r4/item1_repair.diff`, the shape you ruled.

Items 2 and 3 are measured. Item 2's written figures all hold, so the cap stays. Item 3: the parallel limit is right and the head's doubt misses; nothing is repaired. Item 4's changelog corrections are committed, except the item 1 sentence. The whole runs on the final head are green.

Times below come from `date`. Tables, probes and logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r4/`. The two tables are `round4_end.tsv` and `round4_large.tsv` there.

## Item 1: `round4_end.tsv`

"Before" is ae492320, which still has main's `straight_tool`. "After" is ae492320 plus the uncommitted repair. Each end where the square plane fails gets `end_overrun`: over the flat faces through the end that bound the whole stock, the least of (clear + 0.02). No new tolerance or number.

**(a) The reviewer's nine saved Chamfers and the control.** Three are `parts/*-chamfer` and six are `docs/A-{broken,slope,tilt}-{bare,cut}`. Hand: 15000 − 0.125√725 = 14996.634272, and 100 less after the Cut.
- Before: all nine read 14996.642605 (or 14896.642605), written to step 0.001, and fail.
- After: all nine read 14996.634272 (or 14896.634272) on the triangle route, written 14996.634272 (or 14896.634272), and hold.
- Control A-control: its final answer is exact (9996.634272) on both builds. On the triangle route it reads 9996.642605 before and 9996.634272 after.

**(a) The 84 generated Chamfers.** I used my own round 3 set (`r3/gen`: broken, slope and tilt, bare, after a Cut and after a Hole), not the reviewer's files under `read2/parts`.
- Before: all 84 fail their written figure.
- After: all 84 hold their written figure. On 68 the doubt holds too.
- On the other 16 (tilt e2 to e11, bare and cut) the reading is 14996.634271642 to …797 with a doubt of 1.9e-7 to 2.0e-7, against the un-turned hand 14996.634271995. The hand itself moves by about 1e-6 with the 1e-5° turn (e2 and e4 differ by 1.5e-7), so I did not judge those 16.

**(b) The Fillets on the same edges** (hand 14998.555417, 100 less after the Cut, 9998.555417 for the control).
- Yes, the Fillet leaves the same wedge. The bevel rail stops 0.2 mm short of the narrow end before, and 0 short after.
- Triangle route: 14998.551810 before, 14998.549397 after. Before, the wedge offsets part of the polygon arc's over-cut; after, only the over-cut is left.
- Written "14998.6", step 0.1, holds on both builds; the doubt is about 0.008. All 10 hold before and after.
- Generated: 348 Fillet rows hold before and after. 242 refused crease rows are refused on both builds.

**(c) One step to the side** (probe `zz_r4_side.rs`; hand figures by section × length, or by convex clipping).
- **Wide end versus narrow end** (a 20 × 20 to 40 × 20 Loft): the wedge sits at the narrow end only, whichever way up. Rail gaps go from [0.2 at the narrow end, 0 at the wide end] to 0 and 0. The figure becomes the hand figure, for the Chamfer and the Fillet.
- **Concave leaning edge (a fill):** refused on both builds, "The triangle model could not verify the 0.5 mm chamfer/fillet". The square end stands out of the end face, and `check_blend_bounds` refuses it. The repair does not touch concave edges. A straight L is the control: it builds, 15003.125000 = hand.
- **One corner edge of the two at a leaning corner** (box 40 × 20 × 25, corner cut by x + y + z = 50): before 19978.452168 (rails 0.5 short); after 19978.430600, equal to the hand 19978.430600. Written 19979, step 1, holds on both builds. The Fillet: 19979.095255 before, 19979.094464 after, hand 19979.095537, written 19979.10 at step 0.01 on both.
- **Both edges in one feature:** refused on both builds.
- **Both edges in two features. This row breaks the go-on rule.** Hand by clipping: 19979.166667 − 2 × 0.736067 + 0.039284 = 19977.733817.
  - Before: 19977.746563, written 19978, step 1. Holds.
  - After: 19975.238547 ± 0.463, written 19976, step 1. **Fails.**
  - Cause: once the first Chamfer correctly reaches the face x = 20, a vertical box edge (x = 20, y = 10, from z = 0 upward), the first Chamfer's end and edge 2 become one sharp chain. The platform's `feature_edges` chains through any vertex where exactly two sharp edges meet and turn less than 35°; here the turns are 20° and 25°, and the Chamfer's 27° rails are below the crease angle. So the second pick cuts the whole chain, from (20, 10, 0) to (20, 5, 25), including the 20 mm vertical edge: about 0.125 × 20 = 2.5 mm³ too much. Before the repair, the wedge's stub broke the chain: the chain then started at (20, 9.74, 20).
  - The Fillet in two features holds on both builds (written 19980, step 10, against a hand between 19979.024 and 19979.096). Its triangle figure falls from 19979.0655 to 19978.2436 for the same reason.
  - Any repair that makes the first finish right exposes this. The fault is in how the next pick chains, not at the cutter.
- **End meeting two faces** (the narrow end's top edge chamfered first, then the side edge): the triangle route goes from 14994.170815 to 14994.162482, which equals the final exact answer 14994.162482. The final answer is exact and unchanged. For the Fillet, the final answer is on the triangle route, written 15000 at step 100 on both builds.
- **Boss on a plate** (the foot ends inside the stock): the guard holds. At the foot the overrun stays 0 (no bounding face), and the rail gap at the foot is the same before and after. Only the top end gains the overrun.
  - **Found, not from this change:** main's square end at a leaning foot dips 0.2 mm into the plate. The triangle route reads 26996.609272 before and 26996.600939 after, for a hand of 26996.634272: a notch of 0.025 mm³ in the support on both builds. The final answer is exact (26996.634272) on both.
- **End face not flat** (the Loft cut by a cylinder of radius 200): the final answer is exact and unchanged on both builds (Chamfer 14962.810676). The triangle route moves by −0.0094, because the faceted cylinder's flat facet bounds the stock. Its own triangle figure is already 55 under the exact one on both builds.

**(d) Bodies already on record.**
- **tools/gate/volumes.txt:** no line changes. `every_part_builds_to_the_recorded_table_of_volumes` passed with the repair in, and the repair acted in no body of it.
- **Tracked parts:** all 1345 tracked `.solid` files, last row on the triangle route (probe `zz_r4_all.rs`). 1344 are the same on both builds. One changes, `docs/notes/2026-12-06/review-ah-parts/corner-C5R3-chain-r2.solid`, a notes part outside the go-on rule's list:
  - Final answer exact and unchanged: 47153.666830, written 47153.7.
  - Its last row, on the triangle route: refused before ("could not verify the 2 mm fillet"); after, 59146.69 ± 11989.88, an interval that misses the truth by 3.15.
  - Its row 3, a 3 mm Fillet on a vertical edge ending on a 5 mm Chamfer face (hand 47250 − 9(1 − π/4)(45 − 9.329900) = 47181.106172, equal to the exact answer). Before: 47182.489632 ± 0.370941, which misses. After: 47180.962982 ± 0.147319, which holds.
- **Tests on main:** I logged where the repair acts.
  - Engine crate: 479 passed, 0 failed. It acted only in round 3's `finishes_saved_on_a_side_edge_of_the_old_joining_build_on_the_edge_from_the_same_corner`.
  - Model crate: 914 passed, 0 failed, 4 ignored. It acted only in `delete_table::the_table_by_every_route_on_real_documents`, which compares parts with oracle documents built the same way and records no figure.
  - No expected figure of a test on main changed.
- **Demos:** no demo finishes a leaning edge; v0.6 and v0.14 finish boxes and plates. Their fixtures are among the tracked parts. I did not run the demo scripts.

**The round 3 test that records the wedge:** `crates/engine/tests/loft_saved_finishes.rs`, whose `CHAMFER_END = 1/120` allowance applies to the aslant Chamfer branch. With the repair it would tighten to the hand figure.

**Go-on rule:**
- (a): all rows hold after.
- (b), (c), (d): one row holds before and fails after, the two-feature corner Chamfer.
- No line of volumes.txt, no demo figure and no expected test figure changes.
- **So: stop.** Your choice: (i) the repair as it is, with the two-feature corner left open; (ii) the repair plus a rule that a straight picked edge on the triangle route does not chain past a vertex its own finish just made; or (iii) leave it.

## Item 2: `round4_large.tsv` (square turned 44°)

| side (mm) | bands wanted / given | standoff (mm) | triangles | CPU (s) |
| --- | --- | --- | --- | --- |
| 30 | 17 / 17 | 0.00492–0.00496 | 4826 | 0.03 |
| 300 | 54 / 54 | 0.00489–0.00490 | 46430 | 0.30 |
| 400 | 62 / 62 | 0.00494 | 61496 | 0.40 |
| 450 | 65 / 64 | 0.00514 | 66818 | 0.41 |
| 1000 | 97 / 64 | 0.01143 | 83330 | 0.51 |
| 1500 | 119 / 64 | 0.01715 | 83588 | 0.52 |
| 1700 | 127 / 64 | 0.01943 | 83846 | 0.56 |
| 1800 | 130 / 64 | 0.02058 | 83846 | 0.61 |
| 2000 | 137 / 64 | 0.02286 | 84104 | 0.57 |
| 3000 | 168 / 64 | 0.0343 | 84620 | 0.58 |
| 30000 | 531 / 64 | 0.3430 | 99068 | 0.70 |

- 30, 300, 3000 and 30000 were each built at 0.1×, 1× and 10× their side; 400 to 2000 at 1× only.
- Standoff is the largest distance of 1025 × 1025 points per side from the triangles, with the f32 vertices put back on the surface in f64. It does not depend on the height at any size.
- Cuts given (6 pieces): [64, 64, 64, 64, 8, 64] at 3000, wanted [84, 168, 168, 168, 3, 81]; all 64 at 30000.
- On every row the triangle volume equals h·s²·(2 + cos 44°)/3 to 1e-12 relative. The final route is the triangle route on every row, and **every written figure holds.**
- So the cap stays. The 0.02 stops holding between 1.7 m and 1.8 m across for a 44° square.

## Item 3: tilt-shell

**The parallel limit, 3143.356479, is right. The head's 3143.356751 ± 3.26e-7 misses by 2.7e-4.** The written 3143.357 holds (0.00052 against a step of 0.001).
- **Argument:** mirroring y → −y maps the part turned +θ onto the part turned −θ. So the true volume is even in θ, and smooth, so it differs from the θ = 0 value by O(θ²), about 1e-10 at θ = 1.7e-7 rad.
- **Built:** the triangle route gives exactly 3143.356478673 at 0°. It gives 3143.356751410 at +1e-5° and 3143.356782575 at −1e-5°. These two differ by 3e-5, about 100 times the doubt, so the doubt cannot be true for both.
- The built cavity (Loft 15000.000000 minus Shell) is 11856.643249 against a true 11856.643521.
- From 1e-4° up, the triangle route reads 3134.12 ± 37.9, written "about 3100", 9.2 below the truth but within its doubt.
- This is the Shell's on the triangle route (`shellmesh1`). Nothing is repaired here.

## Item 4: the changelog (commit 279cee0a)

Sentences changed:
- "...within a millionth of a degree of 45 is joined corner to corner like one turned 44 or 46: a little under 45 it twists counter-clockwise, a little over 45 clockwise."
- "...within 0.02 mm of the solid drawn by hand over its whole height, whatever the height, on a part up to about 1.7 m across. ...it now stands 0.005 mm off. A side is cut into at most 64 pieces each way, so a larger part stands further off: a square turned 44 degrees stands 0.021 mm off at 1.8 m, 0.034 mm at 3 m and 0.34 mm at 30 m. Its volume still holds to the digits shown."
- The thin Loft now reads “about 3386.667 mm3” and the Hole “about 14998.429 mm3”, each with "Both stay approximate bodies, so the window still says “about”." I checked that both are approximate bodies (exact = false) on parts of the same class; the window was not opened.
- The carried pick: "Main built it on the old shape. Without this carrying, an earlier build of this change put the new shape in and the row said “The edge is no longer...”"
- Still open, the Chamfer: the wedge is 1/120 mm³ "at the end where the edge leans out over it (the narrow end...)". The Fillet "leaves the same wedge, and its figure holds: 14998.552 with a doubt of 0.008". "Main does the same, while the exact build runs, on a Loft from a 20 mm square to the same square moved 10 mm over 25: 9996.643 for 9996.634."
- Still open, the Shell: "The part is 3143.356 (3143.357 is written; the doubt held is less than a millionth and misses by 0.0003). Main shows the same part as 3067.496 with a doubt of 55.224 that misses too." Plus the 1e-4° reading, "changed by `shellmesh1`".
- **Not written:** "a Chamfer on a leaning edge now reaches the end face". The wedge stays on the still-open list, because item 1 is stopped.

## Commits

- `279cee0a`: the changelog (the only commit this round).
- No item 1 commit, no item 1 test and no take-out, because item 1 is stopped.

## Runs on the final head (279cee0a)

All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time.

| Run | Time (PST) | Exit | Result | Seconds |
| --- | --- | --- | --- | --- |
| Engine whole crate, `--no-fail-fast` | 11:31:49–11:39:49 | 0 | 479 passed, 0 failed, 0 ignored (47 binaries) | 480 |
| Model whole crate, `--no-fail-fast` | 11:39:57–13:25:30 | 0 | 914 passed, 0 failed, 4 ignored (101 binaries) | 6332 |
| `tools/gate/volumes.sh` | 13:25:43–13:27:31 | 0 | "39 bodies compared, 0 not compared, all as recorded" | 275.2 of CPU |
| App guards (the seven) | 13:27:40–13:28:54 | 0 | 40 passed, 0 failed, 0 ignored | 74 |

- Inside the model run: `loft_grids` 3 passed, `loftcopies` 3, `loftnames` 4, `loftsides` 4, `sweep_loft_draft` 21. `every_tracked_part_round_trips` and `every_part_builds_to_the_recorded_table_of_volumes` both passed.
- Nothing in the model crate is red, so no comparison with main was needed.
- Measurement runs with the repair in (09:31–11:27): engine crate 479 passed, 0 failed; model crate 914 passed, 0 failed, 4 ignored.

## What I did not run

- The item 1 test and its take-out (stopped).
- The demo scripts.
- Any window: no app was started.
- The reviewer's own 84 generated files: I used my equivalent set.
- A hand figure for the boss notch beyond its own reading.
- A mesh written figure for the control on the triangle route: only its final exact answer and its triangle volume.

## Slips and housekeeping

- One wait loop I wrote (`read -t 30 < /dev/zero`) spun the CPU. I stopped it with TaskStop after about a minute, and used Monitor waits from then on.
- No `kill` or `pkill` in any form.
- Temporary instrumentation (logging lines in `finish.rs` and `sections.rs`, and `zz_*` probes in `tests/`) was used and removed. The probes are kept in `r4/` (`zz_r4_side.rs`, `zz_r4_all.rs`, `zz_r4_large.rs`, `zz_r4_shell.rs`, `zz_r3_open.rs`).
- Nothing of mine is left running. The solid processes still running belong to review-ck, not to me.

`git log --oneline ae492320..HEAD`:
```
279cee0a Changelog (N-499, round 4): the chord holds up to about 1.7 m across, the cap of 64 and what a larger twist stands off; near 45 joined corner to corner; the thin Loft and the Hole still read about; the carried pick and the turned Shell compared with main, not the earlier build; the Chamfer's wedge at the narrow end only (item 1 stopped with its table)
```

`git status --short`: empty.
