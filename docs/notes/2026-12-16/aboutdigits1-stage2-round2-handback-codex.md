# aboutdigits1, stage 2, round 2: the Codex engineer's hand-back, 2026-12-16 (16:44)

The engineer's last message, kept as it came (head `3c953d5b`, nine commits on `ee7e753b`). Its scripts, scans, take-out outputs and window readings stay in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`, which a reboot clears.

---

All four closed Shells build again, the open BQ Shell stays refused, and none of the tested positive measures or uninformative centre coordinates is displayed as zero.

## aboutdigits1, stage 2, round 2

The starting head was `ee7e753b`. The red tables are `99e985d9` and `dd3d6991`. The Shell, figure and bar changes are `3126726c`, `656fdbe0` and `94421eab`. Two test follow-ups distinguish neighbouring skins from duplicate faces and pick the three hand-located faces through the engine. The narrow bar regression test is `dfa16820` and the final repair is `3c953d5b` on `aboutdigits1`.

Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`, called `$REPORT`. I used the review's `oldresults.out` and its private `43b8f981` release as the main reference. The source comparison with main showed no intervening product change there.

### Which figures survive

The panel tested volume and area separately. Mass and size used different tests, and a side could survive as a tiny positive number only to print as 0. A picked face and the selection total went straight to the formatter. The centre had no test for a useful step.

`solid-engine` now decides in `Bounded::readable` beside `rounded_within` in `crates/engine/src/digits.rs`. The step is the smallest power of ten covering twice the error, with a 0.001 floor. The function rejects nonfinite error or result. A positive measure must survive rounding including the final three decimal places. For a centre coordinate the step must be strictly smaller than the unrounded span on that axis. The panel projects the body's local size box onto the world axes of the centre, ignoring translation. That is a box projection, which can exceed the tight width of a rotated non-box. I tested a plate before and after a quarter turn.

The direct callers are `BodyMeasures::has_volume`, `BodyMeasures::has_area` and `fields::measure_text`. The last maps a surviving value through `show_number`. Its seven call sites cover eleven figures. The source guard `tests::seam::every_bounded_writer_has_a_digit_table` inventories those sites and the direct calls, and flags bypasses through the previous rounding functions and direct plain formatting of a measure's value or a face area. It is a source check, not a Rust data-flow analysis.

| Writer | No digit | One digit | Full precision control |
|---|---|---|---|
| `size_and_volume`, each of X Y Z | 0.0004 → unavailable | 0.0011 → 0.001 | 1.234 |
| Same, volume | 4437.5 → volume unavailable | 5510 → about 6000 | 5760 |
| `body_mass` | no mass when volume is unavailable or grams round to 0 | 5.51 → about 6 g | 5.76 g |
| `area_and_centre`, area | 4.372548 → area unavailable | 1932.421 → about 2000 | 2016 |
| Same, X Y Z | centre unavailable | (0, 11.531, −0.197) → (0, 10, 0) | (0, 12, 0) |
| `part_caption`, top face | 140 → area unavailable | 220 → about 200 | 240 |
| `picked_note`, one face | 140 → area unavailable | 220 → about 200 in all | 240 in all |

The flat stock is 20 × 24 × 12. A right bevel of size r removes 20r²/2 at (0, 24−r/3, 6−r/3). Area falls by r² + 20r(2−√2). The table uses r = 0, 1, 5 and 11.5, including the last at ×0.05. For a selection of two faces the back is 480 → about 500, the bevel is 20√2 → unavailable, and their sum 508.284271 → about 1000. The selection adds unrounded values and errors. The individual absence does not erase the total.

### Centres and sides

| Case | Hand centre in mm | Step | Before | After |
|---|---|---:|---|---|
| flat-0.05-big | (0, 0.478305, −0.032286) | 10 | (0, 0, 0) | centre unavailable |
| round-2-second | (0, 24, 0) | 100 | (0, 0, 0) | centre unavailable |
| round-1-filcirc | (32, 11.943543, 0) | 100 | (0, 0, 0) | centre unavailable |
| round-1-lin40 | (624, 11.943543, 0) | 1000 | (1000, 0, 0) | (1000, unavailable, unavailable) |
| Face | (0, 11.531155, −0.196612) | 10 | (0, 10, 0) | unchanged |
| 100 × 100 × 2 plate | (0, 49.875522, −0.001671) | 10 | (0, 50, 0) | (0, 50, unavailable) |
| Plate turned 90° about X | (0, 0.001671, 49.875522) | 10 | (0, 0, 50) | (0, unavailable, 50) |
| 100 × 100 × 10, depth equals step | (0, 49.901136, −0.008684) | 10 | (0, 50, 0) | (0, 50, unavailable) |

The small Chamfer leaves 0.5546875 mm³, written about 1. The second Fillet's centre error is 5.215610 mm, below the smallest half-width of 16, yet its step exceeds even the 48 mm length. The 40-copy pattern keeps X because its span is 1264 mm. The thin extrusion in the brief actually settled as approximate on my normal build, with “a sketch detail is smaller than the exact surface tolerance”. On both routes 1000 × 0 × 10 became 1000 × unavailable × 10, and (500, 0, 0) became (500, unavailable, unavailable). The positive-side rule also runs for exact bodies. Sketch fill text is separate.

`python3 "$REPORT/r2-sums.py"` uses BU's hand sums and the prism differences. `python3 "$REPORT/r2-data.py"` compares 116 earlier readings. Six centre expectations change. R1 Shell, R2 Fillet, R2 Pair, R2 Trio and carried round Mirror go from (0, 0, 0) to centre unavailable. Carried round Pattern goes from (0, 0, 0) to (0, unavailable, unavailable). The test now checks the slots separately. The ten original no-finish reference strings remain unchanged. No recorded demo or fixture text was edited. The edge-total test uses the existing plain number formatter for its unchanged expected text.

### Shell results

The old 10⁻⁸ mm grid merged ends of a genuine edge before looking for its reverse. BU measured one at 1.964 × 10⁻⁹ mm. In `crates/engine/src/shell/closure.rs` equal positions now share an index, including signed zero. Ordinary opposite uses connect triangles into sheets. At line contacts each sheet must contribute one use each way. Only unmatched edges reach the weld. Its Euclidean reach is 5 × 10⁻⁹ times the longest side of the mesh box. It searches adjacent cells and keeps the ends of a short real edge distinct even on another seam. Remaining long edges are compared in intervals split at collinear boundary vertices. The check changes no triangles. `shell::check_volume` still requires positive signed material below the stock volume.

| Stock | Openings | Hand mm³ | Built mm³ on both routes |
|---|---:|---:|---:|
| Box | 2 | 0.00015264 | 0.00015264000000004478 |
| Box | 3 | 0.00012432 | 0.00012432000000004332 |
| Three-section Loft | 2 | 0.00015264 | 0.00015264000000007725 |
| Three-section Loft | 3 | 0.00012432 | 0.00012432000000004353 |

For the two Y openings subtract 0.198 × 0.118 from 0.20 × 0.12 and multiply by 0.24. Opening +X as well makes the inner width 0.199. All eight builds were refused on `ee7e753b`. Both routes now say “volume unavailable”.

Each scale row below covers Box and Loft, on both routes. Values are hand volumes in mm³ at ×1. Lengths including wall scale together, so volume scales by the cube.

| Wall at ×1 | Openings | Volume | ×0.01 | ×1 | ×100 |
|---:|---:|---:|---|---|---|
| 0.1 | 1 | 176.004 | built | built | built |
| 0.1 | 2 | 152.64 | built | built | built |
| 0.1 | 3 | 124.32 | built | built | built |
| 1 | 1 | 1620 | built | built | built |
| 1 | 2 | 1440 | built | built | built |
| 1 | 3 | 1200 | built | built | built |

All 72 checks pass. The independent wall sweep names the two refusals on each scale. Of 0.2 through 3.1 in tenths, 1.1 and 1.6 fail. At ×2 the corresponding walls are 2.2 and 3.2. The other 56 must build. My previous report gave the wrong refusal sentence for this sweep. The captured output on both heads says “The shell walls do not close. Change the thickness or choose another opening.”

| BU corpus | Normal | Forced mesh |
|---|---|---|
| 143 tracked | 139 exact, 4 damaged | 5 built, 133 common refusals, 1 open BQ refused, 4 damaged |
| 216 generated | 148 exact, 50 approximate, 18 common refusals | 162 approximate, 54 common refusals |

`bash "$REPORT/round-scan.sh" repaired` checked route, refusal message or raw volume against `oldresults.out`, allowing 10⁻¹² relative on volumes. The original comparison had eight unexpected refusals. The repaired scan had zero mismatches after requiring the BQ refusal. I counted 148 exact generated rows in the supplied output, one fewer than BU's prose. The four damaged Rface/Rplane documents fail before either route. The exact evaluator was unchanged.

`python3 "$REPORT/r2diag.py"` temporarily counted edges at the check and restored the source. Of 218 visits in the cached corpus replay, 217 paired immediately and BQ had 46 unmatched directed edges. In the sweep, 56 paired immediately and the four refusals had 16 unmatched uses each. No real T-junction was needed. A Boolean difference or sampled cavity can reach this check without a promise of matching subdivisions, so the sealed T is supported. At all three scales it passes and a gap or missing triangle fails. Opposite coincident triangles and a reversed tetrahedron each pair, but fail the signed-volume test alone. A complete Shell consisting of either cannot pass. An inward sheet can legitimately bound a cavity. Total signed material does not exclude an extra reversed component or coincident faces inside an otherwise positive result. I found no such real case and did not prove general mesh validity.

### Why the bar lost the name

If selection came first, the later history supplied the failure and “Showing Loft 1”. If history had answered first, `State::gesture_status` already had the failure and repair directions. It marked that failure as held by the receipt. `health::part_sentence` then returned early for a single held failure, dropping the stock's name along with the repeated reason. This is shared with main. A failed 100 mm Chamfer on the 20 × 24 × 12 Loft there showed 5760 mm³ without the stock name on eight of eight fresh selections.

I initially returned the stock name as a separate row. That broke the three-row test for a failed Fillet and let a narrow bar omit the name. I added the 760-pixel case red, then moved the name into the selection receipt. `State::selected_stock` asks `shown_row` for the current history’s stock. `publish_answer` and `compose_status` update `EditStatus::stock`, and `last_answer` keeps it ahead of the repair directions. For a hidden or nested selection the wording refers to Properties, since another body can be on screen. The repair applies to the shared single-failure path. The existing bar overflow test passes unchanged.

### Red tables and take-outs

The app baseline command was `cargo test --release --offline -p solid --bin solid -- mass_properties::about:: refused_shell_names every_bounded_writer --nocapture`. The engine baseline was `cargo test --release --offline -p solid-engine --lib -- shell::seams:: --nocapture`. The product code was still `ee7e753b`.

| Table | Red on the starting code | Repaired |
|---|---|---|
| Three side positions and thin extrusion | 4 zero widths | pass |
| Face and total | 2 zero captions, 1 zero total | pass |
| Volume, mass, area, centre | 1 false centre | pass |
| Coordinates by axis | 6 cases, including the plate turned and the equality case | pass |
| Earlier Loft and carried tables | 4 whole centres, 1 carried centre and 2 carried coordinates | pass |
| Openings and scales | 8 refusals | pass |
| Bar | 8 missing names after history | pass |
| Source inventory | old independent writers | pass |
| Seams | short edge, T and scale tests failed | pass |
| Sweep, BQ, old strings, sliver sizes, sign controls and exact twin strings | green | pass |

The nine red app tests include 29 numerical or availability checks, the eight selections and the inventory. The first draft of the tests used world picks on a local Box, the wrong refusal wording, a fixed 0.001 step for a coarser exact pair and a non-body root. I corrected those before the counted red run. The first corpus comparison also counted a kernel diagnostic as a table row. I filtered non-records and checked the saved scan again. My first weld revision failed the combined short-edge and seam test. The final check preserves both ends there.

`python3 "$REPORT/r2out.py"` ran each removal alone, restored the source and checked clean status. I repeated the face removal after changing the test pick, and the final name removal with `python3 "$REPORT/r2-bar-out.py"`. The command was `cargo test --release --offline` with `-p solid --bin solid` or `-p solid-engine --lib`, then `-- --exact`, the one test and `--nocapture`. Each exited 101 with 0 passed, 1 failed and 0 ignored.

| Removed | Test | Failure text | Seconds |
|---|---|---|---:|
| Positive digit test | picked_face_and_selection_total | r=5: Flat face on Chamfer 1, about 0 mm2 vs area unavailable | 9 |
| Centre step test | centre_uses_the_written_step_on_each_world_axis | second about 10000 mm2, centre (0, 0, 0) (approximate) vs centre unavailable | 10 |
| Exact pairing before weld | short_paired_edges_are_preserved_even_with_an_unmatched_seam | paired edge on neighbouring skins at 0.01 | 13 |
| Reach by size | seams_have_the_same_reach_at_every_scale | (scale, seam/span, expected closed) [(0.01, 6e-9, false), (100.0, 4e-9, true)] | 6 |
| Stock name | refused_shell_names_the_body_in_properties_on_every_selection | 1 Selected Shell 1. The shell walls do not close. Change the thickness or choose another opening. Press Use Pick, then click the new opening faces. Shift-click to add a reference, then press Return or Use Pick / narrow: Selected Shell 1. The rest is in Properties | 6 |

### Hidden release windows

`bash "$REPORT/r2-screen.sh" r2-last-windows` and `python3 "$REPORT/r2-extra.py" r2-last-fresh` used copies and the review's remote steps in private 1440 × 1050 windows. I read whole `ui json=1` trees. `r2-last-windows.out` and `r2-last-windows.verify` hold the readings. The two routes agreed on the following approximate rows. The centre table above applies to both.

| File | Size mm | Volume mm³ | Mass g | Area mm² |
|---|---|---:|---:|---:|
| Face | 20 × 24 × 12 | 6000 | 6 | 2000 |
| flat-0.05-big | 1 × 1.2 × 0.6 | 1 | 0.001 | unavailable |
| round-2-second | 32 × 48 × 32 | 40000 | 40 | 10000 |
| round-1-filcirc | 80 × 24 × 80 | 20000 | 20 | 6000 |
| round-1-lin40 | 1260 × 24 × 20 | 200000 | 200 | 60000 |
| Box and Loft, two openings | 0.2 × 0.24 × 0.12 | unavailable | — | 0.307 |
| Box and Loft, three openings | 0.2 × 0.24 × 0.12 | unavailable | — | 0.25 |

After Chamfer 1, Top, Fit and a click at (710, 565), the hint read “Flat face on Chamfer 1, area unavailable. Shell, Hole or Sketch on Face”. The total read “Selected: 1 face, area unavailable”. Measure still gave about 7.071 mm and 5 mm to each plane.

Forced mesh refused BQ, with the intact Loft's about 30 × 40 × 15 mm, 10906.667 mm³, 10.907 g, 3359.012 mm² and (0, 23.936, 0). Eight fresh selections and eight repeat clicks all named Loft 1. Rapid repeats can open dimensions, so the fresh selections are the independent control. Normal evaluation gave the exact Shell, 5012.094 mm³, 5.012 g, 5191.431 mm² and (0, 21.864, 0).

The 13 F1 exact window triples matched the strings from the test run. The volumes in mm³ were Stock 10906.667, Fillet 10895.396, Chamfer 10888.945, Shell 5012.094, Hole 10121.269, Cut 10266.667, Pattern 32720, Mirror 21813.333, Pair 10873.38, Trio 10087.98, Bottom 10899.931, Side 10886.894 and Square 5112. The extra exact Union gave 5856 mm³, 5.856 g and 2112 mm², with centre (0, 12, 0).

### Runs and hand-back

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before cargo and both gates. `$REPORT/run-stage.sh` recorded whole seconds with `date`. The final sequence is in `r2-last.sh` and `r2-final.sh`. T means `cargo test --release --offline`, S means `-p solid`. Gate counts are bodies and scripts. Scan counts are documents, with each damaged input checked at load.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| T -p solid-engine --lib -- shell::seams:: --nocapture, red | 101 | 1 | 3 | 0 | 6 |
| T S --bin solid -- mass_properties::about:: refused_shell_names every_bounded_writer --nocapture, red | 101 | 4 | 9 | 0 | 49 |
| bash "$REPORT/round-scan.sh" repaired | 0 | 359 | 0 | 0 | 76 |
| T S --bin solid -- refused_shell_names --nocapture, narrow red | 101 | 0 | 1 | 0 | 9 |
| T S --bin solid -- refused_shell_names selecting_a_failed_row_keeps every_omission_leads selected_at_900 gives_its_notice --nocapture | 0 | 5 | 0 | 0 | 52 |
| cargo build --release --offline -p solid -p solid-remote-client | 0 | — | — | — | 5 |
| bash "$REPORT/r2-windows.sh" r2-last-windows | 0 | 36 | 0 | 0 | 32 |
| python3 "$REPORT/r2-extra.py" r2-last-fresh | 0 | 16 | 0 | 0 | 4 |
| Same release build, cached | 0 | — | — | — | 1 |
| T S -- guards below | 0 | 39 | 0 | 0 | 118 |
| T -p solid-engine --no-fail-fast | 0 | 471 | 0 | 0 | 319 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 313 |
| tools/gate/demos.sh | 0 | 34 | 0 | 0 | 1091 |
| T S -- modules below | 0 | 1129 | 0 | 2 | 9645 |

Guards were `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.

