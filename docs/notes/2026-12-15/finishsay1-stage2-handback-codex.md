# finishsay1, stage 2 (laws F and H, three sentences; N-372): hand-back of the Codex engineer, 2026-12-15, 07:30 to 15:42

The engineer's last message, then its full report, kept as they came. The links in
the report are to its folder `/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage2/`; the records copied from it
are in `finishsay1-stage2-evidence/`.

---

**Finished on `finishsay1` at `43aa6563cafd5944b0cda7d66b5153b62cbed2ce`.**

[Full report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report2.md>) · [Run ledger](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage2/runs.tsv>)

### Law F

All 61 measured cases and two additional cases passed. Removing F restored all 37 measured failures and the multiple-selection failure.

Both routes now give the same specific diagnosis. The hidden windows read:

- “The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it.”
- “You picked Box 1 edge (front / top). Click inside a flat face.”
- “You clicked the Box 1 row. Click a flat face or a plane to start a sketch on it.”
- “Fillet 1 is rolled back. Roll forward, then click a flat face.”
- “The displayed part changed while it was being rebuilt. Pick it again”

The exhaustive obstacle list and every sentence are in the report. The successful openings, fixed sketches, cancellations and existing specific refusals remain intact.

### Law H

All 198 visibility cases and the direct refusal passed. Removing H restored the 25 original and 90 extended failures.

At 760, the replay read “Read the notice in Properties. Show Part 2, then select Union 1 in the tree”. Following it showed “The bodies do not touch”. All 21 checked Properties panels contained their complete notices.

### Three sentences

Loft asks for the first section. A new perpendicular pair says “The two plane faces are not parallel.” Linear Pattern reports “0.000001 mm apart”.

Each removal failed on its old words. The first full run exposed eight precision regressions and four demo failures. The correction distinguishes calculated roundoff from real small values. All four demos subsequently passed unchanged.

### Final verification

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Release build | OK | 0 | — | 8 |
| Tables | 144 | 0 | 0 | 277 |
| Guards | 35 | 0 | 0 | 58 |
| Engine | 463 | 0 | 0 | 323 |
| App | 1,390 | 0 | 4 | 7,066 |
| Demos | 34 | 0 | — | 792 |
| Volumes | 39 | 0 | 0 | 106 |
| Hidden replays | 30 | 0 | — | 69 |

The report records every command, commit, removal and earlier failed run. The main implementation commits are `80748f2f`, `aef82556`, `4fc8a81e`, `8b88aaef`, `c20ca5ce` and `43aa6563`.

Law R remains untouched. No vendor changes or push. I did not run the four ignored tests or the separate model crate. One shell lookup was performed after using `paste`, which resolved to the ordinary command.

All 60 directly driven windows across both builds exited through `quit` and were confirmed gone. **The worktree is clean and nothing of mine is running.**
---

# finishsay1 · N-372

Branch `finishsay1` at `43aa6563cafd5944b0cda7d66b5153b62cbed2ce`.

e7b56e83 Drive the measured support, visibility and wording cases from window actions

80748f2f Ask for the first Loft section until one is picked

aef82556 Distinguish a new midplane from one whose supports have turned

4fc8a81e Keep small nonzero readings and preserve the sketch closing tolerance

8b88aaef Name hidden parts and price the steps to their omitted notices at every prefix

2317e79b Complete a hidden click’s instruction without repeating the show step

bfb05f8f Publish a refused row together with its direction before the first fit

eb6c91a6 Show all the named parts before taking the first row in the visibility table

3b07349f Keep the Properties step beside a refused hidden row

c20ca5ce Carry the Sketch on Face obstacle through both routes and describe the actual wait

91a0c28b Describe the new directions, small values and remaining creation failures

43aa6563 Separate coordinate roundoff from real gaps and nonzero sketch areas

The branch began this stage with a fast-forward of main to `fc9d1bb9`. All changes are local. The three remaining creation examples are in the changelog. Retry, restoration of a feature form, visits and feature replies have no implementation changes here. The Save test fixture changes only Loft with nothing picked.

**Final results.** All 61 measured F cells and both added cases passed, as did the 198 H cells and the direct refusal, the three small window cases and the separate roundoff check. The bar and finish run passed 144 tests, the guards 35, the engine 463, the app 1390 with four ignored. All 34 demos passed and all 39 volumes matched. There were no failures on the final restored build. The isolated removals failed on content, as required. The run ledger includes the earlier failed build.

## F · What stopped the sketch

A press now keeps the failed support check in `FeaturePicker::needs_picks`. The press and the tool click use `State::sketch_support`, with `State::sketch_face` also serving placement. Neither route installs a hidden row as a selection. Its refused click leaves the row ID on the receipt, consulted only for an empty pick on the same document revision. The picker stays open for another try. `app/src/finish/support.rs` writes the following words in one exhaustive match. P below stands for “Click a flat face or a plane to start a sketch on it.”

