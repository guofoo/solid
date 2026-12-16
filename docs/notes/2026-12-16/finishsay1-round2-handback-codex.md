# finishsay1, round 2 (N-396): the Codex engineer's hand-back, 2026-12-15 19:00 to 2026-12-16 02:20

The engineer's last message, kept as it came; its fuller report follows it. Its run records, take-out diffs and windows are in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage4/`.

---

# finishsay1 · Round 2 · N-396

**Head `8facdb90d4d75168e3c430429756c7139303786b` on `finishsay1`.** The requested final runs passed. All 258 field edits agreed with their expected answers. Both Show and Roll Forward led to an open sketch on both routes. The broken plane was repaired through Use Pick and opened Sketch 2.

[Full report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report4.md>) · [Run records](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage4/runs.tsv>)

| Local commit | Change |
|---|---|
| `e7dbeefc` | One six-place formatter, constraint names, field and receipt tests |
| `de93587a` | Follow Sketch on Face through visibility, rollback, repair and rebuild |
| `ff47300a` | Changelog for v0.34.6 |
| `b394dfed` | Correct the model's diagonal and conflict expectations |
| `8facdb90` | Describe the build at the refused click so the words stay true after completion |

## Law N

`field_number` prints fixed decimal notation to six places, trims fractional zeros and the decimal point, and returns `0` for magnitudes below `solid_engine::SMALLEST_LENGTH`. No minus zero or exponent. `show_number` is unchanged for computed readings. Parsing, file precision, the engine and the Hole report are unchanged.

I put the shared function in `crates/model/src/lib.rs` and re-exported it from `app/src/fields.rs`. The reason was a real Value edit. A stored `19.98765432109` produced “Length 1 = 19.988 mm” through the model's three-place name writer. The name, receipt and Value now show `19.987654`. The file still holds `19.98765432109`. The model's 60 × 40 diagonal now reads “Distance 1 = 72.111026 mm” in both its name and conflict message, formerly `72.111`.

The following callers changed.

- `fields.rs` uses the same writer for flat Hole offsets, sketch point U/V, previous and requested point positions, solver comparison and the resulting point receipt. `sketch_ui.rs` uses it for Corners, rectangle centre and sizes, circle centre and diameter. `geometry_field` is gone.
- `inspect_view.rs` stores one numeric offset and drag start. The typed and geometric variants only chose a formatter. Section field and receipt agree, including after drag cancellation.
- `dimensions.rs`, `feature_dimensions.rs` and `refresh.rs` use it for Value, feature drivers and the active dimension field. `sketch_tools/relations.rs` and its `close_tests.rs` use it for the length omitted on closing. The `full_number` alias is gone.
- `crates/model/src/document/sketch.rs` and `sketch/references.rs` share it for length, distance including projected and round references, pattern translations, radius offsets, diameters, radii and angles.
- The existing switches stay for Linear Pattern along X, a picked edge or a cylinder, Circular Pattern sweep, Rib thickness edits, sketch Fillet corners, stored dimension labels and combination densities. Rib creation describes the join. The cylinder Hole's final receipt gives the cut count, so the table also checks its pending creation sentence.

The old expectations for `0.1+0.2`, one radian, one third inch and stored `1e-7` are back to `0.3`, `57.29578`, `8.466667` and `0`.

Of the files changed this round, `sketch_ui.rs` alone is byte-for-byte `main`. No changed test file is identical in full. `patterns/tests.rs` retains the cylinder helper, `fields/tests.rs` adds floor and storage checks, and `inspect_view.rs` retains the projected, typed and dragged offset test. `measurement/tests.rs` was already identical and stays so.

## Field evidence

The placement test opens documents, selects rows and reads all six controls. It uses BO's turned document, copied into the tests, and adds a Cylinder through the toolbar beside a Box at X `12.3456789` turned 37° about X and 30° about Z.

These hand-written expectations also matched the final hidden windows at 1,320 points.

