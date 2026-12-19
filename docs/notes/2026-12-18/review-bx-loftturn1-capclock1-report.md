# Review BX of loftturn1 (`f74accf9`) and capclock1 (`024854ea`): the Opus reviewer's report

Handed back on 2026-12-18 at 20:36; saved here at 20:37. The reviewer's report file, kept as it came. Its logs and probes are in `review-bx-evidence/` beside this note where copied (not the 54 MB trace), and whole in
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bx/`, which a reboot clears.

---

**loftturn1 (`f74accf9`): Clean by N-101. capclock1 (`024854ea`): Clean by N-101.** Neither branch weakens a test. Every figure in `loftturn1` matches my own hand arithmetic, and every take-out I made goes red. Three findings sit outside the branches, against `main` and against the scope N-444 gave `capclock1`: (1) one engine refusal test, outside the 120 the engineer measured, fails when the first allowance is 1 s; (2) at least three model tests assert an exact body straight from a first-allowance build that costs 1.27 to 1.37 s of CPU; (3) the brief places the `cap.rs` change "inside the test module", but it is a `#[cfg(test)]` function at file level, outside that module. Details below.

# Review BX: `loftturn1` and `capclock1` (Opus reviewer), 2026-12-18 17:56 to 20:33 PST

Worktrees: `/Users/edwardtan/git/solid-new/.worktrees/new/agyB` (`loftturn1`, head `f74accf9`) and `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (`capclock1`, head `024854ea`). Both branches are one commit on `main` `df78d684`. Every cargo command ran with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release. The `solid` binary was never started. Evidence (logs, scripts, the probe test) is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bx/`.

## loftturn1

### What I checked and how
- I read the whole diff. It adds 210 lines to `crates/engine/tests/loft_frames.rs` and nothing else (`git diff df78d684 HEAD -- crates/engine/src` is empty).
- I worked every figure by hand (next section).
- I repeated the engineer's take-out and made six more faults. For each one I ran the test as written, plus a probe of mine (`review_bx_cells.rs`, a copy of the test that reports every one of the 24 cells instead of stopping at the first failure). I put the probe in the worktree's `tests/`, ran it, and deleted it; a copy is kept as `review_bx_cells_final.rs` in my folder.
- No clock (item 4): every build is `engine.build_within(&solid, hang())` (loft_frames.rs:325), and `hang()` reads `tools/gate/hang-seconds` (900). The test has no `Instant` and asserts no elapsed time.

## My arithmetic for `loftturn1` (worked from the rectangles as the test states them)

First rectangle, as drawn "ccw": (25,-5), (41,7), (35,15), (19,3).
- Sides: (41,7)-(25,-5) = (16,12), length 20, direction (4/5, 3/5); (35,15)-(41,7) = (-6,8), length 10, direction (-3/5, 4/5); (19,3)-(35,15) = (-16,-12); (25,-5)-(19,3) = (6,-8). A 20 x 10 rectangle, area 200.
- Centre: ((25+41+35+19)/4, (-5+7+15+3)/4) = (120/4, 20/4) = (30, 5).
- "cw": (35,15), (41,7), (25,-5), (19,3): edges (6,-8), (-16,-12), (-6,8), (16,12): the same four corners, the other way round. Its first side (6,-8)/10 = (3/5,-4/5) makes the turn -53.13 deg where "ccw" makes +36.87 deg, so the two directions exercise two different turns.

Second rectangle "ccw": (22.5,-10), (46.5,8), (37.5,20), (13.5,2).
- Offsets of the first from (30,5): (-5,-10), (11,2), (5,10), (-11,-2); times 1.5: (-7.5,-15), (16.5,3), (7.5,15), (-16.5,-3); plus (30,5): (22.5,-10), (46.5,8), (37.5,20), (13.5,2). Matches. Sides (24,18) = 30 and (-9,12) = 15: area 450. Centre (120/4, 20/4) = (30,5).
- "cw": (37.5,20), (46.5,8), (22.5,-10), (13.5,2): same corners reversed.