| Obstacle | Answer, using examples from the fixtures |
|---|---|
| No viewport hit while picking | No face here. P |
| Nothing selected before pressing | P |
| Multiple picks | More than one item is selected. Click one flat face or one plane. |
| Named curved face | The wall of Cylinder 1 is curved. P |
| Curved face with only an origin | That face on Fillet 1 is curved. P |
| Edge | You picked Box 1 edge (front / top). Click inside a flat face. |
| Body or failed feature row | You clicked the Box 1 row. P · You clicked the Fillet 2 row. P |
| Part heading | Part 1 is a heading. P |
| Sketch selected first | Sketch 6 is a sketch. P |
| Hidden part | Part 1 is hidden. Show Part 1, then click a flat face. |
| Past Roll Back | Fillet 1 is rolled back. Roll forward, then click a flat face. |
| Body with no result | The selected body could not be built: Cannot build this sketch because two outlines overlap. |
| Still building | Wait for the selected body to rebuild, then try the command again |
| Unresolved plane | Wait for the plane, or repair its face with Use Pick |
| Body changed before completion | The body changed. Pick a flat face again. |
| Pick lost | The face is no longer selected. Click a flat face. |
| Input not displayed separately | Box 1 is not displayed separately. Click a face on the displayed part. |
| Mesh replaced during a solve | The displayed part changed while solving the sketch. Pick it again |
| Mesh replaced during a rebuild | The displayed part changed while it was being rebuilt. Pick it again |

`deferred_input.rs` remembers a rebuild through replay, even after the waiting flag clears. The control, edited field, focus, action and stale mesh messages use that distinction, as do the two busy messages. The source guard checks the writer, the picker entries and the old compound sentence. `face_first` expects the diagnosis on the opening press as well as on the refusal. Its generated edge 0 is front/right. The measured click in the other document is front/top.

The table sends toolbar, grouped tree and viewport widget actions with hits taken from each document's actual mesh. It reads the bar at 760, button and picker, editor and document JSON. The separate hidden-window checks use pointer positions and whole JSON nodes. The 29 target pairs cover box, rolled stock, visible and hidden plane, cylinder top, nested feature face, flat import, flat triangles, cone, imported frustum, cylinder wall, sphere, blend, patterned hole wall, curved triangles, two misses, hidden row, past Roll Back, edge, corner, rim, two sketch rows, heading, body, failed Fillet, broken plane and unbuilt Extrude. Three Chamfer orderings complete the 61. The display answer is held and released by the test. The successful clear-first case releases the new mesh before the click. An extra test clicks before release, which correctly asks the person to wait. Another selects two rows.

The original failures were the seven curved targets, hidden and rolled rows, three edge hits, heading, body and failed row on both routes, two misses only with the tool up, two sketches, broken plane and unbuilt body only with selection first, and the discarded queued hit. That is 36 paired failures and one stale click. The 24 previously correct results include nine openings per route, with one fixed sketch on each, two plain prompts, two cancellations and the two specific refusals. The first experimental run recorded 38 mismatches because its clear-first press still had the old mesh at the click. See [the first attempt](stage2/redF.txt) and [the corrected ordering](stage2/redTargets.txt).

## H · Getting to an omitted notice

`picks.rs` shares the root's visibility check with `refresh.rs`. A receipt remembers a refused tree target. The bar carries each hidden owner’s row, part ID and heading with its pieces, including on a refit. Each candidate prefix looks only at its own omitted suffix. It lists each part once and excludes the notice already in Properties from the rows to visit.

| Omitted destinations | Example ending |
|---|---|
| One hidden owner | There is more: show Part 1, then select Linear Pattern 1 in the tree |
| Already in Properties plus hidden | Read the notice in Properties. Show Part 2, then select Union 1 in the tree |
| Mixed visible and hidden without Properties | There is more: show Part 1, then select the marked rows in the tree |
| All hidden on two parts | There is more: show Part 1 and Part 2, then select their marked rows in the tree |
| Active feature picker | There is more: leave the tool, show Part 1, then select Linear Pattern 1 in the tree |
| Refused click | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| Refused click with another omitted notice in Properties | Show Part 2 to select its rows. Read the notice in Properties, then select Union 1 in the tree |

When the omitted suffix is visible, the prior Properties, other marked rows, another marked row, a marked row and leave-the-tool endings still apply. No closing is charged when everything fits. The companion to `every_omission_leads_to_the_whole_notice` uses P6U, P12U and P12 at 760, 1000 and 1320, before or after hiding either or both parts. It starts empty, on a pattern, on a Union, inspecting dimensions, or with Fillet up. It prices literal expectations, reads Properties first where directed, uses Escape for the tool, checks the visibility boxes, clicks the actual list rows and checks each whole notice. A separate refused click verifies the selection stays empty. The 56 measured states originally had 25 incorrect directions. There were 90 more failures in 142 extended states. See [the original failures](stage2/redH.txt). The first green traversal made 76 and 184 notice visits respectively. A follow-up test exposed the duplicate show step when the refused ID arrived after the first fit. The receipt now carries that ID before fitting.

## Three smaller changes