| Document and row | X, Y, Z | Rotation X, Y, Z |
|---|---|---|
| README bracket, Sketch 2 | 0, 10, 0 | 0, 0, 0 |
| Knob, D sketch | 0, 0, 0 | 180, 0, 0 |
| Turned box, Sketch 1 | 10.34909, 3.458193, 3.009075 | 37, 0, 30 |
| Linear Pattern copy 3, Sketch 2 | 24.846916, -43.036121, -37.446988 | 46.240038, -33.565165, 0 |
| Added Cylinder 1 | 81.34118, 20, 0 | 0, 0, 0 |

| Typed | Field | Hidden window receipt |
|---|---|---|
| `0.3in` | 7.62 | Width 7.62 mm |
| `0.7 in` | 17.78 | Depth 17.78 mm |
| `0.1+0.2` | 0.3 | Height 0.3 mm |
| `1in/3` | 8.466667 | Width 8.466667 mm |
| `1rad` | 57.29578 | Rotation X 57.29578 degrees |
| `12.3456789` | 12.345679 | Position X 12.345679 mm |
| `0.000001` | 0.000001 | Position X 0.000001 mm |
| `0.0000009` | 0 | Position X 0 mm |

`refresh/tests/field_numbers.rs` maps the numeric controls of 16 row kinds. The old kind keys collided between shapes and features, skipping Cone, Sphere and Torus. The final table clicks the row, types, reads back, returns, checks Properties and the caption, and requires the receipt or refusal.

Of 128 controls, 90 are placement, 14 density and 24 parameters.

| Field | Receipt |
|---|---|
| X/Y/Z and rotations | Position X/Y/Z in mm, Rotation X/Y/Z in degrees |
| Density | Density in g/cm³ |
| Box, Cylinder, Cone, Sphere, Torus | Shape parameter caption in mm, covering Width, Height, Depth, Radius, Top radius and Tube radius |
| Extrude, Plane, Union, Mirror | Depth and Draft, Plane distance, Blind depth, Offset |
| Hole | Diameter. Point count is read-only and says “The holes are at the points of the sketch. Press Edit points to move them.” |
| Fillet, Chamfer, Shell | Radius, Size, Thickness |
| Linear Pattern, Revolve | Spacing and Count, Angle |

Only the pattern caption repeats a mapped number, the requested count in “of N cut”. Other captions give name and state. Valid Count and Revolve edits supplement fractional and negative inputs.

The separate 1,209-cell builder table checks display text, not 1,209 live receipts. The other receipt probes cover the three linear routes, Circular sweep, Rib, sketch Fillet, density, Section and a stored dimension.

| Table | Wrong on `8cc4df73` | Wrong after repair |
|---|---:|---:|
| Field edits | 126 / 258 | 0 |
| Builder texts | 276 / 1,209 | 0 |
| Placement components | 13 / 30 | 0 |
| Typed conversions | 7 / 8 | 0 |
| Linear creation receipts | 3 / 6 | 0 |

The three linear receipt failures were at `4.12345678`. The initial map run used the old selection entry. The final map also takes the list click and checks the specific refusal words.

## Law F

`finish/support.rs` writes the obstacle. `planes.rs` uses the same diagnosis at sketch entry. A pending nested build, a lost reference and other unavailable frames have separate answers. `finish.rs` keeps the existing wait wording for other commands. Show and Roll Forward still end the tool.

The support table has 29 targets on two routes. Sixteen cells open immediately, including two fixed sketches, two sketch-row clicks cancel, and the other 40 follow the answer. **All 58 passed.** The baseline had six wrong cells, with ten assertions failing because the four Show and Roll Forward cells also failed at the next click. Separate cases cover several rows, four rebuild orders and both routes with a held plane answer.

The shared prompt is “Click a flat face or a plane to start a sketch on it.” The ordinary opening reads “Line: click the corners. Return closes the outline”.