Volume: corresponding corners of two similar, concentric, parallel rectangles 40 apart give a frustum of a pyramid:
V = h/3 (A1 + sqrt(A1 A2) + A2) = 40/3 (200 + sqrt(90000) + 450) = 40/3 x 950 = 38000/3 = 12666.6666667. The test's 12666.666667 is 3.3e-7 off the true value, inside its 1e-5.

Local bounds (the side faces are ruled between corresponding corners, so the extremes are at corners):
u in [min(25,41,35,19,22.5,46.5,37.5,13.5), max(...)] = [13.5, 46.5]; v in [min(-5,7,15,3,-10,8,20,2), max] = [-10, 20].

World mapping from the plane conventions documented on `Plane` (`crates/engine/src/sketch.rs:26-33`), not from the code under test:
- Xy: u=+X, v=+Y, n=+Z: (u,v,h) -> (u, v, h).
- Xz: u=+X, v=-Z, n=+Y (X x -Z = +Y, right-handed): (u,v,h) -> (u, h, -v).
- Yz: u=-Z, v=+Y, n=+X (-Z x Y = +X): (u,v,h) -> (h, v, -u).
The second section's position (40 or -40 along the plane's normal, `[0,0,±40]`, `[0,±40,0]`, `[±40,0,0]`) gives h = ±40.

| Plane, side | Bounds by hand | Test (loft_frames.rs) |
| --- | --- | --- |
| Xy above | [13.5,-10,0]..[46.5,20,40] | line 220: same |
| Xy below | [13.5,-10,-40]..[46.5,20,0] | line 236: same |
| Xz above | x [13.5,46.5], y [0,40], z=-v [-20,10] | line 252: [13.5,0,-20]..[46.5,40,10] |
| Xz below | y [-40,0] | line 268: same |
| Yz above | x [0,40], y [-10,20], z=-u [-46.5,-13.5] | line 284: [0,-10,-46.5]..[40,20,-13.5] |
| Yz below | x [-40,0] | line 300: same |

Corners: Xz: (25,-5)->(25,0,5), (41,7)->(41,0,-7), (35,15)->(35,0,-15), (19,3)->(19,0,-3); at y=±40: (22.5,±40,10), (46.5,±40,-8), (37.5,±40,-20), (13.5,±40,-2). Yz: (0,-5,-25), (0,7,-41), (0,15,-35), (0,3,-19); at x=±40: (±40,-10,-22.5), (±40,8,-46.5), (±40,20,-37.5), (±40,2,-13.5). Xy: (u,v,0) and (u,v,±40). All 48 written corners (lines 222-310) agree with mine.

No figure in the test is computed by the code it tests. Corners, bounds and volume are literals (loft_frames.rs:185, 202-312). The test calls neither `plane_axes` nor `SketchFrame::axes`.

### Take-outs (each made in agyB with nothing else running there, run, then put back with `git checkout --`)

