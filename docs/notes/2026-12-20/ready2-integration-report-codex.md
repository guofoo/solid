# ready2 (`fe5a3058`: mirrorframe1, entryomit1, chamfersize1 on main `378c7569`): the integrating engineer's report (Codex, sandbox on, 23:44 to 00:43), 2026-12-20

Saved by the architect from the engineer's `report.md`. Its logs are in `ready2-integration-evidence/`.

---

Start Sat Dec 19 23:44:08 PST 2026

End Sun Dec 20 00:43:06 PST 2026

**All requested runs and both tree gates passed on `fe5a3058`.** The five direct Cargo runs reported 783 passed, 0 failed and 2 ignored. The separate volume gate matched all 39 bodies.

## Integration on `ready2`

| Merge | First parent | Second parent |
| --- | --- | --- |
| `e1bc48f0` | `378c7569` | `mirrorframe1` at `c585d5d5` |
| `c5518839` | `e1bc48f0` | `entryomit1` at `e403bc58` |
| `fe5a3058` | `c5518839` | `chamfersize1` at `4b718598` |

Three local `--no-ff` merges. No repairs, test adaptations or pushes.

## Conflict resolution

In `crates/engine/src/repeat.rs`, `copysay1` (`6492796f`) records the Hole row’s name once. Then `mirrorframe1` (`ee11659a`) saves the drill poses using a clone of the indices. Both blocks precede the move out of `hole_instances`.

```diff
diff --cc crates/engine/src/repeat.rs
index e2568b92,2405a03e..a9d7239f
--- a/crates/engine/src/repeat.rs
+++ b/crates/engine/src/repeat.rs
@@@ -256,7 -253,31 +256,32 @@@ impl Repeat
                          RepeatOperation::Mirror { keep, .. } | RepeatOperation::Across { keep, .. } => (u32::from(!keep)..2, None),
                          _ => return None,
                      };
 +                    if !tag.instance_kinds.iter().any(|(id, _)| *id == item) { tag.instance_kinds.push((item, self.name.clone())); }
+                     // The drill entries below lose their recipe nodes. Retain
+                     // the same resolved poses for later picks on their faces.
+                     let copies = indices.clone().filter(|&i| i != 0).map(|i| {
+                         let m = match self.operation {
+                             RepeatOperation::Pattern { step, .. } => {
+                                 let (p, r) = step.placement(i);
+                                 placement_matrix(p, r)
+                             }
+                             RepeatOperation::Mirror { plane, offset, .. } =>
+                                 crate::names::frames::reflection(plane, offset),
+                             RepeatOperation::Across { face, .. } => {
+                                 let n = face.normal;
+                                 let h = crate::display::dot(face.point, n);
+                                 std::array::from_fn(|j| std::array::from_fn(|k| {
+                                     if k == 3 { 2. * h * n[j] }
+                                     else { f64::from(j == k) - 2. * n[j] * n[k] }
+                                 }))
+                             }
+                             _ => unreachable!("only resolved repeats place drills"),
+                         };
+                         (step.map_or(i, |step| step.slot(i)), m)
+                     });
+                     tag.drill_steps.push(crate::names::frames::DrillStep::new(
+                         item, placement_matrix(self.position, self.rotation), copies,
+                     ));
                      let previous = std::mem::take(&mut tag.hole_instances);
                      let previous = if previous.is_empty() { vec![vec![]] } else { previous };
                      for i in indices {
```

All three changelog conflicts kept the incoming entries whole. I placed the copies and failed-feature entries before v0.34.5 and Chamfer before the December 10 update. Removing the three exact blocks (19, 17 and 66 lines) reproduces `378c7569:CHANGELOG.md` byte for byte. No markers remain. My first line-count check missed one blank separator in its expectation. The corrected count and byte comparison passed without changing the tree.

## Shared files read in the merge