| Obstacle | Words and outcome |
|---|---|
| Hidden row | “Part 1 is hidden. Show Part 1, then press Sketch on Face and click a flat face.” Both hidden routes gave “Shown Part 1. Sketch on Face cancelled”. Press again, follow the prompt, click the face, Sketch 1 opens. |
| Rolled row | “Fillet 1 is rolled back. Roll forward, then press Sketch on Face and click a flat face.” Both gave “Rolled forward to the whole part. Sketch on Face cancelled”. The next press gave “You clicked the Fillet 1 row.” and the prompt. The top face opened Sketch 3. |
| Lost plane | “Plane 1 lost its reference. Press Escape, select Plane 1 and press Use Pick.” Health added “Plane 1 failed. Plane 1: the side of Extrude 1 along Curve 999 is gone. Pick a flat face”. Both table routes reached “Click the new flat face” and opened a sketch after repair. |
| Plane still building | “Plane 1 was still being built. Click its row again when it is ready.” Release the held answer, then click the row. Both routes open. In the hidden replay “Updated Plane 1 from the side of Extrude 1 along Line 4” preceded this answer. When “Finding plane” cleared, the row opened Sketch 2. |
| Rebuilding or replaced body | “The selected body was rebuilding. Click a flat face when it is ready.” or “The displayed part changed while it was being rebuilt. Pick it again”. Release the mesh, click the current face, sketch opens. The other two orders open directly. |
| Curved | “The wall of Cone 1 is curved.”, “The imported face 1 of replay-cone is curved.”, “The wall of Cylinder 1 is curved.”, “The wall of Sphere 1 is curved.”, “The blend of Fillet 1 is curved.”, “The wall of Hole 1, copy 2 of Linear Pattern 1 is curved.” or “That face on Fillet 1 is curved.” Each adds the prompt. A displayed flat face opens a sketch, fixed on triangles. |
| Edge, corner or rim | “You picked Box 1 edge (front / top). Click inside a flat face.” or “You picked edge at Extrude 1 top / Fillet 1 blend. Click inside a flat face.” Flat click opens. |
| Body, failed row, heading or sketch | “You clicked the Box 1 row.”, “You clicked the Fillet 2 row.”, “Part 1 is a heading.”, “Sketch 6 is a sketch.” or “Sketch 3 is a sketch.” Then the prompt and flat click. Tool-first sketch rows instead say “Selected Sketch 6. Sketch on Face cancelled” or the Sketch 3 equivalent. No direction follows cancellation. |
| Empty or hidden view | “No face here.” plus prompt, or just the prompt if nothing was selected before the press. Flat click opens. The sphere and hidden-only scenes were given a visible Box for the next click. |
| Several rows | “More than one item is selected. Click one flat face or one plane.” Flat click opens. Only selection-first can accumulate rows. |
| Failed build | “The selected body could not be built: Cannot build this sketch because two outlines overlap.” The picker remains armed. A flat face on the other body opens. |

**Limits.** No independent real-click fixture forced “The face is no longer selected. Click a flat face.”, “The body changed. Pick a flat face again.”, “[…] is not displayed separately. Click a face on the displayed part.”, “[…] is unavailable. Click another plane or a flat face.” or the deferred “The displayed part changed while solving the sketch. Pick it again”.

These require a lost or stale hit, an undisplayed mesh, a missing frame without a pending job or lost reference, or an open editor. The table follows a changed-body answer if encountered. An early probe using document roots instead of the displayed scene reached it once. I corrected the probe.

I did not change tool persistence, visits or worker replies.

## Verification

All commands used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Times are elapsed seconds from `date`. Counts are passed / failed / ignored.

`T` below expands to `cargo test --release --offline -p solid --`. `stage4` is under the report folder.

| Final command | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | Exit 0 | 2 |
| `python3 stage4/windows/round4.py` | 10 / 0 / 0 windows | 242 |
| `T bar_answers:: bar_fit:: bar_history:: finish::` | 149 / 0 / 0 | 642 |
| `T fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: inspect_view:: visit::` | 315 / 0 / 0 | 1,669 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 39 / 0 / 0 | 58 |
| `T field_numbers:: --nocapture` | 1 / 0 / 0 | 533 |
| `tools/gate/demos.sh` | 34 / 0 / 0 | 882 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 911 / 0 / 4 | 5,832 |

