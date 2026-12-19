# loftflip1 stage 2

Local branch `loftflip1` from `486ba0bf`. Test commit `174b8dd1`, repair `da8dea40015bff8fa83a2f7706df11c4294d692c`. Production code is confined to the engine. No vendor, file-format or recorded volume change. Changelog under v0.34.6. Nothing pushed.

**One ordering case remains open.** The engine gets the right order once it has the two frames. A new Loft issued immediately on opening the two unconsumed sketches can reach the sort before a face-based Plane has a frame. In `ordering0.solid`, selecting Sketch 2 then Sketch 3 saved [3, 5]. After selecting Sketch 3 and reading its Properties first, the same selection saved [5, 3] in `ordering1.solid`, the correct order from z = −40 to 0. Both read 17132.152 mm³. In the opposite selection order both saved [5, 3]. The number is right, the first side parent can differ. The files, trace and full nodes are in stage2. This was observed outside the resolved-frame table. The old-build files also saved [3, 5]. I requested scope to address the app worker and kept production within the engine as briefed.

`crates/model/src/document/sketch/sections.rs:16–30,65–85` falls back to the item's placement when no frame is available. Both placeholder and Front origins can be zero. `app/src/sections.rs:35–47,89,132–148` passes the candidate to the worker, then commits the order already in Kind. The worker resolves the support for the geometry. The engine cannot recover a missing height from the two placeholder placements at sort time, or rewrite the separately held model Kind at build time. A follow-up should resolve the supports on that worker before choosing the pair order for both Kind and geometry. It should include the cold-open selection in both orders. Resorting saved Lofts would break existing references.

## Repair and table

* `crates/engine/src/exact/recipe.rs:417`, `exact/recipe/loft.rs:48,77,181`. Keep section validation. Project the displacement onto the first normal for the signed gap. Dot the other two grid axes and displacement into the first plane for the drawing. Circles keep their radii. The existing facade already takes two sketches and two heights in one plane. Rectangles use a common side direction, with a rotation back for oblique sides. The first outline supplies the map to its original curves through loft_rectangle. Sweep alone keeps the perpendicular-path check at recipe.rs:971.
* `crates/engine/src/sketch.rs:395` compares closed boundaries at any start vertex in either direction, checking the actual arc midpoint. Identical traces use the existing prism path. `crates/engine/src/sections.rs:33` chooses the positive dominant component of a new pair's plane normal, breaking ties X, Y, Z. Three or more sections and the order in a file are unchanged. Names still use the section at each cap and the first section's own line or arc along each side.
* `crates/model/tests/loft_grids.rs` builds 17 × 17 × 3 × 4 × 2 × 2 = 13,872 same-axis cells and 288 crossed-axis controls. The drawings specify the expected stations, projected curve identities and section IDs by hand. The display worker's final answer is checked. No comparison against another generated body supplies a name or figure. The first baseline did fresh support setup per cell. The final test reopens an empty pair for each drawing and still rebuilds its dependencies. The unchanged take-out count confirms agreement.

| Result | Main | Repaired |
|---|---:|---:|
| Exact | 2700 | 8550 |
| Supported pair built approximately | 5850 | 0 |
| Approximate by outline | 5130 | 5130 |
| Refused | 480 | 480 |
| Wrong displayed volume | 0 | 0 |
| Wrong first section for a newly issued command | 4080 | 0 |
| Wrong first-side parent against the plain offset, on exact results | 590 | 0 |
| Wrong reason on the 5130 | 5130 | 0 |

The last checks overlap. Of the 480 refusals, 192 say “Two loft sections lie on the same plane.” and 288 say “The loft section planes must be parallel.” The 590 double-negative exact cases expose a conflict between matching a new plain-offset command and retaining the old command's negative direction. The new command takes the plain-offset direction. A separate file round trip for **all 590** kept the old first section, sides, caps and volume. The other formerly exact cases already agreed. No conversion on opening.

With gap h and scales 8 and r (8 or 15), volume is h times (64 + 8r + r²)/3 times π for circles, 2 for rectangles, 1 + π/4 for slots, 2 + π/2 for D. Lateral centre offset does not affect this integral. Exact figures must agree within 0.0005 mm³, approximate readings within one shown step. For 40 mm and diameters 16 and 30, the hand value is 17132.151937576342.

## Removal checks

