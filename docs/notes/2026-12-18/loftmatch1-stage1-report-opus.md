# loftmatch1, stage 1: the measurement (Opus engineer, 21:52 to 22:08, 2026-12-18)

(Saved by the architect from the engineer's final message, 2026-12-18; the engineer's write of `report.md` was refused, so this is the only copy.)

The write of `report.md` was refused, so the report is here. The tables and probes are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/`.

**How far it reaches.** Three things are wrong, and the brief's picture is narrower in one way and wider in another.

- **Turned squares never get an exact body.** On `main` the exact route refuses a Loft from a square to the same square turned 1 to 45 degrees ("an exact loft needs the sides of the rectangles to be parallel"). So the reviewer's 22047.69 is a hand figure: no code builds it. The person gets the approximate solid, permanently. That solid is not the corner-to-corner loft a SolidWorks user expects: the corners of one section run to points along the sides of the other. It is too big by 0.008 % at 1°, 2.8 % at 20° and 13 % at 45°, and its surface is up to 2.8 mm from the corner-to-corner one.
- **Where an exact body exists, only rectangles of different proportions differ** (40x20 to 20x20, 100x4 to 2x2, 40x20 to 20x40, and these turned). The preview shown before the exact answer is 0.2 to 4.4 % off and up to 3.4 mm away, and the picture jumps when the exact body arrives. If a later step makes the whole part approximate, the wrong preview becomes the part for good. Similar rectangles, offsets, circles, prisms and all 1700 grid cells I ran agree both ways.
- **The doubt's own arithmetic is a third, separate fault.** On a side that twists, or that has a crease at a middle section, it adds or takes off thousands of mm3 from a mesh that is nearly right. Three circles r15, r10, r15 (no turn at all) show 16235 with a doubt of 3636. The part is 19897 and the mesh is 19872, so the true figure is outside the doubt.

Properties rounds most of these to one digit ("about 20000 mm3"), and that written figure stays within one step of the truth in every two-section row. One case breaks even the written rule: a 40x20-to-20x20 Loft united with a body that has no exact build reads "about 15600", where the part is at least 15714.7.

## 1. The reviewer's case replayed

The case is `chamfer_size.rs` 3.5 as written in commit 82b5e884: a square on Xz at y = 0, the same square turned 20° at y = 25, and Chamfer Size 2 on the edge at (0, 0, 15).

- **Exact build: none.** In `exact/recipe/loft.rs`, `prepare` calls `aligned(points.map(map), axis)`, which fails for the turned section and gives `Reason::RectangleSides`.
- **Corner-to-corner V0: 22047.694656 = 7500 (2 + cos 20°)**, by Simpson's rule (the section area is quadratic in height). Python and Rust agree. Only a hand figure.
- **The approximate solid's own surface V0: 22662.969466.** It comes from `sections.rs` `matched_rings`. The seam on the turned square is at x = 15/cos 20° = 15.962667, and the rings have 9 matched points (listed in `hand.txt`). The approximate route therefore builds 615.27 mm3 (2.8 %) too much. No code computes this own-surface figure.
- **Approximate mesh: 22503.079729**, from `sections.rs::loft` with 8 bands; the volume comes from `display.rs` `mass_properties`.
- **Shown value and doubt: 23595.939894 ± 1272.944252** without the Chamfer, **23530.176767 ± 1255.646417** with it. They come from `digits.rs` `Mesh::shown_volume`: the mesh plus `Facets::shortfall` (from `display.rs::facet_shortfall`), which adds 1092.86. With the Chamfer the kernel refuses for the Loft's own reason and the whole part is built by mesh.
- **Chamfer removal:** 59.549776 corner to corner and 59.729629 on the own surface. V1 is 21988.144880 corner to corner and 22603.239837 on the own surface. All match the reviewer and the author.
- **Against the shown 23530.18 ± 1255.65:** the own solid is off by 926.94 (inside the doubt), the corner-to-corner solid by 1542.03 (outside).
- **What Properties writes** (`app/src/mass_properties.rs` with `rounded_within`) is "about 20000 mm3", to a step of 10000. That is within one step of both solids.

## 2. The table

The whole table (46 rows plus three extra cases) is in `table.md`; the raw output is in `engine_rows.tsv`. Every row was built both ways:
- exact: `MeshEngine::new().build_within`;
- approximate: `MeshEngine::mesh_only().build`, which is how the model tests force the approximate build.

The reference is the exact body where one exists, otherwise the corner-to-corner hand figure. Distances are sampled point to triangle in both directions.

- **Square to the same square turned 0° or 90°** (90° joins nearest corners, so it is a prism): exact body; the two builds are equal.
- **Turned 1° and 5° (centred, and off centre by (8,5)):** no exact body. The own surface is +1.70 and +41.64 above corner to corner. The doubt (1650 to 2170) holds. Written "about 20000". Distance 0.09 and 0.44 mm.
- **Turned 10°:** +162.1 (0.72 %). The doubt fails by 7.0 when centred and holds when off centre. Distance 0.83 mm.
- **Turned 20°, 30°, 44°, 45°:** +615.3, +1311.3, +2558.7, +2651.7 (+2.8, +6.1, +12.5, +13.1 %). The doubt fails, short by 243 to 1972. Distance 1.55, 2.07, 2.65, 2.84 mm. Setting the turn by the sketch frame instead of by the drawing gives identical figures.
- **Similar rectangles** (40x20 to 20x10, 30 to 15, also off centre, and the oblique loft from `loft_frames.rs`) **and an identical rectangle off centre:** equal to 0.000, distance 0.
- **Rectangle 40x20 to square 20:** −138.9 (−0.93 %). The doubt is 36.8 and the error 115. Written "about 14900" against 15000: exactly one step out. Distance 1.36 mm.
- **40x20 to 20x40 (crosswise):** −833.3 (−3.85 %). Doubt 186 against an error of 796. Written "about 21000". Distance 3.40 mm.
- **40x20 to 30x20, off centre by (8,3):** −27.8. Doubt 6.8 against 23.2. Distance 0.57 mm.
- **40x20 to square 20, both turned 20°:** −157.3 on the own surface. The doubt fails. Distance 1.90 mm.
- **100x4 to 2x2, both orders (the Lofts in the `loftnames.rs` test):** −147.7 (−4.36 %). Doubt 39.2 against 113.6. Distance 0.73 mm.
- **Circles (r15 to r8, centred and off centre; an offset circle prism):** exact body. Differences are chord-sized only. The doubt holds. Distance 0.02 to 0.04 mm.
- **Slot and D outlines (offset copies, and scaled 1.5):** no exact body. Within 3 mm3 of the hand figure; the doubt holds.
- **D turned 37°:** no exact body and no closed form, so nothing to check against.
- **Three squares turned 0°, 10°, 20°:** +165.0 on the own surface. The doubt fails (550 against 610).
- **Three squares 20, 14, 10:** the mesh is exactly right (8746.667), but the value shown is 8458.4. The doubt holds only at its very edge (288.251 against 288.251), and Properties writes "about 8000". The same Loft without the crease (20, 15, 10) shows 9333.333 with no doubt.
- **Three rectangles 40x20, 20x20, 20x40:** −138.9. The doubt fails. Written figure exactly one step out.
- **Three circles r15, r10, r15:** the mesh is 25.2 low (chords). The value shown takes off 3636, and the doubt misses the part by 25.2. Without a crease (r15, r10, r5, or r15 three times) the doubt holds.
- **The whole part made approximate** (the 40x20-to-20 Loft united with a circle-to-square Loft): the mesh is 15575.84, the part is at least 15714.73, and the doubt is 39.7. Written "about 15600" with a step of 100: outside the app's own rule.

**Grid cells** (`crates/model/tests/loft_grids.rs`): I took every 5th pair of grids, 170 pairs, each with the 10 drawings that have an exact body: 1700 cells.
- All 1700 were built exact; the approximate doubt held the exact volume in every cell, and every written figure was within one step.
- Rectangle cells are identical. Worst mesh-to-exact difference 1.27e-3 of the volume (chords); worst distance 0.0047 mm.
- Every drawing in the grid is a pair of similar outlines facing the same way, so the grid cannot show this fault.

Rows with no hand figure: D turned 37°. At 45° "corner to corner" is ambiguous: the two possible twists have the same volume but are mirror images.

## 3. The causes, separated

- **(i) Where each ring starts (the turn).** Same square, so the corners sit at the same fractions of each perimeter; only the seam moves. Own surface minus corner to corner: +1.70, +41.6, +162, +615, +1311, +2559, +2652 at 1, 5, 10, 20, 30, 44, 45°. Moving the section off centre changes no volume (it is a shear). None of these rows has an exact body.
- **(ii) The perimeter fractions (no turn).** Parallel rectangles of different proportions: −27.8, −138.9, −833.3, −147.7; similar ones 0.000. All of these rows have an exact body.
- **(iii) The doubt's own arithmetic.**
  - At 1°, the mesh is 12.4 below its own surface, yet the value shown adds 2162.
  - Three squares 20/14/10 and the three-circle waist are wrong only at the crease of the middle section. That crease is not treated as sharp: `loftnames/faces.txt` lists those sides as "curved".
  - The doubt changes when the same solid is moved: at 20°, 1272.9 centred and 817.0 off centre.
  - In the reviewer's case the three add up: +615.3 from cause (i), the mesh −159.9 below its own surface, and +933.0 from cause (iii).

## 4. What a person sees

- **Turned straight-sided Lofts and Lofts through three sections:** the picture never moves, because there is no exact answer. The creases run from corners to points along the other section's sides. Measured in horizontal slices at mid-height, the surface is 0.09 to 2.87 mm from the corner-to-corner one. Properties says "about 20000 mm3" for every turn from 1° to 45°.
- **Rectangles of different proportions:** the sides jump by 0.57 to 3.40 mm when the exact body replaces the preview. The volume goes from "about 14900" to "15000", "about 21000" to "21666.667", "about 3300" to "3386.667".
- **Names:** an approximate Loft carries no face names at all (`loftnames/faces.txt`: "triangles | named 0"). Exact Lofts are named from `prepare`'s `sides`. So no saved name depends on the approximate solid.
- **Picks stored as points:** cap rims are the same in both solids; side edges are not. I did not check in a window whether a side edge can be picked on the preview.
- **`volumes.txt`** records an approximate body's mesh volume, not the shown value: handle-and-funnel Loft 1 is recorded as 9718.568201, while it shows 9737.83.

## 5. The ways out (measured, not built)

**(A) The approximate Loft joins as `prepare` does.** For parallel rectangles `prepare` knows the rectangles it rebuilds, `turn` (the first rectangle's axis) and `sides` (which curve lies on each kernel side). The kernel joins side i to side i. So `matched_rings` would start both rings at the corresponding corner and use fractions of each side instead of the whole perimeter.
- Circles (equal angles) and identical outlines already agree: 0.02 to 0.04 mm, and 0 on the 1700 grid cells.
- It fixes the rectangle rows of different proportions and the whole-part case.
- Outlines with no exact joining keep today's rule: turned rectangles, slots and D outlines unless identical and in line, sections with different numbers of curves, three or more sections. So **(A) alone does not touch the reviewer's case.**

**(A′) Corner to corner for any two straight outlines with the same number of corners.** It would start at the pairing that twists least (90° stays a prism) and work section pair by section pair.
- Every turned row would give 7500 (2 + cos t); three turned squares and three rectangles would come out right.
- There is no exact solid to agree with here, only what a SolidWorks user expects.

**What (A) or (A′) changes:**
- `tools/gate/volumes.txt` (39 lines): its only Loft is handle-and-funnel Loft 1, a circle to straight lines, so 0 lines move.
- Tracked parts with a Loft (10 files, `files_rows.tsv`): exchange-coupon (circles, exact), copywords chamfer and hole (exact prisms, 2000 both ways), shown-as-tag/loft, hf, handle-and-funnel, circle-square-loft(-hole) (circle against straight lines), and nurbs-loft(-hole) (no Loft item). 0 changes.
- `loft_grids.rs` counts, the unit tests in `sections.rs` and the `loftnames` table are all unchanged.

**(B) Widen the doubt to hold the other solid.** The widening needed:
- turned rows: 7.0, 275.3, 926.1, 1690.8, 1972.1 at 10, 20, 30, 44, 45° (243 to 1962 off centre);
- rectangle rows: 16.4 to 610.1;
- three-section rows: 25.2 to 78.5.

The turned rows already write one digit, so nothing visible changes there. The rectangle rows lose a digit: "about 14900" becomes "about 15000", "about 21000" becomes "about 20000", "about 3300" becomes "about 3000". To widen it you must already know the other solid's volume, and once that is known (A) or (A′) is cheaper. No `volumes.txt` line moves.

**(C) What I would recommend: (A′) plus a doubt worked out for what a Loft is.**
- For straight outlines, the matched rings give a ruled solid whose volume is exactly Simpson's rule per section pair (my copy of the code, a separate Python version and the engine agree to 1e-6). That could be the shown value, with a doubt of rounding only.
- For arcs, use the chord shortfall per section pair and treat the middle sections' rings as sharp. That fixes "about 8000" (it becomes 8746.667) and the three-circle waist.
- No `volumes.txt` line moves (it records the mesh). The `loftnames/faces.txt` line for three squares (faces 6, "curved") may change its face count.

## What I did not measure

- Nothing in a window: picks made on the preview, or the jump as seen on screen.
- Lofts through 4 or more sections, turned polygons other than four-sided ones, and planes other than Xy, the reviewer's Xz case and the grid sample.
- The grid in full: 1700 of the 8550 exact cells.
- Distances for the slot and D rows. For circles, distances only against the exact body's own tessellation.
- The kernel's circle joining is inferred from the volumes and distances, not read.
- In the whole-part case, the truth of the other body is known only from below (by its mesh).
- `tools/gate/volumes.sh` was not run; I read the file and built the tracked Lofts in my probe.

## Runs

All `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release; times from `date`.