### Independent take-outs

Each ran alone and was restored to clean before the next build. All failed on content.

| Command | Result | Seconds | Evidence |
|---|---|---:|---|
| `T nonzero_spacing_receipt circular_sweep_beside rib_thickness_beside sketch_fillet_uses_size a_combination_shows_which_density a_typed_value_keeps_every_digit --nocapture` | 0 / 6 / 0 | 20 | All three spacings `4.123` beside `4.123457`, sweep `120.123`, thickness `7.123`, corner `2.512`, wrong density, Length `19.988` |
| `T placement_from_documents conversions_beside_the_receipt every_length_and_angle --nocapture` | 0 / 3 / 0 | 171 | Keeping the floor but removing six places broke 11/30 components, 6/8 conversions and 151/1,209 builder texts |
| `T numbers_show_without conversions_beside_the_receipt --nocapture` | 0 / 2 / 0 | 10 | Removing the floor produced `-0` and “Position X 0.000001 mm” for `0.0000009` |
| `T supports_on_both_routes a_plane_still_building a_click_before_replacement --nocapture` | 0 / 3 / 0 | 88 | Six bad route cells, ten assertions, plus the pending plane and early body click. Show and Roll Forward led only to “Selected the top of Box 1” and “Selected the bottom of Extrude 1”. |

### Earlier runs and corrections

- `T field_numbers:: --nocapture` instrumented baseline, 0 / 1 / 0 in 506 s. The focused command was `T bar_answers::numbers:: bar_answers::support:: numbers_show_without every_length_and_angle a_typed_value_keeps_every_digit sketch_fillet_uses_size a_combination_shows_which_density converted_angles_and_fractional on_face_sets_an_oblique leaving_a_rounded_field the_centred_hole --nocapture`. Two test-code compilation failures took 3 and 7 s, no tests ran. After fixing iteration, borrowing and mesh types it ran 5 / 16 / 0 in 117 s, then 21 / 0 / 0 in 183 s after repair. `T field_numbers:: supports_on_both_routes a_plane_still_building a_click_before_replacement --nocapture` on starting production gave 0 / 4 / 0 in 431 s, after correcting the display pick and observing the plane's nested worker.
- `ff47300a` used the same commands as the final run. Field map 1 / 0 / 0 in 1,183 s, build exit 0 in 6 s, windows 9 / 1 / 0 in 258 s, guards 39 / 0 / 0 in 76 s, numbers 315 / 0 / 0 in 1,524 s, model 910 / 1 / 4 in 5,837 s, bar 149 / 0 / 0 in 618 s and demos 34 / 0 / 0 in 1,174 s. The extra plane replay clicked while Properties still said “Finding plane”. I changed the script to wait for that observation to clear. The model failure was the diagonal above.
- `b394dfed` repeated the four take-outs in the listed order with the same failure counts in 24, 213, 12 and 102 s. Build exit 0 in 2 s, windows 10 / 0 / 0 in 211 s and bar 149 / 0 / 0 in 408 s. The replay showed that “Plane 1 is being built” could remain after completion. I changed the words and added a check after release. The run wrapper stopped before the next suite on seeing the edits. All final checks above ran again on `8facdb90`.

## Recorded text and remaining work

No demo step or expected text changed. `visit/tests/savehand/cells.txt` has no change this round. Its one prior difference from `main` is `Visit(Loft, Nothing)`, both routes, “Saved <file>. Pick another closed sketch section for Loft.” to “Saved <file>. Pick the first closed sketch section for Loft.” under N-372.

The changelog records the 483-point closing with two hidden parts and a 56-character name, the disappearing notice on hide, the temporary Cone face name and configurable precision for later.

I did not run the architect's whole app suite or volumes. The engine was untouched, so I did not run its whole crate.

`stage4/runs.tsv` records commands and times. Outputs, take-out diffs, JSON reads, traces and closure records are in `stage4/`.

