# shellwalls1 stage 1, first stop: an exact figure wrong on an ordinary cell (Codex engineer's report, sandbox on, 2026-12-19, 11:17 to 11:23)

**STOP — cube-99998-0-49, exact volume wrong by 187 written steps.** A 99998 mm cube with 0.05 mm walls, open at +X and ±Z, builds exact through `MeshEngine::new()`. It writes **1499939500.797 mm³** at a step of 0.001. By hand, with s = 99998 and t = 0.05, s³ − s(s − t)(s − 2t) = st(3s − 2t) = **1499939500.610 mm³**. The unrounded result is 1499939500.7973347 with a stated doubt of 0.000014999395 mm³.

All three outside sizes and the −X and ±Y wall pairs are present. The exact mesh has 10 faces and 28 triangles. Its area is 59997620023.59 mm² by hand and before rounding. Both `for_command()` and `mesh_only()` return triangles and write 1499900000 mm³ at a step of 100000, within one step. This is the first wrong ordinary cell encountered. I stopped there as instructed.

## Tables and reach

- `stage1_replay.tsv` contains 27 distinct documents × 3 routes = 81 rows. Five of the eight named parts overlap the 24 failures. All 81 built from triangles. All 24 failures lost walls on every route, giving 72 wrong rows and 9 right to a step.
- `stage1_class.tsv` is partial. Its 3878 cases × 3 routes = 11634 rows comprise 10940 right to a step, 693 failures with a sentence, one outside its doubt and zero missing walls. In 275 rows within a written step, an unrounded figure exceeded its estimate, recorded in `offDoubt`. I used the one-step rule of N-538 for the stop.
- The completed widths cover all 63 nonempty opening masks for three block shapes and both ends open for the triangle, hexagon and L. Bits in increasing order mean +X, −X, +Y, −Y, +Z, −Z. In `planesWithArea`, i marks an inner plane. Prism numbers follow the outline in `measure.py`.

| Width in mm | New exact | New triangles | Failed per route | Command or mesh triangles per route |
|---:|---:|---:|---:|---:|
| 10 | 679 | 142 | 139 | 821 |
| 100 | 436 | 462 | 62 | 898 |
| 1000 | 396 | 549 | 15 | 945 |
| 10000 | 396 | 549 | 15 | 945 |
| 99998, partial | 8 | 30 | 0 | 38 |

For each axis, subtract t per kept face from the stock span. Subtract the resulting cavity volume and first moments from the stock and divide the remaining moments by material volume for the centre. Add the inner rectangle to each kept face and subtract it from each opening. For prisms, intersect adjacent lines inset by t, subtract polygon areas and moments by the shoelace formula, and multiply by height. Surface area is both perimeters times height plus two end rings.

## Where the large block loses walls

`cause.txt` records the private probe in `src/bin/cause.rs`. At both heights, `crates/engine/src/shell.rs:34–93, 118–124` produces a complete cutter. The prism branch at lines 291–298 skips `wall_layers` at 337 and 355. Line 348 requests the difference. The platform result matched the engine triangle for triangle on all six builds.

Makepad’s `csg_boolean/src/tri_tri.rs:420–424` sets tolerance to 10⁻⁹ times the largest absolute coordinate, floored at unit scale. `corefine.rs:91–125` uses the joint bounds and groups coincident planes through `classes.rs:106–135`. The frame’s Z axis changes from 0.9999999999999999 to 1 in its Z component. Projection and reconstruction change the actual gap.

| Height | Z gap in mm | Tolerance in mm | Difference |
|---:|---:|---:|---|
| 120000000 | 0.06000000610947609 | 0.06000000006000000 | 52 triangles, three walls |
| 120000001 | 0.05999999865889549 | 0.06000000056000001 | 24 triangles, −X only |

At the larger height, corefinement moves the cutter’s Z planes from ±29999999.94 onto the stock at ±30000000. The −X gap of 0.06000000238418579 survives. The closed slab passes `shell.rs:461–469` and reads 430000000000000 against 1872000014735999.9928 mm³.

## Recommendation and limits

Investigate the ordinary exact reading separately, starting with the integral and its error estimate in `digits.rs:263–285`. I did not isolate that error. For the large triangle case, test the wall-pair guard first. It would catch both replay patterns. Its effect on valid parts and its CPU cost remain unmeasured.

The stop left the rest of the size and height sweep, the minimum failing size and maximum failing wall, tracked-part builds and hand figures, all four option trials, diffs, timings and Shell tests unrun. I counted 1345 tracked parts and opened none for reach. No `stage1_reach.tsv` or `stage1_options.tsv` was generated. No window, demo, process listing or suite ran. The initial offline build lacked the workspace’s local smallvec mapping. Reusing the workspace mappings in the private package resolved it.

Started Sat Dec 19 11:17:30 PST 2026 on `shellwalls1` at `12fbeb1d`, matching main at start. No source changes or commits. `git status --short` was empty.
Ended Sat Dec 19 11:23:28 PST 2026.