| run | exit | passed | failed | ignored | seconds |
| --- | --- | --- | --- | --- | --- |
| warm-up `--no-run` build of `loft_frames` (21:58:11 to 21:58:16) | 0 | (no tests run) | – | – | 5 |
| engine probe, pass 1 (21:59:57 to 22:00:13) | 0 | 1 | 0 | 0 | 16 |
| engine probe, pass 2 (22:02:49 to 22:03:07) | 0 | 1 | 0 | 0 | 18 |
| model grid probe, stride 5, 1700 cells (22:03:11 to 22:05:47) | 0 | 1 | 0 | 0 | 156 |
| engine probe, pass 3 (22:06:02 to 22:06:22) | 0 | 1 | 0 | 0 | 20 |
| model probe of the tracked parts (22:06:22 to 22:06:24) | 0 | 1 | 0 | 0 | 2 |
| `hand.py` (hand figures in Python, written separately from the Rust probe) | 0 | – | – | – | – |

The probes were put in, run, copied to `probes/` and taken out. No source changed, nothing was committed, and no window was started.

## `git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`

(empty, checked at 22:08:02)

## Files

All in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/`:
- `table.md` (the whole table) and `table.py`
- `engine_rows.tsv`, `grid_rows.tsv`, `files_rows.tsv`
- `hand.txt` and `hand.py`
- `probes/zz_loftmatch_probe.rs`, `probes/zz_loftmatch_grid_probe.rs`, `probes/zz_loftmatch_files_probe.rs`
- logs: `probe1.log`, `probe2.log`, `probe3.log`, `grid1.log`, `files1.log`, `build1.log`