**Final state verified.** Every replay used a private hidden window and copy, full `json=1` reads and typed-text verification before Return. All 30 replay windows across three passes received remote `quit`, exited 0 and were confirmed gone with `pgrep`. No work of mine remains running. `git status --short` and `git diff --check 8cc4df73..HEAD` are empty. No push or vendor edit.
---

## The fuller report (`report4.md`)

# finishsay1 · Round 2 · N-396

**Head `8facdb90d4d75168e3c430429756c7139303786b` on `finishsay1`.** The requested final runs passed. All 258 field edits agreed with their expected answers. Both Show and Roll Forward led to an open sketch on both routes. The broken plane was repaired through Use Pick and opened Sketch 2.

| Local commit | Change |
|---|---|
| `e7dbeefc` | One six-place formatter, constraint names, field and receipt tests |
| `de93587a` | Follow Sketch on Face through visibility, rollback, repair and rebuild |
| `ff47300a` | Changelog for v0.34.6 |
| `b394dfed` | Correct the model's diagonal and conflict expectations |
| `8facdb90` | Describe the build at the refused click so the words stay true after completion |

## Law N

`field_number` prints fixed decimal notation to six places, trims fractional zeros and the decimal point, and returns `0` for magnitudes below `solid_engine::SMALLEST_LENGTH`. No minus zero or exponent. `show_number` is unchanged for computed readings. Parsing, file precision, the engine and the Hole report are unchanged.

I put the shared function in `crates/model/src/lib.rs` and re-exported it from `app/src/fields.rs`. The reason was a real Value edit. A stored `19.98765432109` produced “Length 1 = 19.988 mm” through the model's three-place name writer. The name, receipt and Value now show `19.987654`. The file still holds `19.98765432109`. The model's 60 × 40 diagonal now reads “Distance 1 = 72.111026 mm” in both its name and conflict message, formerly `72.111`.

The following callers changed.

- `fields.rs` uses the same writer for flat Hole offsets, sketch point U/V, previous and requested point positions, solver comparison and the resulting point receipt. `sketch_ui.rs` uses it for Corners, rectangle centre and sizes, circle centre and diameter. `geometry_field` is gone.
- `inspect_view.rs` stores one numeric offset and drag start. The typed and geometric variants only chose a formatter. Section field and receipt agree, including after drag cancellation.
- `dimensions.rs`, `feature_dimensions.rs` and `refresh.rs` use it for Value, feature drivers and the active dimension field. `sketch_tools/relations.rs` and its `close_tests.rs` use it for the length omitted on closing. The `full_number` alias is gone.
- `crates/model/src/document/sketch.rs` and `sketch/references.rs` share it for length, distance including projected and round references, pattern translations, radius offsets, diameters, radii and angles.
- The existing switches stay for Linear Pattern along X, a picked edge or a cylinder, Circular Pattern sweep, Rib thickness edits, sketch Fillet corners, stored dimension labels and combination densities. Rib creation describes the join. The cylinder Hole's final receipt gives the cut count, so the table also checks its pending creation sentence.

The old expectations for `0.1+0.2`, one radian, one third inch and stored `1e-7` are back to `0.3`, `57.29578`, `8.466667` and `0`. Of the files changed this round, `sketch_ui.rs` alone is byte-for-byte `main`. No changed test file is identical in full. `patterns/tests.rs` retains the cylinder helper, `fields/tests.rs` adds floor and storage checks, and `inspect_view.rs` retains the projected, typed and dragged offset test. `measurement/tests.rs` was already identical and stays so.

## Field evidence

The placement test opens documents, selects rows and reads all six controls. It uses BO's turned document, copied into the tests, and adds a Cylinder through the toolbar beside a Box at X `12.3456789` turned 37° about X and 30° about Z. These hand-written expectations also matched the final hidden windows at 1,320 points.

