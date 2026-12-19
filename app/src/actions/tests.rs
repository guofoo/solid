use super::*;
use crate::tests;
use crate::tests::widget_tree_without_a_window;

#[test]
fn part_size_and_placement_ignore_field_actions_during_a_sketch_and_return_after_finish() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![body]);
    app.document_changed(&mut cx);
    assert!(app.ui.view(&cx, ids!(placement_fields)).visible());
    let shown = app.s.shown_fields.clone();
    app.s.new_sketch(solid_engine::Plane::Xy);
    app.s.set_input_rows(vec![body]);
    app.refresh_selection_panels(&mut cx);
    assert!(!app.ui.view(&cx, ids!(placement_fields)).visible());
    assert!(!app.ui.view(&cx, ids!(param0_row)).visible());
    assert!(!app.s.shown_fields.iter().any(|(_, field, _)| matches!(field, Field::Position(_) | Field::Rotation(_) | Field::Size(_))));
    let before = app.s.doc.item(body).cloned().unwrap();
    for (_, field, _) in shown {
        if matches!(field, Field::Position(_) | Field::Rotation(_) | Field::Size(_)) {
            assert!(FieldExit::Return("150".into()).finish_displayed(&mut app.s, body, field).is_none());
        }
    }
    assert_eq!(app.s.doc.item(body), Some(&before));
    app.s.finish_sketch();
    app.s.set_input_rows(vec![body]);
    app.document_changed(&mut cx);
    assert!(app.ui.view(&cx, ids!(placement_fields)).visible());
    assert!(app.ui.view(&cx, ids!(param0_row)).visible());
    assert!(FieldExit::Return("150".into()).finish_displayed(&mut app.s, body, Field::Position(0)).is_some());
    assert_eq!(app.s.doc.item(body).unwrap().position[0], 150.);
}

