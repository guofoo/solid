Can this be merged: Yes

All six findings are fixed on `fixribs` at `2668f4e`. The final offline release suite passed 1,355 tests with four repository-marked tests ignored. All 29 demo scripts passed on that build, with v0.26 passing three times. Six runs that started before the last placement correction were repeated. No demo timed out, and every app process exited. The worktree is clean.

**2. Exact hole volume.** The 23° radial counterbore reproduced at 50,068.541 mm³. Exact cutters now locate the entry on the stock’s bounded B-rep faces. I chose the permitted flat-entry rule. A saved hole on a curved wall gets an approximate volume and an explanation. `radial_drills_on_a_cylinder_always_identify_the_curved_entry` covers 0°, 23° and −37°, blind holes and through rows, simple and tapped drills, counterbores and countersinks. The hidden window showed the approximate-volume warning at both 0° and 23°. Flat entries, mirrored holes and bolt circles still match their formulas to 0.001 mm³. Commit `6f7b07e`.

**3. Add beside a rib.** The new box overlapped the rotated rib by 1,260.000 mm³. `add_shape_clears_the_exact_end_of_a_rotated_rib_and_its_pattern` now measures 0.000 mm³ overlap and 20.000 mm clearance at either end and beside a patterned rib. The hidden-window Add Box command also gave 20.000 mm clearance. The first full suite caught a regression on the sample flange. Add waited for geometry although the dimensions already bounded the part. `fixed_dimension_features_place_a_new_shape_before_the_display_worker_finishes` and the existing Save-conflict test both pass after the follow-up. Commits `9c6120d` and `2668f4e`.

**5. Rib across a gap.** Three section samples missed the 0.8 mm notch. The builder now checks the full strip of contact, including curved trim boundaries on an exact body. `a_rib_contacts_both_walls_between_the_middle_and_ends_of_its_thickness` exercises both walls, both thickness directions and notches outside contact. `a_round_notch_grazing_the_contact_corner_cannot_hide_between_chords` distinguishes a 0.0001 mm incursion from a clear rim. An end-face rib still joins across the available stock. Commit `1a160ff`.

**12. Two ends on one wall.** The builder discarded a valid pocket when its endpoints landed on the same edge. `both_ends_on_one_flat_wall_enclose_a_rib_in_either_drawing_direction` now measures the 18.000 mm² triangle adding 108.000 mm³ in either drawing direction. Flipping toward open air gives a reason. Inside a closed aperture, both complementary pockets build to their calculated volumes. Commit `775ffa8`.

**8. Converted sketch geometry.** Rib now uses the same section lookup for the sketch frame and its evaluated geometry. `a_rib_with_a_converted_construction_edge_rebuilds_on_its_face` keeps the rib at 57,420.000 mm³ with a converted guide and a separate hand-drawn construction line. It reopens and follows the bracket from 80 to 120 mm. The neighboring test exercises both Loft section orders and both Sweep sketch roles. Commit `3c5b844`.

**9. Named rib faces.** The slope now names the sketch line that made it. Exposed sides along the stock name their supporting faces. `sketches_follow_each_rib_slope_and_the_exposed_supports_after_resize` attaches sketches to both slopes, both caps and both exposed walls of a rib with a converted guide. All six retain their identities and follow their planes after a bracket resize, a sketch edit and reopening. A collinear-line test checks a slope with two generators. On the hidden window, both Sketch on Face and Use Pick saved the same slope identity and retained it through reopening and saving again. Commit `1e81dce`.

**Deferred UI work.** A model command taking the selected item IDs could resolve the stock and return the proposed Rib and its build recipe together. It would own the 6 mm thickness and initial side, with tests for either selection order, an attached sketch and ambiguous stock. The app would submit the recipe and display the result.

**Merge overlap.** The Shell branch also edits `crates/engine/src/exact/recipe.rs`. This branch changes the Hole and Rib arms there. The other changed files are listed below.

- Repository root — `CHANGELOG.md`.
- `crates/engine/src/` — `bindings/sketch.rs`, `exact.rs`, `exact/drill.rs`, `exact/names.rs`, `exact/rib_contact.rs`, `extrusion_end.rs`, `face_plane.rs`, `finish.rs`, `footprint.rs`, `hole_shape.rs`, `lib.rs`, `mesh_engine.rs`, `names.rs` and `rib.rs`.
- `crates/engine/tests/` — `hole_profiles.rs` and `rib.rs`.
- `crates/model/src/` — `document.rs`, `document/attachment.rs`, `document/sketch/paths.rs` and `document/sketch/references.rs`. The model test file is `crates/model/tests/reference_planes.rs`.
- `vendor/csg_brep_model/src/` — `engine.rs` and `tess.rs`.

The supplemental slope-window driver initially failed on an empty text field and a label the reopened properties panel does not display. Its final run drew the circle with two clicks and checked the saved face identities after reopening. No demo script changed. [Hand-back](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixview/report-fixribs.md) · [Verification log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixview/ribs/verified.log)
