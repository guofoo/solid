# `shellwalls1` round 5 (`40d617b9` on the merge `3b2af466`): the engineer's report (Opus), 2026-12-22

Saved by the architect at the hand-back (about 06:50), verbatim: this is its only copy. The Opus
engineer of rounds 3 and 4, by a go-on started at 04:16 (decision N-667). Worktree `shellW`. The
message it worked from is `shellwalls1-round5-message.md` (decision N-666).

---

shellwalls1 round 5 is committed: head 40d617b9 on the merge 3b2af466, worktree /Users/edwardtan/git/solid-new/.worktrees/new/shellW. This replaces any earlier report of mine. Every owed run is green. Two things are not as asked: four of the new counts stay green when taken out alone (item 9), and 17 exact rows of the sweep are now coarser than on main (item 5).

1. FOUND MYSELF
- Far booleans weld faces (platform, not repaired). The mesh Boolean treats a corner within 1e-9 x its operands' largest coordinate as lying on the other operand's face (plane_tolerance, platform csg_boolean/tri_tri.rs). That is 5,500 mm at 5.5e12 and 0.1 mm at 1e8.
  - A 400 mm box 100 mm from a 0.05 mm Shell at 5.5e12 welded the Shell's walls onto it. The area was written 210000 against 307168, on both routes.
  - The table now sizes its keeping boxes at 400 + 8e-9 x reach, so they stay clear of it.
  - The platform is read-only, so this is for you to queue.
- Review DE's two Pattern documents at 3.35e8 and 3e9 are refused, on both engines, the same as on main ("The intersection is empty"). They stay as rows: a refusal is not a wrong figure.
- A sketch cannot reach 1e8. At 1e8 the sketch refuses the rectangle, so a Revolve about a far sketch line can stand at most 5e7 out. Its rows are at 5e7 and -3.3e7.
- The exact route builds at most 32 copies as one (EXACT_GROUP_LIMIT). A 200-copy Pattern falls to the triangles' route, so finding 4's Pattern row uses 32 copies 3 m apart.

2. THE MERGE
- git merge main made merge commit 3b2af466. No rebase, no conflicts.
- The only file both sides changed is app/src/mass_properties/about/walls.rs. Main added one keep-table line in ordinary_shell_walls (Soft if !forced => [true; 5], shelldrop1). It merged cleanly beside round 4's test.
- Main also brought vendor changes (shell_check, bernstein, offset p2), engine tests (shallow_arc_shell.rs, shelldrop.rs) and app files. Nothing under crates/engine/src changed on main.
- I read that diff and checked that walls.rs keeps both sides. The engine, model, app and volumes runs below are all on the merged tree.

3. THE CLASS, AND WHERE EACH STEP IS COUNTED
Triangles' route (FinishSpread::moved, through the new count_moves in mesh_engine.rs):
- Placed and Mirror: as in round 4.
- Each copy of a Pattern (linear, circular, grid; of a body or of a feature): counted after the copies loop.
- The Boolean's stock frame, in Combine, Hole and the third call site: boolean_in_stock_frame counts the stock and every tool taken there, and the result taken back.
- Revolve about an off-axis line: the move from the origin to the line.
- Hole cutters (cylinder and parallel prism): built at the origin and put at the hole.
- Fillet and Chamfer: finish::blend lists its stock-frame moves and the rounded box put where the stock stands (Blend.moves).
- Sampled Shell open at a face that does not look along Y: open_shell lists both turns.
- An Extrude's +/-1 scale is exact, so it is not counted.
Exact route (exact.rs moved_through): every Place and Mirror step of the recipe. That covers Pattern copies, feature copies and hole-cutter Places.

