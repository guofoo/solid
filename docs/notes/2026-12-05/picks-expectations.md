# Changes to demo and test expectations

Red lines are the old steps, assertions or words at stage 1. Green lines are their replacements. All test bodies changed in the implementation are included, including tests whose assertions stayed the same but whose fixtures must now open a tool.

## Visible changes

| Cases | Before | After |
| --- | --- | --- |
| v0.7, v0.10 | Selected 2 objects | Selected 2 objects followed by both row names |
| v0.15, v0.17, v0.22 and repair tests | Select a target, click a face or edge, press Use Pick | Select the target, press Use Pick, click the reference, press Use Pick. The cyclic reference is refused on its original target. |
| v0.23 and End field tests | Click a stock face, then set End on the row Properties kept showing | Select Union 1, set End to Up to Face, then click the stock face. The field reports the picked face. |
| Face, Properties and Delete tests | A picked surface could light a feature and show another row, and Boolean status could name only a tool. Multiple surface owners could refuse Delete. | Properties shows the sole lit feature, including when Fillet is pressed. Boolean surface status leads with the lit row. Multiple identified owners are named and deletable. Unresolved owners still refuse. |
| Heading, Shift+Delete, Loft and other owned inputs | Whole parts and owned tools or sketches could go at once | An additional row requires confirmation, with its name, by key or menu. Cancel keeps the document. |
| Command-first and worker tests | Inspect the shared input rows for a result and restore the previous selection on exit | Inspect the row selected by completion. Picking and cancelling preserve the whole independent selection. A continuing Hole tool keeps its operands. |
| Move, Rotate, Measure, menu and Escape tests | Switching tools cleared selected topology. A menu command could be taken as a pick. Escape from an axis question could close a sketch. | Selection persists. A menu command acts on its target. Escape names the cancelled question and preserves an open sketch. |
| Sweep and Loft | Press over an empty selection and receive an instruction | Press over an empty selection, then pick the two sketches. Inside a sketch the second input can be picked or the question cancelled. |
| Existing test fixtures | Prepare a pick by writing the shared selection. A model test transferred its deletion plan to a reopened document. | Stage a tool operand inside its visit or select a row expressly for the shown panel. Plan on the document being edited. |

## Exact changes to the six demo scripts

### demos/v0.10.sh

```diff
--- before
+++ after
@@ -552,3 +552,3 @@
 shift_click_row "Sketch 2"
-expect_status "Selected 2 objects"
+expect_status "Selected 2 objects: Sketch 1, Sketch 2"
 press Sweep
@@ -606,3 +606,3 @@
 shift_click_row "Sketch 3"
-expect_status "Selected 2 objects"
+expect_status "Selected 2 objects: Sketch 4, Sketch 3"
 press Loft
```

### demos/v0.15.sh

```diff
--- before
+++ after
@@ -143,3 +143,5 @@
         w.view('Top')
-        w.press('Sketch 2')
+        # Its first sketch can see the finished part, which depends on that sketch.
+        w.press('Sketch 1')
+        w.press('Use Pick')
         w.centre()
@@ -180,2 +182,3 @@
     w.view('Top')
+    w.press('Use Pick')
     w.centre()
@@ -201,2 +204,3 @@
     w.press('Sketch 2')
+    w.press('Use Pick')
     w.centre()
```

### demos/v0.17.sh

```diff
--- before
+++ after
@@ -195,3 +195,3 @@
     w.press('Hole 1 (failed)'); w.expect(old['description']+' is gone')
-    w.press('Right'); w.key('KeyF'); w.point(0,0); w.expect('Picked: 1 face'); w.press('Use Pick')
+    w.press('Right'); w.key('KeyF'); w.press('Use Pick'); w.point(0,0); w.expect('Picked: 1 face'); w.press('Use Pick')
     w.volume('Hole 1',through_side)
```

### demos/v0.22.sh

```diff
--- before
+++ after
@@ -232,2 +232,3 @@
     w.press('Top'); w.key('KeyF')
+    w.press('Use Pick')
     w.point(27,13,size=(100,10,100),height=5)
```

### demos/v0.23.sh

```diff
--- before
+++ after
@@ -93,3 +93,3 @@
             self.rc('mouse', f'k={event}', f'x={px}', f'y={py}', 'wait=1')
-        self.expect('Picked: 1 face')
+        self.expect('Up to Face follows')
 
@@ -235,4 +235,6 @@
     w.fit('Front')
+    w.press('Union 1')
+    w.field(1, 'Up to Face')
+    w.expect('Click the flat face to extrude up to')
     w.pick_front((24, 0), (50, 40, 30), zoom=True)
-    w.field(1, 'Up to Face')
     w.expect('Up to Face follows the front of Enclosure stock')
```

### demos/v0.7.sh

```diff
--- before
+++ after
@@ -508,3 +508,3 @@
 shift_click_row "Linear Pattern 1"
-expect_status "Selected 2 objects"
+expect_status "Selected 2 objects: Box 1, Linear Pattern 1"
 press Cut
@@ -542,3 +542,3 @@
 shift_click_row "Circular Pattern 1"
-expect_status "Selected 2 objects"
+expect_status "Selected 2 objects: Cylinder 2, Circular Pattern 1"
 press Cut
```

## Regressions found by unchanged demos

An intermediate v0.33 run entered a Sketch Row count in Name. Restoring the original Properties field order fixed it. An intermediate v0.16 run left Preparing Hole 1 coordinates in the status after Fillet 1 had been created. Reading the row selected by completion fixed it. Both scripts and their expected geometry are unchanged, and both passed in the 34-demo release run.

## Existing tests

### delete_counts_removed_requests_and_explains_each_refused_input

app/src/combine.rs

```diff
--- before
+++ after
@@ -17,3 +17,3 @@
         s.set_input_rows(vec![root, a]);
-        assert_eq!(s.delete_whole_parts(), "Deleted 1 part: Part 1");
+        assert_eq!(s.confirm_whole_part_deletion(), "Deleted 1 part: Part 1");
         assert!(s.inputs().rows().is_empty());
```

### duplicate_refuses_loose_inputs_and_copies_only_the_selected_roots

app/src/combine.rs

```diff
--- before
+++ after
@@ -9,3 +9,3 @@
         assert_eq!(s.inputs().rows(), [a]);
-        s.inputs_mut().rows_mut().push(root);
+        s.pick_input_row(Some(root), true, false);
         assert_eq!(s.duplicate_selection(), "Duplicated");
```

### deleting_combinations_keeps_placed_inputs_and_a_mixed_refusal_is_atomic

app/src/combine.rs

```diff
--- before
+++ after
@@ -21,2 +21,6 @@
         s.delete_selection();
+        if mode != CombineMode::Intersect {
+            let plan = s.delete_question.take().unwrap();
+            s.delete_planned(&plan);
+        }
         assert_eq!(s.doc.parent_of(a), Some(outer));
@@ -31,3 +35,3 @@
         s.set_input_rows(vec![a,b]);
-        assert_eq!(s.delete_whole_parts(), "Deleted 1 part: Part 1");
+        assert_eq!(s.confirm_whole_part_deletion(), "Deleted 1 part: Part 1");
         assert_eq!(s.doc.items().len(), 1);
```

### whole_part_history_from_a_nested_row_gives_the_root_and_count_in_both_directions

app/src/combine.rs

```diff
--- before
+++ after
@@ -10,3 +10,3 @@
     s.doc.remember_selection(&s.inputs().rows().to_vec());
-    assert_eq!(s.delete_whole_parts(), "Deleted 1 part: Part 1");
+    assert_eq!(s.confirm_whole_part_deletion(), "Deleted 1 part: Part 1");
     s.doc.remember_selection(&s.inputs().rows().to_vec());
```

### hole_pressed_first_asks_for_the_face_whatever_body_is_selected

app/src/commands/picking.rs

```diff
--- before
+++ after
@@ -9,3 +9,3 @@
                 s.rollback = (state == "rolled back to the plate").then_some(hole);
-                s.inputs_mut().rows_mut().clone_from(&selection);
+                s.set_input_rows(selection.clone());
                 assert!(FeaturePicker::Hole.needs_picks(&s), "{state}{above}");
```