| Fault | Edit | New test (first failing line) | Cells failing (probe) | `parallel_rectangles_need_not_follow_either_grid` |
| --- | --- | --- | --- | --- |
| F1 turn's sign flipped (the brief's take-out) | `loft.rs:136` `-axis[1].atan2(axis[0])...` | FAILED at `loft_frames.rs:334:21`: `Xy above first=ccw second=ccw: bounds [-3.299999999999999, -42.4, 0.0]..[29.700000000000003, -12.399999999999999, 40.00000000000001] != [13.5, -10.0, 0.0]..[46.5, 20.0, 40.0]` (the engineer's line and figures, exactly) | 24 of 24; 8/8 corners missed in each | **passes** (which is why the test exists) |
| F2 turn dropped | `loft.rs:136` turn `0.` | FAILED `334:21`, `bounds [12.0, -21.5, 0.0]..[42.0, -6.5, 40.0...]` | 24 of 24 | fails (`loft_frames.rs:157:13`) |
| F3 axes exchanged | `loft.rs:136` `axis[0].atan2(axis[1])` | FAILED `334:21`, `bounds [12.4, -3.3, 0.0]..[42.4, 29.7, 40.0]` | 24 of 24 | fails (`157:13`) |
| F4 sign wrong on Xz only | `recipe.rs:433` `-turn` when `plane == Xz` | FAILED `334:21`, first cell `Xz above first=ccw second=ccw` | the 8 Xz cells, all others pass | passes |
| F5 sign wrong only when the second section is below | `loft.rs:136` `-angle` when `height < 0` | FAILED `334:21`, first cell `Xy below first=ccw second=ccw` | the 12 "below" cells | passes |
| F6 sign wrong on Yz only (my addition) | `recipe.rs:433` `-turn` when `plane == Yz` | FAILED `334:21`, `Yz above first=ccw second=ccw` | the 8 Yz cells | passes |
| F7 turn about world Z instead of the plane's normal (my addition) | `recipe.rs:433` `rotate = [0., 0., turn]` | FAILED `334:21`, `Xz above ...` | the 16 Xz and Yz cells | passes |

Logs: `lt-F*.log`. In every fault the failure is on content: the bounds, and 8 of 8 corners. No volume or exactness assertion ever failed. Under F1, F4, F5, F6 and F7, `main`'s own Loft test still passes, so the new table is the only thing that catches those faults.

### One step to the side: what the table would not catch
- The first section is always at the origin with no rotation (loft_frames.rs:191-196, 321). A turn composed in the wrong order with the frame's placement, or turned about the wrong point, would be invisible while that placement is the identity. My probe `review_bx_cells_shifted` moved both sections by (3,7,11) and passed 24 of 24 on the branch (`lt-shifted.log`). So the code is right there today, but nothing in the table holds it.
- No cell uses a frame `rotation` other than zero, and none uses an `Outline::Rect` in a rotated frame (the other route `parallel_rectangles_need_not_follow_either_grid` takes).
- The second section's draw direction never changed a cell's outcome in any of my seven faults, because the turn comes from the first rectangle only. It would matter to the side naming (`sides`, `origins.loft_sides`), which the table does not assert. Face orientation is not asserted either.
- Volume, bounds and corners are all that is held. A fault that keeps those three would pass, but any change to the ruled side faces between the same corners would also change the volume.

### Findings on loftturn1
None.

## capclock1

### 1. Nothing but the wait changed
I read the whole `git diff main...capclock1` (6 files, +58 -17). Every change is one of three things: `engine.build(x)` becomes `engine.build_within(x, LAST_ALLOWANCE)` in `src` (or `build_within(x, hang())` in `tests/`); a `hang()` helper is added (same form as `fitted_edges.rs:17`); or an import changes (`LAST_ALLOWANCE` added and `Engine` dropped in `cap.rs`; `Duration` added in five files). No assertion is removed or weakened, no expected figure changes, and no production code changes. Building the branch prints no warnings.
- About the brief's "in `cap.rs` the change is inside the test module": the changed function `a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop` (cap.rs:110-168) is a `#[cfg(test)] #[test]` item at file level, after `mod tests` closes at cap.rs:108. That placement is the same on `main`. It is compiled only for tests, so this is still no production change; the brief's wording is what is inexact.
- I listed every build call inside the ten tests and in `check_draft`. All of them are now `build_within`. No first-allowance build is left in any of the ten.
- `exact_limits.rs:88-89` keeps its `Instant::now()` and prints `start.elapsed()` but asserts nothing on it. That is `main`'s code, unchanged.

### 2. The same bodies by the same route
- `build` (mesh_engine.rs:500-543): a solid that needs pick resolution goes to `build_named(first_allowance)`, with a retry at `LAST_ALLOWANCE` when holes are unfinished. Any other solid goes `exact_until(FIRST_ALLOWANCE)` and, if not Ready, `build_preview`.
- `build_within` (mesh_engine.rs:401-408): a solid that needs pick resolution goes to `build_named(allowance)`. Any other solid goes `build_preview`, then `refine_for`, then `exact_until(allowance)`.
- So the only difference is when the preview is built (before the exact attempt rather than after it), and the allowance. A Ready exact mesh is returned as is in both. `Unsupported(Some(reason))` gives `settled(preview, reason)` in both. A preview error gives `finish_error(e, why)` in both.
- The route of each of the ten, from `needs_pick_resolution` (names.rs:286-290):
  - `NodeTag::new` has no picks, no capture and no legacy, so a plain tag does not change the route.
  - `Shell.open` face picks are not on the list.
  - Only `exact_limits`' "bolt holes" cases (a `Holes` with n entries, so `needs_placement` is true) go by `build_named`, and they did so before as well.
  - Every other case is plain, before and after. **None of the ten changed route.**
- The not-exact assertions keep their meaning. `check_draft(true)` asserts `!exact` with the reason "selected shell opening", and `exact_limits` at n = limit+1 asserts the reason "more than 12 ...". Both are refusals, which a longer allowance cannot turn exact.

### 3. Take-outs (in reviewP, `FIRST_ALLOWANCE` edited at mesh_engine.rs:16 and put back; `main`'s test files put in with `git show main:<file> > <file>` and put back with `git checkout --`)
I did all ten, not only three.

| Run | `cap.rs` | exact.rs (3) | shell_offset.rs (3) | names.rs | shell_round.rs | exact_limits.rs |
| --- | --- | --- | --- | --- | --- | --- |
| allowance 0, branch's tests (18:03) | ok | 3 ok | 3 ok | ok | ok | ok |
| allowance 0, `main`'s tests (18:04) | FAILED `cap.rs:149:5` `input.exact && wrong.exact` | FAILED `exact.rs:131:9`, `180:5` `mesh.exact`, `514:9` | FAILED `shell_offset.rs:40:13`, `67:13` (reason not "selected shell opening"), `102:5` | FAILED `names.rs:415:9` | FAILED `shell_round.rs:71:9` | FAILED `exact_limits.rs:87:13` `copies 9` left false right true |
| allowance **1 s**, `main`'s tests (18:04, mine) | FAILED `149:5` | FAILED `131:9`, `199:5` (the rounded block), `514:9` | FAILED `40:13`, `67:13`, `102:5` | FAILED `415:9` | FAILED `71:9` | **ok** (measured 1.07 s: at the edge) |

The failing lines are the engineer's. The 1 s run stands for a machine five times slower: 9 of the 10 fail on `main`'s version, and the tenth is the one measured at 1.07 s. That fits the table.

### 4. The table, re-measured my own way
`SOLID_ENGINE_TRACE=1` (the engine's own trace, mesh_engine.rs:579-590: process CPU per build), each test alone, `--test-threads=1`, branch head, allowance as on `main`, run twice each (`cpu-run2.log`, 18:02, load about 37):

| Test | Engineer (largest attempt) | Mine (largest build, two runs) | Ratio |
| --- | ---: | ---: | ---: |
| `the_same_frustum_as_a_primitive_has_the_same_offset_volume` (over 1 s) | 3.398 s | 3.782 / 3.605 s | 1.06 to 1.11 |
| `extrusion_end::cap::a_through_nick_...` (over 1 s) | 4.159 s | 3.234 / 3.367 s (second build 2.07 s) | 0.78 to 0.81 |
| `a_gusset_conforms_to_a_drafted_circular_extrusion` (0.25 to 1 s) | 0.620 s | 0.656 / 0.670 s | 1.06 to 1.08 |
| `rounded_sketch_makes_an_exact_open_enclosure` (under 0.25 s) | 0.159 s | 0.121 / 0.124 s | 0.76 to 0.78 |

All within a factor of two. The table's split (10 over 1 s, 14 between 0.25 and 1 s, 96 under, 120 rows) is as the hand-back says, and its ten are the ten repaired.

### 5. One step to the side
(a) **Engine crate, outside the 120: a refusal test at risk (a fault of `main`, outside N-444's scope).**
- I ran the engine's whole crate on the branch with `FIRST_ALLOWANCE` at 1 s (18:05 to 18:13): 466 passed, 1 failed.
- The failure is `crates/engine/tests/finish.rs:573` `the_rounds_of_a_finished_box_meet_without_edges_for_a_later_chamfer`, panicking at `finish.rs:584:9` with "Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again." where the test expects "no sharp edges".
- It is one of the engineer's 22 refusal tests, which N-444 left out of the measurement as failing "only when the allowance is nothing". Measured alone at 5 s it takes 6.1 s of process CPU: two Fillet builds of 1.5 to 1.9 s each, plus two Chamfer attempts of about 1.2 to 1.4 s each that refuse only after the Fillet is built. A refusal that arrives after the allowance is reported as a timeout (the engineer's `timeoutmask1` finding). So this test belongs to the same class: on a core 4 to 5 times slower it fails at the real 5 s.
- It is not a fault of the branch, and the brief did not ask for it to be repaired. I did not try `build_within` on it.

(b) **Model crate: measured, not only read.**
- I ran the model's whole crate on the capclock1 tree with the trace on, four tests at a time, output kept per test (`--show-output`). 914 passed, 0 failed, 4 ignored, 18:14 to 20:15. The trace figures from that run are process-wide, so they over-count when tests run in parallel.
- I crossed the tests that showed a build over 1 s with the ones that call a first-allowance `.build(` and mention `.exact` (`model-candidates.txt`).
- Then I re-ran five alone, single-threaded (20:16). Three are confirmed: they assert an exact body straight from `MeshEngine::new().build(..)` with a build over 1 s:
  - `crates/model/tests/lasting_faces.rs:248` `each_flat_face_on_the_three_saved_parts_resolves_to_itself`: builds at 0.53, 1.30 and 1.27 s; `assert!(mesh.exact)` at line 255.
  - `crates/model/tests/lasting_faces.rs:371` `the_old_clevis_rim_acquires_its_unique_name_on_the_next_edit_only`: builds at 1.33 and 1.28 s; `assert!(mesh.exact)` at lines 377 and 385.
  - `crates/model/tests/names.rs:237` `requesting_names_keeps_the_flange_samples_validated_exact_body`: one build at 1.37 s; asserts `mesh.exact` (line 247).
- Not confirmed: `patterns.rs` `a_cut_copy_that_only_touches_the_bracket_leaves_it_exact_as_it_was` (largest build 0.58 s alone, so under 1 s), and `round_part_dimensions.rs` hub keyway (one build of 1.98 s, but through the test's `query` helper, whose engine path I did not trace).
- Other candidates from the crossed list, not re-measured alone: `exact_profiles.rs` (pillow blocks, turned profiles), `refgone.rs` `h1_...`, `lasting_faces.rs` clevis pin and slotted base, `attached_tests.rs` (two tests), `loft_grids.rs` `old_points_...`, `step_seams.rs` (two), `sketch_holes.rs` `four_points_...`, `linear_grid.rs`, `review_h_grid.rs`, `imported_step.rs`, `command_picks.rs`, `extrusion_tests.rs` `up_to_next_...`, `src/tests.rs` `exact_primitive_volumes_...`, `step_round.rs`, `plane_projections.rs`, `round_part_dimensions.rs` mirrored rim. All are in `model-candidates.txt` with their parallel-run figures.

(c) **App (read only, not run).** `app/` has 248 lines of the form `MeshEngine::new().build(`. My scan found 189 places in model and app (plus viewport and worker) where a `.build(` is followed within ten lines by an `.exact` assertion (`side-scan.txt`). Some app tests already use `build_within(.., GATE_WAIT)` (for example `app/src/patterns/tests.rs:55`, `app/src/edge_edit/tests.rs:94`); many do not. Heavy-looking places I read:
- `app/src/edge_edit/tests.rs:26` (`exact_input` helper)
- `app/src/features/cut_part_tests.rs:179, 190, 199` (sheave revolve cut)
- `app/src/patterns/tests.rs:1669, 1683` (Hole then Fillet, then patterned)
- `app/src/part_sketch/tests.rs:153` (Fillet)
- `app/src/sections/tests.rs:559` (drafted boss)

Their CPU is not measured.

### Findings on capclock1
None against the branch.

## Faults of `main`, apart from the branches
1. `crates/engine/tests/finish.rs:573-588`: the refusal in this test arrives after 1.2 to 1.4 s of exact CPU, and with a 1 s first allowance it reads "Exact geometry timed out" (run above). It is the same at-risk class as the ten, but it is in the refusal group N-444 left out, and it ties to `timeoutmask1`.
2. `crates/model/tests/lasting_faces.rs:248` and `:371`, `crates/model/tests/names.rs:237` assert exact from first-allowance builds of 1.27 to 1.37 s. More model and app candidates are listed in 5(b) and 5(c).
3. (Wording) The brief says the `cap.rs` change is inside the test module. It is a file-level `#[cfg(test)]` function (cap.rs:110), as it is on `main`.

## Probes I did not run, and why
- The model's whole crate with a 1 s first allowance (which would list every model test at risk at once). It is a second two-hour run on this loaded machine, and the per-test trace already found three.
- The app's crate in any form: about 40 minutes or more, and the brief allowed a list by reading. The 5(c) candidates are not measured.
- Re-measuring alone the other model candidates in 5(b): time, after a two-hour model run.
- Whether `build_within` actually repairs `finish.rs:573` (it is not this branch's work).
- A take-out for loftturn1 that composes the turn with a non-identity frame placement in the wrong order: no small edit expresses it. I probed the code instead (24 shifted cells pass), and the table's gap is listed above.
- loftturn1 with a non-zero frame rotation or an `Outline::Rect` first section: not probed.
- The `testtime` feature: I measured with the engine's `SOLID_ENGINE_TRACE` instead, because `testtime` needs the app harness to open its file.
- Demos, volumes, `solid-viewport`, the source guards (no file under `app/` or `crates/viewport/` changed), the `solid` binary: not part of this review.

## Runs

| Command | Where, condition | Start, end | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `cargo test ... -p solid-engine --test loft_frames --test review_bx_cells -- --nocapture` | agyB, head + my probe | 17:58:47, 17:58:52 | 0 | 4 + 1 | 0 | 0 | 4.5 wall |
| same, seven faults F1 to F7 (`takeout.sh`) | agyB, one fault each, put back | 17:59:07, 18:00:08 | 101 each | 3 / 2 / 2 / 3 / 3 / 3 / 3 of loft_frames | 1 / 2 / 2 / 1 / 1 / 1 / 1 | 0 | 5 to 9 each |
| `cargo test ... --test review_bx_cells` (with the shifted probe) | agyB | about 18:01 | 0 | 2 | 0 | 0 | 0.41 test |
| ten tests by binary (`ten.sh`) | reviewP, allowance 0, branch's tests | 18:03:22, 18:04:13 | 0 | 10 | 0 | 0 | 37 test |
| same | reviewP, allowance 0, `main`'s tests | 18:04:21, 18:04:35 | 101 | 0 | 10 | 0 | 1.3 test |
| same | reviewP, allowance 1 s, `main`'s tests | 18:04:46, 18:05:23 | 101 | 1 | 9 | 0 | 18.6 test |
| four tests alone, engine trace (`cpu.sh`), twice | reviewP, head | 18:02:40, 18:03:00 | 0 | 8 | 0 | 0 | 20 wall |
| `cargo test ... -p solid-engine --no-fail-fast` | reviewP, allowance 1 s, branch's tests | 18:05:39, 18:13:48 | 101 | 466 | 1 | 0 | 488.81 |
| `finish` test alone, trace, twice | reviewP, head | about 18:14, before the model run | 0 | 2 | 0 | 0 | 6.2 / 6.1 |
| `SOLID_ENGINE_TRACE=1 cargo test ... -p solid-model --no-fail-fast -- --show-output` | reviewP, head | 18:14:54, 20:15:45 | 0 | 914 | 0 | 4 | 7251 wall |
| five model tests alone, trace | reviewP, head | 20:16:25, 20:16:44 | 0 | 5 | 0 | 0 | 19 wall |
| **`cargo test --release --offline -p solid-engine --no-fail-fast`** | **agyB, head `f74accf9`, everything put back** | 20:17:05, 20:24:12 | 0 | 468 | 0 | 0 | 426.33 |
| **`cargo test --release --offline -p solid-engine --no-fail-fast`** | **reviewP, head `024854ea`, everything put back** | 20:24:30, 20:33:14 | 0 | 467 | 0 | 0 | 523.49 |

(The final runs differ by one test: loftturn1 adds one.)

## End state (20:33:30)
- `git status --short` in agyB: empty.
- `git status --short` in reviewP: empty.
- Nothing committed. Nothing of mine is left running.