I restored the three pre-repair engine files from 486ba0bf while keeping the tests, disconnected the added module by that restoration, and restored the committed files after the run. `without-engine.txt` reports 2700 exact, 5850 missing exact, 4080 order differences, 590 side-parent differences, 5130 words and zero volume errors. The old-point test also failed on content. The stored-order control passed. Initial red runs are `red.txt` and `red-engine.txt`. The latter failed all three focused tests including rotated rectangles and a reversed arc.

The reason match in `crates/engine/src/exact/recipe/loft.rs:8–31` has no default arm. Replacing each sentence in turn with the old aligned-sections claim failed the corresponding assertion in `why_a_loft_still_needs_triangles`. Each run had one failed, zero passed and zero ignored. No failure above was a timeout.

| File | Expected sentence | Seconds |
|---|---|---:|
| without-words-0.txt | an exact loft needs two sections | 3 |
| without-words-1.txt | an exact loft needs a gap from 0.05 to 100000 mm | 5 |
| without-words-2.txt | a loft between a round and a straight-sided section uses triangles | 6 |
| without-words-3.txt | an exact loft needs the sides of the rectangles to be parallel | 6 |
| without-words-4.txt | an exact loft needs identical outlines here, directly in line | 4 |

## Real files and windows

`old.py` used the baseline app's tools on copies of the tester's stock and sketches. `read.py` reopened the saved files on each build. All 11 `parts/old-*.solid` matched the corresponding `parts/final-*.solid` byte for byte after Save. See `reopen-main.txt`, `reopen-all.txt` and the full node JSON. The flipped Loft originally read about 17130 and now reads 17132.152 mm³. No old point acquired a name in the file.

| Suffix | Baseline | Final mm³ or result |
|---|---|---|
| fillet | about 20000 | 17104.796, small rim |
| fillet-back | about 20000 | 17017.324, large rim |
| chamfer | about 17100 | 17115.182, small rim |
| chamfer-back | about 17100 | 17068.436, large rim |
| pattern | about 51400 | 51396.456, three copies |
| cut | about 64600 | 64570, consistent with the brief's 64570.433 |
| shell | about 6000 | about 6000, “the exact kernel could not offset the shell walls inward by 2 mm” |
| fixed | Sketch 4 (fixed) | “Parallel to Front, 0 mm from it; fixed, does not follow the part”, area 12.566 mm² |
| plane | “A plane needs a named flat face on an exact body” | No Plane could be saved on the approximate cap. Bare Loft reopened exact. |
| plane_control | Plane 3 on the exact control | Reference plane retained |
| attached | Sketch 5 on the exact control | “Sketch on the section cap of Loft 1”, area 12.566 mm² |

The saved edge points were (42, 10, 0) and (35, 10, −40) to displayed precision. For the finish controls, use distance z inward from each cap, local wall radius r + kz and k = ±7/40. For a round of radius t the arc centre is (r + t(k − √(1+k²)), t). It meets the wall at z = t(1 − k/√(1+k²)). Integrate π times radius squared using the arc for the 2 mm Fillet and the chord between tangencies for the 1 mm Chamfer. `hand.py` and `hand.txt` give 17104.795530, 17017.324415, 17115.181897 and 17068.435913 respectively. The stored-point regression also checks the fixed sketch stays at zero when the part moves.

`windows-final.txt`, `*Final*.json`, `pics/` and `parts/` record new commands in hidden windows. Top and a Plane +40, Front with the back-face Plane at −40, a 37° grid turn, and a +27 mm grid shift with a −27 mm local centre all gave 17132.152 mm³. Each small rim Fillet of 2 mm read 17104.796. I undid the finish, made a Plane from the cap, undid that Plane and made a new Ø4 sketch on the cap. Each Plane said “Created Plane 2 from the section cap of Loft 1” (Plane 1 on turn and shift). Each sketch said “Sketch on the section cap of Loft 1”. Moving the Loft moved the sketch from 0 to 5 mm in Y on Top and Z for the others. The D drawing in `approxFinal` stayed at about 39000 mm³ and said “approximate: an exact loft needs identical outlines here, directly in line”.


## Runs and limits

All commands were run in reviewP, offline release, with CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. Wall seconds come from /bin/date. See runs.tsv, summary.txt and the matching .txt outputs. The final table run is also included in the whole model run. Counts are per invocation.