### command_first_fillet_collects_edges_without_shift_and_uses_the_radius_in_its_job

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -21,3 +21,3 @@
     assert!(message.contains("Created Fillet"), "{message}");
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Fillet { radius: 3., ref edges, .. } if edges.len() == 2));
```

### command_first_shell_uses_its_thickness_after_picking_two_openings

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -19,3 +19,3 @@
     assert!(result.contains("Created Shell"), "{result}");
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Shell { thickness: 3., ref open, .. } if open.len() == 2));
```

### command_first_circular_pattern_uses_the_typed_sweep_and_count

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -17,3 +17,3 @@
     assert!(result.unwrap().contains("4 of Box 1 about Y"));
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Pattern { pattern: solid_model::PatternKind::Circular { count: 4, angle: 120., .. }, .. }));
```

### command_first_rib_takes_the_open_sketch_and_uses_the_entered_thickness

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -23,3 +23,3 @@
     assert!(result.contains("Rib 1"), "{result}");
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Rib { source, sketch, thickness: 7., .. } if source == stock && sketch == path));
```

### hole_first_drills_at_the_flat_face_click_and_a_second_press_during_build_waits

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -30,3 +30,3 @@
     assert!(result.contains("Created Hole"), "{result}");
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Hole { at, sketch: None, .. } if at.point == point));
```

### hole_first_accepts_a_point_sketch_row_and_remains_ready_after_an_empty_sketch

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -18,3 +18,3 @@
     assert!(app.s.hole_picking());
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Hole { source, sketch: Some(input), .. } if source == body && input == sketch));
```

### hole_first_asks_which_part_to_drill_when_a_point_sketch_has_two_candidates

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -13,3 +13,3 @@
     app.pick_tree_row(&mut cx, target, true, true, false);
-    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
+    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
         Kind::Hole { source, sketch: Some(input), .. } if source == target && input == sketch));
```

### fillet_or_chamfer_pressed_after_a_face_pick_shows_only_the_tools_panel

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -1,3 +1,3 @@
 #[test]
-fn fillet_or_chamfer_pressed_after_a_face_pick_shows_only_the_tools_panel() {
+fn fillet_or_chamfer_keeps_the_selected_faces_maker_in_properties() {
     let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
@@ -16,7 +16,7 @@
         assert!(app.ui.view(&cx, ids!(props)).visible());
-        // From the press on, the panel is the tool's alone.
+        // The tool asks for edges while Properties continues to show the face's maker.
         assert!(app.command(&mut cx, command));
         assert!(app.ui.widget(&cx, ids!(feature_pick_panel)).visible(), "{command:?}");
-        assert!(!app.ui.view(&cx, ids!(props)).visible(), "{command:?} shows another feature's fields");
-        assert!(app.s.shown_fields.is_empty(), "{command:?}: {:?}", app.s.shown_fields.iter().map(|f| f.2.clone()).collect::<Vec<_>>());
+        assert_eq!(app.ui.text_input(&cx, ids!(name)).text(), "Box 1");
+        assert_eq!(app.s.tree_selection(), [(stock, false)]);
         // Escape leaves the tool and the panel shows what is selected again.
```

### a_command_pressed_in_another_tool_starts_with_nothing_picked_for_every_pair

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -23,7 +23,2 @@
                 }