* Loft asks “Pick the first closed sketch section for Loft.” With one section it still asks for another.
* `planes.rs::take_plane` checks the proposed pair with `SketchFrame::midway`. Both engine paths use the same geometry. New pairs get “The two plane faces are not parallel.” Existing references that turn get “The two plane faces are no longer parallel.” The engine test builds a parallel pair before turning one support.
* `fields.rs::keep_nonzero` uses the engine’s finer drill reading only where a three-decimal reading or six-decimal field would otherwise say 0. This also corrects the former field expectation at 0.0000001. Actual signed zero still reads 0. Precision increases to nine decimals, then scientific notation for magnitudes below 1e-9. The pre-existing uncertainty rounding of body measures stays in force. Sketch closing and circular copy names retain the original half-thousandth threshold independently of the label. The sketch tests use that numeric boundary as their oracle.
* Affected wording includes all three Linear Pattern spacing receipts (axis, picked edge, cylinder), Fillet and Chamfer run lengths, Move and Rotate, sketch coordinates, dimensions, segments, joins, rounding and tangent radii, measurements of gaps, angles, diameters, areas and edges, and mass, density and export readings where those formatters would have erased the number. The six-decimal field fallback also reaches accepted or refused field-value sentences. [Call sites](stage2/formatters.txt) list the scope. The directly replayed tiny receipt is “Linear Pattern 1: 3 of Box 1 along X, 0.000001 mm apart”.


## Checks

At the first candidate `91a0c28b`, the F and H tables, guards, engine and release replays passed. The app and demo runs failed. I corrected the failures and repeated the final checks at the new head. Neither tag evidence nor demo scripts changed.

* The original app run had eight failures. Two very flat rectangular sketches now correctly say 0.00011 mm² (1000 × 1.1e-7) and 0.000003 mm² (200 × 1.5e-8). The tagged-word test keeps the original file and checks just those two readings against the rectangle products. The near-coplanar test deliberately lifts a second face by 1e-10 mm. It now verifies the positive gap to within 1e-14 mm on guide and bar, and still requires exact zero on the same face.
* The other six were arithmetic residuals in two path/size tests, two centre-of-mass tests and two axis measurements. v0.9, v0.11, v0.22 and v0.30 failed on the same problem. v0.9 expected a Shell centre coordinate of 0. v0.11 lines 246–260 and 417 expected centred Hole offsets 0|0. The [whole node](stage2/boss.json) showed −3.673940397e-16 in Y. The decimal-only demo reader returned an empty pair. v0.22 lines 286–288 expected “at (-12, 0)” and saw −4.262300161e-15 in Y. v0.30 expected “centre (0, 0, 5)” and saw residuals in both zero coordinates. The four original scripts passed together after the correction.
* The precision distinction is important. Applying the fallback indiscriminately would say that concentric axes were 6.076257625e-15 mm apart. The shared display helper `fields::computed_component` treats residuals within 16 floating-point epsilons times the calculation scale (at least 1) as zero, and never does this at or above the model's smallest length. This is a display tolerance for projected pairs, transformed centres and axis distances. Those call sites have the scale that the scalar formatter lacks. Independently supplied numbers, including tiny spacing, still go straight through the nonzero formatter. The helper cannot distinguish a true displacement below its roundoff bound from numerical noise in those derived results. The bound and test cases are in `fields.rs` and `fields/tests.rs`. No stored points or geometry were changed.
* The intermediate `greenF` run also caught two stale edge expectations in the old fixture and the first-fit ordering issue. `near` reran those and the closing, held-input and Save tests. The 54-test `rounding` run exercised all eight failing tests.
* [Final replay audit](stage2/finalruns/audit.py) compares both routes, the three rebuild outcomes, the three small answers and the **entire** Properties text of each pattern and Union. [Window dimensions and complete statuses](stage2/finalruns/fit.tsv) are from the JSON nodes. A one-line label is 18.5 points tall. Each additional line adds 19.2. On P6U at 760 either direction after selection fits on one line. At 1000 and 1320 both notices fit in three lines without a closing. Fillet on hidden P12 and Fillet with both parts of P12U hidden take two lines at 760 and 1000, one at 1320.


All commands ran locally, serially, with CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. Cargo ran offline. Whole seconds are differences of date +%s. The counts sum the result lines of each Cargo run. A dash means the command does not have this count. Runs named red or without are intended failures. See [run records](stage2/runs.tsv) and [heads](stage2/heads.tsv).