4. THE EXACT ROUTE'S CHARGE
- What is charged: a translation charges the coordinates it changes, where they land (sqrt(3)/2 eps x reach). A mirror charges 2(x - c) and its subtraction; a mirror through the origin rounds nothing. A turn charges its six roundings.
- How it adds up: along the worst path of the recipe, axis by axis where no turn follows. The 4 eps x size term is gone from this route and stays on the triangles' route. fitted.standing keeps its name and meaning, and exactdoubt1 is not merged.
- What I checked in the kernel:
  - ops::place -> p5::transform transforms vertices (o + u.x + v.y + w.z), curves, and the surface's control points.
  - Plane::transform re-derives the plane from the moved control points.
  - mirror::mirror computes p - 2((p - o).n)n, which is exact in the other axes.
  - Nothing is worked out across the whole body. The plane's re-derivation is held by the measurement below rather than by a separate charge.
- Measured margin: 217 exact rows (box, hexagonal prism, oblique prism, cylinder, cone, sphere, torus, turned box, big box), each moved, mirrored, turned, and out and back, from 1e3 to 1e10.
  - The largest miss over the whole volume error is 0.288 (sphere out and back at 1e9), a margin of 3.5.
  - Above the integration noise already present at 1e3, the largest share of the move charge is 0.29 (sphere), 0.27 (cone) and 0.21 (cylinder). Flat bodies are at most 0.11.
  - The raw shares of the sphere (624) and torus (47) at 1e3 are that integration noise. It is covered by the existing EXACT_VOLUME_ERROR term (miss 1.45e-6 against an error of 2.8e-5).

5. THE THREE ROWS AND THE SWEEP
Rows, branch against main (engine at f8767b0d):
- 4 m Box moved 100 mm: step 0.01 (error 6.6e-4); main 0.01.
- 2 m Box moved 100 m: step 0.001 (error 3.5e-4); main 0.001.
- The L moved 12.3 m: written 8207857.04, step 0.01; main 0.01.
- 32 Boxes 3 m apart: step 0.001; main 0.001.
- The brief's 0.001 for the 4 m Box is the reviewer's closed form; main itself writes 0.01.
- All four rows are held by moves::a_moved_exact_body_pays_for_its_move_and_not_for_its_size.
Sweep: 410 lines (cubes, slabs and cylinders 1-10 m, the L, the L shelled; ten places and mirrors; both routes). 393 are the same as main and 17 are coarser. All 17 are exact volume only, and the cause is the new move charge, which main does not have:
- cube 2 m and slab 4 m, turned at 12 m or mirrored at 50 m: 0.001 -> 0.01.
- cube 7 m at x 50 m, x 100 m, diagonal 100 m, turned at 12 m, turned in place, mirrored at 5 m and at 50 m: 0.01 -> 0.1.
- slab 10 m, the L and the L shelled, turned at 12 m or mirrored at 50 m: 0.01 -> 0.1.
- Main's errors are 8e-5 to 3.4e-3; the added charge is 9e-4 to 1.3e-2. Example: cube 7 m at x 50 m goes from 3.43e-3 to 5.18e-3, which crosses 5e-3.
- What adds it: for a turn, the six roundings (6 eps x reach x area); for a mirror at 50 m, three roundings where the image lands at about 100 m.

6. COST NEAR THE ORIGIN
Review DE's five ordinary parts, alone, patterned (linear, circular, grid), joined, cut and mirrored, within 100 m, on both routes: 350 lines, every step the same as main.

7. THE TABLE
crates/model/tests/shell_documents/round_trips.rs, generated from CLASS (13 steps).
- Each step sends the body out, removes what stayed there, and brings it back by the same kind of step and by another.
- Places are 1e8, -3.3e8, 4.6e10 and 5.5e12, on both engines, against hand figures. Review DE's six documents (review_de/*.solid.unchecked) are rows.
- 356 rows in 10 tests, all green.
- Red on fc361e7e: 13 rows.
  - Panic line: round_trips.rs:374:5: "Shell 0.05 open 2 sent out by Linear at 45848969577.067345, back by Pattern (mesh, exact false): volume written 7677.776 vs 7677.6 step 0.001"
  - The 13 are 5 Pattern rows, 2 stock-frame rows, and 6 of review DE's documents (bool 3.35e8 written 7677.602, bool 1e10 written 7677.48).