-                // Sweep and Loft take sections that a sketch's Finish hands them; pressed on
-                // their own with nothing picked they answer what they need.
-                Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)) => {
-                    assert!(app.s.feature_pick.is_none(), "{pair}");
-                }
                 _ => {
```

### only_what_the_tool_made_in_this_visit_stays_selected_when_it_is_left

app/src/commands/picking/tests.rs

```diff
--- before
+++ after
@@ -4,9 +4,10 @@
     let f = two_parts_and_a_point_sketch(&mut app);
-    let first_made = app.s.doc.next_item_id();
+    let selected = app.s.selected_value();
     app.command(&mut cx, Command::Finish(Finish::Hole));
     app.s.set_input_rows(vec![f.body]);
-    assert!(app.s.made_since(first_made).is_empty(), "the Hole that was there before is not the tool's");
+    assert_eq!(app.s.selected_value(), selected);
     let made = app.s.doc.hole(f.body, 3., None, solid_engine::FacePick { point: [5., 10., 5.], normal: [0., 1., 0.] }).unwrap();
-    app.s.set_input_rows(vec![made]);
-    assert_eq!(app.s.made_since(first_made), [made]);
+    app.s.select_result(vec![made]);
+    assert_eq!(app.s.inputs().rows(), [f.body]);
+    assert_eq!(app.s.properties_row(), Some((made, false)));
     assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
```

### delete_asks_in_a_bar_and_yes_removes_every_named_row_in_one_undo_step

app/src/delete_question.rs

```diff
--- before
+++ after
@@ -12,5 +12,5 @@
         assert_eq!(app.s.doc.items(), before.as_slice());
-        // The tree marks every row that would go.
+        // The selected row stays blue. The question names its dependents.
         let marked: Vec<_> = app.s.tree_rows().into_iter().filter(|r| r.selected).map(|r| r.id).collect();
-        assert_eq!(marked.len(), 3);
+        assert_eq!(marked, [cut]);
         // A way of looking leaves the question; yes takes all three rows in one step.
```

### delete_with_nothing_built_on_it_does_not_ask

app/src/delete_question.rs

```diff
--- before
+++ after
@@ -9,5 +9,5 @@
         assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Removed Chamfer 1"));
-        // Shift+Delete still removes the whole part without a question.
         app.s.set_input_rows(vec![cut]);
         app.command(&mut cx, Command::DeletePart);
+        choose(&mut app, &mut cx, ids!(delete_confirm));
         assert!(app.s.delete_question.is_none() && app.s.doc.items().is_empty());
```

### switching_to_move_or_rotate_drops_picked_faces_and_edges

app/src/dimensions/tests.rs

```diff
--- before
+++ after
@@ -1,3 +1,3 @@
 #[test]
-fn switching_to_move_or_rotate_drops_picked_faces_and_edges() {
+fn switching_to_move_rotate_or_measure_keeps_the_selected_face_and_edge() {
     let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
@@ -5,14 +5,10 @@
     app.s.set_input_rows(vec![body]);
+    app.s.set_input_parts([solid_viewport::Part::Face(0), solid_viewport::Part::Edge(0)]
+        .map(|part| PickedPart { body, part, point: [0.; 3], normal: [0., 1., 0.] }).to_vec());
     app.document_changed(&mut cx);
-    for tool in [Tool::Move, Tool::Rotate] {
-        app.s.set_input_parts([solid_viewport::Part::Face(0), solid_viewport::Part::Edge(0)]
-            .map(|part| PickedPart {
-                body,
-                part,
-                point: [0.; 3],
-                normal: [0., 1., 0.],
-            })
-            .to_vec());
+    let before = app.s.selected_value();
+    for tool in [Tool::Move, Tool::Rotate, Tool::Measure] {
         app.set_tool(&mut cx, tool);
-        assert!(app.s.inputs().parts().is_empty());
+        assert_eq!(app.s.selected_value(), before);
+        assert_eq!(app.s.properties_row(), Some((body, false)));
     }
```

### a_refused_extrude_cut_keeps_both_picks_and_the_document

app/src/dimensions/tests.rs

```diff
--- before
+++ after
@@ -8,3 +8,3 @@
     s.pending_extrusion = Some(crate::features::PendingExtrusion {
-        revision, input_rows: vec![body, id], mode: CombineMode::Cut, feature: crate::features::Feature::Cut,
+        revision, pick_intent: s.pick_intent, mode: CombineMode::Cut, feature: crate::features::Feature::Cut,
         rollback: None, omitted: Default::default(),
```

### the_section_commands_explain_shift_click_and_an_implied_relation_says_so

app/src/dimensions/tests.rs

```diff
--- before
+++ after
@@ -4,8 +4,8 @@
     s.finish_sketch();
-    assert_eq!(s.start_sections(crate::sections::Sections::Loft), "Loft needs two or more sketches: Shift-click them in the list");
-    assert_eq!(s.start_sections(crate::sections::Sections::Sweep), "Sweep needs a profile sketch and a path sketch: Shift-click them in the list");
     let sketch = s.inputs().rows()[0];
-    *s.inputs_mut().rows_mut() = vec![s.doc.add(ShapeKind::Box)];
-    assert_eq!(s.start_sections(crate::sections::Sections::Loft), "Loft needs two or more sketches: Shift-click them in the list");
-    assert_eq!(s.start_sections(crate::sections::Sections::Sweep), "Sweep needs a profile sketch and a path sketch: Shift-click them in the list");
+    for id in [sketch, s.doc.add(ShapeKind::Box)] {
+        s.set_input_rows(vec![id]);
+        assert_eq!(s.start_sections(crate::sections::Sections::Loft), "Loft needs two or more sketches: Shift-click them in the list");
+        assert_eq!(s.start_sections(crate::sections::Sections::Sweep), "Sweep needs a profile sketch and a path sketch: Shift-click them in the list");
+    }
     s.set_input_rows(vec![sketch]);
```

### edges_lights_the_fillets_edge_and_a_click_adds_or_takes_one_away_but_not_the_last

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -13,3 +13,3 @@
     app.command(&mut cx, Command::Part(Some(right), false));
-    assert!(status(&app, &cx).starts_with("Added "), "{}", status(&app, &cx));
+    assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
     assert_eq!(count(&app, &cx), "2 edges");
```

### escape_cancel_or_another_command_keeps_the_feature_as_it_was

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -27,3 +27,3 @@
             app.command(&mut cx, Command::Part(Some(right), false));
-            assert!(!status(&app, &cx).starts_with("Added"), "{}", status(&app, &cx));
+            assert!(!status(&app, &cx).starts_with("Picked:"), "{}", status(&app, &cx));
             assert!(app.s.edge_edit.is_none());
```

### finish_applies_what_was_chosen_when_the_exact_body_replaces_the_preview

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -29,3 +29,3 @@
         app.s.accept_body(b, Ok(exact.clone()));
-        assert!(click(&mut app, &mut cx, b, new).starts_with("Added "));
+        assert!(click(&mut app, &mut cx, b, new).starts_with("Picked: "));
         assert!(click(&mut app, &mut cx, b, old).starts_with("Took away "));
```

### a_finish_on_every_edge_shows_every_edge_and_taking_one_away_keeps_the_others

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -33,3 +33,3 @@
         assert_eq!((app.s.inputs().parts().len(), count(&app, &cx)), (11, "11 edges".to_string()));
-        assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Added "));
+        assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Picked: "));
         assert_eq!(app.s.inputs().parts().len(), 12);
@@ -45,3 +45,3 @@
         assert!(!second.contains("by name"), "said once: {second}");
-        assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Added "));
+        assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Picked: "));
         finish_with_round(&mut app, &mut cx);
```

### a_lost_edge_is_shown_as_lost_kept_as_stored_and_taken_out_only_by_name

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -35,5 +35,5 @@
         // A click where the lost edge lay adds the copy's edge as an edge of its own.
-        assert!(click(&mut app, &mut cx, c, at).starts_with("Added "));
+        assert!(click(&mut app, &mut cx, c, at).starts_with("Picked: "));
         assert!(click(&mut app, &mut cx, c, at).starts_with("Took away "));
-        assert!(click(&mut app, &mut cx, c, [0., 10., -10.]).starts_with("Added "));
+        assert!(click(&mut app, &mut cx, c, [0., 10., -10.]).starts_with("Picked: "));
         assert_eq!(count(&app, &cx), "2 edges, 1 lost");
```

### a_rim_whose_hole_is_gone_stays_in_the_set_when_an_edge_is_added

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -17,3 +17,3 @@
     assert_eq!(app.s.inputs().parts().len(), 1);
-    assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Added "));
+    assert!(click(&mut app, &mut cx, b, TOP_FRONT).starts_with("Picked: "));
     finish_with_round(&mut app, &mut cx);
```

### a_click_before_finishs_answer_waits_and_is_an_ordinary_click

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -16,3 +16,3 @@
     assert_eq!(app.s.doc.finish_edges(f).unwrap().points.len(), 2);
-    assert!(!status(&app, &cx).starts_with("Added") && !status(&app, &cx).starts_with("Took away"), "{}", status(&app, &cx));
+    assert!(!status(&app, &cx).starts_with("Picked:") && !status(&app, &cx).starts_with("Took away"), "{}", status(&app, &cx));
     app.command(&mut cx, Command::Plane);
@@ -20,3 +20,3 @@
     app.command(&mut cx, Command::Part(Some(front), false));
-    assert!(!status(&app, &cx).starts_with("Added"), "{}", status(&app, &cx));
+    assert!(!status(&app, &cx).starts_with("Picked:"), "{}", status(&app, &cx));
 }
```

### changed_edges_follow_repeats_rims_and_a_resized_part

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -33,3 +33,3 @@
         app.command(&mut cx, Command::EditEdges);
-        assert!(click(&mut app, &mut cx, stock, second).starts_with("Added "), "{which}: {}", status(&app, &cx));
+        assert!(click(&mut app, &mut cx, stock, second).starts_with("Picked: "), "{which}: {}", status(&app, &cx));
         let before = app.s.doc.to_json();
```

### edges_chosen_then_the_part_resized_before_finish_follow_the_part

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -11,3 +11,3 @@
     app.command(&mut cx, Command::EditEdges);
-    assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Added "));
+    assert!(click(&mut app, &mut cx, b, TOP_BACK).starts_with("Picked: "));
     app.s.doc.set_shape(b, Shape::Box { width: 44., height: 20., depth: 30. });
```

### the_clamps_chamfer_on_two_interrupted_rims_shows_two_edges_none_lost

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -24,3 +24,3 @@
             app.command(&mut cx, Command::Part(Some(rim), false));
-            assert!(status(&app, &cx).starts_with("Added "), "{}", status(&app, &cx));
+            assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
             app.command(&mut cx, Command::FinishEdges);
```

### a_click_acts_only_on_what_the_build_answers_for_every_drawing_and_click

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -53,3 +53,3 @@
             let said = click(&mut app, &mut cx, cut, at);
-            let changed = if matches!(clicked, Clicked::LitMember | Clicked::RealMember) { "Took away " } else { "Added " };
+            let changed = if matches!(clicked, Clicked::LitMember | Clicked::RealMember) { "Took away " } else { "Picked: " };
             assert!(said.starts_with(changed), "{row}: {said}");
```

### edges_stands_on_the_body_the_build_gives_the_feature

app/src/edge_edit/tests.rs

```diff
--- before
+++ after
@@ -17,3 +17,3 @@
     assert_eq!(app.s.inputs().parts().len(), 1);
-    assert!(click(&mut app, &mut cx, failed, TOP_BACK).starts_with("Added "), "{}", status(&app, &cx));
+    assert!(click(&mut app, &mut cx, failed, TOP_BACK).starts_with("Picked: "), "{}", status(&app, &cx));
     app.command(&mut cx, Command::FinishEdges);
```

### only_root_selected_or_edited_sketches_are_shown_and_only_the_editor_is_active

app/src/features.rs

```diff
--- before
+++ after
@@ -10,5 +10,5 @@
         assert_eq!(s.sketch_look(a), None, "the selected extrusion hides its absorbed profile");
-        s.inputs_mut().heading_ids_mut().insert(f);
+        s.pick_input_row(Some(f), false, true);
         assert_eq!(s.sketch_look(a), None, "the part heading also hides its absorbed profile");
-        s.inputs_mut().heading_ids_mut().clear();
+        s.pick_input_row(Some(f), false, false);
         s.set_input_rows(vec![a, b]);
```

### a_sketch_is_shown_while_its_feature_has_failed_or_waits_and_hidden_once_it_builds

app/src/features.rs

```diff
--- before
+++ after
@@ -5,3 +5,3 @@
         let profile = circle(&mut s, 0.);
-        s.inputs_mut().rows_mut().clear();
+        s.set_input_rows(Vec::new());
         let f = s.doc.extrude(profile, 10.).unwrap();
@@ -22,3 +22,3 @@
         let (boss, _) = s.doc.extrude_on_body(CombineMode::Union, block, sketch, 5.).unwrap();
-        s.inputs_mut().rows_mut().clear();
+        s.set_input_rows(Vec::new());
         assert_eq!(s.sketch_look(sketch), None);
```

### undoing_and_redoing_the_feature_restores_and_hides_the_unselected_sketch

app/src/features.rs

```diff
--- before
+++ after
@@ -4,3 +4,3 @@
         let profile = circle(&mut s, 5.);
-        s.inputs_mut().rows_mut().clear();
+        s.set_input_rows(Vec::new());
         s.doc.extrude(profile, 10.).unwrap();
```

### a_reference_plane_cut_finds_one_part_and_names_two_candidates

app/src/features.rs

```diff
--- before
+++ after
@@ -25,3 +25,3 @@
                 assert_eq!(s.inputs().rows(), [sketch]);
-                s.inputs_mut().rows_mut().push(other.unwrap());
+                s.pick_input_row(Some(other.unwrap()), true, false);
                 let status = s.build_cut_for_test();
```

### revolve_cut_pressed_in_the_sketch_asks_its_axis_as_revolve_does_and_cuts_the_groove_in_one_step

app/src/features/revolve_cut_tests.rs

```diff
--- before
+++ after
@@ -12,3 +12,3 @@
     assert!(asked.starts_with("Revolve Cut needs an axis: Sketch 2 has no centreline."), "{asked}");
-    assert!(s.editor.is_none() && s.revolve_waiting());
+    assert!(s.editor.is_some() && s.revolve_waiting());
     let choices: Vec<_> = s.revolve_ask.as_ref().unwrap().choices.iter().map(|c| c.0.clone()).collect();
```

### edge_placement_while_rolled_back_draws_the_hole_and_resolves_edges_on_its_input

app/src/finish/edge_hole.rs

```diff
--- before
+++ after
@@ -1,24 +1,24 @@
 #[test]
-    fn edge_placement_while_rolled_back_draws_the_hole_and_resolves_edges_on_its_input() {
-        // F11: while its edges are picked the hole is drawn where it is now, not its input alone.
-        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
-        let stock = app.s.doc.add(ShapeKind::Box);
-        let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
-        let hole = app.s.doc.hole(stock,4.,Some(3.),at).unwrap();
-        let above = app.s.doc.shell(hole,1.,None).unwrap();
-        let other = app.s.doc.add(ShapeKind::Sphere);
-        app.s.set_input_rows(vec![above]);
-        app.s.roll_back();
-        assert_eq!(app.s.rollback_body(),Some(hole));
-        app.s.set_input_rows(vec![hole]);
-        app.s.props_item=Some(hole);
-        app.s.edge_hole=Some(EdgeHole { id:hole,revision:app.s.doc.revision(), first:None, ready:false });
-        let visible: Vec<_> = app.s.displayed_items().iter().map(|i|i.id).collect();
-        assert!(visible.contains(&hole) && visible.contains(&other) && !visible.contains(&stock),"{visible:?}");
-        let input = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
-        app.s.hole_inputs.insert(stock, input);
-        app.announce_edge_input(&mut cx);
-        assert_eq!(app.ui.label(&cx,ids!(status)).text(),"Pick the first straight edge for the hole: any edge of the part parallel to its face");
-        app.s.edge_hole=None;
-        assert!(app.s.displayed_items().iter().any(|i|i.id==hole));
-    }
+fn edge_placement_while_rolled_back_draws_the_hole_and_resolves_edges_on_its_input() {
+    // F11: while its edges are picked the hole is drawn where it is now, not its input alone.
+    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
+    let stock = app.s.doc.add(ShapeKind::Box);
+    let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
+    let hole = app.s.doc.hole(stock,4.,Some(3.),at).unwrap();
+    let above = app.s.doc.shell(hole,1.,None).unwrap();
+    let other = app.s.doc.add(ShapeKind::Sphere);
+    app.s.set_input_rows(vec![above]);
+    app.s.roll_back();
+    assert_eq!(app.s.rollback_body(),Some(hole));
+    app.s.set_input_rows(vec![hole]);
+    app.s.props_item=Some(hole);
+    app.s.edge_hole=Some(EdgeHole { id:hole,revision:app.s.doc.revision(), first:None, ready:false });
+    let visible: Vec<_> = app.s.displayed_items().iter().map(|i|i.id).collect();
+    assert!(visible.contains(&hole) && visible.contains(&other) && !visible.contains(&stock),"{visible:?}");
+    let input = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
+    app.s.hole_inputs.insert(stock, input);
+    app.announce_edge_input(&mut cx);
+    assert_eq!(app.ui.label(&cx,ids!(status)).text(),"Pick the first straight edge for the hole: any edge of the part parallel to its face");
+    app.s.edge_hole=None;
+    assert!(app.s.displayed_items().iter().any(|i|i.id==hole));
+}
```

### a_failed_input_ends_two_edge_placement_with_its_build_reason

app/src/finish/edge_hole.rs

```diff
--- before
+++ after
@@ -1,14 +1,14 @@
 #[test]
-    fn a_failed_input_ends_two_edge_placement_with_its_build_reason() {
-        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
-        let stock = app.s.doc.add(ShapeKind::Box);
-        let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
-        let hole = app.s.doc.hole(stock,4.,None,at).unwrap();
-        app.s.set_input_rows(vec![hole]);
-        app.s.edge_hole=Some(EdgeHole {id:hole,revision:app.s.doc.revision(),first:None,ready:false});
-        app.s.failures.insert(stock,solid_engine::BuildError::new("The supporting face is gone."));
-        app.s.root_builds.finish(stock);
-        app.announce_edge_input(&mut cx);
-        assert!(app.s.edge_hole.is_none());
-        assert!(app.ui.label(&cx,ids!(status)).text().contains("supporting face is gone"));
-    }
+fn a_failed_input_ends_two_edge_placement_with_its_build_reason() {
+    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
+    let stock = app.s.doc.add(ShapeKind::Box);
+    let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
+    let hole = app.s.doc.hole(stock,4.,None,at).unwrap();
+    app.s.set_input_rows(vec![hole]);
+    app.s.edge_hole=Some(EdgeHole {id:hole,revision:app.s.doc.revision(),first:None,ready:false});
+    app.s.failures.insert(stock,solid_engine::BuildError::new("The supporting face is gone."));
+    app.s.root_builds.finish(stock);
+    app.announce_edge_input(&mut cx);
+    assert!(app.s.edge_hole.is_none());
+    assert!(app.ui.label(&cx,ids!(status)).text().contains("supporting face is gone"));
+}
```

### the_finishing_tools_explain_wrong_picks_and_leave_the_document_alone

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -16,3 +16,3 @@
         for n in 0..4 {
-            s.inputs_mut().parts_mut().clear();
+            s.set_input_parts(Vec::new());
             match n {
```

### choosing_a_split_cap_repairs_the_same_blind_hole_and_reopens_on_that_half

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -22,2 +22,3 @@
     s.accept_body(h,Ok(input.clone()));
+    open_repair(&mut s, h);
     pick_face(&mut s,h,face as usize,p);
```

### choosing_the_piece_that_contains_a_hole_keeps_its_place_after_reopening

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -22,2 +22,3 @@
     s.accept_body(h,Ok(input.clone()));
+    open_repair(&mut s, h);
     pick_face(&mut s,h,face as usize,p);
```

### a_nested_suppressed_finish_can_expose_its_own_input_even_when_the_parent_hides_it

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -8,3 +8,3 @@
     s.doc.set_suppressed(hole,true);
-    s.set_input_rows(vec![hole]); s.inputs_mut().parts_mut().clear();
+    s.set_input_rows(vec![hole]); s.set_input_parts(Vec::new());
     app.s=s;
```

### a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -6,3 +6,3 @@
     let hole = create(&mut s, Finish::Hole);
-    let mut s = State { doc: Document::from_json(&s.doc.to_json()).unwrap(), ..State::default() };
+    let mut s = State::with_document(Document::from_json(&s.doc.to_json()).unwrap());
     s.doc.set_shape(plate, Shape::Box { width: 20., height: 20., depth: 30. });
```

### selecting_a_hole_on_the_bracket_never_scans_its_cached_input_on_the_ui_thread

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -17,3 +17,3 @@
         for _ in 0..31 {
-            app.s.inputs_mut().rows_mut().clear();
+            app.s.set_input_rows(Vec::new());
             app.refresh_panels(&mut cx);
```

### selecting_a_failed_buried_hole_exposes_its_input_and_keeps_the_repair_on_that_row

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -19,2 +19,3 @@
     assert_eq!(app.s.scene_bodies().iter().map(|b|b.id).collect::<Vec<_>>(),[b]);
+    app.command(&mut cx, Command::UsePick);
     pick_face(&mut app.s,b,top(&mesh),[1.,10.,0.]);
```

### centre_and_coordinates_can_use_a_replacement_face_before_the_buried_hole_is_rebuilt

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -17,4 +17,5 @@
     s.accept_measure(base,Ok(input.clone()));
-    pick_face(&mut s,base,top(&input),[1.,10.,0.]);
     app.s=s;
+    app.command(&mut cx, Command::UsePick);
+    pick_face(&mut app.s,base,top(&input),[1.,10.,0.]);
     app.refresh_panels(&mut cx);
```

### use_pick_after_hole_coordinates_arrive_reports_the_chosen_face_in_one_undo

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -10,3 +10,3 @@
     s.accept_body(hole, Ok(input.clone()));
-    s.repair_view = Some(hole);
+    open_repair(&mut s, hole);
     pick_face(&mut s, hole, face, [3., 2., 15.]);
```

### a_repaired_shell_names_its_new_opening_with_the_current_document_label

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -11,2 +11,3 @@
     s.accept_body(shell, Ok(input));
+    open_repair(&mut s, shell);
     pick_face(&mut s, shell, face as usize, point);
```

### choosing_another_named_piece_of_the_same_top_reports_the_piece_and_can_be_undone

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -21,2 +21,3 @@
     let before = s.doc.items().to_vec();
+    open_repair(&mut s, hole);
     pick_face(&mut s, hole, face(right), right.point);
```

### a_lost_edge_can_be_repaired_on_a_fillet_that_built_without_an_earlier_hole

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -38,2 +38,3 @@
     let hit = [-20., 0., 15.];
+    app.command(&mut cx, Command::UsePick);
     let edge = app.s.bodies[&f].mesh.edge_at(hit).unwrap();
```

### use_pick_keeps_the_last_edge_driven_hole_centre_after_the_wall_grows

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -26,2 +26,3 @@
     state.accept_body(hole, Ok(stock));
+    open_repair(&mut state, hole);
     pick_face(&mut state, hole, top, [1., 5., 1.]);
```

### the_two_edge_hole_can_start_over_after_losing_its_worker

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -26,3 +26,3 @@
     app.take_built(&mut cx);
-    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Checking the two hole edges");
+    assert!(app.ui.label(&cx, ids!(status)).text().ends_with(". Checking the two hole edges"));
     let (send, fence) = std::sync::mpsc::channel::<()>();
@@ -43,3 +43,3 @@
         let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
-        while app.ui.label(&cx, ids!(status)).text() == "Checking the two hole edges" {
+        while app.edge_reply.is_some() {
             assert!(std::time::Instant::now() < limit);
```

### hole_on_a_round_face_says_how_a_hole_is_drilled_there

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -17,3 +17,3 @@
     let flat = mesh.face_info.iter().position(|f| f.normal.is_some_and(|n| n[1] > 0.99999)).unwrap();
-    s.inputs_mut().parts_mut().clear();
+    s.set_input_parts(Vec::new());
     pick_face(&mut s, c, flat, mesh.face_info[flat].middle);
```

### a_repair_answered_without_names_keeps_the_picked_name

app/src/finish/tests.rs

```diff
--- before
+++ after
@@ -11,3 +11,3 @@
     s.set_input_rows(vec![f]);
-    s.inputs_mut().parts_mut().clear();
+    s.set_input_parts(Vec::new());
     let input = MeshEngine::new().build(&s.doc.tagged_solid_of(f).unwrap()).unwrap();
@@ -15,2 +15,3 @@
     s.retain_visible_selection();
+    open_repair(&mut s, f);
     let sent = pick_named_edge(&mut s, f, [0., 10., -15.]);
```

### rolled_back_booleans_insert_at_the_shown_stock_and_keep_the_tool_in_place

app/src/history/tests.rs

```diff
--- before
+++ after
@@ -18,3 +18,3 @@
         s.roll_back();
-        s.inputs_mut().rows_mut().push(tool);
+        s.pick_input_row(Some(tool), true, false);
         s.retain_visible_selection();
```

### the_panel_has_no_fields_for_a_rolled_back_tool

app/src/history/tests.rs

```diff
--- before
+++ after
@@ -9,3 +9,3 @@
     app.pick_row(&mut cx, tool, false, false);
-    assert_eq!(app.s.props_item, None);
+    assert_eq!(app.s.props_item, Some(tool));
     assert!(app.s.shown_fields.is_empty());
```

### selecting_a_part_heading_and_another_parts_feature_deletes_each_at_its_own_scope

app/src/history/tests.rs

```diff
--- before
+++ after
@@ -13,3 +13,4 @@
     assert!(rows.iter().any(|r|r.id==round && r.selected && !r.heading));
-    app.s.delete_selection();
+    app.command(&mut cx, Command::Delete);
+    app.command(&mut cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
     assert_eq!(app.s.doc.items().iter().map(|i|i.id).collect::<Vec<_>>(),[pin]);
```

### imported_stock_is_a_heading_without_a_feature_and_a_later_fillet_is_its_first_row

app/src/history/tests.rs

```diff
--- before
+++ after
@@ -2,6 +2,5 @@
 fn imported_stock_is_a_heading_without_a_feature_and_a_later_fillet_is_its_first_row() {
-    let step = include_str!("../../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp");
-    let (doc, _) = solid_model::Document::from_step(step).unwrap();
+    let (doc, _) = solid_model::Document::from_step(include_str!("../../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp")).unwrap();
     let stock = doc.roots()[0].id;
-    let mut s = State { doc, ..Default::default() };
+    let mut s = State::with_document(doc);
     let rows = s.tree_rows();
```

### selecting_a_nested_primitive_builds_its_area_and_uses_its_ancestors_current_placement

app/src/mass_properties.rs

```diff
--- before
+++ after
@@ -9,3 +9,3 @@
         assert!(state.nested_job().unwrap().bodies.is_empty());
-        state.inputs_mut().rows_mut().push(a);
+        state.pick_input_row(Some(a), true, false);
         let job = state
```

### the_mass_note_is_hidden_until_the_current_body_mesh_is_ready

app/src/mass_properties.rs

```diff
--- before
+++ after
@@ -40,3 +40,3 @@
 
-        app.s.inputs_mut().rows_mut().clear();
+        app.s.set_input_rows(Vec::new());
         app.refresh_panels(&mut cx);
```

### feature_replies_preserve_a_newer_measure_readout_and_section_edit

app/src/measurement/tests.rs

```diff
--- before
+++ after
@@ -13,3 +13,3 @@
         let base = box_at(&mut app.s, [0.; 3], [0.; 3]);
-        *app.s.inputs_mut().rows_mut() = match command {
+        let rows = match command {
             Command::Sketch(SketchCommand::Feature(feature)) => {
@@ -17,3 +17,2 @@
                 app.s.doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [6., 0.], radius: 2. }).unwrap();
-                // One centreline: Revolve takes it without asking (N-088).
                 if feature == Feature::Revolve { app.s.doc.sketch_add_curve(sketch, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([0., 0.]), b: solid_model::SketchPoint::At([0., 1.]) }).unwrap(); }
@@ -38,2 +37,3 @@
         };
+        app.s.set_input_rows(rows);
         app.s.worker = Some(display_worker());
```

### dimension_click_pairs_parallel_support_edges_and_keeps_a_live_reference_gap

app/src/part_sketch/tests.rs

```diff
--- before
+++ after
@@ -32,3 +32,3 @@
     assert!(s.doc.sketch_set_dimension(sketch, id, 100.).is_err());
-    let mut s = State { doc: Document::from_json(&s.doc.to_json()).unwrap(), ..State::default() };
+    let mut s = State::with_document(Document::from_json(&s.doc.to_json()).unwrap());
     resize(&mut s, 95.);
```

### time_bracket_replacement_with_a_picked_face_and_edge_and_section

app/src/parts.rs

```diff
--- before
+++ after
@@ -15,3 +15,3 @@
         for _ in 0..15 {
-            app.s.inputs_mut().parts_mut().clear();
+            app.s.set_input_parts(Vec::new());
             app.s.accept_body(id, Ok(preview.clone()));
```

### clearing_the_last_part_only_allows_all_edges_after_an_explicit_body_pick

app/src/parts.rs

```diff
--- before
+++ after
@@ -10,3 +10,4 @@
         if toggle { app.s.pick_part(Some(hit), true); } else { app.s.choose_tool(Tool::Move); }
-        assert!(app.s.modifier_job(Finish::Fillet).is_err(), "cleared part widened the recipe");
+        if !toggle { assert_eq!(app.s.inputs().parts(), [hit]); }
+        assert_eq!(app.s.modifier_job(Finish::Fillet).is_err(), toggle, "only the toggled edge was cleared");
         app.pick(&mut cx, Some(id), false);
```

### triangle_picks_label_each_approximate_length_area_and_mixed_total

app/src/parts.rs

```diff
--- before
+++ after
@@ -13,3 +13,3 @@
             assert_eq!(s.describe_part(&hit).unwrap().contains("about "),!exact);
-            s.inputs_mut().parts_mut().push(hit);
+            s.pick_part(Some(hit), true);
         }
```

### stock_and_added_faces_light_their_rows_in_both_directions_without_becoming_command_picks

app/src/parts.rs

```diff
--- before
+++ after
@@ -9,3 +9,3 @@
         assert_eq!(lit,[plate,union]);
-        s.inputs_mut().parts_mut().clear();
+        s.set_input_parts(Vec::new());
         for (row,expected,excluded) in [(plate,stock,added),(tool,added,stock),(union,added,stock)] {
```

### deleting_a_picked_plate_face_keeps_the_boss_and_deleting_the_boss_face_removes_the_union

app/src/parts.rs

```diff
--- before
+++ after
@@ -9,3 +9,6 @@
         s.pick_part(Some(face(&s, union, tool)), false);
-        assert!(s.delete_selection().contains("Removed Union 1 with its tool Cylinder 1"));
+        assert!(s.delete_selection().contains("Delete 2"));
+        let plan = s.delete_question.take().unwrap();
+        assert!(plan.question().contains("Union 1 together with Cylinder 1"));
+        s.delete_planned(&plan);
         assert_eq!(s.doc.roots()[0].id, plate);
```

### ambiguous_view_picks_leave_the_document_and_selection_untouched

app/src/parts.rs

```diff
--- before
+++ after
@@ -1,3 +1,3 @@
 #[test]
-    fn ambiguous_view_picks_leave_the_document_and_selection_untouched() {
+    fn named_picks_select_both_features_and_unresolved_picks_leave_the_document_untouched() {
         let (mut s, plate, tool, union) = boss();
@@ -6,6 +6,7 @@
         let rev = s.doc.revision();
-        assert!(s.delete_selection().contains("select the feature in the tree"));
-        assert_eq!(s.inputs().parts().len(), 2);
+        assert_eq!(s.tree_selection(), [(plate, false), (union, false)]);
+        assert!(s.delete_targets(false).is_ok_and(|plan| plan.selected == [plate, union]));
+        let hit = s.inputs().parts()[0];
         s.bodies.get_mut(&union).unwrap().current = false;
-        s.inputs_mut().parts_mut().pop();
+        s.pick_part(Some(hit), false);
         assert!(s.delete_selection().contains("select the feature in the tree"));
```

### a_flange_names_the_bore_bolt_walls_rims_and_top_by_what_made_them

app/src/parts.rs

```diff
--- before
+++ after
@@ -36,3 +36,3 @@
             let name = mesh.face_description(index as usize).unwrap();
-            let expected = format!("Selected {name}");
+            let expected = if want == "Flat face of Cylinder 2" { format!("Selected the face of Union 1 ({name})") } else { format!("Selected {name}") };
             assert_eq!(s.pick_part(Some(hit), false), expected, "patterned={patterned}");
@@ -48,3 +48,3 @@
         assert!(name.contains("Cylinder 2") && name.contains("Hole 1"), "{name}");
-        assert_eq!(s.pick_part(Some(hit), true), format!("Selected {name}"));
+        assert_eq!(s.pick_part(Some(hit), true), "Selected 2 objects: Union 1, Hole 1");
         let remaining = s.inputs().parts()[0];
@@ -52,5 +52,5 @@
         assert_eq!(s.pick_part(Some(hit), true),
-            format!("Removed {name} from the picks. Selected {}", mesh.face_description(index as usize).unwrap()));
+            format!("Removed {name} from the picks. Selected the face of Union 1 ({})", mesh.face_description(index as usize).unwrap()));
         assert_eq!(s.pick_part(None, false), "Nothing selected");
-        s.inputs_mut().parts_mut().clear();
+        s.set_input_parts(Vec::new());
         s.clear_measurement();
```

### a_face_waits_for_its_feature_owner_while_the_extrude_row_can_repeat_at_once

app/src/patterns/tests.rs

```diff
--- before
+++ after
@@ -25,3 +25,3 @@
     s.set_input_rows(vec![tool]);
-    s.inputs_mut().parts_mut().clear();
+    s.set_input_parts(Vec::new());
     assert_eq!(s.pattern_job(PatternTool::Linear, None).unwrap().bodies[0].0, root);
```

### every_row_that_repeats_in_place_is_taken_with_its_part_and_a_picked_reference

app/src/patterns/tests.rs

```diff
--- before
+++ after
@@ -19,3 +19,3 @@
     // With no reference picked on the part, two rows are not a repeat's input.
-    s.inputs_mut().parts_mut().clear();
+    s.set_input_parts(Vec::new());
     s.set_input_rows(vec![hole, last]);
```

### undoing_deletion_from_a_part_heading_restores_the_heading_even_when_it_shares_a_feature_id

app/src/picks/tests.rs

```diff
--- before
+++ after
@@ -7,9 +7,9 @@
     app.pick_tree_row(&mut cx, top, true, false, false);
-    app.command(&mut cx, Command::Delete);
-    assert!(app.s.doc.items().is_empty());
-    app.undo(&mut cx);
-    assert_eq!(app.s.inputs().rows(), [top]);
-    assert!(app.s.inputs().heading_ids().contains(&top), "Undo must restore the part heading");
-    app.command(&mut cx, Command::Delete);
-    assert!(app.s.doc.items().is_empty(), "Delete again should act on the same part");
+    for attempt in 0..2 {
+        assert_eq!(app.s.properties_row(), Some((top, true)), "heading on attempt {attempt}");
+        app.command(&mut cx, Command::Delete);
+        app.command(&mut cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
+        assert!(app.s.doc.items().is_empty());
+        if attempt == 0 { app.undo(&mut cx); }
+    }
 }
```

### mirror_reply_preserves_the_source_name_being_typed

app/src/replies/tests.rs

```diff
--- before
+++ after
@@ -11,3 +11,3 @@
     app.mirror_chosen(&mut cx, Some(solid_model::Plane3::Yz));
-    assert!(app.s.props_item.is_none());
+    assert_eq!(app.s.props_item, Some(id));
     name.set_text(&mut cx, "Typed after Mirror");
```

### a_line_picked_last_in_the_sketch_is_the_axis_and_a_stale_choice_is_refused

app/src/revolve_axis/tests.rs

```diff
--- before
+++ after
@@ -29,4 +29,3 @@
     assert!(s.make_feature(Feature::Revolve).starts_with("Revolve needs an axis"));
-    assert!(s.editor.is_none() && s.revolve_waiting());
-    s.enter_editor(id, SketchTool::Pick, Vec::new());
+    assert!(s.editor.is_some() && s.revolve_waiting());
     s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(edge), dimensions::Pick::Datum(SketchDatum::VerticalAxis)];
```

### revolve_first_waits_for_one_closed_sketch_then_asks_the_same_axis_question

app/src/revolve_axis/tests.rs

```diff
--- before
+++ after
@@ -6,3 +6,3 @@
     let profile = knob(&mut app.s);
-    app.s.inputs_mut().rows_mut().clear();
+    app.s.set_input_rows(Vec::new());
     let before = app.s.doc.revision();
@@ -25,3 +25,3 @@
     let (choices, prompt) = app.s.revolve_question(profile);
-    assert_eq!(app.ui.label(&cx, ids!(status)).text(), prompt);
+    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Picked: {}. {prompt}", app.s.doc.item(profile).unwrap().name));
     assert_eq!(app.s.revolve_ask.as_ref().unwrap().choices, choices);
```

### a_new_command_an_edit_or_a_selection_change_discards_a_pending_sweep

app/src/sections/tests.rs

```diff
--- before
+++ after
@@ -14,3 +14,3 @@
             1 => s.doc.rename(a, "New profile"),
-            _ => s.inputs_mut().rows_mut().reverse(),
+            _ => s.set_input_rows(vec![b, a]),
         }
```

### a_section_reply_commits_the_focused_name_to_its_rendered_sketch_before_selecting_the_body

app/src/sections/tests.rs

```diff
--- before
+++ after
@@ -27,3 +27,3 @@
         // Deliver the worker reply with the two inputs selected and the old field still bound.
-        app.s.inputs_mut().rows_mut().push(b);
+        app.s.pick_input_row(Some(b), true, false);
         assert_eq!(app.s.start_sections(command), format!("Building {command:?}"));
```

### a_refused_menu_selection_cannot_apply_the_command_to_a_different_row

app/src/tree_menu.rs

```diff
--- before
+++ after
@@ -9,3 +9,3 @@
     assert!(!s.menu_target_selected(Target::Row(a, true)));
-    s.inputs_mut().heading_ids_mut().insert(a);
+    s.pick_input_row(Some(a), false, true);
     assert!(!s.menu_target_selected(Target::Row(a, false)));
```

### every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected

app/src/visit/tests.rs

```diff
--- before
+++ after
@@ -3,75 +3,89 @@
     let mut oracle = std::collections::HashMap::new();
+    let mut failures = Vec::new();
     let mut cells = 0;
-    // The ids of the fixture's rows, the same in every fresh fixture.
     let ids = fixture().2;
-    let mut failures = Vec::new();
+    let rows = |doc: &Document| doc.items().iter().map(|i| i.id).collect::<Vec<_>>();
     for tool in TOOLS {
         for &control in controls(tool) {
-            // With a plane selected first, Mirror has its plane and builds: no question.
-            for &stage in stages(tool).iter().filter(|&&stage| !(tool == Tool::Mirror && control == Control::PlaneRow && stage == Stage::Question)) {
-                // Plane pressed in Plane's own visit is that tool's own command, not another tool.
-                let exits = EXITS.into_iter().chain(PRESSES.map(Exit::Press));
-                for exit in exits.filter(|&exit| !(tool == Tool::Plane && exit == Exit::Plane)) {
-                  let pressed_with = match exit {
-                      Exit::Press(kind) => match pressed(&ids, tool, kind) { Some(what) => Some((kind, what)), None => continue },
-                      _ => None,
-                  };
-                  for &last in ends(exit) {
-                    cells += 1;
-                    let cell = format!("{tool:?} / {stage:?} / {exit:?} / {last:?} / control {control:?}");
-                    // The invariant, after every step of the walk, with a tool open too.
-                    let check = |cx: &mut Cx, app: &mut App, step: &str, failures: &mut Vec<String>| {
-                        if let Err(why) = agree(cx, app) { failures.push(format!("{cell}: after {step}, {why}")); }
-                    };
-                    let (mut cx, mut app, f) = fixture();
-                    select_control(&mut cx, &mut app, &f, control);
-                    check(&mut cx, &mut app, "the control", &mut failures);
-                    open(&mut cx, &mut app, tool);
-                    check(&mut cx, &mut app, "the tool opened", &mut failures);
-                    reach(&mut cx, &mut app, &f, tool, stage);
-                    check(&mut cx, &mut app, "the stage", &mut failures);
-                    if stage == Stage::WorkerRefused && app.s.visit.is_some() {
-                        failures.push(format!("{cell}: the worker's refusal did not end the visit"));
+            for stage in std::iter::once(None).chain(stages(tool).iter().copied().map(Some)) {
+                let exits = EXITS.into_iter().chain(PRESSES.map(Exit::Press)).filter(|exit| match *exit {
+                    Exit::Press(kind) => pressed(&ids, tool, kind).is_some(),
+                    _ => true,
+                });
+                for exit in std::iter::once(None).chain(exits.filter(|_| stage.is_some()).map(Some)) {
+                    for &opened in if stage.is_none() { &[false,true][..] } else { &[true][..] } {
+                      for last in [End::Delete, End::DeletePart] {
+                        cells += 1;
+                        let cell = format!("{tool:?}/{control:?}/open={opened}/{stage:?}/{exit:?}/{last:?}");
+                        let (mut cx, mut app, f) = fixture();
+                        select_control(&mut cx, &mut app, &f, control);
+                        let original = app.s.selected_value();
+                        let initial_rows = rows(&app.s.doc);
+                        if opened { open(&mut cx, &mut app, tool); }
+                        if let Some(stage) = stage { reach(&mut cx, &mut app, &f, tool, stage); }
+                        let before = if rows(&app.s.doc) == initial_rows { original } else { app.s.selected_value() };
+                        if app.s.selected_value() != before { failures.push(format!("{cell}: the tool changed the selection")); }
+                        if stage == Some(Stage::WorkerRefused) && app.s.visit.is_some() {
+                            failures.push(format!("{cell}: the worker's refusal left the visit open"));
+                        }
+                        if stage == Some(Stage::FirstPick) && !app.ui.label(&cx, ids!(status)).text().starts_with("Picked: ") {
+                            failures.push(format!("{cell}: a taken pick was reported as {}", app.ui.label(&cx, ids!(status)).text()));
+                        }
+                        let old_rows = rows(&app.s.doc);
+                        let identity = app.s.doc.identity();
+                        let visit_open = app.s.visit.is_some();
+                        let mut keeps = true;
+                        if let Some(exit) = exit {
+                            if let Exit::Press(kind) = exit {
+                                let what = pressed(&f, tool, kind).unwrap();
+                                let taken = app.s.visit.is_some() && takes(tool, stage.unwrap(), kind);
+                                press(&mut cx, &mut app, what);
+                                keeps = taken;
+                                let shown = shown_selection(&cx, &app);
+                                if taken && app.s.visit.is_none() { failures.push(format!("{cell}: pick ended the visit")); }
+                                if !taken && !matches!(what, Pressed::View(Some(_))) {
+                                    let mut expected = crate::selection::Selection::default();
+                                    match what {
+                                        Pressed::Row(id) => expected.pick_row(Some(id), false, false),
+                                        Pressed::Heading(id) => expected.pick_row(Some(id), false, true),
+                                        _ => {}
+                                    }
+                                    if app.s.selected_value() != expected { failures.push(format!("{cell}: an ordinary press kept hidden operands")); }
+                                }
+                                if !taken && match what {
+                                    Pressed::Row(id) => shown != [(id,false)],
+                                    Pressed::Heading(id) => shown != [(id,true)],
+                                    Pressed::View(None) => !shown.is_empty(),
+                                    Pressed::View(Some(hit)) => app.s.selected_value().parts() != [hit],
+                                } { failures.push(format!("{cell}: the press selected {shown:?}")); }
+                            } else {
+                                leave(&mut cx, &mut app, tool, exit);
+                                if !visit_open && matches!(exit, Exit::Escape | Exit::Cancel) {
+                                    // Once a command has finished, Escape is an ordinary empty selection.
+                                    keeps = false;
+                                    if app.s.selected_value() != Default::default() { failures.push(format!("{cell}: idle Escape kept a selection")); }
+                                }
+                                if replaces(exit) {
+                                    keeps = false;
+                                    if identity == app.s.doc.identity() || app.s.selected_value() != Default::default() {
+                                        failures.push(format!("{cell}: replacing the document kept a selection"));
+                                    }
+                                }
+                            }
+                        }
+                        if keeps && rows(&app.s.doc) == old_rows && app.s.selected_value() != before {
+                            failures.push(format!("{cell}: the exit changed the selection"));
+                        }
+                        if let Err(reason) = agree(&cx, &app) { failures.push(format!("{cell}: {reason}")); }
+                        let shown = shown_selection(&cx, &app);
+                        let bytes = app.s.doc.to_json();
+                        let want = oracle.entry((bytes.clone(), shown.clone(), last)).or_insert_with(|| {
+                            agreement::delete_lit(&bytes, &shown, last)
+                        });
+                        if let Err(reason) = end(&mut cx, &mut app, last) { failures.push(format!("{cell}: {reason}")); }
+                        if saved(&mut app) != *want || app.s.visit.is_some() {
+                            failures.push(format!("{cell}: Delete on the window differed from Delete on {shown:?}"));
+                        }
+                      }
                     }
-                    let first = app.s.doc.identity();
-                    match pressed_with {
-                        Some((_, what)) => press(&mut cx, &mut app, what),
-                        None => leave(&mut cx, &mut app, tool, exit),
-                    }
-                    check(&mut cx, &mut app, "the exit", &mut failures);
-                    // From the lists: a press the tool takes leaves it open; a row or a heading
-                    // it does not take is then the one row the tree lights.
-                    if let Some((kind, what)) = pressed_with {
-                        let lit = app.ui.object_list(&cx, ids!(object_list)).lit_rows();
-                        let lit: Vec<_> = lit.iter().map(|row| (row.id, row.heading)).collect();
-                        let taken = takes(tool, stage, kind);
-                        if taken && app.s.visit.is_none() {
-                            failures.push(format!("{cell}: the tool did not take the press"));
-                        }
-                        match what {
-                            Pressed::Row(id) if !taken && lit != [(id, false)] => failures.push(format!("{cell}: the row pressed is not what is lit: {lit:?}")),
-                            Pressed::Heading(id) if !taken && lit != [(id, true)] => failures.push(format!("{cell}: the heading pressed is not what is lit: {lit:?}")),
-                            _ => {}
-                        }
-                    }
-                    // What Delete must act on: what the screen shows selected now, less what the
-                    // open tool holds as its picks.
-                    let shown = shown_selection(&mut cx, &mut app);
-                    // A document replaced: nothing is selected, and Delete removes nothing of it.
-                    let want = if replaces(exit) {
-                        assert_ne!(app.s.doc.identity(), first, "{tool:?} {exit:?}: the document was not replaced");
-                        if !shown.is_empty() { failures.push(format!("{cell}: rows lit in the new document: {shown:?}")); }
-                        app.s.doc.to_json()
-                    } else {
-                        let saved = app.s.doc.to_json();
-                        oracle.entry((saved.clone(), shown.clone(), format!("{last:?}"))).or_insert_with(|| expected(&saved, &shown, last)).clone()
-                    };
-                    end(&mut cx, &mut app, last);
-                    check(&mut cx, &mut app, "Delete", &mut failures);
-                    if app.s.visit.is_some() { failures.push(format!("{cell}: the visit did not end")); }
-                    if app.s.doc.to_json() != want {
-                        let names = |text: &str| Document::from_json(text).unwrap().items().iter().map(|i| i.name.clone()).collect::<Vec<_>>();
-                        failures.push(format!("{cell}: rows {:?}, expected {:?} (the screen showed {shown:?})", names(&app.s.doc.to_json()), names(&want)));
-                    }
-                  }
                 }
@@ -81,3 +95,3 @@
     eprintln!("visit table: {} tools, {cells} cells", TOOLS.len());
-    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
+    assert!(failures.is_empty(), "{} failures in {cells} cells:\n{}", failures.len(), failures.join("\n"));
 }
```

### a_selection_taken_in_one_document_restores_nothing_in_another

app/src/visit/tests.rs

```diff
--- before
+++ after
@@ -1,21 +1,11 @@
 #[test]
-fn a_selection_taken_in_one_document_restores_nothing_in_another() {
-    let (_cx, mut app, f) = fixture();
+fn replacing_the_document_drops_the_visit_even_when_row_ids_coincide() {
+    let (mut cx, mut app, f) = fixture();
     app.s.set_input_rows(vec![f.body]);
-    let record = app.s.pick_state();
-    let mut other = Document::new();
-    for _ in 0..6 { other.add(ShapeKind::Box); }
-    assert!(other.item(f.body).is_some(), "the other document has a row of the same id");
-    app.s.doc = other;
-    app.s.restore_pick_state(record);
-    assert!(app.s.inputs().rows().is_empty() && app.s.inputs().parts().is_empty());
-    // In its own document it puts back what it held, through edits and Undo.
-    let (_cx, mut app, f) = fixture();
-    app.s.set_input_rows(vec![f.body]);
-    let record = app.s.pick_state();
-    app.s.inputs_mut().rows_mut().clear();
-    app.s.doc.add(ShapeKind::Box);
-    assert!(app.s.doc.undo());
-    app.s.restore_pick_state(record);
-    assert_eq!(app.s.inputs().rows(), [f.body]);
+    open(&mut cx, &mut app, Tool::Plane);
+    reach(&mut cx, &mut app, &f, Tool::Plane, Stage::Question);
+    let other = Document::from_json(&app.s.doc.to_json()).unwrap();
+    app.replace_document(&mut cx, other);
+    assert!(app.s.visit.is_none());
+    assert_eq!(app.s.selected_value(), Default::default());
 }
```

### every_row_of_the_plate_deleted_with_only_leaves_a_part_whose_rows_wait_for_nothing_gone

crates/model/tests/delete_only_states.rs

```diff
--- before
+++ after
@@ -8,4 +8,4 @@
     for id in original.tree_order() {
-        let plan = original.delete_plan(&[id], &HashSet::new()).unwrap();
         let mut d = Document::from_json(PLATE).unwrap();
+        let plan = d.delete_plan(&[id], &HashSet::new()).unwrap();
         let name = original.item(id).unwrap().name.clone();
```

### a_loft_or_a_sweep_deleted_without_a_question_names_the_sketches_that_go_with_it

crates/model/tests/delete_references.rs

```diff
--- before
+++ after
@@ -1,3 +1,3 @@
 #[test]
-fn a_loft_or_a_sweep_deleted_without_a_question_names_the_sketches_that_go_with_it() {
+fn a_loft_names_its_owned_sketches_before_they_are_deleted() {
     // Review I, third pass, finding 3.
@@ -10,5 +10,5 @@
     let loft = d.loft(&[low, high]).unwrap();
-    assert!(!plan(&d, &[loft]).asks());
-    let (_, message, _) = d.delete_unasked(&[loft], &HashSet::new()).unwrap();
-    assert_eq!(message, "Deleted Loft 1 with Sketch 1 and Sketch 2");
+    let asked = plan(&d, &[loft]);
+    assert!(asked.asks() && asked.question().contains("Sketch 1 and Sketch 2"));
+    d.delete_planned(&asked).unwrap();
     assert!(d.items().is_empty());
```

## Table and shared fixtures

The visit table grew from 1,398 cells. Every prefix is replayed with both keyboard commands and compared through the saved document. A new document, a new ordinary click, Undo and a completed edit each supply their own control. A refused or cancelled tool keeps the entire original selection.

The row construction, replacement reference, Boolean, menu and field helpers and their changed callers are visible in the annotated source diff below.

[Changed source and existing expectations](all-changes.patch)