| Run | Exit | Passed | Failed | Ignored | Seconds | Command |
|---|---:|---:|---:|---:|---:|---|
| [redH](stage2/redH.txt) | 101 | 0 | 4 | 0 | 296 | `cargo test --release --offline -p solid -- bar_answers::hidden:: bar_answers::support:: --nocapture` |
| [redF](stage2/redF.txt) | 101 | 0 | 1 | 0 | 162 | `cargo test --release --offline -p solid -- bar_answers::support::supports_on_both_routes --nocapture` |
| [redTargets](stage2/redTargets.txt) | 101 | 0 | 5 | 0 | 86 | `cargo test --release --offline -p solid -- bar_answers::support:: --nocapture` |
| [greenH](stage2/greenH.txt) | 0 | 6 | 0 | 0 | 318 | `cargo test --release --offline -p solid -- bar_answers::hidden:: first_loft_section nonzero_spacing_receipt new_midplane_on_perpendicular_faces numbers_show_without_trailing_zeros --nocapture` |
| [greenF](stage2/greenF.txt) | 101 | 16 | 3 | 0 | 127 | `cargo test --release --offline -p solid -- bar_answers::support:: the_refused_click_names face_first:: numbers_show_without_trailing_zeros every_length_and_angle_field circular_copy_whose held_value_tests:: deferred_input:: one_place_says_why --nocapture` |
| [near](stage2/near.txt) | 0 | 84 | 0 | 0 | 231 | `cargo test --release --offline -p solid -- face_first:: the_refused_click_names held_exits::values:: close_tests:: save_with_work_in_hand --nocapture` |
| [withoutF](stage2/withoutF.txt) | 101 | 4 | 3 | 0 | 197 | `cargo test --release --offline -p solid -- bar_answers::support:: --nocapture` |
| [withoutH](stage2/withoutH.txt) | 101 | 0 | 2 | 0 | 282 | `cargo test --release --offline -p solid -- bar_answers::hidden:: --nocapture` |
| [withoutLoft](stage2/withoutLoft.txt) | 101 | 0 | 1 | 0 | 24 | `cargo test --release --offline -p solid -- first_loft_section --nocapture` |
| [withoutPlane](stage2/withoutPlane.txt) | 101 | 0 | 1 | 0 | 8 | `cargo test --release --offline -p solid -- new_midplane_on_perpendicular_faces --nocapture` |
| [withoutNumber](stage2/withoutNumber.txt) | 101 | 0 | 1 | 0 | 9 | `cargo test --release --offline -p solid -- nonzero_spacing_receipt --nocapture` |
| [build](stage2/build.txt) | 0 | – | – | – | 3 | `cargo build --release --offline -p solid -p solid-remote-client` |
| [guards](stage2/guards.txt) | 0 | 35 | 0 | 0 | 77 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` |
| [replay](stage2/replay.txt) | 0 | 30 | 0 | – | 130 | `python3 /private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage2/replays.py` |
| [tables](stage2/tables.txt) | 0 | 144 | 0 | 0 | 475 | `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::` |
| [engine](stage2/engine.txt) | 0 | 463 | 0 | 0 | 353 | `cargo test --release --offline -p solid-engine --no-fail-fast` |
| [app](stage2/app.txt) | 101 | 1381 | 8 | 4 | 13140 | `cargo test --release --offline -p solid --no-fail-fast` |
| [demos](stage2/demos.txt) | 1 | 30 | 4 | – | 4460 | `tools/gate/demos.sh` |
| [volumes](stage2/volumes.txt) | 0 | – | – | – | 68 | `tools/gate/volumes.sh` |
| [rounding](stage2/rounding.txt) | 0 | 54 | 0 | 0 | 149 | `cargo test --release --offline -p solid -- selecting_and_finishing_a_sketch_keeps a_picked_paths_corners typed_values_by_hold mass_properties:: measurement:: the_centred_hole numbers_show_without_trailing_zeros every_length_and_angle_field nonzero_spacing_receipt --nocapture` |
| [checkFour](stage2/checkFour.txt) | 0 | 4 | 0 | – | 91 | `tools/gate/demos.sh demos/v0.9.sh demos/v0.11.sh demos/v0.22.sh demos/v0.30.sh` |
| [out-Computed](stage2/out-Computed.txt) | 101 | 0 | 1 | 0 | 10 | `cargo test --release --offline -p solid -- the_centred_hole --nocapture` |
| [out-Number](stage2/out-Number.txt) | 101 | 0 | 1 | 0 | 8 | `cargo test --release --offline -p solid -- bar_answers::support::nonzero_spacing_receipt --nocapture` |
| [out-Loft](stage2/out-Loft.txt) | 101 | 0 | 1 | 0 | 7 | `cargo test --release --offline -p solid -- first_loft_section --nocapture` |
| [out-Plane](stage2/out-Plane.txt) | 101 | 0 | 1 | 0 | 6 | `cargo test --release --offline -p solid -- new_midplane_on_perpendicular_faces --nocapture` |
| [out-F](stage2/out-F.txt) | 101 | 4 | 3 | 0 | 72 | `cargo test --release --offline -p solid -- bar_answers::support:: --nocapture` |
| [out-H](stage2/out-H.txt) | 101 | 0 | 2 | 0 | 183 | `cargo test --release --offline -p solid -- bar_answers::hidden:: --nocapture` |
| [final-build](stage2/final-build.txt) | 0 | – | – | – | 8 | `cargo build --release --offline -p solid -p solid-remote-client` |
| [final-guards](stage2/final-guards.txt) | 0 | 35 | 0 | 0 | 58 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` |
| [final-replay](stage2/final-replay.txt) | 0 | 30 | 0 | – | 69 | `python3 /private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage2/finalruns/replays.py` |
| [final-tables](stage2/final-tables.txt) | 0 | 144 | 0 | 0 | 277 | `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::` |
| [final-demos](stage2/final-demos.txt) | 0 | 34 | 0 | – | 792 | `tools/gate/demos.sh` |
| [final-volumes](stage2/final-volumes.txt) | 0 | – | – | – | 106 | `tools/gate/volumes.sh` |
| [final-engine](stage2/final-engine.txt) | 0 | 463 | 0 | 0 | 323 | `cargo test --release --offline -p solid-engine --no-fail-fast` |
| [final-app](stage2/final-app.txt) | 0 | 1390 | 0 | 4 | 7066 | `cargo test --release --offline -p solid --no-fail-fast` |

