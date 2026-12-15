# Refusals near Sketch on Face

This is a source audit. Only the linked measurement tables in the report count window trials. The raw [string candidates](grep.tsv) include prompts and false positives. This table follows guard branches for shared requirements, alternatives and compound numeric bounds. Single-condition refusals with optional remedies, pure menus, field labels, worker infrastructure, file operations and instructions before any pick are outside the count. Model and engine entries below are selected call-throughs. Text in braces is a format slot. Locations start in app/src unless prefixed with crates/.

## Finish and selection

| Source and function | Words | States reaching them |
|---|---|---|
| finish.rs:326 picked_face | To sketch on a face, pick a flat face of a part of its own | No single pick, edge, curved face or no current flat normal. One known failed or stale body can get its own earlier answer. No ownership check here. |
| finish.rs:324 picked_face | Pick flat faces to leave open on one part of its own | One opening expected, no face or wrong surface. Multiple openings have separate checks at 498–499 for mixed bodies and nonflat openings. |
| finish.rs:325 picked_face | Pick a flat or cylindrical face for the hole on a part of its own, or select a sketch with points | Wrong count or kind, or unavailable flat normal outside the cylinder, round-face and sketch routes. |
| finish.rs:336 picked_face | Hole needs a selected flat or cylindrical face, or a sketch with points. Click the face, then press Hole | Exactly one built body row and no subpart. The missing face is known. |
| finish.rs:348 edge_modifier | Pick edges on one body, or select the body for all sharp edges. Choose a part of its own | No single unambiguous body, nested non-repair input, non-body, face instead of edge, mixed bodies or missing current edge. Whole-body mode is valid too. |
| parts.rs:99 pickable_body | Pick a visible part of its own | Mesh exists but item is absent from displayed inputs or hidden outside repair. Missing mesh gets a wait message. |
| finish/hole_points.rs:31 sketch_hole_body | Select the sketch and the part to drill (Shift-click the part), then press Hole | A sketch is already in hand. No unambiguous target by rollback, explicit body, support or sole visible body. Multiple choices in an open Hole get a different answer. |
| finish.rs:265 suppress_selected | Select one finishing feature | Suppress or enable with wrong count or ineligible kind. Remove at 280 and 287 also shares count and missing row, with a separate wrong-kind explanation. |
| finish.rs:445 repick_job | Select a failed or suppressed finishing feature | Wrong count, item cannot be repaired, or unsupported modifier. Missing replacement is checked separately at 452. |
| finish.rs:452 repick_job | Pick the replacement face or edges first | No replacement picked. The tool knows which of face or edges it needs. |
| finish.rs:462 edge_set_job | Select a Fillet or a Chamfer | Missing row or wrong kind for replacing the edge set. |
| edge_edit.rs:314 start_edge_edit | Select one Fillet or Chamfer, then press Edges | Wrong count or no stored finish edges. Rollback and suppression are separate. |
| history.rs:174 roll_back | Select one feature in the tree to roll back | Wrong count only. A single unsuitable feature is checked by history_input. |
| finish/face_sketch.rs:49 apply_face_sketch | This face has no lasting name. Pick a flat face on an exact body. | Replacement support has no lasting name, including exact ambiguous and triangle meshes. A new sketch instead reports why it is fixed. |
| inspect_view.rs:147 section_on_face | Pick a flat face for Section | No hit or edge in choose_section_face or section_on_face, also used as a prompt. A face without a plane gets “Section needs a flat face”. |

## Profiles and references

| Source and function | Words | States reaching them |
|---|---|---|
| features.rs:494 make_feature_at_depth | Select an unused sketch with a closed outline | Wrong count or standalone extrude rejects the item at 497, including already used and no closed outline. |
| features.rs:508 revolve_cut | For Revolve Cut, select an unused sketch with a closed outline | No root sketch in the selection for Revolve Cut. Missing axis and invalid cut inputs have other answers. |
| features.rs:522 revolve_job | To revolve, select an unused sketch with a closed outline | Count other than one or no root sketch. The axis and shape are later checks. |
| crates/model/src/document/extrusions.rs:218 extrusion_inputs | For {}, select an unused sketch with a closed outline and a part of its own | No pair, no unused closed profile, wrong stock type or stock unavailable in this history. Also returned by a draft cut. |
| crates/model/src/document/extrusions.rs:391 change_extrusion_end | Pick a named flat face on the stock for Up to Face. | No single named face or name outside stock. app/src/extrusion_ends/pick.rs extrusion_end_face collapses wrong count, missing current mesh and no suitable name. |
| crates/model/src/document/history.rs:343 combine_at | Select two or more bodies: the first one selected is the base | Empty, no second body, non-body tool or wrapping failed. Stock and dependency checks can give other reasons. |
| sections.rs:82 section_job_with_thickness | Sweep needs a profile sketch and a path sketch: Shift-click them in the list | Row count other than two. With two, profile and path validation are later and specific. |
| sections.rs:83 section_job_with_thickness | Loft needs two or more sketches: Shift-click them in the list | Fewer than two rows. Does not yet establish section eligibility. |
| crates/model/src/document/rib.rs:58 rib_candidate_for_selection | Select a line sketch and its body for Rib. | No pair or sole usable sketch selection. With a single sketch and ambiguous stock, asks to Shift-select both. |
| crates/model/src/document/rib.rs:35 rib_inputs | Choose a root body and an unused line sketch for the Rib. | Body or sketch already has a parent. |
| crates/model/src/document/rib.rs:10 rib_path | Rib needs one open line or one connected chain of lines. | Sketch contains a closed outline. Closed or non-straight path at 18 gets the variant with “straight lines”. |
| features/sketch_inputs.rs:49 prepare_feature_sketch | {name} needs one connected open path for Rib. Draw or repair the path. | Finishing for Rib without exactly one path. No path and several paths share this. |
| patterns.rs:561 configured_pattern_job | For {}, select a part of its own | No unique repeat selection without a more specific refusal, no usable repeatable body, or missing root. Two independent boxes reach this. |
| patterns.rs:569 configured_pattern_job | Select a body of its own and one plane for Mirror | A plane already chosen with a non-body or ineligible repeat seed. |
| patterns.rs:606 configured_pattern_job | Pick one round face or edge for the axis. {question} | Extra compatible reference after the first. The axis question can also take a straight edge. |
| patterns.rs:608 configured_pattern_job | Pick one part to set the plane or direction | Extra candidate for Mirror or Linear. The command knows which reference is wanted. |
| crates/engine/src/repeat.rs:100 resolve | Pick a part with a unique name on an exact body. | Mesh after re-evaluation is inexact or the picked feature has no unique name. Lost hit is a separate earlier branch. |
| planes.rs:272 plane_face | Pick one or two flat faces for a plane | Non-face while waiting, non-face in start_plane at 317 or more than two otherwise usable faces at 340. A round face gets the specific reason at 192. |
| planes.rs:365 start_plane | A plane needs a named flat face on an exact body | Inexact body or failed sketch_support lookup at 369 on a face already known flat. |
| planes.rs:193 start_plane_sketch | Wait for the plane, or repair its face with Use Pick | Plane frame unavailable, whether still pending or permanently unresolved. See also inspect_view.rs at 276. |