| Document and row | X, Y, Z | Rotation X, Y, Z |
|---|---|---|
| README bracket, Sketch 2 | 0, 10, 0 | 0, 0, 0 |
| Knob, D sketch | 0, 0, 0 | 180, 0, 0 |
| Turned box, Sketch 1 | 10.34909, 3.458193, 3.009075 | 37, 0, 30 |
| Linear Pattern copy 3, Sketch 2 | 24.846916, -43.036121, -37.446988 | 46.240038, -33.565165, 0 |
| Added Cylinder 1 | 81.34118, 20, 0 | 0, 0, 0 |

| Typed | Field | Hidden window receipt |
|---|---|---|
| `0.3in` | 7.62 | Width 7.62 mm |
| `0.7 in` | 17.78 | Depth 17.78 mm |
| `0.1+0.2` | 0.3 | Height 0.3 mm |
| `1in/3` | 8.466667 | Width 8.466667 mm |
| `1rad` | 57.29578 | Rotation X 57.29578 degrees |
| `12.3456789` | 12.345679 | Position X 12.345679 mm |
| `0.000001` | 0.000001 | Position X 0.000001 mm |
| `0.0000009` | 0 | Position X 0 mm |

`refresh/tests/field_numbers.rs` maps the numeric controls of 16 row kinds. The old kind keys collided between shapes and features, skipping Cone, Sphere and Torus. The final table clicks the row, types, reads back, returns, checks Properties and the caption, and requires the receipt or refusal. Of 128 controls, 90 are placement, 14 density and 24 parameters.

| Field | Receipt |
|---|---|
| X/Y/Z and rotations | Position X/Y/Z in mm, Rotation X/Y/Z in degrees |
| Density | Density in g/cm³ |
| Box, Cylinder, Cone, Sphere, Torus | Shape parameter caption in mm, covering Width, Height, Depth, Radius, Top radius and Tube radius |
| Extrude, Plane, Union, Mirror | Depth and Draft, Plane distance, Blind depth, Offset |
| Hole | Diameter. Point count is read-only and says “The holes are at the points of the sketch. Press Edit points to move them.” |
| Fillet, Chamfer, Shell | Radius, Size, Thickness |
| Linear Pattern, Revolve | Spacing and Count, Angle |

Only the pattern caption repeats a mapped number, the requested count in “of N cut”. Other captions give name and state. Valid Count and Revolve edits supplement fractional and negative inputs. The separate 1,209-cell builder table checks display text, not 1,209 live receipts. The other receipt probes cover the three linear routes, Circular sweep, Rib, sketch Fillet, density, Section and a stored dimension.

Against `8cc4df73` production, 126 of 258 edits, 276 of 1,209 builder texts, 13 of 30 placement components and 7 of 8 typed cells were wrong. Three of six linear receipts failed at `4.12345678`. All those checks passed after repair. The initial map run used the old selection entry. The final map also takes the list click and checks the specific refusal words.

## Law F

`finish/support.rs` writes the obstacle. `planes.rs` uses the same diagnosis at sketch entry. A pending nested build, a lost reference and other unavailable frames have separate answers. `finish.rs` keeps the existing wait wording for other commands. Show and Roll Forward still end the tool.

The support table has 29 targets on two routes. Sixteen cells open immediately, including two fixed sketches, two sketch-row clicks cancel, and the other 40 follow the answer. All 58 passed. The baseline had six wrong cells, with ten assertions failing because the four Show and Roll Forward cells also failed at the next click. Separate cases cover several rows, four rebuild orders and both routes with a held plane answer.

The shared prompt is “Click a flat face or a plane to start a sketch on it.” The ordinary opening reads “Line: click the corners. Return closes the outline”.