volumes · volumes: 39 bodies compared, 0 not compared, all as recorded

final-volumes · volumes: 39 bodies compared, 0 not compared, all as recorded

### Taking each repair out alone

The [removal runner](stage2/removefinal.py) required an empty git status before and after every case, saved the changed files and diff, and restored the exact bytes in a finally block. Each run kept the window tests. F disconnected the support module and reverted the press, placement and deferred input changes. H reverted the fit and refusal while retaining the visibility query used by F. The other removals restored Loft’s old arm, routed new pairs through existing plane reference resolution, or disabled the shared small-value fallback.

* **F** · [removed code](stage2/out-F/removed.diff)
  * two rows: got "Click a flat face or a plane to start a sketch on it.", expected "More than one item is selected. Click one flat face or one plane."
  * support 58 cells, 36 faults
  * cylinder tool-first=true: got "To sketch on a face, pick a flat face of a part of its own", expected "The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it."
  * cylinder tool-first=false: got "Click a flat face or a plane to start a sketch on it.", expected "The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it."
  * support 3 cells, 1 faults
  * Press: got "The displayed part changed while solving the sketch. Pick it again", expected "The displayed part changed while it was being rebuilt. Pick it again"
* **H** · [removed code](stage2/out-H/removed.diff)
  * left: "Hidden objects cannot be selected. There is more: select a marked row in the tree to read it"
  * right: "Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice"
  * hidden original=true 56 cells, 33 visits, 25 faults
  * hidden original=false 142 cells, 16 visits, 90 faults
* **Loft** · [removed code](stage2/out-Loft/removed.diff)
  * left: "Pick another closed sketch section for Loft."
  * right: "Pick the first closed sketch section for Loft."
* **Plane** · [removed code](stage2/out-Plane/removed.diff)
  * left: "The two plane faces are no longer parallel."
  * right: "The two plane faces are not parallel."
* **Number** · [removed code](stage2/out-Number/removed.diff)
  * left: "Linear Pattern 1: 3 of Box 1 along X, 0 mm apart"
  * right: "Linear Pattern 1: 3 of Box 1 along X, 0.000001 mm apart"
* **Computed** · [removed code](stage2/out-Computed/removed.diff)
  * left: [("X", "0"), ("Y", "-3.673940397e-16")]
  * right: [("X", "0"), ("Y", "0")]

## Hidden release windows

Private copies, data and locks, status and Properties from whole JSON nodes, typed replacements verified before Return. Every trace and full panel is under [windows](stage2/finalruns/windows/). The table gives the full status, including health. S selected first and T pressed first. A hidden target was also deliberately clicked before showing it to exercise the old loop. The two-part extra cases show both parts before selecting the rows.