## Sketch tools and measurements

| Source and function | Words | States reaching them |
|---|---|---|
| part_sketch.rs:197 choose_reference_at | Pick one replacement support edge. | No single support at the point or support lookup failed. |
| part_sketch.rs:286 part_command | Pick a referenced curve, point or dimension. | No link for the picked curve, point or label, or wrong selection shape. Several linked curves get a distinct message. |
| part_sketch.rs:297 part_command | Shift-click one replacement support edge. | Replacement mode with zero or multiple sources. |
| part_sketch.rs:348 dimension_to_source | Pick two parallel edges, two round edges, or a sketch item and one support edge. | No supported pair solution and not exactly one source edge. |
| part_sketch.rs:366 dimension_to_source | Pick one sketch point or line and one support edge. | One edge already chosen and multiple sketch picks. |
| part_sketch.rs:381 dimension_to_source | Pick a sketch point or line to dimension to the rim. | Round rim already known, incompatible sketch pick. |
| part_sketch.rs:386 dimension_to_source | Pick a point or line and a round edge parallel to the sketch plane. | Rim converted but geometry cannot construct the requested measurement. |
| part_sketch.rs:398 dimension_to_source | Pick a parallel sketch line or one of its endpoints. | Specifically nonparallel lines. Useful alternatives rather than a claim that both failed. |
| part_sketch.rs:405 dimension_to_source | Pick a sketch point, circle or straight line. | Unsupported pick against a straight edge. |
| dimensions/tool.rs:114 place_axis_dimension | Pick a point or a parallel line and a centreline. | axis_dimension_measure returned no measure for the given placement. |
| sketch_copies.rs:133 apply_copy | Pick the direction line last, after the points or curves to copy | Direction Line with last pick not a curve, or insufficient seed and guide picks at 138. |
| sketch_copies.rs:44 row | Enter a whole count, spacing and direction, for example 5 8 X or 5, 8, X | Combined row entry does not yield count, spacing and direction. |

## Numeric and choice boundaries

| Source and function | Words | States reaching them |
|---|---|---|
| commands/picking.rs:548 start_picked_feature | Count must be a whole number from 2 to 200 | Count parse, units, non-integral or outside 2–200. Also patterns.rs at 1273 and sketch_copies.rs at 38 and 151. This is a domain, not a specific diagnosis. |
| commands/picking.rs:557 start_picked_feature | Enter nonzero spacing of at least 0.000001 mm | Absolute spacing below minimum including zero. Negative spacing of sufficient magnitude passes. |
| commands/picking.rs:561 start_picked_feature | Enter a sweep of at most 360 degrees with distinct copy angles | Outside 0 to 360 or spacing of angles below minimum, including zero. Full turn uses count intervals. |
| patterns.rs:1250 edit_pattern | Spacing must be a finite, nonzero number | Edited spacing fails numeric conversion or is zero. Other parse failures can be reported first. |
| fields.rs:310 apply_field | Angle must be greater than zero and at most 360 degrees | Angle outside the accepted range. Also patterns.rs at 1264. |
| sketch_tools/next.rs:512 read_line_size | Enter a positive length, or a length and angle from the horizontal axis, such as 20 45 | Invalid typed length or length and angle syntax or domain. |
| sketch_tools.rs:569 parse_path | Expected two finite coordinates at '{s}', for example 10 20 or 10,20 | Coordinate pair could not be parsed as two finite numbers. |
| commands/picking.rs:539 start_picked_feature | Enter Front, Top or Right, or pick a mirror plane | Mirror plane text not recognized. The alternatives are choices, like end modes in extrusion_ends.rs at 39–41, not multiple failed checks. |
| deferred_input.rs:554 apply_deferred_input | The displayed part changed while solving the sketch. Pick it again | Queued viewport pick sees a different mesh, including during a body rebuild. The cause in the sentence is more specific than the guard supports. |