#[test]
fn drawing_and_editing_through_widget_actions_updates_the_tree_fields_and_sketch_mode() {
    use solid_viewport::Snap;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
        let button = app.ui.button(cx, path);
        let actions = cx
            .capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
        app.handle_actions(cx, &actions);
    };
    let click = |cx: &mut Cx, app: &mut App, point| {
        let view = app.ui.solid_viewport(cx, ids!(viewport));
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(
                view.widget_uid(),
                ViewportAction::SketchClick { point, raw: point, reach: 0.5, snap: Snap::Free, additive: false, double: false },
            )
        });
        app.handle_actions(cx, &actions);
    };
    let field = |cx: &mut Cx, app: &mut App, path: &[LiveId], text: &str| {
        let input = app.ui.text_input(cx, path);
        app.type_into_field(&input, cx, text);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default()))
        });
        app.handle_actions(cx, &actions);
    };
    assert!(app.ui.widget(&cx, ids!(feature_bar)).visible());
    assert!(!app.ui.widget(&cx, ids!(sketch_bar)).visible());
    press(&mut cx, &mut app, ids!(sketch_front));
    assert!(app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
    assert!(!app.ui.widget(&cx, ids!(feature_bar)).visible());
    assert!(app.ui.widget(&cx, ids!(sketch_bar)).visible());
    let a = app.s.inputs().rows()[0];
    assert!(!app.s.tree_rows()[0].visibility_box);
    press(&mut cx, &mut app, ids!(add_box));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
    press(&mut cx, &mut app, ids!(sketch_rectangle));
    click(&mut cx, &mut app, [2., 2.]);
    field(&mut cx, &mut app, ids!(sketch_size), "8x6");
    let rect = || solid_engine::Outline::Rect { center: [6., 5.], size: [8., 6.] };
    assert_eq!(app.s.doc.profile_of(a).unwrap().outlines.len(), 1);
    assert_eq!(app.s.doc.sketch_outline(a, 1), Some(rect()));
    for path in [ids!(tool_move), ids!(tool_rotate), ids!(tool_measure)] {
        press(&mut cx, &mut app, path);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
    }
    press(&mut cx, &mut app, ids!(tool_select));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Pick: click an outline to edit it");
    assert!(app.ui.button(&cx, ids!(sketch_pick)).open());
    click(&mut cx, &mut app, [2., 2.]);
    click(&mut cx, &mut app, [10., 8.]);
    assert_eq!(app.s.doc.profile_of(a).unwrap().outlines.len(), 1);
    press(&mut cx, &mut app, ids!(undo));
    assert!(app.s.doc.profile_of(a).unwrap().outlines.is_empty());
    press(&mut cx, &mut app, ids!(redo));
    press(&mut cx, &mut app, ids!(finish_sketch));
    assert!(!app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
    assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), "Front (XY)");
    assert_eq!(app.ui.label(&cx, ids!(measure)).text(), "1 closed outline, area 48 mm2");
    assert!(!app.ui.widget(&cx, ids!(colour_row)).visible());
    assert!(app.ui.widget(&cx, ids!(feature_bar)).visible());
    assert!(!app.ui.widget(&cx, ids!(sketch_bar)).visible());
    press(&mut cx, &mut app, ids!(extrude));
    let f = app.s.inputs().rows()[0];
    assert!(app.ui.widget(&cx, ids!(colour_row)).visible());
    assert!(app.ui.widget(&cx, ids!(both_sides)).visible());
    app.s.accept_body(f, solid_engine::Engine::build(&mut MeshEngine::new(), &app.s.doc.solid_of(f).unwrap()));
    app.refresh_measure(&mut cx);
    assert!(app.ui.label(&cx, ids!(measure)).text().contains("480 mm3"));
    field(&mut cx, &mut app, ids!(param0), "-12");
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Use Reverse Direction"));
    assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "10");
    let reverse = app.ui.check_box(&cx, ids!(reverse_direction));
    let actions = cx.capture_actions(|cx| cx.widget_action(reverse.widget_uid(), CheckBoxAction::Change(true)));
    app.handle_actions(&mut cx, &actions);
    field(&mut cx, &mut app, ids!(param0), "12");
    assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "12");
    let both = app.ui.check_box(&cx, ids!(both_sides));
    let actions = cx.capture_actions(|cx| cx.widget_action(both.widget_uid(), CheckBoxAction::Change(true)));
    app.handle_actions(&mut cx, &actions);
    assert_eq!(app.s.doc.item(f).unwrap().kind, solid_model::Kind::Extrude { sketch: a, height: -12., both: true, draft: 0. });
    app.pick(&mut cx, Some(a), false);
    press(&mut cx, &mut app, ids!(edit_sketch));
    click(&mut cx, &mut app, [2., 4.]);
    assert_eq!(app.ui.text_input(&cx, ids!(param3)).text(), "6");
    field(&mut cx, &mut app, ids!(param2), "10");
    assert_eq!(app.s.doc.volume_of(f), Some(720.));
    assert!(app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
    app.command(&mut cx, Command::Pick(Some(f), false));
    assert!(!app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
    assert_eq!(app.s.inputs().rows(), [f]);
}

#[test]
fn a_viewport_click_reports_the_body_and_part_and_the_buttons_use_that_pick() {
    use solid_engine::Engine;
    use solid_viewport::Part;
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.set_tool(&mut cx, Tool::Select);
    let body = app.s.doc.add(ShapeKind::Box);
    app.document_changed(&mut cx);
    app.s.accept_body(body, MeshEngine::new().build(&app.s.doc.solid_of(body).unwrap()));
    app.document_changed(&mut cx);
    let id = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    let hit = |cx: &mut Cx, app: &mut App, index, additive| {
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(id, ViewportAction::Pick { id: None, additive });
            cx.widget_action(
                id,
                ViewportAction::PickPart {
                    body,
                    part: Part::Edge(index),
                    point: [0.; 3],
                    normal: [0.; 3],
                    additive,
                },
            );
        });
        app.handle_actions(cx, &actions);
    };
    hit(&mut cx, &mut app, 0, false);
    hit(&mut cx, &mut app, 1, true);
    assert_eq!(app.s.inputs().parts().len(), 2);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Selected edge of Box 1");
    assert!(app.ui.label(&cx, ids!(hint)).text().starts_with("Edge of Box 1"));
    assert!(app.ui.label(&cx, ids!(selection_note)).text().starts_with("Selected: 2 edges"));
    let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
        let id = app.ui.button(cx, path).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(id, ButtonAction::Clicked(Default::default())));
        app.handle_actions(cx, &actions);
    };
    press(&mut cx, &mut app, ids!(fillet));
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_modifier.is_some() {
        assert!(std::time::Instant::now() < deadline, "the Fillet was not built");
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    let f = app.s.inputs().rows()[0];
    assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Radius");
    assert!(app.ui.widget(&cx, ids!(suppressed)).visible());
    assert!(app.ui.label(&cx, ids!(measure)).text().contains("mm3"));
    let checkbox = app.ui.check_box(&cx, ids!(suppressed)).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(checkbox, CheckBoxAction::Change(true)));
    app.handle_actions(&mut cx, &actions);
    assert!(app.s.doc.item(f).unwrap().suppressed);
    press(&mut cx, &mut app, ids!(remove_feature));
    assert_eq!(app.s.inputs().rows(), [body]);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Fillet 1 removed. Box 1 is back");
    assert!(!app.ui.widget(&cx, ids!(remove_feature)).visible());
    press(&mut cx, &mut app, ids!(sketch_top));
    assert!(!app.ui.widget(&cx, ids!(operation_bar)).visible());
    let rev = app.s.doc.revision();
    for id in [ids!(fillet), ids!(chamfer), ids!(shell), ids!(sketch_on_face)] {
        press(&mut cx, &mut app, id);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
    }
    // Hole pressed in a sketch finishes it and drills at its points (N-093); this one has none.
    press(&mut cx, &mut app, ids!(hole));
    assert!(app.ui.label(&cx, ids!(status)).text().ends_with("has no point for a Hole. Place points with Point, then press Hole."));
    assert_eq!(app.s.doc.revision(), rev);
    press(&mut cx, &mut app, ids!(finish_sketch));
    assert!(app.ui.widget(&cx, ids!(operation_bar)).visible());
}