8. THE GUARD
tests::seam::every_bounded_writer_has_a_digit_table is unchanged and green. The walls test now reads the written note text, as the file's first test does; it no longer calls .shown(.

9. TAKE-OUTS (each alone, restored, then green on the full runs)
Red:
- Pattern count: 5 of 96, round_trips.rs:374:5, Linear at 4.6e10 back by Pattern, written 7677.776, step 0.001.
- Stock-frame count: 2 of 32, the stock frame at -3.3e8, written 7677.602, step 0.001.
- Exact route's 4 eps x size put back: moves.rs:180:5, 32 Boxes written at step 0.01 where main writes 0.001.
- Exact route summed over every branch instead of the worst path: same line, error 2.07e-3.
- Walls text put back to round 4's: seam.rs:428:5, "Check none, one and all digits at each writer".
Round 4's seven on the new head, all red:
- Size in f32: places.rs:488:5, centre X written 574438727824.082 against ...824.0847.
- Exact standing set to 0: 32 of 400, moves.rs:141:5, written 7677.776.
- Mirror count alone: 14 of 400, same line.
- Every moved count (early return): 28 of 400, same line.
- Join noise: 4 of 400, refused "could not be trusted".
- Cells slack: places.rs:424:5, 35 rows.
- App world_centre: walls.rs:574:5, centre X at 1e13 with doubles 0.00195 apart.
Green alone: the Revolve, Hole, Blend and ShellTurn counts.
- In every row, the body they move is next joined, moved, or taken to a frame at the same reach by a step that is counted. One count at reach p (sqrt(3)/2 eps p, which is 0.87-1.7 ulp) pays for more than one real rounding (at most 0.5 ulp).
- Hole: the stock frame takes the cutters from p, and that subtraction is exact by Sterbenz, so its count pays for the cutters' own move.
- I found no document a person can make in which one of these is the only far step, so none of the four has a red test.

10. RUNS
All with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline, one at a time. Before each app run I read the app count in a call of its own.
- Model shell_documents + shell_walls: start 05:50:17, exit 0, 22 + 3 passed, 298 s.
- Engine whole crate: start 05:55:32, exit 0, 54 binaries, 532 passed, 0 failed, 1619 s.
- App mass_properties:: and export:: (count 1): start 06:22:53, exit 0, 66 passed, 982 s.
- App 25 guard filters (count 1): start 06:39:35, exit 0, 136 passed, 322 s.
- tools/gate/volumes.sh: start 06:46:17, exit 0, 39 bodies all as recorded, 74 s.
- Table final: table-3 started 04:52:57 (119 s, green); the built-out-there part in table-4 started 04:55:37 (552 s, green).
- Table on fc361e7e: start 05:44:48, exit 101, 13 red, 288 s.
- Take-outs ran 05:05-05:32, 06:45:26 (world_centre, count 0) and 06:45:52 (seam, count 0).
- After the model run I edited comments only, in round_trips.rs and moves.rs. I recompiled and ran two of those tests at 06:47:40: green.
- Figures that move: the 17 sweep rows are probe bodies and appear nowhere in the repository. The demos' volume figures are small parts near the origin, where nothing changed. I searched the repository, app/ and demos/ included, for every changed figure; it appears only in the new tests.

11. NOT RUN
The model's whole crate, the kernel crates and the demos, as the brief allowed. The margin was measured only on the branch, and only rows the kernel built exactly count.

12. STATE
- git log --oneline --first-parent fc361e7e..HEAD:
  40d617b9 shellwalls1 round 5 (N-666) ...
  3b2af466 Merge branch 'main' into shellwalls1 (130 commits of main)
- git status --short is empty.
- The temporary probe crates/model/tests/zz_r5_probe.rs is removed; a copy is in my scratch folder.
- Nothing of mine is still running. I did not touch b34obtjrj.

Logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r5/logs/ and the take-out logs in /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r5/takeout/.