Modules were `mass_properties:: measurement:: finish:: features:: patterns:: refresh:: combine:: dimensions:: edge_edit:: export:: fields:: history:: part_sketch:: parts:: sections:: sketch_tools:: state:: layout:: picks:: actions:: selection:: tree_menu:: visit::`. I used `git grep` for the earlier readout names and `mm2 in all`, `picked_note`, `part_caption`, `selection_note` and `shown_face_area`. The ignored cases are manual timings in combine and parts replacements.

The first guard run failed 38/1 in 66 seconds on a direct face catalogue lookup in the new test. I replaced it with hand points and normals through `Mesh::face_at` and repeated the zero take-out. The first broad module run had 659 passes, two ignored and one failure when I stopped that foreground task. The isolated failure was `selecting_a_failed_row_keeps_its_piece_after_the_face_answer`, four messages instead of three. I kept the existing expectation. The added narrow test then failed with “Selected Shell 1. The rest is in Properties”. Both pass at the final head. All final recorded volumes matched, none skipped.

I did not run the entire app crate, model crate, kernel suite or ignored timings. No model source or fixture changed. I did not repeat BU's full independent measurement matrix. The changelog explains the coarse allowance with 6996.076 → about 10000 mm² and 5750 → about 5800 mm³. Tighter bounds, the exact Shell error, Chamfer rules, short ends and thick rim remain open.

The first `date` was December 16 at 12:09:06 PST. The final module run ended at 16:40:00 PST. All 116 of my direct hidden launches across baseline, controls and repaired runs acknowledged remote `quit`, exited 0 and were confirmed gone by `pgrep`. The unmodified demo gate managed its windows. No task of mine remains running. `git diff --check ee7e753b HEAD` passed and `git status --short` was empty. All commits are local on `aboutdigits1`.