| File | What survived from each side |
| --- | --- |
| `crates/engine/src/bindings.rs` | Main builds drill notices from repeat kinds and slots. Mirror resolves new anchors in copy frames and preserves saved coordinate conventions. |
| `crates/engine/src/lib.rs` | Main registers `finish_spread` and exports the repeat and entry names. `Mesh` has both Mirror’s `ItemFrames` and Chamfer’s `chamfer_unmeasured`. |
| `crates/engine/src/names.rs` | Main qualifies picks through repeat changes and initializes `instance_kinds`. Mirror retains the legacy frames, adds and checks `fixed_to` and initializes `drill_steps`. |
| `crates/model/src/document.rs` | Main passes item names into mirror and repeat construction. Mirror remaps `fixed_to` IDs on duplication. |
| `app/src/combine.rs` | Main qualifies headings and tests the words for omitted drills. Entry follows evaluated supports and history omissions to the cause of failure. |
| `app/src/editor_entry/tests.rs` | Main’s `pending_with(doc)` helper and Entry’s `mod law_v` are both present. |
| `app/src/replies.rs` | Main keeps field edits keyed and refreshes the selected row’s message. Entry refreshes free projections when support history arrives and protects final history rows from late replies. |
| `crates/model/src/document/history.rs` | Main qualifies saved picks when inserting a repeat. Entry resolves projected stock and walks through omitted rows when finding a failed support. |
| `crates/engine/src/display.rs` | Main uses facet bounds and wall offsets for measurement allowances. Chamfer initializes the unmeasured count to zero. |
| `crates/engine/src/exact.rs` | Main retains supported lengths, face origins and merged originals in the build path. Chamfer copies the unmeasured count from exact properties. |

## Tree gates

- PASS. `HEAD:vendor` and `4b718598:vendor` both resolve to `1986d61dd5cf612fde8e6934e7832e63d6cb0c43`. The branch changes four facade source files and adds its integration test.
- PASS. `docs/`, `tools/`, `demos/` and `AGENTS.md` each have the same Git object ID as at `378c7569`. `git diff --check 378c7569 HEAD` was clean.

## Test inventory

I took each branch’s changes from its merge base with `378c7569`. Every file containing a listed test matches its branch byte for byte, including helpers, table rows and expected values.

| Branch | Tests added or changed | Present unchanged |
| --- | --- | --- |
| `mirrorframe1` | 13 added, 1 changed, 3 fixtures | 14/14 and 3/3 |
| `entryomit1` | 12 added | 12/12 |
| `chamfersize1` | 30 added, 1 changed | 31/31 |

### `mirrorframe1`

- `crates/engine/src/names/frames.rs` — `copy_path_before_hole_to_next_resolves_its_depth`
- `crates/model/tests/copy_frames.rs` — `unticking_keep_leaves_the_new_extrusion_on_the_copy`, `ticking_keep_leaves_the_new_extrusion_on_the_copy`, `the_new_extrusion_follows_the_repeat`, `legacy_main_documents_keep_their_open_and_toggle_results`, `the_mark_belongs_to_the_picked_copy_even_in_a_duplicate`, `a_point_and_a_repeat_can_both_name_a_drill_floor`, `the_angular_zero_of_a_radial_hole_stays_on_the_copy`, `a_nested_copy_moves_in_recipe_order`, `the_hole_anchor_uses_the_resolved_face_mirror`, `removing_the_last_copy_reference_restores_the_old_file_bytes`, `damaged_copy_marks_report_an_unreadable_name`, `the_copy_grid_reaches_through_later_features`
- `crates/model/tests/imported_step.rs` — `imported_stock_and_m3_tapped_hole_round_trip_together_at_version_25`
- `crates/model/tests/copy_frames/` — `boss-keep-false.solid`, `boss-keep-true.solid`, `drill.solid`. All three open/toggle rows, the Sketch/Hole/Plane damaged marks and the Hole, SketchHoles, ExtrudeUntil, Chamfer, Fillet and Shell rows match.

### `entryomit1`