| Window | Step | Bar |
|---|---|---|
| Both1000 | [tool](stage2/finalruns/windows/Both1000/tool.json) | Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. There is more: leave the tool, show Part 1 and Part 2, then select their marked rows in the tree |
| Both1000 | [leave](stage2/finalruns/windows/Both1000/leave.json) | Fillet cancelled. There is more: show Part 1 and Part 2, then select their marked rows in the tree |
| Both1000 | [Linear](stage2/finalruns/windows/Both1000/Linear.json) | Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree · Properties — 2 of 12 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 7 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 8 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 9 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 10 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| Both1000 | [Union](stage2/finalruns/windows/Both1000/Union.json) | Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it · Properties — The bodies do not touch. |
| Both1320 | [tool](stage2/finalruns/windows/Both1320/tool.json) | Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. There is more: leave the tool, show Part 1 and Part 2, then select their marked rows in the tree |
| Both1320 | [leave](stage2/finalruns/windows/Both1320/leave.json) | Fillet cancelled. There is more: show Part 1 and Part 2, then select their marked rows in the tree |
| Both1320 | [Linear](stage2/finalruns/windows/Both1320/Linear.json) | Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree · Properties — 2 of 12 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 7 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 8 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 9 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 10 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| Both1320 | [Union](stage2/finalruns/windows/Both1320/Union.json) | Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it · Properties — The bodies do not touch. |
| Both760 | [tool](stage2/finalruns/windows/Both760/tool.json) | Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. There is more: leave the tool, show Part 1 and Part 2, then select their marked rows in the tree |
| Both760 | [leave](stage2/finalruns/windows/Both760/leave.json) | Fillet cancelled. There is more: show Part 1 and Part 2, then select their marked rows in the tree |
| Both760 | [Linear](stage2/finalruns/windows/Both760/Linear.json) | Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree · Properties — 2 of 12 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 7 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 8 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 9 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 10 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| Both760 | [Union](stage2/finalruns/windows/Both760/Union.json) | Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it · Properties — The bodies do not touch. |
| Exact3S | [click](stage2/finalruns/windows/Exact3S/click.json) | Selected the wall of Cylinder 1 |
| Exact3S | [press](stage2/finalruns/windows/Exact3S/press.json) | The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it. |
| Exact3S | [answer](stage2/finalruns/windows/Exact3S/answer.json) | The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it. |
| Exact3T | [click](stage2/finalruns/windows/Exact3T/click.json) | The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it. |
| Exact3T | [press](stage2/finalruns/windows/Exact3T/press.json) | The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it. |
| Exact3T | [answer](stage2/finalruns/windows/Exact3T/answer.json) | The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it. |
| Face08S | [first](stage2/finalruns/windows/Face08S/first.json) | Show Part 1 to select its rows |
| Face08S | [answer](stage2/finalruns/windows/Face08S/answer.json) | Part 1 is hidden. Show Part 1, then click a flat face. |
| Face08T | [first](stage2/finalruns/windows/Face08T/first.json) | Part 1 is hidden. Show Part 1, then click a flat face. |
| Face08T | [answer](stage2/finalruns/windows/Face08T/answer.json) | Part 1 is hidden. Show Part 1, then click a flat face. |
| Face10S | [first](stage2/finalruns/windows/Face10S/first.json) | Selected Fillet 1 |
| Face10S | [answer](stage2/finalruns/windows/Face10S/answer.json) | Fillet 1 is rolled back. Roll forward, then click a flat face. |
| Face10T | [first](stage2/finalruns/windows/Face10T/first.json) | Fillet 1 is rolled back. Roll forward, then click a flat face. |
| Face10T | [answer](stage2/finalruns/windows/Face10T/answer.json) | Fillet 1 is rolled back. Roll forward, then click a flat face. |
| Face15S | [first](stage2/finalruns/windows/Face15S/first.json) | Selected Box 1 edge (front / top) |
| Face15S | [answer](stage2/finalruns/windows/Face15S/answer.json) | You picked Box 1 edge (front / top). Click inside a flat face. |
| Face15T | [first](stage2/finalruns/windows/Face15T/first.json) | You picked Box 1 edge (front / top). Click inside a flat face. |
| Face15T | [answer](stage2/finalruns/windows/Face15T/answer.json) | You picked Box 1 edge (front / top). Click inside a flat face. |
| Face20S | [first](stage2/finalruns/windows/Face20S/first.json) | Selected Box 1 |
| Face20S | [answer](stage2/finalruns/windows/Face20S/answer.json) | You clicked the Box 1 row. Click a flat face or a plane to start a sketch on it. |
| Face20T | [first](stage2/finalruns/windows/Face20T/first.json) | You clicked the Box 1 row. Click a flat face or a plane to start a sketch on it. |
| Face20T | [answer](stage2/finalruns/windows/Face20T/answer.json) | You clicked the Box 1 row. Click a flat face or a plane to start a sketch on it. |
| Face21S | [first](stage2/finalruns/windows/Face21S/first.json) | Selected Fillet 2. The edge is no longer at the stored point. Pick it again. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick |
| Face21S | [answer](stage2/finalruns/windows/Face21S/answer.json) | You clicked the Fillet 2 row. Click a flat face or a plane to start a sketch on it. Fillet 2 failed. The edge is no longer at the stored point. Pick it again. Showing Box 2 |
| Face21T | [first](stage2/finalruns/windows/Face21T/first.json) | You clicked the Fillet 2 row. Click a flat face or a plane to start a sketch on it. Fillet 2 failed. The edge is no longer at the stored point. Pick it again. Showing Box 2 |
| Face21T | [answer](stage2/finalruns/windows/Face21T/answer.json) | You clicked the Fillet 2 row. Click a flat face or a plane to start a sketch on it. Fillet 2 failed. The edge is no longer at the stored point. Pick it again. Showing Box 2 |
| FlatHotSFalse | [typed](stage2/finalruns/windows/FlatHotSFalse/typed.json) | Size 2.8 mm |
| FlatHotSFalse | [armed](stage2/finalruns/windows/FlatHotSFalse/armed.json) | Size 2.8 mm |
| FlatHotSFalse | [click](stage2/finalruns/windows/FlatHotSFalse/click.json) | Selected flat face on Chamfer 1. The feature could not be identified |
| FlatHotSFalse | [press](stage2/finalruns/windows/FlatHotSFalse/press.json) | Waiting for the body of Chamfer 1 before running the command |
| FlatHotSFalse | [answer](stage2/finalruns/windows/FlatHotSFalse/answer.json) | Line: click the corners. Return closes the outline |
| FlatHotTFalse | [typed](stage2/finalruns/windows/FlatHotTFalse/typed.json) | Size 2.8 mm |
| FlatHotTFalse | [armed](stage2/finalruns/windows/FlatHotTFalse/armed.json) | Waiting for the body of Chamfer 1 before running the command |
| FlatHotTFalse | [click](stage2/finalruns/windows/FlatHotTFalse/click.json) | Waiting for the body of Chamfer 1 before running the command |
| FlatHotTFalse | [press](stage2/finalruns/windows/FlatHotTFalse/press.json) | Waiting for the body of Chamfer 1 before running the command |
| FlatHotTFalse | [answer](stage2/finalruns/windows/FlatHotTFalse/answer.json) | The displayed part changed while it was being rebuilt. Pick it again |
| FlatHotTTrue | [typed](stage2/finalruns/windows/FlatHotTTrue/typed.json) | Size 2.8 mm |
| FlatHotTTrue | [armed](stage2/finalruns/windows/FlatHotTTrue/armed.json) | Click a flat face or a plane to start a sketch on it. |
| FlatHotTTrue | [click](stage2/finalruns/windows/FlatHotTTrue/click.json) | Finding the sketch face |
| FlatHotTTrue | [press](stage2/finalruns/windows/FlatHotTTrue/press.json) | Finding the sketch face |
| FlatHotTTrue | [answer](stage2/finalruns/windows/FlatHotTTrue/answer.json) | Line: click the corners. Return closes the outline |
| H1000P121 | [selected](stage2/finalruns/windows/H1000P121/selected.json) | Selected Linear Pattern 1. The rest is in Properties |
| H1000P121 | [hide](stage2/finalruns/windows/H1000P121/hide.json) | Hidden Part 1. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H1000P121 | [beforeTool](stage2/finalruns/windows/H1000P121/beforeTool.json) | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| H1000P121 | [direction](stage2/finalruns/windows/H1000P121/direction.json) | Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. There is more: leave the tool, show Part 1, then select Linear Pattern 1 in the tree |
| H1000P121 | [leave](stage2/finalruns/windows/H1000P121/leave.json) | Fillet cancelled. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H1000P121 | [refused](stage2/finalruns/windows/H1000P121/refused.json) | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| H1000P121 | [shown](stage2/finalruns/windows/H1000P121/shown.json) | Shown Part 1. There is more: select a marked row in the tree to read it |
| H1000P121 | [read](stage2/finalruns/windows/H1000P121/read.json) | Selected Linear Pattern 1. The rest is in Properties · Properties — 2 of 12 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 7 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 8 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 9 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 10 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| H1000P6U1 | [hide](stage2/finalruns/windows/H1000P6U1/hide.json) | Hidden Part 1. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U1 | [direction](stage2/finalruns/windows/H1000P6U1/direction.json) | Selected Union 1. The bodies do not touch. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane |
| H1000P6U1 | [refused](stage2/finalruns/windows/H1000P6U1/refused.json) | Show Part 1 to select its rows. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U1 | [shown](stage2/finalruns/windows/H1000P6U1/shown.json) | Shown Part 1. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U1 | [read](stage2/finalruns/windows/H1000P6U1/read.json) | Selected Linear Pattern 1. 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch · Properties — 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| H1000P6U2 | [hide](stage2/finalruns/windows/H1000P6U2/hide.json) | Hidden Part 2. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U2 | [direction](stage2/finalruns/windows/H1000P6U2/direction.json) | Selected Linear Pattern 1. 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U2 | [refused](stage2/finalruns/windows/H1000P6U2/refused.json) | Show Part 2 to select its rows. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U2 | [shown](stage2/finalruns/windows/H1000P6U2/shown.json) | Shown Part 2. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1000P6U2 | [read](stage2/finalruns/windows/H1000P6U2/read.json) | Selected Union 1. The bodies do not touch. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane · Properties — The bodies do not touch. |
| H1320P121 | [selected](stage2/finalruns/windows/H1320P121/selected.json) | Selected Linear Pattern 1. The rest is in Properties |
| H1320P121 | [hide](stage2/finalruns/windows/H1320P121/hide.json) | Hidden Part 1. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H1320P121 | [beforeTool](stage2/finalruns/windows/H1320P121/beforeTool.json) | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| H1320P121 | [direction](stage2/finalruns/windows/H1320P121/direction.json) | Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. There is more: leave the tool, show Part 1, then select Linear Pattern 1 in the tree |
| H1320P121 | [leave](stage2/finalruns/windows/H1320P121/leave.json) | Fillet cancelled. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H1320P121 | [refused](stage2/finalruns/windows/H1320P121/refused.json) | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| H1320P121 | [shown](stage2/finalruns/windows/H1320P121/shown.json) | Shown Part 1. There is more: select a marked row in the tree to read it |
| H1320P121 | [read](stage2/finalruns/windows/H1320P121/read.json) | Selected Linear Pattern 1. The rest is in Properties · Properties — 2 of 12 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 7 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 8 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 9 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 10 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| H1320P6U1 | [hide](stage2/finalruns/windows/H1320P6U1/hide.json) | Hidden Part 1. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U1 | [direction](stage2/finalruns/windows/H1320P6U1/direction.json) | Selected Union 1. The bodies do not touch. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane |
| H1320P6U1 | [refused](stage2/finalruns/windows/H1320P6U1/refused.json) | Show Part 1 to select its rows. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U1 | [shown](stage2/finalruns/windows/H1320P6U1/shown.json) | Shown Part 1. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U1 | [read](stage2/finalruns/windows/H1320P6U1/read.json) | Selected Linear Pattern 1. 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch · Properties — 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| H1320P6U2 | [hide](stage2/finalruns/windows/H1320P6U2/hide.json) | Hidden Part 2. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U2 | [direction](stage2/finalruns/windows/H1320P6U2/direction.json) | Selected Linear Pattern 1. 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U2 | [refused](stage2/finalruns/windows/H1320P6U2/refused.json) | Show Part 2 to select its rows. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U2 | [shown](stage2/finalruns/windows/H1320P6U2/shown.json) | Shown Part 2. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Union 1: The bodies do not touch |
| H1320P6U2 | [read](stage2/finalruns/windows/H1320P6U2/read.json) | Selected Union 1. The bodies do not touch. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane · Properties — The bodies do not touch. |
| H760P121 | [selected](stage2/finalruns/windows/H760P121/selected.json) | Selected Linear Pattern 1. The rest is in Properties |
| H760P121 | [hide](stage2/finalruns/windows/H760P121/hide.json) | Hidden Part 1. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H760P121 | [beforeTool](stage2/finalruns/windows/H760P121/beforeTool.json) | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| H760P121 | [direction](stage2/finalruns/windows/H760P121/direction.json) | Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply. There is more: leave the tool, show Part 1, then select Linear Pattern 1 in the tree |
| H760P121 | [leave](stage2/finalruns/windows/H760P121/leave.json) | Fillet cancelled. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H760P121 | [refused](stage2/finalruns/windows/H760P121/refused.json) | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| H760P121 | [shown](stage2/finalruns/windows/H760P121/shown.json) | Shown Part 1. There is more: select a marked row in the tree to read it |
| H760P121 | [read](stage2/finalruns/windows/H760P121/read.json) | Selected Linear Pattern 1. The rest is in Properties · Properties — 2 of 12 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 7 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 8 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 9 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 10 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| H760P6U1 | [hide](stage2/finalruns/windows/H760P6U1/hide.json) | Hidden Part 1. There is more: show Part 1, then select the marked rows in the tree |
| H760P6U1 | [direction](stage2/finalruns/windows/H760P6U1/direction.json) | Selected Union 1. The bodies do not touch. There is more: show Part 1, then select Linear Pattern 1 in the tree |
| H760P6U1 | [refused](stage2/finalruns/windows/H760P6U1/refused.json) | Show Part 1 to select its rows. Read the notice in Properties, then select Linear Pattern 1 in the tree |
| H760P6U1 | [shown](stage2/finalruns/windows/H760P6U1/shown.json) | Shown Part 1. The rest is in Properties and at the other marked rows in the tree |
| H760P6U1 | [read](stage2/finalruns/windows/H760P6U1/read.json) | Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree · Properties — 2 of 6 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 4 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 5 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 6 lands off the part and removes nothing: check the pattern's spacing, count or plane. |
| H760P6U2 | [hide](stage2/finalruns/windows/H760P6U2/hide.json) | Hidden Part 2. There is more: show Part 2, then select the marked rows in the tree |
| H760P6U2 | [direction](stage2/finalruns/windows/H760P6U2/direction.json) | Selected Linear Pattern 1. Read the notice in Properties. Show Part 2, then select Union 1 in the tree |
| H760P6U2 | [refused](stage2/finalruns/windows/H760P6U2/refused.json) | Show Part 2 to select its rows. Read the notice in Properties, then select Union 1 in the tree |
| H760P6U2 | [shown](stage2/finalruns/windows/H760P6U2/shown.json) | Shown Part 2. The rest is in Properties and at the other marked rows in the tree |
| H760P6U2 | [read](stage2/finalruns/windows/H760P6U2/read.json) | Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it · Properties — The bodies do not touch. |
| LinearPattern | [answer](stage2/finalruns/windows/LinearPattern/answer.json) | Linear Pattern 1: 3 of Box 1 along X, 0.000001 mm apart |
| Loft | [answer](stage2/finalruns/windows/Loft/answer.json) | Pick the first closed sketch section for Loft. |
| Plane | [answer](stage2/finalruns/windows/Plane/answer.json) | The two plane faces are not parallel. |