#[cfg(test)]
#[test]
fn a_view_click_without_topology_requires_the_tree_for_a_feature_but_can_delete_a_plain_body() {
    let (mut cx,mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let finish = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    let simple = app.s.doc.add(ShapeKind::Cylinder);
    app.document_changed(&mut cx);
    let viewport = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    for (body, expected) in [(finish, "select the feature in the tree"), (simple, "Deleted Part 2 (Cylinder 1)")] {
        let actions = cx.capture_actions(|cx| cx.widget_action(viewport, ViewportAction::Pick {id: Some(body), additive: false}));
        app.handle_actions(&mut cx,&actions);
        app.command(&mut cx,Command::Delete);
        assert!(app.ui.label(&cx,ids!(status)).text().contains(expected));
    }
    app.pick_row(&mut cx,finish,false,false);
    app.command(&mut cx,Command::Delete);
    assert!(app.ui.label(&cx,ids!(status)).text().starts_with("Removed Fillet 1"));
}

#[test]
fn a_pick_tool_names_what_the_pointer_rests_on_and_says_select_other_once() {
    use solid_engine::Engine;
    use solid_viewport::{view::PartHit, Part};
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.document_changed(&mut cx);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.document_changed(&mut cx);
    let id = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    let hover = |cx: &mut Cx, app: &mut App, part: Option<Part>| {
        let hit = part.map(|part| {
            let point = match part { Part::Edge(i) => mesh.edge_info[i as usize].middle, Part::Face(i) => mesh.face_info[i as usize].middle };
            PartHit { body, part, point, normal: [0.; 3] }
        });
        let actions = cx.capture_actions(|cx| cx.widget_action(id, ViewportAction::PartHover(hit)));
        app.handle_actions(cx, &actions);
        app.ui.label(cx, ids!(status)).text()
    };
    // In Select, with no tool waiting for a pick, the status is the person's own.
    app.status(&mut cx, "Opened box.solid");
    assert_eq!(hover(&mut cx, &mut app, Some(Part::Edge(0))), "Opened box.solid");
    // Fillet pressed first: the edge a click would pick is named before the tool's words,
    // and the first time the right button's Select Other is said too.
    app.command(&mut cx, Command::Finish(Finish::Fillet));
    let prompt = app.ui.label(&cx, ids!(status)).text();
    assert!(prompt.starts_with("Pick edges on one body to round"), "{prompt}");
    assert_eq!(
        hover(&mut cx, &mut app, Some(Part::Edge(0))),
        format!("Under the pointer: Box 1 edge (front / right). {prompt} {}", parts::SELECT_OTHER_TIP)
    );
    // A face is named as one, since Fillet picks edges; Select Other is not said again.
    let face = hover(&mut cx, &mut app, Some(Part::Face(0)));
    assert!(face.starts_with("Under the pointer: ") && face.contains(", a face; this tool picks edges. Pick edges"), "{face}");
    assert!(!face.contains("Select Other"), "{face}");
    // Off the part, the tool's own words come back.
    assert_eq!(hover(&mut cx, &mut app, None), prompt);
    // A status written since is what the next hover keeps.
    app.status(&mut cx, "Picked: 1 edge");
    let next = hover(&mut cx, &mut app, Some(Part::Edge(1)));
    assert!(next.starts_with("Under the pointer: Box 1 edge (") && next.ends_with(". Picked: 1 edge"), "{next}");
    assert_eq!(hover(&mut cx, &mut app, None), "Picked: 1 edge");
    // Escape leaves the tool, and the hover leaves the status alone again.
    app.command(&mut cx, Command::Finish(Finish::Fillet));
    let closed = app.ui.label(&cx, ids!(status)).text();
    assert_eq!(hover(&mut cx, &mut app, Some(Part::Edge(0))), closed);
}

/// smalls2 D.5 (the thirteenth by-hand session, finding 7): a prompt that ends without a full
/// stop ("... or choose X, Y or Z") and the first hover's Select Other tip are two sentences.
#[test]
fn the_select_other_tip_is_its_own_sentence_after_a_prompt_with_no_full_stop() {
    use solid_engine::Engine;
    use solid_viewport::{view::PartHit, Part};
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.document_changed(&mut cx);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Pick(Some(body), false));
    app.command(&mut cx, Command::Pattern(patterns::PatternTool::Circular));
    let prompt = app.ui.label(&cx, ids!(status)).text();
    assert!(prompt.contains("or choose X, Y or Z"), "{prompt}");
    let id = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    let hit = PartHit { body, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.; 3] };
    let actions = cx.capture_actions(|cx| cx.widget_action(id, ViewportAction::PartHover(Some(hit))));
    app.handle_actions(&mut cx, &actions);
    let status = app.ui.label(&cx, ids!(status)).text();
    assert!(status.contains(&format!("or choose X, Y or Z. {}", parts::SELECT_OTHER_TIP)), "{status}");
}