- `app/src/editor_entry/tests/jobs.rs` — `walkup_entry_follows_recovered_stock`
- `app/src/editor_entry/tests/law_v.rs` — `law_v_orders_used_and_free_clean_at_rest`, `finding1_cut_removes_edge_under_failing_fillet`, `finding1_fillet1_rounds_edge_under_failing_chamfer`, `finding2_failing_fillet_below_disjoint_intersect`, `law_v_routes_used_and_free_table`, `law_v_restored_support_refreshes_free_sketch_once`, `law_v_review_ch_120_random_orders`
- `crates/model/tests/projection_history.rs` — `walk_up_failing_fillet_omitted_in_follower_history`, `all_routes_follow_stock_with_omissions`, `non_passing_walk_up_failure_makes_sketch_wait_not_is_gone`, `built_walk_up_stock_that_removes_edge_still_says_is_gone`
- `projection_history.rs` retains 20 routes and 80 cells. `law_v.rs` retains all 38 routes (114 readings), six delivery orders (23 cells), WalkUp_free and Transitive_free, and the 120 randomized orders across two_parts, chain3 and two_failed.
- Shared routes — `ModifierSource`, `CombineBase`, `CombineTool`, `CombineUpToFace`, `PatternWholeSource`, `PatternFeatureSeed`, `MirrorSource`, `MirrorOnPlane`, `SketchOnFace`, `FollowedEdgeUpstream`, `FollowedEdgeWalkUp`, `PlaneFromFaceStock`, `PlaneFromFaceFrame`, `PlaneMidwaySecondFace`, `RevolveSketchInput`, `SweepPathInput`, `LoftSectionInput`, `RibSketchInput`, `HoleSketchInput`, `TransitiveWalkUp`
- Additional app routes — `NonPassingIntersectWalkUp`, `NonPassingIntersectWithFilletWalkUp`, `WalkUpChamfer200`, `WalkUpShell50`, `WalkUpHoleOff`, `WalkUpCutBlindEmpty`, `GoneCutRemovesEdgeFillet200`, `GoneFillet1Chamfer200`, `GoneCutRemovesEdgeIntersectDisjoint`, `PassBelowNonPassFillet200Intersect`, `PassAboveNonPassIntersectFillet200`, `WalkUpMirrorNoKeepFails`, `WalkUpPatternFails`, `WalkUpRibFails`, `WalkUpRepeatFails`, `RolledBackWalkUpFillet200`, `RolledBackWalkUpIntersect`, `RolledBackWalkUpCutRemovesEdgeIntersect`
- Delivery orders — `NestedRawThenDisplayThenHistory`, `DisplayThenNestedRawThenHistory`, `DisplayThenHistoryThenNestedRaw`, `DisplayThenHist1ThenNestedRawThenHist2`, `DisplayThenHistoryThenNestedRawThenNestedOmit`, `DisplayThenNestedRawThenHistoryThenNestedOmit`

### `chamfersize1`

