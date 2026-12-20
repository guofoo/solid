**STOP — the engine test target failed to compile on `ready1` at `18ac259f`.** Return this to the `repeattoggle1` engineer for integration with `copysay1`.

```text
error[E0063]: missing field `name` in initializer of `solid_engine::Repeat`
   --> crates/engine/tests/absent_original_instance.rs:251:15
    |
251 |     let rep = solid_engine::Repeat {
    |               ^^^^^^^^^^^^^^^^^^^^ missing `name`
```

`repeattoggle1` added `marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false` at line 239. Its linear Pattern fixture at lines 251–260 supplies the operation, position, rotation, Whole body flag and seed. `copysay1` requires `pub name: crate::RepeatName` at `crates/engine/src/repeat.rs:151`. Git merged both changes automatically. I left the failing fixture untouched and made no repair.

Started Sat Dec 19 16:23:03 PST 2026  
Ended Sat Dec 19 16:33:27 PST 2026

## Runs

Release, offline, one at a time with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`. Seconds include compilation and come from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Seven app guards | 0 | 49 | 0 | 0 | 501 |
| Whole engine with `--no-fail-fast` | 101 | — | — | — | 54 |

The engine emitted no test results. One test target failed to build. The guards covered `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::` and `tests::demo_lines::`. The sources group includes `senders` and `copy_words`.

**Not run after the stop**

- Remaining app filters from the diffs were `dimensions::` (including `ask_ends` and `ask_table`), `editor_entry::tests::transition::`, `fields::`, `refresh::tests::bar_fit::`, `visit::tests::savehand::`, `combine::` and `patterns::`. Neither conflict test ran. The clicked value remains unverified.
- Model targets were `removealone1`, `repeatin1`, `repeattoggle1`, `copykept` (including `records`), `copysay`, `copywords`, `hole_copies` (including `review_r` and `two_cuts`), `repeat_history` and `round_part_dimensions`.
- `tools/gate/volumes.sh` did not run.

The full app and model suites, all demos, live windows and process listing were outside this run. I counted the viewport test in the inventory and did not run a separate viewport suite. No requested table cell required a window. No sandbox refusal occurred.

## Merges

The clean `ready1` checkout started at `991bbb95`, two documentation-only commits after `30dac0bd`. All three merges used `--no-ff` and stayed local.

| Branch | Tip | Merge |
|---|---|---|
| dimvalue1 | 3050d3aa | 29ee0398 |
| repeattoggle1 | f4bfa2f8 | a25b6ebd |
| copysay1 | c3310ae7 | 18ac259f |

Only `app/src/fields/tests.rs` conflicted. The first test types `19.98765432109`, expects `19.987654` in the field and checks the original value after JSON round-trip. The second clicks a curve of that length and expects `19.987654` both stored and shown. I kept both bodies and all assertions. The resolution from `git show --remerge-diff -U0` follows.

```diff
--- a/app/src/fields/tests.rs
+++ b/app/src/fields/tests.rs
@@ -116 +115,0 @@ mod dimensions_from_geometry {
-<<<<<<< a25b6ebd (Merge branch 'repeattoggle1' into ready1)
@@ -128 +127,2 @@ mod dimensions_from_geometry {
-=======
+    }
+
@@ -132 +132 @@ mod dimensions_from_geometry {
-    fn a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit() {
+    fn a_clicked_curve_stores_and_shows_the_rounded_length() {
@@ -140 +139,0 @@ mod dimensions_from_geometry {
->>>>>>> c3310ae7 (Keep Hole copy notices and restore main's pick words and owner records (N-532))
```

The old name is in the N-069 file-and-test-name inventories. See `docs/notes/2026-12-19/copysay1-merge-evidence/pre-names.out` and `copysay1-merge-report-codex.md` lines 38–46. The earlier comparison flagged the rename to `…uses_six_places`. No executable guard references the literal name. Only the typed test's comment mentions the historical name. The old name, the six-place formatter test and the newly named clicked test remain at lines 119, 143 and 132.

## Shared files

I compared each branch's changes from its merge base with the corresponding merge against its first parent. Every file's added and removed lines matched in order except the resolved test file.

| File | What survived |
|---|---|
| `app/src/fields.rs` | `aboutdigits1` formats bounded measurements and adds stock to status. `dimvalue1` routes invalid and applied dimensions through the ask receipt. `copysay1` removes the obsolete copy-name claim from the tolerance comment. |
| `app/src/main.rs` | The narrower fields import remains alongside the new ask state, input filter and event checks. |
| `app/src/refresh.rs` | The ask receipt goes into earlier messages before selected stock is recorded. Both the wait prefix and stock refresh remain. |
| `app/src/replies.rs` | Independent blur handling uses the ask worker exit. Selection receipts still refresh on counts and failures. |
| `app/src/tests/sources.rs` | The existing locked loft-plane guard remains alongside the ask caller, tap reader, sender, finger-state and queue checks. |
| `crates/engine/src/names.rs` | `repeattoggle1` qualifies inserted originals and resolves saved marks against built faces. `copysay1` adds and initializes `NodeTag.instance_kinds`. |
| `crates/engine/tests/absent_original_instance.rs` | `copysay1` names the earlier Mirror and Pattern fixtures. The later `repeattoggle1` test is intact but its third `Repeat` initializer in the file lacks `name`. |
| `crates/model/src/document/patterns.rs` | `repeated_by` passes the label and kind. `set_whole_body` groups the change and pick rewrite for Undo. |
| `crates/engine/src/exact.rs` | The supported-length export remains alongside face-origin recording and merged originals passed to `Makers`. |
| `crates/engine/src/exact/recipe.rs` | The shared length check and Shell cavity validation remain. Both parallel drill cuts receive origins. |
| `crates/engine/src/finish.rs` | Blend bounds and uncertainty still feed measurement allowances. Miss notices now use the named entry's subject. |
| `crates/engine/src/lib.rs` | Both the `finish_spread` module and the `EntryName` and `Place` exports remain. |
| `crates/engine/src/mesh_engine.rs` | Finish allowances still propagate through lowering, cache keys and facets. The measurement test names its linear repeat. |
| `crates/engine/tests/finish.rs` | Open-shell wall and turned-block tests remain alongside the revised seed and copy expectations for cancellation and misses. |
| `CHANGELOG.md` | Dimension entry and limitations (+112), repeat insertion and toggles (+43/−3), and Hole notice wording (+20/−10) match their branches. The corrected Shell text from `30dac0bd` remains. No conflict markers. |

Two files listed against `aboutdigits1` already matched on both sides of `ba2b65b1`. The source guard came from `d4ac7a51` and the open-shell tests from `3762f0e6`.

## Test inventory

| Branch | Added | Changed | Present with matching bodies |
|---|---:|---:|---:|
| dimvalue1 | 79 literal + 21 generated | 4 | 104/104 |
| repeattoggle1 | 13 | 3 | 16/16 |
| copysay1 | 23 | 22 | 45/45 |

Across 78 changed Rust files the four parents contributed 588 distinct file/name pairs. All are present, plus the renamed test, for 589. The counts compare source, independent of compilation. I checked the 21 `cells!` rows and their generator. The two updated `save_with_work_in_hand` rows are `Field("bad-dimension")` and `Toolbar("bad-dimension")`. They remain in `cells.txt`.

Helper changes also reached `circular_copy_whose_written_angle_is_zero_has_a_number`, `circular_copy_whose_written_angle_is_a_full_turn_has_a_number`, `only_the_one_match_makes_words_from_an_instance_number`, `a_placed_input_is_repeated_only_under_its_own_seeds_tag`, `repeated_drill_table` (round stock, coincident drills and close bores) and `a_copy_over_what_is_already_cut_is_measured_against_everything_cut_together`. Their unchanged function bodies are excluded from the changed count.

The lists below mark changed bodies with `~` and generated tests with `*`. Other names are additions. Each list uses the merged name.

### dimvalue1

```text
app/src/dimensions/ask_ends.rs
  every_end_of_an_ask_by_where_it_was_typed_on_both_paths
  every_click_with_text_typed_takes_it_first_on_both_paths
  the_asks_sentences_give_the_stored_number_whole
  untouched_ask_preserves_the_stored_digits_on_disk
  retyping_the_displayed_value_changes_the_saved_number
  review_bn_1_a_number_typed_in_size_stays_with_its_dimension
  review_bn_2_an_answer_from_the_worker_ends_the_ask
  review_bn_3_save_ends_the_ask
  review_bn_3_an_ask_is_not_found_again_by_selecting_its_label
  review_bn_law_5_a_placing_click_says_what_it_took_first
  review_bn_law_5_a_click_on_another_label_takes_the_text_and_selects_it
app/src/dimensions/ask_ends/numbers.rs
  distance
  length
  angle
  negative_angle
  radius
  diameter
  empty_deletions_keep_the_distance
  offered_size_writes_the_distance
  replacement_over_the_displayed_digits
app/src/dimensions/ask_ends/product.rs
  every_opening_source_draft_send_and_path
  equal_standing_draft
  printable_starters
  first_key
  pending_size_at_each_opening
app/src/dimensions/ask_ends/wait.rs
  corrections
  gestures
  review_bn_three
  an_ended_ask_owns_only_its_receipt
  bn_framed_insertion
  bn_framed_row
app/src/dimensions/ask_ends/wait/entry.rs
  another_sketch_cannot_start_entry_during_an_ask
  the_ask_filter_passes_every_window_input_during_entry
  cancellation_retires_before_reentry_and_an_ask_send
app/src/dimensions/ask_ends/wait/press.rs
  first
  second
  third
  bn_five_before
  bn_five_wheel
  retry_at_the_same_place
  same_place_across_return
  bn_five_quick
  move_to_save_after_the_circles_release
  correction_before_the_first_press
  a_refused_press_does_not_delay_a_display_reply
  refused_release_does_not_reach_the_window
  bn_five_cpu
  bn_five_tree
  bn_five_no_frame
  bn_five_motion
app/src/dimensions/ask_ends/wait/press/input.rs
  bn_six_without_a_solve
  bn_six_replacement
  bn_six_later_wait
  window_events
  accessibility_actions
  held_return_repeats_and_release_are_quiet
  live_and_quiet_inputs
  close_and_quit_wait_for_the_answer
app/src/dimensions/ask_ends/wait/press/input/senders.rs
  bn_seven_save
  held_digit_across_answer
  exits_without_a_new_ask_edit
  field_exits
  saves
  held
  replies
app/src/dimensions/ask_table.rs
  reference_placements_leave_standing_size_alone
  the_table_holds_every_maker_state_and_key
  smoke
  no_ask_opens_on_a_placement_the_gate_refuses
  an_ask_open_when_the_check_starts_follows_the_gate_and_keeps_its_text
  keys_held_for_the_value_meet_the_gate_at_its_door
  escape_and_digits_on_the_canvas_go_to_an_open_ask
  *length_by_the_tool
  *length_by_picks
  *distance_by_the_tool
  *distance_by_picks
  *point_to_line_by_the_tool
  *point_to_line_by_picks
  *gap_by_the_tool
  *gap_by_picks
  *across_a_centreline_by_the_tool
  *across_a_centreline_by_picks
  *radius_by_the_tool
  *radius_by_picks
  *angle_by_the_tool
  *angle_by_picks
  *diameter_by_the_tool
  *diameter_by_picks
  *to_an_axis_by_the_tool
  *to_an_axis_by_picks
  *to_a_part_edge_by_the_tool
  *to_a_part_edge_by_picks
  *a_double_click_on_a_label
app/src/dimensions/tests.rs
  ~deleting_the_height_row_then_dragging_point_three_updates_the_plate
app/src/editor_entry/tests/transition.rs
  ~two_presses_in_the_document_view
app/src/fields/tests.rs
  a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit
app/src/refresh/tests/bar_fit.rs
  ask_wait_note_widths
app/src/tests/sources.rs
  ~every_caller_of_commit_fields_stops_on_refused
  the_window_leaves_finger_state_to_makepad
  the_ask_filter_precedes_the_solve_queue_and_never_enqueues_input
  ~every_reader_of_a_tap_count_is_known
app/src/tests/sources/senders.rs
  every_dimension_sender_is_in_the_wait_table
  only_the_worker_start_sets_pending_ask
crates/viewport/src/view/sketch/tests.rs
  a_click_on_a_label_keeps_the_label_it_pressed_when_the_labels_change_before_the_release
```

### repeattoggle1

```text
crates/engine/src/edge_match.rs
  ~a_seam_that_went_says_nothing_and_a_face_still_made_and_absent_speaks
  ~the_whole_edge_of_one_feature_is_found_and_only_it
  same_ends_passes_body_before_saved_for_asymmetric_equality
crates/engine/tests/absent_original_instance.rs
  marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false
crates/model/tests/removealone1.rs
  ~controls_copy_unqualified_and_recessed_shell
crates/model/tests/repeatin1.rs
  insert_repeat_writes_instance_zero_and_matches_engine_with_hand_volumes
  merged_faces_overlapping_holes_partial_merge_derived_and_picked_refs
  nested_72_cells_finding1_and_unsafe_controls
  drafted_extrude_t5_has_origin_reports_could_not_verify
  split_edge_ends_qualified_on_insert
  split_face_piece_beside_reindexed_on_insert
crates/model/tests/repeattoggle1.rs
  whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places
  mirror_keep_original_e2_e3_e4_and_copy_safety
  nested_and_merged_whole_body_and_keep_toggles
  suppressed_seed_replays_seedhole_and_pause_line23_and_mirror
  suppress_and_rollback_table_matches_nothing_off_bytes
```

### copysay1

```text
app/src/combine.rs
  ~selecting_a_partly_cut_hole_row_names_its_omission_once
  ~the_selected_mirror_numbers_every_omitted_drill_in_its_seed_row
  ~a_mirror_keeps_its_seed_row_and_its_moved_row_distinct_in_the_status
app/src/fields/tests.rs
  a_clicked_curve_stores_and_shows_the_rounded_length
app/src/patterns/tests.rs
  ~the_written_turn_keeps_the_half_thousandth_of_a_degree
  ~coincident_circular_feature_copies_explain_why_they_add_no_bores
app/src/patterns/tests/copy_sequences.rs
  every_order_of_renames_and_losses_speaks_from_the_rows
  an_older_save_drops_only_the_departed_kinds_through_a_rename_and_another_loss
  three_repeats_and_a_mirror_of_a_mirror
  an_original_and_a_copy_on_the_same_finish_keep_separate_records
  a_mirrored_sketch_keeps_the_picked_side_through_removal_and_an_older_save
app/src/patterns/tests/copysay.rs
  every_notice_about_an_entry_names_it_as_a_picks_words_do
app/src/tests/copy_words.rs
  ~the_guard_finds_a_number_after_copy_where_it_is_not_listed
  the_guard_catches_the_nine_spellings_of_review_be_in_each_crate
crates/engine/src/mesh_engine.rs
  ~a_command_waits_for_the_measurement_after_the_first_allowance_is_used
crates/engine/tests/absent_original_instance.rs
  ~original_pick_survives_absent_repeat_across_every_engine_lookup
crates/engine/tests/copy_names.rs
  ~cutting_away_either_instance_loses_its_own_face_edge_and_mirror_plane
  ~a_feature_pattern_gives_each_hole_its_own_wall_rims_and_blind_floor
  ~each_feature_refuses_a_reference_when_only_the_other_instance_survives
crates/engine/tests/edge_members.rs
  ~a_straight_edge_tangent_to_a_corner_round_measures_and_directs_patterns_by_itself
crates/engine/tests/exact.rs
  ~a_hole_pattern_projects_its_seed_and_drills_each_copy_into_the_original_face
crates/engine/tests/finish.rs
  ~the_worker_checks_for_supersession_at_each_drill_entry
  ~a_hole_copy_that_misses_the_part_says_so_and_never_asks_for_a_pick
crates/engine/tests/hole_profiles.rs
  ~mirrors_and_bolt_circles_copy_the_whole_drill_profile
  ~repeated_recesses_keep_their_surface_role_and_their_copy
crates/model/tests/copykept.rs
  review_bps_two_sequences_say_the_copy_as_it_was_called_when_its_repeat_left
  a_missing_kind_does_not_hide_the_remaining_rows
  a_repeat_leaving_writes_its_copys_words_as_they_are_then_for_every_holder
  a_group_keeps_the_name_at_removal_even_if_undo_goes_back_further
  records_outlive_two_losses_and_overrule_the_saved_sentence
crates/model/tests/copykept/records.rs
  a_bad_kind_cannot_move_a_chamfer_to_the_other_bore
  an_older_save_keeps_the_literal_name_only_in_the_stored_sentence
  a_returned_piece_names_the_border_without_the_lost_kind
  a_save_after_renaming_preserves_the_stored_sentence_and_live_names_on_return
  an_untouched_file_keeps_its_original_description_and_bytes
  a_plane_keeps_the_side_of_its_mirrored_support
  two_turns_and_a_mirror_removal_preserve_the_picked_side_on_disk
  a_failed_hole_keeps_the_picked_side_in_the_chamfer_reason
crates/model/tests/copysay.rs
  a_repeat_removed_alone_leaves_its_copys_pick_named_as_it_stood
crates/model/tests/copywords.rs
  ~a_copy_is_said_by_what_the_window_shows_for_every_kind_and_route
crates/model/tests/hole_copies.rs
  ~n3_long_near_coincident_drills_cut_a_measurable_crescent
  ~a_zero_turn_names_the_same_opening_wall_as_the_drill_in_its_seed_row
crates/model/tests/hole_copies/review_r.rs
  ~a_missing_nested_drill_names_the_point_inside_its_copy
crates/model/tests/repeat_history.rs
  ~retrying_the_stock_keeps_an_intersection_with_the_union_of_copies
crates/model/tests/round_part_dimensions.rs
  a_dimension_to_a_removed_copy_keeps_the_picked_rim
```

## Git

`git log --oneline --first-parent main..HEAD`

```text
18ac259f Merge branch 'copysay1' into ready1
a25b6ebd Merge branch 'repeattoggle1' into ready1
29ee0398 Merge branch 'dimvalue1' into ready1
```

`git status --short` produced no output.