| Final command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | success | 0 | — | 23 |
| `cargo test --release --offline -p solid-model --test loft_grids -- --nocapture` | 3 | 0 | 0 | 859 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 467 | 0 | 0 | 472 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 914 | 0 | 4 | 6772 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38 | 0 | 0 | 84 |
| `cargo test --release --offline -p solid -- patterns:: finish:: features::` | 222 | 0 | 0 | 284 |
| `tools/gate/volumes.sh` | 39 | 0 | 0 | 144 |
| `tools/gate/demos.sh` | 34 | 0 | 0 | 931 |

The volume gate reported 39 bodies compared, zero unexamined, all as recorded. The only recorded Loft row is samples/handle-and-funnel.solid, the round-to-straight case. Its reason and approximate status stayed the same. No tolerance change.

I did not run the app's whole crate, delegated to the architect, or force the four ignored model measurements (measure_the_designers_new_features, measure_the_knobs_reversed_hole_to_next, where_the_time_goes, five_thousand_mapped_gauges). No missed cells in the requested table. I could not save a Plane made from the old approximate cap. I did not change the app to address premature ordering or run the entire matrix with unresolved supports. Compatibility probes cover the saved parts listed here, not every possible downstream feature chain.

**Other run details.** Baseline build of the app and remote succeeded in 16 s (base-build.txt). The initial UI reader used the plain Sketch 4 label and failed to find Sketch 4 (fixed). The final reader initially caught an accessibility node being replaced. I corrected the label and retried on an observable complete tree. Both full reruns passed. The first engine compile reported a moved closure. Borrowing it fixed compilation. The baseline and deliberate removal failures below are content failures. Early UI measurements without a timed wrapper have their traces and no wall-time assertion.

| Run | Command | Exit | Seconds |
|---|---|---:|---:|
| reopen-base | `python3 -u $STAGE/read.py before` | 1 | 13 |
| reopen-main | `python3 -u $STAGE/read.py main` | 0 | 23 |
| red | `cargo test --release --offline -p solid-model --test loft_grids -- --nocapture` | 101 | 688 |
| red-engine | `cargo test --release --offline -p solid-engine --test loft_frames` | 101 | 2 |
| stored-main | `cargo test --release --offline -p solid-model --test loft_grids stored_reversed -- --nocapture` | 0 | 17 |
| first-engine | `cargo test --release --offline -p solid-engine --test loft_frames` | 101 | 4 |
| first-probes | `cargo test --release --offline -p solid-engine --test loft_frames` | 0 | 11 |
| first-build | `cargo build --release --offline -p solid -p solid-remote-client` | 0 | 14 |
| reopen-first | `python3 -u $STAGE/read.py first` | 0 | 46 |
| windows1 | `python3 -u $STAGE/windows.py 1` | 0 | 55 |
| first-table | `cargo test --release --offline -p solid-model --test loft_grids -- --nocapture` | 0 | 347 |
| points | `cargo test --release --offline -p solid-model --test loft_grids old_points -- --nocapture` | 0 | 5 |
| bounds | `cargo test --release --offline -p solid-engine --test loft_frames` | 0 | 7 |
| without-words-0 | `cargo test --release --offline -p solid-engine --test loft_frames why_a_loft_still_needs_triangles -- --exact` | 101 | 3 |
| without-words-1 | `cargo test --release --offline -p solid-engine --test loft_frames why_a_loft_still_needs_triangles -- --exact` | 101 | 5 |
| without-words-2 | `cargo test --release --offline -p solid-engine --test loft_frames why_a_loft_still_needs_triangles -- --exact` | 101 | 6 |
| without-words-3 | `cargo test --release --offline -p solid-engine --test loft_frames why_a_loft_still_needs_triangles -- --exact` | 101 | 6 |
| without-words-4 | `cargo test --release --offline -p solid-engine --test loft_frames why_a_loft_still_needs_triangles -- --exact` | 101 | 4 |
| without-engine | `cargo test --release --offline -p solid-model --test loft_grids -- --nocapture` | 101 | 377 |
| reopen-final | `python3 -u $STAGE/read.py verified` | 1 | 5 |
| reopen-all | `python3 -u $STAGE/read.py final` | 0 | 60 |
| windows-final | `python3 -u $STAGE/windows.py Final` | 0 | 59 |

The direct app audit in summary.txt matched all 79 application launches to 79 successful remote quits and individual pgrep absence checks. No outstanding window or job of mine. The demo gate used its own lifecycle checks unchanged. git status --short and git diff --check 486ba0bf..HEAD both empty.
