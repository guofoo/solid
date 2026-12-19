# capclock1: the agy engineer's stop (2026-12-18, 16:34)

The engineer stopped at the brief's stop rules after the measurement. Its report (`report.md` in its folder), kept as it came. No edit, no commit.

---

# capclock1 report (stopped at Step 1 / Step 2)

Date: Fri Dec 18 16:34:00 PST 2026
Branch: `capclock1` (HEAD `df78d684`, unchanged)
Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`

## Summary — why I stopped

Setting `FIRST_ALLOWANCE = Duration::ZERO` in `crates/engine/src/mesh_engine.rs:16` (uncommitted, now reverted) and running the whole `solid-engine` crate failed **148 of 467 tests** across **24 of 45 targets** (`319 passed; 148 failed; 0 ignored`).

I stopped before editing any tests because the measurement hit **both** stop conditions in the brief:

1. **Step 1 ("If a test fits neither, say so and stop at it"):** **28 of the 148 failing tests fit neither (A) nor (B)**:
   - **3 tests** (`worker::tests::builds_in_the_background_and_wakes`, `tests/sketch.rs::sketch_refusals_start_with_a_capital_letter`, `tests/finish.rs::superseded_graph_construction_stops_inside_a_cached_boolean`) do not assert `exact` or an exact-only figure, are not about the allowance, and cannot be repaired with `build_within(..., LAST_ALLOWANCE)` without bypassing what they test (`Worker` only calls `Engine::build_cancellable`; `sketch_refusals_start_with_a_capital_letter` specifically tests `MeshEngine::for_command().build`; `superseded_graph_construction_stops_inside_a_cached_boolean` tests `build_cancellable`).
   - **22 invalid-input / refusal tests** (`src/tests.rs` x 8, `tests/sketch.rs` x 7, `tests/finish.rs` x 5, `tests/names.rs` x 1, `tests/hole_profiles.rs` x 1) assert input-validation or mesh-and-exact refusal messages (e.g., zero-width `Box`, `Mirror` with `NaN` offset, invalid sketch, invalid counterbore). They assert neither an exact body nor an exact-only figure (`MeshEngine::mesh_only()` returns the same errors) and are not about the allowance.
   - **3 `DisplayWorker` wake-order tests** (`tests/exact.rs`: lines 634, 647, 687) already build through `DisplayWorker` (`LAST_ALLOWANCE`, not `FIRST_ALLOWANCE`). Zeroing `FIRST_ALLOWANCE` also zeroed `MeshEngine.first_allowance`, making `DisplayWorker::refine_body` emit a `still_building` (`long_build`) wake before pushing the final reply; unlike `a_display_job_publishes_its_preview_before_refining_after_quiet` (`tests/exact.rs:621`) and `tests/support/display.rs::final_mesh`, these 3 tests do a single `rx.recv_timeout(...); worker.poll().unwrap();` and panic on `None`. (On a loaded machine with `FIRST_ALLOWANCE = 5s`, any of these 3 builds passing 5 s of CPU would also trip `worker.poll().unwrap()`, but `build_within` does not apply to them.)
2. **Step 2 ("no code outside tests changes. If production code seems to need a change, stop and report"):** Two production paths in `crates/engine/src/mesh_engine.rs` caused the 25 non-`DisplayWorker` "neither" failures:
   - **`crates/engine/src/mesh_engine.rs:535` (real production bug even at normal `FIRST_ALLOWANCE`):** `Err(_) if matches!(refinement, Refinement::TimedOut) && !stop() => Err(timeout_error(deadline.timeout()))` does not check `matches!(e.kind, crate::BuildErrorKind::Cancelled)` (unlike `build_named` at `mesh_engine.rs:357`), so when `build_preview` returns `Err(BuildError::cancelled())` on an edge-triggered `stop` closure (`polls == limit`), line 535 calls `stop()` again and overwrites `Cancelled` with `TimedOut`.
   - **`crates/engine/src/mesh_engine.rs:183`, `427`, `535` (timeout masking refusals / validation errors):** In `exact_until` (`mesh_engine.rs:183`), `let expired = deadline.expired()` is checked unconditionally after `exact.build` returns; when `FIRST_ALLOWANCE == Duration::ZERO`, `WorkTime::spent() >= Duration::ZERO` is always `true`, so even an instant `Err(FeatureRefusal)` or `Refinement::Unsupported` (e.g., `Box { size: [0., ...] }`, `Sphere { radius: -1. }`, empty sketch) becomes `Refinement::TimedOut`. Then `build_cancellable` (`mesh_engine.rs:535`) and `timed_out` (`mesh_engine.rs:427`, reached from `MeshEngine::for_command().build` via `self.refine`) overwrite `build_preview`'s validation error with `"Exact geometry timed out."`. (Even at `FIRST_ALLOWANCE = 5s`, a slow base body inside a refusal test can hit the same masking.)

Additionally, class (A) itself is **117 tests across 22 files** (including 1 mixed (A)+(B) test and 2 tests that also exercise `MeshEngine::for_command().build`), much larger than a narrow fix around `cap.rs:112`, so stopping here lets the architect decide (a) whether to fix `mesh_engine.rs` first, (b) whether the 3 `DisplayWorker` wake-order tests and 22 refusal tests are in scope, and (c) how to scope the 117-test class-(A) sweep.

## Classification of all 148 failing tests (under `FIRST_ALLOWANCE = Duration::ZERO`)

Format: `<file>:<fn_line>` (panic at `<file>:<panic_line>`) — `<test_name>`.

### Neither (A) nor (B) — stopped here (28 tests)

#### 1. Production-code / non-`build_within` path tests (3 tests)

- `crates/engine/src/worker.rs:254` (panic `crates/engine/src/worker.rs:267`) — `worker::tests::builds_in_the_background_and_wakes`: Submits `(12, Solid::Sphere { radius: -1.0 })` to `Worker::new(Box::new(MeshEngine::new()), ...)` and asserts the error mentions `"sphere radius"`. Does not assert `exact` or an exact-only figure, and is not about the allowance. `Worker` only calls `Engine::build_cancellable`, never `build_within`. Fails because under zero `FIRST_ALLOWANCE`, `exact_until` (`mesh_engine.rs:183`) treats `deadline.expired()` (`spent >= 0`) as `Refinement::TimedOut` even after `exact.build` returns `Unsupported`, and `build_cancellable` (`mesh_engine.rs:535`) overwrites `build_preview`'s `"sphere radius"` error with `timeout_error`.
- `crates/engine/tests/finish.rs:757` (panic `crates/engine/tests/finish.rs:767`) — `superseded_graph_construction_stops_inside_a_cached_boolean`: Tests `engine.build_cancellable(&solid, &stop)` cancellation where `stop` returns `true` only on `polls == limit` (`1` or `5`). Does not assert `exact` or an exact-only figure, and is not about the allowance. Fails because after `exact_until` returns `TimedOut`, `build_preview` cancels at `polls == 5` and returns `Err(BuildError::cancelled())`, and then `build_cancellable` (`mesh_engine.rs:535`: `Err(_) if matches!(refinement, Refinement::TimedOut) && !stop()`) does **not** check `matches!(e.kind, BuildErrorKind::Cancelled)` (unlike `build_named` at `mesh_engine.rs:357`), calls `stop()` a 6th time (`6 != 5`, so `!stop()` is `true`), and overwrites `BuildError::cancelled()` with `"Exact geometry timed out."` (a production bug in `mesh_engine.rs:535` even at normal `FIRST_ALLOWANCE`).
- `crates/engine/tests/sketch.rs:512` (panic `crates/engine/tests/sketch.rs:520`) — `sketch_refusals_start_with_a_capital_letter`: Calls `MeshEngine::for_command().build(&solid)` on invalid sketches (`radius: 0.`, 2-point path, empty profile) expecting capitalized refusal messages (`"The circle is too small to draw"`, etc.). Does not assert `exact` or an exact-only figure, and is not about the allowance. `build_preview` returns the sketch refusal, `build_cancellable` (`mesh_engine.rs:536`) invokes `self.refine(solid, Err(e), stop)` (which uses `FIRST_ALLOWANCE`), `exact_until` returns `Refinement::TimedOut`, and `timed_out(Err(e), TimedOut)` (`mesh_engine.rs:427`) overwrites the refusal with `"Exact geometry timed out."`. Switching to `build_within` would bypass `for_command().build()`'s `preview_first` path.

#### 2. `DisplayWorker` wake-order tests (3 tests)

- `crates/engine/tests/exact.rs:647` (panic `crates/engine/tests/exact.rs:682`) — `a_drag_can_pause_without_starting_exact_work_and_a_crossing_hole_never_reports_a_preview_error`: Same `DisplayWorker` `still_building` wake issue as `opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview`: `DisplayWorker` uses `LAST_ALLOWANCE`, not `FIRST_ALLOWANCE`, and the test panics at `worker.poll().unwrap()` when the `still_building` wake arrives before the final reply.
- `crates/engine/tests/exact.rs:687` (panic `crates/engine/tests/exact.rs:705`) — `an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final`: Same `DisplayWorker` `still_building` wake issue: `DisplayWorker` uses `LAST_ALLOWANCE`, and the test panics at `worker.poll().unwrap()` when the `still_building` wake arrives before the final reply.
- `crates/engine/tests/exact.rs:634` (panic `crates/engine/tests/exact.rs:643`) — `opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview`: Uses `DisplayWorker` (which already refines with `LAST_ALLOWANCE`, not `FIRST_ALLOWANCE`). Zeroing `FIRST_ALLOWANCE` also zeroed `MeshEngine.first_allowance`, causing `DisplayWorker::refine_body` to emit a `still_building` (`long_build`) wake before pushing the final reply; unlike `a_display_job_publishes_its_preview_before_refining_after_quiet` (`exact.rs:621`) and `tests/support/display.rs::final_mesh`, this test calls `rx.recv_timeout(...); worker.poll().unwrap();` once and panics on `None`.

#### 3. Input-validation and mesh-and-exact refusal tests masked by `TimedOut` (22 tests)

Each asserts an error message or `FeatureRefusal` that `MeshEngine::mesh_only()` also produces; under `FIRST_ALLOWANCE = Duration::ZERO`, `exact_until` (`mesh_engine.rs:183`) turns the immediate failure into `Refinement::TimedOut` and `build_cancellable` (`mesh_engine.rs:535`) overwrites `build_preview`'s refusal with `"Exact geometry timed out."`:

- `crates/engine/src/tests.rs:516` (panic `crates/engine/src/tests.rs:523`) — `tests::a_cut_that_removes_the_whole_base_is_empty`
- `crates/engine/src/tests.rs:822` (panic `crates/engine/src/tests.rs:829`) — `tests::a_mirror_refuses_a_nonfinite_offset`
- `crates/engine/src/tests.rs:602` (panic `crates/engine/src/tests.rs:608`) — `tests::a_rebuilt_blind_hole_starts_at_the_nearest_entry_surface`
- `crates/engine/src/tests.rs:676` (panic `crates/engine/src/tests.rs:683`) — `tests::crossing_circles_are_refused_even_between_tessellation_vertices`
- `crates/engine/src/tests.rs:505` (panic `crates/engine/src/tests.rs:512`) — `tests::disjoint_bodies_have_nothing_to_intersect`
- `crates/engine/src/tests.rs:638` (panic `crates/engine/src/tests.rs:645`) — `tests::intersecting_profiles_refuse_extrude_and_revolve`
- `crates/engine/src/tests.rs:409` (panic `crates/engine/src/tests.rs:436`) — `tests::invalid_input_is_an_error`
- `crates/engine/src/tests.rs:914` (panic `crates/engine/src/tests.rs:917`) — `tests::stl_rounding_names_oversized_and_distant_bodies_separately`
- `crates/engine/tests/finish.rs:342` (panic `crates/engine/tests/finish.rs:347`) — `a_round_wider_than_a_cylindrical_body_cannot_wrap_around_its_rim`
- `crates/engine/tests/finish.rs:773` (panic `crates/engine/tests/finish.rs:778`) — `a_tall_post_does_not_make_a_lower_ledge_an_outermost_shell_face`
- `crates/engine/tests/finish.rs:201` (panic `crates/engine/tests/finish.rs:204`) — `an_inside_step_cannot_open_the_outer_wall`
- `crates/engine/tests/finish.rs:782` (panic `crates/engine/tests/finish.rs:790`) — `finishing_a_whole_body_with_too_many_edges_tells_the_person_what_to_pick`
- `crates/engine/tests/finish.rs:573` (panic `crates/engine/tests/finish.rs:584`) — `the_rounds_of_a_finished_box_meet_without_edges_for_a_later_chamfer`
- `crates/engine/tests/hole_profiles.rs:169` (panic `crates/engine/tests/hole_profiles.rs:182`) — `a_recess_cannot_invert_its_radii_or_extend_past_the_pilot`
- `crates/engine/tests/names.rs:425` (panic `crates/engine/tests/names.rs:437`) — `a_tagged_plate_still_refuses_a_shell_beyond_the_cavity_limit`
- `crates/engine/tests/sketch.rs:485` (panic `crates/engine/tests/sketch.rs:419`) — `a_boundary_that_enters_and_leaves_only_at_vertices_still_overlaps`
- `crates/engine/tests/sketch.rs:257` (panic `crates/engine/tests/sketch.rs:263`) — `a_degenerate_contour_beside_a_rectangle_cannot_silently_disappear_from_a_solid`
- `crates/engine/tests/sketch.rs:407` (panic `crates/engine/tests/sketch.rs:419`) — `a_hole_touching_the_edge_explains_the_zero_thickness_wall`
- `crates/engine/tests/sketch.rs:491` (panic `crates/engine/tests/sketch.rs:497`) — `a_loft_cannot_drop_one_lobe_of_a_self_touching_section`
- `crates/engine/tests/sketch.rs:192` (panic `crates/engine/tests/sketch.rs:207`) — `invalid_profiles_and_feature_parameters_explain_the_problem`
- `crates/engine/tests/sketch.rs:473` (panic `crates/engine/tests/sketch.rs:419`) — `the_warning_for_a_shared_stretch_depends_on_which_side_contains_material`
- `crates/engine/tests/sketch.rs:424` (panic `crates/engine/tests/sketch.rs:419`) — `two_holes_touching_inside_one_plate_explain_the_zero_thickness_between_them`

### List (B) — Tests about the allowance itself (3 tests)

- `crates/engine/src/display_worker.rs:478` (panic `crates/engine/src/display_worker.rs:501`) — `display_worker::retry_tests::a_build_past_its_first_allowance_says_so_once_and_ends_exact`: Asserts that inside `first_allowance` (`FIRST_ALLOWANCE`) a `DisplayWorker` build emits 0 `still_building` notices (`quiet == 0`, got `1`).
- `crates/engine/src/mesh_engine.rs:1070` (panic `crates/engine/src/mesh_engine.rs:1083`) — `mesh_engine::tests::a_retry_waits_for_the_retired_workers_cpu_slot_then_returns_exact`: Calls `engine.refine_for(&solid, preview, FIRST_ALLOWANCE * 2, ...)` — zero when `FIRST_ALLOWANCE == Duration::ZERO`.
- `crates/engine/src/mesh_engine.rs:1028` (panic `crates/engine/src/mesh_engine.rs:1038`) — `mesh_engine::tests::elapsed_time_and_cpu_exhaustion_give_distinct_final_answers`: Directly tests `expired_reason(FIRST_ALLOWANCE / 2, FIRST_ALLOWANCE) == Approximation::Watchdog` — at zero, `0 < 0` is false so it returns `TimedOut`.

### List (A) — Tests asserting an exact body, or an exact-only figure / name / refusal / approximation reason, straight from a first-allowance build (117 tests)

- `crates/engine/src/approximation.rs:121` (panic `crates/engine/src/approximation.rs:126`) — `approximation::tests::a_ball_that_exceeds_the_triangle_budget_explains_its_approximation`
- `crates/engine/src/bindings.rs:1887` (panic `crates/engine/src/bindings.rs:1893`) — `bindings::replacement_tests::a_legacy_face_offset_remembers_the_built_axis_when_its_old_face_is_removed`
- `crates/engine/src/extrusion_end/cap.rs:112` (panic `crates/engine/src/extrusion_end/cap.rs:149`) — `extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop`
- `crates/engine/src/extrusion_end/cap.rs:90` (panic `crates/engine/src/extrusion_end/cap.rs:97`) — `extrusion_end::cap::tests::the_exact_cut_cannot_leave_a_floor_inside_the_tool_at_its_proposed_stop`
- `crates/engine/src/extrusion_end/first_wall.rs:763` (panic `crates/engine/src/extrusion_end/first_wall.rs:771`) — `extrusion_end::first_wall::tests::a_bore_near_the_silhouette_has_a_gap_only_while_the_whole_drill_fits`
- `crates/engine/src/legacy_picks.rs:91` (panic `crates/engine/src/legacy_picks.rs:94`) — `legacy_picks::tests::an_old_point_in_an_edge_interior_can_gain_a_name_but_a_shared_vertex_cannot`
- `crates/engine/src/measurement/trim.rs:533` (panic `crates/engine/src/measurement/trim.rs:552`) — `measurement::trim::parallel_disk_faces_measure_to_their_true_circular_boundaries`
- `crates/engine/src/tests.rs:321` (panic `crates/engine/src/../tests/support/child.rs:10`) — `tests::a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers` [mixed (A)+(B): line 397 tests first-allowance timeout while a retired worker holds the slot; panic is at child line 402 `assert!(engine.build(&notch).unwrap().exact)`]
- `crates/engine/tests/attached_plane.rs:8` (panic `crates/engine/tests/attached_plane.rs:14`) — `an_attached_grid_follows_all_six_faces_without_sliding_as_the_stock_grows`
- `crates/engine/tests/attached_plane.rs:23` (panic `crates/engine/tests/attached_plane.rs:28`) — `coplanar_pieces_carry_a_sketch_across_the_gap_and_a_consumed_cap_refuses_it`
- `crates/engine/tests/attached_plane.rs:51` (panic `crates/engine/tests/attached_plane.rs:63`) — `sketches_picked_after_a_split_keep_their_boundary_and_follow_the_whole_face_after_a_join`
- `crates/engine/tests/attached_plane.rs:81` (panic `crates/engine/tests/attached_plane.rs:91`) — `the_inner_wall_of_an_open_shell_keeps_its_support_when_the_plate_widens`
- `crates/engine/tests/attached_plane.rs:101` (panic `crates/engine/tests/attached_plane.rs:113`) — `three_piece_planes_rejoin_and_return_to_the_same_borders`
- `crates/engine/tests/by_hand.rs:59` (panic `crates/engine/tests/by_hand.rs:79`) — `a_plate_edge_can_be_bevelled_after_a_cut`
- `crates/engine/tests/by_hand.rs:40` (panic `crates/engine/tests/by_hand.rs:45`) — `the_boss_vertical_round_and_the_plate_front_bevel_finish_exactly`
- `crates/engine/tests/copy_names.rs:152` (panic `crates/engine/tests/copy_names.rs:156`) — `all_coincident_copies_share_the_original_wall_but_no_single_survivor_can_answer_for_it`
- `crates/engine/tests/copy_names.rs:22` (panic `crates/engine/tests/copy_names.rs:51`) — `cutting_away_either_instance_loses_its_own_face_edge_and_mirror_plane`
- `crates/engine/tests/copy_names.rs:178` (panic `crates/engine/tests/copy_names.rs:199`) — `each_feature_refuses_a_reference_when_only_the_other_instance_survives`
- `crates/engine/tests/edge_members.rs:4` (panic `crates/engine/tests/edge_members.rs:18`) — `a_straight_edge_tangent_to_a_corner_round_measures_and_directs_patterns_by_itself`
- `crates/engine/tests/enclosure.rs:247` (panic `crates/engine/tests/enclosure.rs:300`) — `a_drilled_block_a_boss_and_a_revolved_cup_are_exact`
- `crates/engine/tests/enclosure.rs:442` (panic `crates/engine/tests/enclosure.rs:462`) — `a_fillet_shell_and_a_boss_root_report_the_faces_they_can_identify`
- `crates/engine/tests/enclosure.rs:225` (panic `crates/engine/tests/enclosure.rs:240`) — `a_reversed_blind_notch_reports_no_cut_on_a_rounded_enclosure`
- `crates/engine/tests/enclosure.rs:164` (panic `crates/engine/tests/enclosure.rs:176`) — `complete_enclosure_keeps_its_exact_volume_after_every_feature`
- `crates/engine/tests/enclosure.rs:537` (panic `crates/engine/tests/enclosure.rs:583`) — `opening_both_caps_of_a_filleted_box_or_a_revolved_cup_removes_both_floors` [also iterates `MeshEngine::for_command()` at line 582, whose `.build(&tube)` exercises the `preview_first` -> `self.refine()` fallback]
- `crates/engine/tests/enclosure.rs:60` (panic `crates/engine/tests/enclosure.rs:69`) — `rounded_sketch_makes_an_exact_open_enclosure`
- `crates/engine/tests/enclosure.rs:502` (panic `crates/engine/tests/enclosure.rs:520`) — `shrinking_a_round_to_a_sharp_corner_cannot_create_a_negative_radius`
- `crates/engine/tests/enclosure.rs:343` (panic `crates/engine/tests/enclosure.rs:361`) — `the_floor_walls_and_rim_keep_their_generators_after_a_resize`
- `crates/engine/tests/enclosure.rs:305` (panic `crates/engine/tests/enclosure.rs:324`) — `two_and_three_open_faces_leave_the_expected_walls_in_both_engines`
- `crates/engine/tests/enclosure.rs:109` (panic `crates/engine/tests/enclosure.rs:129`) — `vertical_fillets_make_the_same_exact_enclosure`
- `crates/engine/tests/exact.rs:488` (panic `crates/engine/tests/exact.rs:514`) — `a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals`
- `crates/engine/tests/exact.rs:1008` (panic `crates/engine/tests/exact.rs:1042`) — `a_circle_crossing_either_way_fills_and_extrudes_the_same_notch`
- `crates/engine/tests/exact.rs:906` (panic `crates/engine/tests/exact.rs:915`) — `a_five_metre_cylinder_stays_within_the_same_chord_as_trimmed_faces`
- `crates/engine/tests/exact.rs:142` (panic `crates/engine/tests/exact.rs:166`) — `a_hole_crossing_the_plate_edge_removes_only_the_material_inside_the_plate`
- `crates/engine/tests/exact.rs:730` (panic `crates/engine/tests/exact.rs:732`) — `a_preview_edge_on_a_smooth_cylinder_wall_does_not_jump_to_a_distant_rim`
- `crates/engine/tests/exact.rs:437` (panic `crates/engine/tests/exact.rs:455`) — `a_superseded_rounding_returns_control_and_the_next_body_builds`
- `crates/engine/tests/exact.rs:178` (panic `crates/engine/tests/exact.rs:180`) — `cylinder_picks_belong_to_two_rims_two_caps_and_one_wall`
- `crates/engine/tests/exact.rs:540` (panic `crates/engine/tests/exact.rs:560`) — `drafting_a_circle_gives_the_frustum_between_the_two_exact_radii`
- `crates/engine/tests/exact.rs:989` (panic `crates/engine/tests/exact.rs:995`) — `exact_history_depth_and_pattern_count_include_their_last_supported_value`
- `crates/engine/tests/exact.rs:460` (panic `crates/engine/tests/exact.rs:484`) — `extruding_nested_outlines_subtracts_the_hole_and_puts_its_island_back`
- `crates/engine/tests/exact.rs:933` (panic `crates/engine/tests/exact.rs:954`) — `four_sketch_lines_loft_like_the_same_literal_rectangle`
- `crates/engine/tests/exact.rs:963` (panic `crates/engine/tests/exact.rs:981`) — `hole_tools_fit_beside_the_base_contour_up_to_the_exact_limit`
- `crates/engine/tests/exact.rs:204` (panic `crates/engine/tests/exact.rs:274`) — `intersecting_drilling_reflecting_and_repeating_keep_their_measures_and_frames`
- `crates/engine/tests/exact.rs:574` (panic `crates/engine/tests/exact.rs:597`) — `lofting_two_similar_rectangles_encloses_a_pyramidal_frustum`
- `crates/engine/tests/exact.rs:806` (panic `crates/engine/tests/exact.rs:814`) — `planar_trimmed_faces_keep_outward_normals_in_every_frame`
- `crates/engine/tests/exact.rs:391` (panic `crates/engine/tests/exact.rs:425`) — `sweeping_a_normal_line_or_lofting_parallel_copies_preserves_the_exact_section`
- `crates/engine/tests/exact.rs:322` (panic `crates/engine/tests/exact.rs:333`) — `the_stored_top_front_pick_still_finishes_the_same_edge_after_widening_the_box`
- `crates/engine/tests/exact.rs:34` (panic `crates/engine/tests/exact.rs:131`) — `the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces`
- `crates/engine/tests/exact_limits.rs:73` (panic `crates/engine/tests/exact_limits.rs:87`) — `ordinary_rows_bolt_circles_and_perforated_plates_finish_exactly`
- `crates/engine/tests/exact_limits.rs:108` (panic `crates/engine/tests/exact_limits.rs:137`) — `the_wall_of_each_hole_in_a_single_extrusion_names_its_sketch_circle`
- `crates/engine/tests/finish.rs:38` (panic `crates/engine/tests/finish.rs:61`) — `a_boss_root_fillet_or_chamfer_stays_above_the_bottom_of_the_plate`
- `crates/engine/tests/finish.rs:677` (panic `crates/engine/tests/finish.rs:694`) — `a_neck_narrower_than_two_walls_splits_the_cavity_into_two_flat_bottomed_chambers`
- `crates/engine/tests/flange_hole.rs:21` (panic `crates/engine/tests/flange_hole.rs:40`) — `a_hole_on_the_disc_accepts_each_edit_on_the_ring_and_refuses_the_hub_and_air`
- `crates/engine/tests/hole_coordinates.rs:7` (panic `crates/engine/tests/hole_coordinates.rs:33`) — `growing_a_wall_and_turning_its_owner_preserve_the_two_numbers_in_the_holes_frame`
- `crates/engine/tests/hole_profiles.rs:24` (panic `crates/engine/tests/hole_profiles.rs:49`) — `blind_and_through_remove_the_shaft_plus_only_the_recess_and_name_each_surface`
- `crates/engine/tests/hole_profiles.rs:230` (panic `crates/engine/tests/hole_profiles.rs:247`) — `radial_drills_on_a_cylinder_always_identify_the_curved_entry`
- `crates/engine/tests/loft_frames.rs:87` (panic `crates/engine/tests/loft_frames.rs:106`) — `equal_arcs_can_start_elsewhere_and_run_backwards`
- `crates/engine/tests/loft_frames.rs:113` (panic `crates/engine/tests/loft_frames.rs:142`) — `parallel_rectangles_need_not_follow_either_grid`
- `crates/engine/tests/loft_frames.rs:52` (panic `crates/engine/tests/loft_frames.rs:82`) — `why_a_loft_still_needs_triangles`
- `crates/engine/tests/loft_names.rs:78` (panic `crates/engine/tests/loft_names.rs:107`) — `a_loft_section_moving_below_its_partner_carries_its_bore`
- `crates/engine/tests/loft_names.rs:41` (panic `crates/engine/tests/loft_names.rs:55`) — `equal_and_tapered_lofts_keep_the_same_section_cap`
- `crates/engine/tests/loft_names.rs:116` (panic `crates/engine/tests/loft_names.rs:130`) — `loft_caps_have_section_names_on_each_plane_and_the_sides_their_first_sections_lines`
- `crates/engine/tests/names.rs:164` (panic `crates/engine/tests/names.rs:201`) — `a_hole_on_a_face_split_by_a_cut_asks_for_a_new_pick`
- `crates/engine/tests/names.rs:82` (panic `crates/engine/tests/names.rs:118`) — `a_mesh_finish_on_a_union_still_remembers_an_exact_input_edge` [uses `MeshEngine::for_command().build(&finish)` at line 116 to capture an exact input edge while asserting `!m.exact`]
- `crates/engine/tests/names.rs:772` (panic `crates/engine/tests/names.rs:775`) — `a_picked_face_reports_its_generating_item_and_a_preview_has_no_owner`
- `crates/engine/tests/names.rs:881` (panic `crates/engine/tests/names.rs:896`) — `a_piece_that_a_widened_slot_removes_whole_is_gone_not_split`
- `crates/engine/tests/names.rs:824` (panic `crates/engine/tests/names.rs:831`) — `a_saved_edge_of_an_added_wing_still_names_its_end_after_the_caps_are_joined`
- `crates/engine/tests/names.rs:851` (panic `crates/engine/tests/names.rs:863`) — `a_saved_piece_border_still_resolves_when_an_adjacent_plane_acquires_a_name`
- `crates/engine/tests/names.rs:781` (panic `crates/engine/tests/names.rs:805`) — `drill_round_and_bevel_keep_their_piece_through_changes_to_a_corner_finish`
- `crates/engine/tests/names.rs:487` (panic `crates/engine/tests/names.rs:663`) — `each_exact_generator_exposes_only_identifiable_faces_to_a_finishing_command`
- `crates/engine/tests/names.rs:746` (panic `crates/engine/tests/names.rs:757`) — `each_shell_opening_keeps_its_hit_inside_the_named_face_as_the_box_grows`
- `crates/engine/tests/names.rs:214` (panic `crates/engine/tests/names.rs:266`) — `editing_a_finish_size_reuses_its_resolved_edge_but_a_changed_input_waits`
- `crates/engine/tests/names.rs:729` (panic `crates/engine/tests/names.rs:740`) — `either_piece_of_a_split_face_can_be_picked_again_and_saved_individually`
- `crates/engine/tests/names.rs:300` (panic `crates/engine/tests/names.rs:314`) — `finishing_surfaces_name_the_blend_its_rails_and_the_blind_hole_floor`
- `crates/engine/tests/names.rs:391` (panic `crates/engine/tests/names.rs:415`) — `placing_a_tagged_round_body_keeps_its_exact_surface_and_owner`
- `crates/engine/tests/names.rs:4` (panic `crates/engine/tests/names.rs:23`) — `the_named_short_top_edge_moves_with_the_end_of_a_lengthened_plate`
- `crates/engine/tests/names.rs:669` (panic `crates/engine/tests/names.rs:695`) — `the_open_face_of_a_named_shell_turns_with_its_box`
- `crates/engine/tests/names.rs:339` (panic `crates/engine/tests/names.rs:368`) — `the_two_lengths_of_a_notched_plate_edge_are_distinguished_by_their_end_faces`
- `crates/engine/tests/names.rs:271` (panic `crates/engine/tests/names.rs:292`) — `two_identical_boxes_placed_in_a_combination_keep_their_own_right_faces`
- `crates/engine/tests/owner_identity.rs:56` (panic `crates/engine/tests/owner_identity.rs:88`) — `a_named_oblique_hole_uses_evaluation_precision_at_every_placement`
- `crates/engine/tests/owner_identity.rs:23` (panic `crates/engine/tests/owner_identity.rs:44`) — `resizing_an_identical_sibling_preserves_both_distinct_owners`
- `crates/engine/tests/part_references.rs:4` (panic `crates/engine/tests/part_references.rs:28`) — `a_flat_support_offers_four_distinct_named_boundary_lines_or_one_round_rim`
- `crates/engine/tests/part_references.rs:99` (panic `crates/engine/tests/part_references.rs:112`) — `a_nearby_parallel_edge_on_the_other_face_places_a_hole_and_is_told_apart`
- `crates/engine/tests/part_references.rs:45` (panic `crates/engine/tests/part_references.rs:59`) — `a_round_corner_converts_as_an_arc_and_an_oblique_rim_is_refused_as_an_ellipse`
- `crates/engine/tests/part_references.rs:129` (panic `crates/engine/tests/part_references.rs:145`) — `three_named_shell_openings_rebuild_as_openings_and_two_hole_distances_remain_hole_parameters`
- `crates/engine/tests/repeat_seed.rs:36` (panic `crates/engine/tests/repeat_seed.rs:31`) — `a_placed_input_is_repeated_only_under_its_own_seeds_tag`
- `crates/engine/tests/rib.rs:337` (panic `crates/engine/tests/rib.rs:347`) — `a_bent_approximate_rib_keeps_references_on_the_original_plate`
- `crates/engine/tests/rib.rs:137` (panic `crates/engine/tests/rib.rs:143`) — `a_centred_rib_on_an_end_face_joins_across_the_inside_half_its_thickness`
- `crates/engine/tests/rib.rs:149` (panic `crates/engine/tests/rib.rs:165`) — `a_curved_contact_keeps_its_fallback_reason_through_step_omission`
- `crates/engine/tests/rib.rs:114` (panic `crates/engine/tests/rib.rs:129`) — `a_drilled_bracket_still_has_exact_planar_rib_contacts`
- `crates/engine/tests/rib.rs:373` (panic `crates/engine/tests/rib.rs:378`) — `a_gusset_conforms_to_a_drafted_circular_extrusion`
- `crates/engine/tests/rib.rs:262` (panic `crates/engine/tests/rib.rs:269`) — `a_gusset_fills_only_the_air_above_the_inside_fillet`
- `crates/engine/tests/rib.rs:294` (panic `crates/engine/tests/rib.rs:302`) — `a_gusset_meets_the_cylinder_across_its_full_width`
- `crates/engine/tests/rib.rs:405` (panic `crates/engine/tests/rib.rs:412`) — `a_gusset_over_the_fillet_of_a_thin_sheet_bracket_stays_inside_its_walls`
- `crates/engine/tests/rib.rs:434` (panic `crates/engine/tests/rib.rs:445`) — `a_hole_on_the_top_of_the_base_under_an_approximate_rib_takes_the_edge_beside_the_fillet`
- `crates/engine/tests/rib.rs:328` (panic `crates/engine/tests/rib.rs:333`) — `a_notch_under_a_filleted_gusset_between_the_two_end_planes_is_still_refused`
- `crates/engine/tests/rib.rs:307` (panic `crates/engine/tests/rib.rs:312`) — `a_rib_across_a_chamfer_subtracts_the_bevel_from_the_triangle`
- `crates/engine/tests/rib.rs:177` (panic `crates/engine/tests/rib.rs:190`) — `a_rib_contacts_both_walls_between_the_middle_and_ends_of_its_thickness`
- `crates/engine/tests/rib.rs:207` (panic `crates/engine/tests/rib.rs:224`) — `a_round_notch_grazing_the_contact_corner_cannot_hide_between_chords`
- `crates/engine/tests/rib.rs:58` (panic `crates/engine/tests/rib.rs:63`) — `bent_chain_adds_its_polygon_and_an_open_end_names_the_problem`
- `crates/engine/tests/rib.rs:233` (panic `crates/engine/tests/rib.rs:237`) — `both_ends_on_one_flat_wall_enclose_a_rib_in_either_drawing_direction`
- `crates/engine/tests/rib.rs:282` (panic `crates/engine/tests/rib.rs:289`) — `both_rib_ends_can_land_on_the_round_itself`
- `crates/engine/tests/rib.rs:80` (panic `crates/engine/tests/rib.rs:104`) — `flipping_a_line_in_a_rectangular_aperture_fills_the_other_pocket`
- `crates/engine/tests/rib.rs:38` (panic `crates/engine/tests/rib.rs:48`) — `gusset_closes_at_both_faces_again_after_the_bracket_changes`
- `crates/engine/tests/rib.rs:418` (panic `crates/engine/tests/rib.rs:424`) — `over_a_fillet_a_short_line_reaches_the_wall_as_over_a_sharp_corner_and_the_open_side_is_refused`
- `crates/engine/tests/rib.rs:316` (panic `crates/engine/tests/rib.rs:324`) — `the_sloped_face_of_a_drafted_wall_trims_a_gusset`
- `crates/engine/tests/shell_offset.rs:131` (panic `crates/engine/tests/shell_offset.rs:151`) — `a_blind_pocket_floor_closer_than_the_wall_cannot_be_certified`
- `crates/engine/tests/shell_offset.rs:106` (panic `crates/engine/tests/shell_offset.rs:127`) — `a_drafted_rectangle_names_its_triangle_fallback`
- `crates/engine/tests/shell_offset.rs:85` (panic `crates/engine/tests/shell_offset.rs:67`) — `a_picked_small_cap_never_seals_the_cavity`
- `crates/engine/tests/shell_offset.rs:158` (panic `crates/engine/tests/shell_offset.rs:181`) — `a_wall_equal_to_the_vertical_fillet_radius_leaves_a_sharp_inside_corner`
- `crates/engine/tests/shell_offset.rs:80` (panic `crates/engine/tests/shell_offset.rs:40`) — `steep_draft_keeps_its_normal_offset`
- `crates/engine/tests/shell_offset.rs:90` (panic `crates/engine/tests/shell_offset.rs:102`) — `the_same_frustum_as_a_primitive_has_the_same_offset_volume`
- `crates/engine/tests/shell_round.rs:7` (panic `crates/engine/tests/shell_round.rs:34`) — `closed_ball_shell_is_exact_and_exchangeable`
- `crates/engine/tests/shell_round.rs:16` (panic `crates/engine/tests/shell_round.rs:34`) — `closed_torus_shell_is_exact_and_exchangeable`
- `crates/engine/tests/shell_round.rs:50` (panic `crates/engine/tests/shell_round.rs:71`) — `round_shell_keeps_outer_and_inner_face_owners_after_placement`
- `crates/engine/tests/solver_bits.rs:74` (panic `crates/engine/tests/solver_bits.rs:11`) — `solved_points_keep_the_tags_bits`
- `crates/engine/tests/step_import.rs:190` (panic `crates/engine/tests/step_import.rs:247`) — `a_native_generator_and_the_same_import_take_the_same_modeling_tools`
- `crates/engine/tests/step_import.rs:150` (panic `crates/engine/tests/step_import.rs:163`) — `linear_and_revolution_surfaces_share_the_bounded_cylinder_and_its_bore_axis`

## What I changed

None. The temporary measurement edit (`FIRST_ALLOWANCE = Duration::ZERO` in `crates/engine/src/mesh_engine.rs:16`) was reverted; no files are modified and no commits were made on `capclock1`.

## Runs

All cargo runs used `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`.

| Command | Condition | Start / End (`date`) | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | Uncommitted `FIRST_ALLOWANCE = Duration::ZERO` | `Fri Dec 18 16:09:02 PST 2026` / `Fri Dec 18 16:18:39 PST 2026` | 101 | 319 | 148 | 0 | 484.35 s summed across 45 targets (548 s wall incl. 32.00 s compile) |
| `SOLID_TEST_TIMEOUT_CHILD=1 cargo test --release --offline -p solid-engine --lib -- --exact tests::a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers` | Uncommitted `FIRST_ALLOWANCE = Duration::ZERO` (diagnostic; kept `SOLID_TEST_HANG_SECONDS`) | `Fri Dec 18 16:26:55 PST 2026` / `Fri Dec 18 16:30:54 PST 2026` | 101 | 0 | 1 | 0 | 238.24 s |
| `cargo test --release --offline -p solid-engine --lib -- --exact tests::a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers` | Uncommitted `FIRST_ALLOWANCE = Duration::ZERO` (diagnostic; confirms child panic at `src/tests.rs:402:34`) | `Fri Dec 18 16:31:00 PST 2026` / `Fri Dec 18 16:31:02 PST 2026` | 101 | 0 | 1 | 0 | 0.46 s (child 0.43 s) |

### Failing targets in the zero-allowance whole-crate run (24 of 45 targets)

- `src/lib.rs`: `128 passed; 20 failed; 0 ignored; finished in 4.01s`
- `tests/attached_plane.rs`: `0 passed; 5 failed; 0 ignored; finished in 0.00s`
- `tests/by_hand.rs`: `1 passed; 2 failed; 0 ignored; finished in 0.01s`
- `tests/copy_names.rs`: `1 passed; 3 failed; 0 ignored; finished in 0.31s`
- `tests/edge_members.rs`: `1 passed; 1 failed; 0 ignored; finished in 0.05s`
- `tests/enclosure.rs`: `1 passed; 10 failed; 0 ignored; finished in 0.06s`
- `tests/exact.rs`: `15 passed; 21 failed; 0 ignored; finished in 57.33s`
- `tests/exact_limits.rs`: `0 passed; 2 failed; 0 ignored; finished in 0.01s`
- `tests/finish.rs`: `34 passed; 8 failed; 0 ignored; finished in 12.05s`
- `tests/flange_hole.rs`: `0 passed; 1 failed; 0 ignored; finished in 0.02s`
- `tests/hole_coordinates.rs`: `0 passed; 1 failed; 0 ignored; finished in 0.00s`
- `tests/hole_profiles.rs`: `3 passed; 3 failed; 0 ignored; finished in 9.60s`
- `tests/loft_frames.rs`: `0 passed; 3 failed; 0 ignored; finished in 0.00s`
- `tests/loft_names.rs`: `1 passed; 3 failed; 0 ignored; finished in 0.21s`
- `tests/names.rs`: `4 passed; 18 failed; 0 ignored; finished in 0.44s`
- `tests/owner_identity.rs`: `0 passed; 2 failed; 0 ignored; finished in 0.12s`
- `tests/part_references.rs`: `0 passed; 4 failed; 0 ignored; finished in 0.01s`
- `tests/repeat_seed.rs`: `0 passed; 1 failed; 0 ignored; finished in 0.45s`
- `tests/rib.rs`: `0 passed; 20 failed; 0 ignored; finished in 0.03s`
- `tests/shell_offset.rs`: `0 passed; 6 failed; 0 ignored; finished in 0.72s`
- `tests/shell_round.rs`: `2 passed; 3 failed; 0 ignored; finished in 41.21s`
- `tests/sketch.rs`: `23 passed; 8 failed; 0 ignored; finished in 0.04s`
- `tests/solver_bits.rs`: `0 passed; 1 failed; 0 ignored; finished in 0.01s`
- `tests/step_import.rs`: `23 passed; 2 failed; 0 ignored; finished in 13.87s`

## What I did not run

- Did not run the post-repair zero-allowance run or the final restored whole-crate `solid-engine` run (Steps 2–4 were not executed because I stopped at Step 1 / Step 2 per the brief).
- Did not run `solid`, demos, volumes, `solid-model`, or other workspace crates.

## Git state

`git status --short`:
```
(empty)
```

`git log --oneline main..capclock1`:
```
(empty)
```