| Obstacle | Words and outcome |
|---|---|
| Hidden row | “Part 1 is hidden. Show Part 1, then press Sketch on Face and click a flat face.” Both hidden routes gave “Shown Part 1. Sketch on Face cancelled”. Press again, follow the prompt, click the face, Sketch 1 opens. |
| Rolled row | “Fillet 1 is rolled back. Roll forward, then press Sketch on Face and click a flat face.” Both gave “Rolled forward to the whole part. Sketch on Face cancelled”. The next press gave “You clicked the Fillet 1 row.” and the prompt. The top face opened Sketch 3. |
| Lost plane | “Plane 1 lost its reference. Press Escape, select Plane 1 and press Use Pick.” Health added “Plane 1 failed. Plane 1: the side of Extrude 1 along Curve 999 is gone. Pick a flat face”. Both table routes reached “Click the new flat face” and opened a sketch after repair. |
| Plane still building | “Plane 1 was still being built. Click its row again when it is ready.” Release the held answer, then click the row. Both routes open. In the hidden replay “Updated Plane 1 from the side of Extrude 1 along Line 4” preceded this answer. When “Finding plane” cleared, the row opened Sketch 2. |
| Rebuilding or replaced body | “The selected body was rebuilding. Click a flat face when it is ready.” or “The displayed part changed while it was being rebuilt. Pick it again”. Release the mesh, click the current face, sketch opens. The other two orders open directly. |
| Curved | “The wall of Cone 1 is curved.”, “The imported face 1 of replay-cone is curved.”, “The wall of Cylinder 1 is curved.”, “The wall of Sphere 1 is curved.”, “The blend of Fillet 1 is curved.”, “The wall of Hole 1, copy 2 of Linear Pattern 1 is curved.” or “That face on Fillet 1 is curved.” Each adds the prompt. A displayed flat face opens a sketch, fixed on triangles. |
| Edge, corner or rim | “You picked Box 1 edge (front / top). Click inside a flat face.” or “You picked edge at Extrude 1 top / Fillet 1 blend. Click inside a flat face.” Flat click opens. |
| Body, failed row, heading or sketch | “You clicked the Box 1 row.”, “You clicked the Fillet 2 row.”, “Part 1 is a heading.”, “Sketch 6 is a sketch.” or “Sketch 3 is a sketch.” Then the prompt and flat click. Tool-first sketch rows instead say “Selected Sketch 6. Sketch on Face cancelled” or the Sketch 3 equivalent. No direction follows cancellation. |
| Empty or hidden view | “No face here.” plus prompt, or just the prompt if nothing was selected before the press. Flat click opens. The sphere and hidden-only scenes were given a visible Box for the next click. |
| Several rows | “More than one item is selected. Click one flat face or one plane.” Flat click opens. Only selection-first can accumulate rows. |
| Failed build | “The selected body could not be built: Cannot build this sketch because two outlines overlap.” The picker remains armed. A flat face on the other body opens. |

**Limits.** No independent real-click fixture forced “The face is no longer selected. Click a flat face.”, “The body changed. Pick a flat face again.”, “[…] is not displayed separately. Click a face on the displayed part.”, “[…] is unavailable. Click another plane or a flat face.” or the deferred “The displayed part changed while solving the sketch. Pick it again”. These require a lost or stale hit, an undisplayed mesh, a missing frame without a pending job or lost reference, or an open editor. The table follows a changed-body answer if encountered. An early probe using document roots instead of the displayed scene reached it once. I corrected the probe. I did not change tool persistence, visits or worker replies.

## Verification

All commands used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Times are elapsed seconds from `date`. Counts are passed / failed / ignored. `T` below expands to `cargo test --release --offline -p solid --`. `stage4` is under the report folder.

| Final command | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 2 |
| `python3 stage4/windows/round4.py` | 10 / 0 / 0 windows | 242 |
| `T bar_answers:: bar_fit:: bar_history:: finish::` | 149 / 0 / 0 | 642 |
| `T fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: inspect_view:: visit::` | 315 / 0 / 0 | 1669 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 39 / 0 / 0 | 58 |
| `T field_numbers:: --nocapture` | 1 / 0 / 0 | 533 |
| `tools/gate/demos.sh` | 34 / 0 / 0 | 882 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 911 / 0 / 4 | 5832 |

### Independent take-outs

Each ran alone and was restored to clean before the next build. All failed on content.