- `crates/engine/tests/chamfer_size.rs` — `flat_faces_convex_and_concave_match_hand_figures_on_exact_and_mesh`, `cone_rims_3_1_and_3_2_match_hand_figures_through_engine`, `narrow_60_degree_wedge_3_9_and_engine_envelope_assumptions`, `varying_angle_edges_build_approximately_with_reason`, `box_three_edge_corner_and_mixed_angle_corners_through_engine`, `bumped_sweep_step_body_falls_back_to_mesh_with_doubt_holding_hand_figure`, `cut_cylinders_fall_back_to_mesh_with_curved_reason_and_doubt_holding_hand_figure`, `high_degree_aliased_step_prisms_fall_back_to_mesh`, `returning_trim_extrusion_from_probe_a_is_not_exact`, `fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`, `split_edge_and_consumed_face_chamfers_stay_exact_through_engine`, `mixed_good_and_bad_edges_in_one_feature_still_refuse_through_engine`
- `crates/model/tests/loft_grids.rs` — `old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed`
- `vendor/csg_brep_model/src/ops.rs` — `mixed_convexity_with_identical_angle_is_refused`, `constant_non_right_angles_scale_by_tan_half_and_spread_above_tol_is_refused`, `zero_normal_sample_keeps_target_and_unmeasured_face_is_refused`, `rail_measure_never_merges_nan_and_unmeasured_does_not_refuse`, `overhang_on_unknown_carrier_counts_unmeasured_without_refusing`
- `vendor/csg_brep_model/tests/chamfer_size.rs` — `flat_faces_convex_and_concave_put_rails_at_size_and_match_hand_volume`, `cone_rims_put_both_rails_at_size_and_match_hand_volume`, `narrow_60_degree_wedge_3_9_now_builds_exact`, `varying_angle_edges_are_refused_in_plain_words`, `box_three_edge_corner_and_mixed_angle_two_edge_corners`, `bumped_sweep_table_refuses_every_bump_and_keeps_plain_sweep_exact`, `real_convex_to_concave_loft_edge_is_refused`, `curved_across_bevel_cuts_are_refused_by_rail_measure`, `unknown_piece_surface_is_not_refused_up_front`, `many_bump_sweep_exits_early_and_refuses`, `untargeted_edges_are_refused_in_plain_words`, `continued_bevels_stay_exact_with_rails_at_size_and_hand_volume`, `shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`
- Both Chamfer suites retain the 60°, 90°, 120° and 135° flat cases, both cone rims, mixed corners and fillet radii 1, 2, 3 and 5. Engine rows include 3.3–3.6 and 3.10, cut cylinders, four prism peaks and sizes 1, 2 and 5. Facade rows include six sweeps, cylinder/sphere/torus cuts, all twelve notches, orthogonal corners, half rims, webs, adjacent fillets and symmetric/asymmetric splits. Both loft rim rows at −8 and −15 match the branch.
- Facade continuation and split rows — `notch_w6_long_same_2_2`, `notch_w6_long_diff_2_3`, `notch_w2_long_same_2_2`, `notch_w2_long_diff_2_3`, `notch_w2_short2_same_2_2`, `notch_w2_short2_diff_2_3`, `notch_w2_short2_diff_2_1`, `notch_w1_short_same_2_2`, `notch_w1_short_diff_2_3`, `notch_w1_short_diff_2_1`, `notch_narrow_w0.5_long_s2`, `notch_narrow_w0.5_short_s2`, `corner_ortho_2_2`, `corner_ortho_2_3`, `circular_rim_R10_halves_s2`, `circular_rim_R3_halves_s1.5`, `concave_L_web_w2_s2`, `concave_L_web_w1_s2`, `chamfer_beside_fillet_w1_s2`, `chamfer_beside_fillet_w2_s2`, `split_sym_s2`, `split_asym_s2`

## Runs in order

Each ran alone in the foreground, release and offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds include compilation and come from `date +%s`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| Whole `solid-engine --no-fail-fast` | 0 | 503 | 0 | 0 | 495 |
| Eight `solid-model --test` targets | 0 | 73 | 0 | 1 | 1171 |
| `makepad-csg-brep-model --test chamfer_size` | 0 | 13 | 0 | 0 | 12 |
| `tools/gate/volumes.sh` (bodies) | 0 | 39 | 0 | 0 | 128 |
| Seven `solid` guards | 0 | 49 | 0 | 0 | 167 |
| `solid` module filters | 0 | 145 | 0 | 1 | 1475 |

The volume script reports bodies separately from Cargo test totals. All 39 matched, 0 unexamined.

- Model targets from the diffs were `copy_frames`, `imported_step`, `projection_history` and `loft_grids`. Main’s checks were `copysay`, `copywords`, `hole_copies` and `repeat_history`.
- Guard filters were `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::` and `tests::demo_lines::`.
- `editor_entry::tests::` covers Entry’s `jobs` and `law_v` changes (41 passes across the filter). `combine::` covers the shared failure path and main’s drill notices (30 passes). `patterns::` covers main’s repeat behavior (74 passes).
- All 52 changed or added functions in scope have individual pass lines. App warnings concerned `makepad_os` in `main.rs` and unused `show_number` in `mass_properties.rs`, both unchanged.

## Checks not run

No requested run was skipped. Cargo ignored `imported_step::five_thousand_mapped_gauges` and `combine::time_row_selection_and_one_box_edit`, both measurements. By scope I skipped the full model, app, facade and kernel suites, including the five facade unit tests above and `exact_profiles` (no retry triggered). No window, demos or process listing under N-531.

## Git

`git log --oneline --first-parent main..HEAD`

```text
fe5a3058 Merge branch 'chamfersize1' into ready2
c5518839 Merge branch 'entryomit1' into ready2
e1bc48f0 Merge branch 'mirrorframe1' into ready2
```

`git status --short` produced no output.