[30 window records](stage2/finalruns/closed.txt), 30 quit traces, 30 successful exits confirmed absent by pgrep. The driver also checked the copies against their original bytes on exit.

[Before the roundoff correction](stage2/closed.txt), the same 30 replays also ended through quit, exited successfully and were absent in pgrep.

Git status --short at hand-back — empty.

## Boundaries and cleanup

* No source under vendor, crates/model, the platform or demos changed. No retry work or push. I did not run the model crate separately, the whole workspace, or tests marked ignored. The four ignored app tests are two controller timing probes, manual sketch latency and the reference-solver replay. The standard demo gate ran all 34.
* The 61 targets ran at the window-action boundary. Two additional tests cover an unresolved rebuild and multiple rows. Direct hidden replays cover the requested subset. An unavailable nested input is also exercised by the older picker table. There is no separate pair of real pointer replays for an already-disappeared pick or an injected stale internal input. The window-action table held and released the worker replies for the three rebuild orderings. A live window's scheduling is not forced. The closing widths reported are for these fixtures, with their actual names. I did not test arbitrarily long custom names or a suffix with more than two hidden parts.
* The whole engine and app ran once each at the final head. Both had also run on the earlier candidate before the precision regressions showed up. The first aggregate app result was 1381 passed, eight failed, four ignored. The original demo result was 30 passed and four failed. No demo line changed. The narrow 54-test run and four-demo rerun passed before the final runs.
* All of my directly driven hidden apps exited with remote quit and were checked gone with pgrep. Gate demos used the gate's own lifecycle. No test, gate, driver or hidden app from this task is running. The final diff check passed. One shell-procedure slip occurred during analysis. I used paste once to join test labels before checking it with whence. It resolved to the command, not an alias. No file was changed by that pipeline.