| Command | Result | Seconds | Evidence |
|---|---|---:|---|
| `T nonzero_spacing_receipt circular_sweep_beside rib_thickness_beside sketch_fillet_uses_size a_combination_shows_which_density a_typed_value_keeps_every_digit --nocapture` | 0 / 6 / 0 | 20 | All three spacings `4.123` beside `4.123457`, sweep `120.123`, thickness `7.123`, corner `2.512`, wrong density, Length `19.988` |
| `T placement_from_documents conversions_beside_the_receipt every_length_and_angle --nocapture` | 0 / 3 / 0 | 171 | Keeping the floor but removing six places broke 11/30 components, 6/8 conversions and 151/1,209 builder texts |
| `T numbers_show_without conversions_beside_the_receipt --nocapture` | 0 / 2 / 0 | 10 | Removing the floor produced `-0` and “Position X 0.000001 mm” for `0.0000009` |
| `T supports_on_both_routes a_plane_still_building a_click_before_replacement --nocapture` | 0 / 3 / 0 | 88 | Six bad route cells, ten assertions, plus the pending plane and early body click. Show and Roll Forward led only to “Selected the top of Box 1” and “Selected the bottom of Extrude 1”. |

### Earlier runs and corrections

- `T field_numbers:: --nocapture` instrumented baseline, 0 / 1 / 0 in 506 s. The focused command was `T bar_answers::numbers:: bar_answers::support:: numbers_show_without every_length_and_angle a_typed_value_keeps_every_digit sketch_fillet_uses_size a_combination_shows_which_density converted_angles_and_fractional on_face_sets_an_oblique leaving_a_rounded_field the_centred_hole --nocapture`. Two test-code compilation failures took 3 and 7 s, no tests ran. After fixing iteration, borrowing and mesh types it ran 5 / 16 / 0 in 117 s, then 21 / 0 / 0 in 183 s after repair. `T field_numbers:: supports_on_both_routes a_plane_still_building a_click_before_replacement --nocapture` on starting production gave 0 / 4 / 0 in 431 s, after correcting the display pick and observing the plane's nested worker.
- `ff47300a` used the same commands as the final run. Field map 1 / 0 / 0 in 1183 s, build exit 0 in 6 s, windows 9 / 1 / 0 in 258 s, guards 39 / 0 / 0 in 76 s, numbers 315 / 0 / 0 in 1524 s, model 910 / 1 / 4 in 5837 s, bar 149 / 0 / 0 in 618 s and demos 34 / 0 / 0 in 1174 s. The extra plane replay clicked while Properties still said “Finding plane”. I changed the script to wait for that observation to clear. The model failure was the diagonal above.
- `b394dfed` repeated the four take-outs in the listed order with the same failure counts in 24, 213, 12 and 102 s. Build exit 0 in 2 s, windows 10 / 0 / 0 in 211 s and bar 149 / 0 / 0 in 408 s. The replay showed that “Plane 1 is being built” could remain after completion. I changed the words and added a check after release. The run wrapper stopped before the next suite on seeing the edits. All final checks above ran again on `8facdb90`.

No demo step or expected text changed. `visit/tests/savehand/cells.txt` has no change this round. Its one prior difference from `main` is `Visit(Loft, Nothing)`, both routes, “Saved <file>. Pick another closed sketch section for Loft.” to “Saved <file>. Pick the first closed sketch section for Loft.” under N-372.

The changelog records the 483-point closing with two hidden parts and a 56-character name, the disappearing notice on hide, the temporary Cone face name and configurable precision for later. I did not run the architect's whole app suite or volumes. The engine was untouched, so I did not run its whole crate.

`stage4/runs.tsv` records commands and times. Outputs, take-out diffs, JSON reads, traces and closure records are in `stage4/`. Every replay used a private hidden window and copy, full `json=1` reads and typed-text verification before Return. All 30 replay windows across three passes received remote `quit`, exited 0 and were confirmed gone with `pgrep`. No work of mine remains running. `git status --short` and `git diff --check 8cc4df73..HEAD` are empty. No push or vendor edit.
