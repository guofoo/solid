use super::*;
use solid_engine::{Outline, Plane};
use Pick::{Curve as C, Label as K, Point as P};

fn rectangle() -> (State, ItemId) {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    s.doc
        .sketch_add(
            id,
            Outline::Rect {
                center: [30., 20.],
                size: [60., 40.],
            },
        )
        .unwrap();
    (s, id)
}

#[test]
fn points_win_over_curves_inside_reach_and_shift_toggles_geometry_and_labels() {
    let (s, id) = rectangle();
    let g = s.doc.sketch_geometry(id).unwrap();
    assert_eq!(hit(&g, [0.9, 0.], 1.), Some(P(1)));
    assert_eq!(hit(&g, [20., 0.99], 1.), Some(C(1)));
    assert_eq!(hit(&g, [20., 1.01], 1.), None);
    let mut picked = vec![];
    for (thing, shift, expected) in [
        (P(1), false, vec![P(1)]),
        (C(1), true, vec![P(1), C(1)]),
        (K(1), true, vec![P(1), C(1), K(1)]),
        (C(1), true, vec![P(1), K(1)]),
        (K(2), false, vec![K(2)]),
    ] {
        select(&mut picked, Some(thing), shift);
        assert_eq!(picked, expected);
    }
    select(&mut picked, None, true);
    assert!(picked.is_empty());
}

#[test]
fn a_short_side_still_has_a_middle_and_corner_picks_at_each_zoom() {
    let g = SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (2, [2., 0.]), (3, [10., 10.])],
        curves: vec![(1, Curve::Line { a: 1, b: 2 })],
        constraints: vec![],
    };
    for zoom in [0.75, 3.6, 20.] {
        let projection = |[x, y]: P2| Some([x * zoom, y * zoom]);
        assert_eq!(hit_projected(&g, [zoom, 0.], projection), Some(C(1)));
        assert_eq!(hit_projected(&g, [0.2, 0.], projection), Some(P(1)));
        assert_eq!(hit_projected(&g, [10. * zoom + 2.5, 10. * zoom], projection), Some(P(3)));
        assert_ne!(hit_projected(&g, [10. * zoom + 3.5, 10. * zoom], projection), Some(P(3)));
    }
}

fn press(s: &mut State, cmd: Command, picks: &[Pick]) -> String {
    s.editor.as_mut().unwrap().picked = picks.to_vec();
    s.constrain_picked(cmd)
}

#[test]
fn each_relation_checks_its_operands_and_reports_what_the_button_needs() {
    use Command::*;
    let (s, id) = rectangle();
    let mut g = s.doc.sketch_geometry(id).unwrap();
    g.curves.extend([
        (5, Curve::Circle { center: 1, radius: 5. }),
        (
            6,
            Curve::Arc {
                center: 1,
                start: 2,
                end: 3,
                clockwise: false,
            },
        ),
    ]);
    for (cmd, picks, expected, bad, message) in [
        (
            Horizontal,
            vec![C(1), C(3)],
            vec![Constraint::Horizontal(1), Constraint::Horizontal(3)],
            vec![C(5)],
            "Horizontal needs a line or two points. Pick both points to put them level.",
        ),
        (
            Vertical,
            vec![C(2), C(4)],
            vec![Constraint::Vertical(2), Constraint::Vertical(4)],
            vec![C(1), P(1)],
            "Vertical needs a line or two points. Pick both points to put one above the other.",
        ),
        (
            Parallel,
            vec![C(1), C(3)],
            vec![Constraint::Parallel(1, 3)],
            vec![C(1)],
            "Parallel needs two lines",
        ),
        (
            Perpendicular,
            vec![C(1), C(2)],
            vec![Constraint::Perpendicular(1, 2)],
            vec![C(1), C(5)],
            "Perpendicular needs two lines",
        ),
        (
            Tangent,
            vec![C(5), C(2)],
            vec![Constraint::Tangent(5, 2)],
            vec![C(1), C(2)],
            "Tangent needs a line and a round curve, or two round curves",
        ),
        (
            Tangent,
            vec![C(6), C(5)],
            vec![Constraint::Tangent(6, 5)],
            vec![C(1)],
            "Tangent needs a line and a round curve, or two round curves",
        ),
        (
            Equal,
            vec![C(1), C(2)],
            vec![Constraint::Equal(1, 2)],
            vec![C(1), C(5)],
            "Equal needs two lines or two round curves",
        ),
        (
            Equal,
            vec![C(5), C(6)],
            vec![Constraint::Equal(5, 6)],
            vec![P(1), P(2)],
            "Equal needs two lines or two round curves",
        ),
        (
            Coincident,
            vec![P(1), P(2)],
            vec![Constraint::Coincident(1, 2)],
            vec![C(1), C(2)],
            "Coincident needs two points or a point and a curve",
        ),
        (
            Coincident,
            vec![C(5), P(2)],
            vec![Constraint::PointOn(2, 5)],
            vec![P(1)],
            "Coincident needs two points or a point and a curve",
        ),
        (
            Fix,
            vec![P(1), P(2)],
            vec![Constraint::Fix(1), Constraint::Fix(2)],
            vec![C(1)],
            "Fix needs one or more points",
        ),
    ] {
        assert_eq!(cmd.constraints(&g, &picks), Ok(expected));
        assert_eq!(cmd.constraints(&g, &bad), Err(message.into()));
    }
}

#[test]
fn each_dimension_starts_at_the_existing_measurement_and_selects_its_value() {
    for (picks, expected) in [
        (vec![C(1)], Constraint::Length(1, 60.)),
        (vec![P(2), P(3)], Constraint::Distance(2, 3, 40.)),
        (vec![C(1), P(5)], Constraint::DistanceToLine(5, 1, 15.)),
        (vec![C(1), C(5)], Constraint::DistanceToLine(5, 1, 15.)),
        (vec![C(5)], Constraint::Diameter(5, 10.)),
        (vec![C(2), C(1)], Constraint::Angle(2, 1, 90.)),
    ] {
        let (mut s, id) = rectangle();
        s.doc
            .sketch_add(
                id,
                Outline::Circle {
                    center: [15., 15.],
                    radius: 5.,
                },
            )
            .unwrap();
        if matches!(expected, Constraint::Angle(..)) {
            // Release the vertical side so the angle can drive it.
            assert!(s.doc.sketch_unconstrain(id, 2));
        }
        let before = s.doc.sketch_geometry(id).unwrap();
        let msg = press(&mut s, Command::Dimension, &picks);
        let after = s.doc.sketch_geometry(id).unwrap();
        assert_eq!(after.constraints.last().unwrap().1, expected, "{msg}");
        assert_eq!(before.points, after.points);
        assert_eq!(before.curves, after.curves);
        assert_eq!(s.editor.as_ref().unwrap().picked, [K(5)]);
        assert!(s.sketch_panel(id).fields.len() == 1);
        assert!(msg.contains("degrees of freedom left") && msg.contains("can still"), "{msg}");
    }
    let (mut s, _) = rectangle();
    let before = s.doc.revision();
    assert!(press(&mut s, Command::Dimension, &[K(1)]).contains("two lines"));
    assert_eq!(s.doc.revision(), before);
}

#[test]
fn a_multi_line_relation_is_one_undo_step_and_a_conflicting_batch_leaves_no_trace() {
    let (mut s, id) = rectangle();
    let before = s.doc.to_json();
    assert!(press(&mut s, Command::Horizontal, &[C(1), C(3)]).starts_with("The relation is redundant"));
    assert_eq!(s.doc.to_json(), before);
    assert!(s.doc.sketch_unconstrain(id, 1));
    assert!(s.doc.sketch_unconstrain(id, 3));
    let before = s.doc.to_json();
    assert!(press(&mut s, Command::Horizontal, &[C(1), C(3)]).starts_with("Horizontal added."));
    assert_eq!(s.doc.sketch_geometry(id).unwrap().constraints.len(), 4);
    assert!(s.doc.undo());
    let before_rev = s.doc.revision();
    let before_bad = s.doc.to_json();
    let reason = press(&mut s, Command::Horizontal, &[C(1), C(2)]);
    assert!(!reason.starts_with("Horizontal added"), "{reason}");
    assert_eq!(s.doc.revision(), before_rev);
    assert_eq!(s.doc.to_json(), before_bad);
    assert!(s.doc.redo());
    assert_ne!(s.doc.to_json(), before);
}

#[test]
fn the_panel_names_picks_lists_relations_and_shows_only_their_editable_fields() {
    let (mut s, id) = rectangle();
    let panel = s.sketch_panel(id);
    assert_eq!(panel.state, "Under-constrained: 4 degrees of freedom");
    assert_eq!(panel.rows[0], (1, "Horizontal: Line 1".into()));
    for (pick, description, fields) in [
        (P(2), "Point 2 at (60, 0)", vec!["U", "V"]),
        (C(1), "Line 1, 60 mm", vec!["Centre u", "Centre v", "Width", "Height"]),
        (K(2), "Vertical: Line 2", vec![]),
    ] {
        s.select_sketch(Some(pick), false);
        let panel = s.sketch_panel(id);
        assert_eq!(panel.picked, description);
        assert_eq!(panel.fields.iter().map(|(name, _)| *name).collect::<Vec<_>>(), fields);
    }
    s.doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [15., 15.],
                radius: 5.,
            },
        )
        .unwrap();
    s.select_sketch(Some(C(5)), false);
    assert_eq!(s.sketch_panel(id).picked, "Circle 1, diameter 10 mm");
    press(&mut s, Command::Dimension, &[C(5)]);
    let panel = s.sketch_panel(id);
    assert_eq!(panel.rows.last().unwrap().1, "Diameter 1 = 10 mm");
    assert_eq!(panel.fields, [("Value", "10".into())]);
}

#[test]
fn deleting_a_selected_relation_dimension_or_curves_preserves_other_outlines_and_undo() {
    let (mut s, id) = rectangle();
    s.doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [15., 15.],
                radius: 5.,
            },
        )
        .unwrap();
    press(&mut s, Command::Dimension, &[C(5)]);
    for picks in [vec![K(5)], vec![K(1)], vec![C(1), C(2)]] {
        let before = s.doc.sketch_geometry(id).unwrap();
        s.editor.as_mut().unwrap().picked = picks.clone();
        s.delete_sketch_picks();
        let after = s.doc.sketch_geometry(id).unwrap();
        assert!(after.curves.iter().any(|(k, _)| *k == 5));
        match picks[0] {
            K(id) => assert!(!after.constraints.iter().any(|(k, _)| *k == id)),
            C(_) => assert_eq!(after.curves.len(), 3),
            _ => unreachable!(),
        }
        assert!(s.doc.undo());
        assert_eq!(s.doc.sketch_geometry(id).unwrap(), before);
    }
    s.select_sketch(Some(P(1)), false);
    let rev = s.doc.revision();
    assert!(s.delete_sketch_picks().contains("outline"));
    assert_eq!(rev, s.doc.revision());
}

#[test]
fn the_coordinate_fields_move_free_points_and_report_constrained_coordinates() {
    let (mut s, id) = rectangle();
    press(&mut s, Command::Fix, &[P(1)]);
    apply_field(&mut s.doc, id, Field::Point(2, 0), "80");
    assert!((point(&s.doc.sketch_geometry(id).unwrap(), 2)[0] - 80.).abs() < 1e-6);
    let message = apply_field(&mut s.doc, id, Field::Point(2, 1), "8");
    assert!(message.contains("constraints"), "{message}");
    assert!(point(&s.doc.sketch_geometry(id).unwrap(), 2)[1].abs() < 1e-6);
    let rev = s.doc.revision();
    let message = apply_field(&mut s.doc, id, Field::Point(1, 1), "20");
    assert!(message.contains("Point 1 is fully constrained"), "{message}");
    assert_eq!(rev, s.doc.revision());
}

#[test]
fn the_dimensioned_plate_rebuilds_around_its_positioned_hole_and_refuses_a_second_width() {
    use solid_engine::Engine;
    let (mut s, id) = rectangle();
    for picks in [[C(1)], [C(2)]] {
        press(&mut s, Command::Dimension, &picks);
    }
    assert!(press(&mut s, Command::Fix, &[P(1)]).ends_with("Sketch 1 is fully constrained"));
    assert_eq!(s.sketch_panel(id).state, "Fully constrained");
    s.doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [15., 15.],
                radius: 5.,
            },
        )
        .unwrap();
    for picks in [vec![C(5)], vec![P(5), C(4)], vec![P(5), C(1)]] {
        press(&mut s, Command::Dimension, &picks);
    }
    assert_eq!(s.sketch_panel(id).state, "Fully constrained");
    s.finish_sketch();
    assert_eq!(s.sketch_panel(id).state, "Fully constrained");
    let body = s.doc.extrude(id, 10.).unwrap();
    let check = |s: &State, gross: f64| {
        let expected = gross - 250. * std::f64::consts::PI;
        assert!((s.doc.volume_of(body).unwrap() - expected).abs() < 1e-5);
        let mesh = MeshEngine::new().build(&s.doc.solid_of(body).unwrap()).unwrap();
        assert!((mesh.volume - expected).abs() < 3., "{}", mesh.volume);
    };
    check(&s, 24000.);
    s.edit_sketch();
    assert!(apply_field(&mut s.doc, id, Field::Dimension(5), "80").ends_with("Sketch 1 is fully constrained"));
    check(&s, 32000.);
    let g = s.doc.sketch_geometry(id).unwrap();
    assert!(length(sub(point(&g, 5), [15., 15.])) < 1e-6);
    assert_eq!(radius(&g, lookup(&g.curves, 5).unwrap()), Some(5.));
    // Both distances locate the centre. Release the left distance to drag it horizontally.
    let left_distance = g
        .constraints
        .iter()
        .find(|(_, c)| matches!(c, Constraint::DistanceToLine(5, 4, _)))
        .unwrap()
        .0;
    s.select_sketch(Some(K(left_distance)), false);
    s.delete_sketch_picks();
    s.begin_point_drag(4);
    s.preview_point_drag([20., 22.]);
    assert!(s.end_point_drag().unwrap().ends_with("1 degree of freedom left. Point 5 can still move"));
    assert!(length(sub(point(&s.doc.sketch_geometry(id).unwrap(), 5), [20., 15.])) < 1e-5);
    check(&s, 32000.);
    let before = s.doc.to_json();
    let rev = s.doc.revision();
    let message = press(&mut s, Command::Dimension, &[C(3)]);
    assert!(message.to_lowercase().contains("redundant"), "{message}");
    assert_eq!(s.doc.to_json(), before);
    assert_eq!(s.doc.revision(), rev);
    check(&s, 32000.);
}

#[test]
fn the_sketch_toolbar_rows_panel_buttons_and_finish_status_drive_the_real_commands() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let press = |cx: &mut Cx, app: &mut App, button: WidgetRef| {
        let actions =
            cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
        app.handle_actions(cx, &actions);
    };
    let (s, id) = rectangle();
    app.s = s;
    app.document_changed(&mut cx);
    for name in [
        "Horizontal",
        "Vertical",
        "Parallel",
        "Perpendicular",
        "Tangent",
        "Equal",
        "Coincident",
        "Fix",
        "Dimension",
    ] {
        let path = [LiveId::from_str(&format!("sketch_{}", name.to_lowercase()))];
        assert_eq!(app.ui.button(&cx, &path).text(), name);
    }
    let row = app.ui.widget(&cx, ids!(constraint_rows)).child(LiveId(1));
    assert_eq!(row.text(), "Horizontal: Line 1");
    press(&mut cx, &mut app, row);
    assert_eq!(app.s.editor.as_ref().unwrap().picked, [K(1)]);
    app.s.select_sketch(Some(C(1)), false);
    let dimension = app.ui.widget(&cx, ids!(sketch_dimension));
    press(&mut cx, &mut app, dimension);
    assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "60");
    assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Value");
    let finish = app.ui.widget(&cx, ids!(finish_sketch));
    press(&mut cx, &mut app, finish);
    assert_eq!(
        app.ui.label(&cx, ids!(status)).text(),
        "Sketch 1: 1 closed outline. Extrude makes a body from it"
    );
    let note = app.ui.label(&cx, ids!(sketch_status)).text();
    assert!(
        note.contains("extruded") && note.ends_with("Sketch 1 has 3 degrees of freedom left. Point 1 can still move"),
        "{note}"
    );
    assert_eq!(
        app.ui.label(&cx, ids!(sketch_state)).text(),
        app.s.sketch_panel(id).state
    );
}

#[test]
fn switching_to_move_rotate_or_measure_keeps_the_selected_face_and_edge() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![body]);
    app.s.set_input_parts([solid_viewport::Part::Face(0), solid_viewport::Part::Edge(0)]
        .map(|part| PickedPart { body, part, point: [0.; 3], normal: [0., 1., 0.] }).to_vec());
    app.document_changed(&mut cx);
    let before = app.s.selected_value();
    for tool in [Tool::Move, Tool::Rotate, Tool::Measure] {
        app.set_tool(&mut cx, tool);
        assert_eq!(app.s.selected_value(), before);
        assert_eq!(app.s.properties_row(), Some((body, false)));
    }
}

#[test]
fn live_point_dragging_changes_only_the_preview_and_release_is_one_undo_step() {
    let (mut s, id) = rectangle();
    s.edit_sketch();
    let body = s.doc.extrude(id, 10.).unwrap();
    let before = s.doc.sketch_geometry(id).unwrap();
    let rev = s.doc.revision();
    s.begin_point_drag(2);
    for target in [[68., 42.], [75., 55.]] {
        assert!(s.preview_point_drag(target).is_some());
        let Some(Drag::Point(d)) = &s.editor.as_ref().unwrap().drag else {
            panic!()
        };
        assert!(length(sub(point(&d.preview, 3), target)) < 1e-6);
        assert_eq!(s.doc.revision(), rev);
        assert_eq!(s.doc.volume_of(body), Some(24000.));
    }
    let msg = s.end_point_drag().unwrap();
    assert!(msg.ends_with("4 degrees of freedom left. Point 1 can still move"), "{msg}");
    assert!(s.doc.revision() > rev);
    assert!(length(sub(point(&s.doc.sketch_geometry(id).unwrap(), 3), [75., 55.])) < 1e-6);
    assert!(s.doc.undo());
    assert_eq!(s.doc.sketch_geometry(id).unwrap(), before);
}

#[test]
fn foreign_snaps_fixed_points_and_escape_restorations_leave_history_untouched() {
    let (mut s, _) = rectangle();
    s.edit_sketch();
    s.editor.as_mut().unwrap().face_snaps.push([90., 100.]);
    press(&mut s, Command::Fix, &[P(1)]);
    let before = s.doc.to_json();
    let rev = s.doc.revision();
    s.begin_point_drag(4);
    assert!(matches!(s.editor.as_ref().unwrap().drag, Some(Drag::Foreign)));
    assert!(s.preview_point_drag([90., 100.]).is_none());
    assert!(s.end_point_drag().is_none());
    s.begin_point_drag(0);
    s.preview_point_drag([70., 50.]);
    assert!(s.end_point_drag().unwrap().contains("Point 1 is fully constrained"));
    s.begin_point_drag(2);
    s.preview_point_drag([80., 60.]);
    s.preview_point_drag([60., 40.]); // viewport Escape returns the original position
    s.end_point_drag();
    assert_eq!(s.doc.to_json(), before);
    assert_eq!(s.doc.revision(), rev);
    assert!(s.editor.is_some());
}

#[test]
fn escape_during_a_point_drag_is_delivered_to_the_view() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (s, _) = rectangle();
    app.s = s;
    app.s.edit_sketch();
    app.s.begin_point_drag(1);
    assert!(!app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert!(app.s.editor.is_some());
}

#[test]
fn solved_points_and_curves_get_defined_active_and_picked_ink_without_losing_the_fill() {
    use solid_viewport::{math::IDENTITY, SketchLook::*};
    let (mut s, id) = rectangle();
    press(&mut s, Command::Fix, &[P(1), P(2)]);
    let sk = features::sketch(&s.doc, id).unwrap();
    let scene = display::compose(
        id,
        sk,
        &s.doc.sketch_geometry(id).unwrap(),
        &s.doc.sketch_state(id).unwrap(),
        &[P(3), C(4), K(1)],
        IDENTITY,
        true,
    );
    let count = |look| {
        scene
            .pieces
            .iter()
            .filter(|s| s.look == look)
            .fold((0, 0), |(p, l), s| (p + s.points.len(), l + s.lines.len()))
    };
    assert_eq!(count(Defined), (2, 1));
    assert_eq!(count(Active), (1, 2));
    assert_eq!(count(Preview), (1, 1));
    assert!(scene.pieces.iter().any(|s| !s.fill_indices.is_empty()));
    assert_eq!(scene.labels[0].look, solid_viewport::LabelLook::Picked);
}

#[test]
fn each_driving_dimension_adds_witnesses_or_arrowheads_without_adding_pickable_labels() {
    let (mut s, id) = rectangle();
    s.doc.sketch_add(id, Outline::Circle { center: [15., 15.], radius: 5. }).unwrap();
    let sk = features::sketch(&s.doc, id).unwrap();
    let mut g = s.doc.sketch_geometry(id).unwrap();
    for (constraint, min_segments) in [
        (Constraint::Length(1, 60.), 7),
        (Constraint::Distance(1, 3, 72.111), 7),
        (Constraint::DistanceToLine(5, 4, 15.), 7),
        (Constraint::Radius(5, 5.), 4),
        (Constraint::Angle(1, 2, 90.), 8),
    ] {
        g.constraints = vec![(1, constraint)];
        let scene = display::compose(id, sk, &g, &s.doc.sketch_state(id).unwrap(), &[],
            solid_viewport::math::IDENTITY, false);
        assert_eq!(scene.labels.len(), 1);
        let count: usize = scene.pieces.iter().filter(|s| s.look == solid_viewport::SketchLook::Guide)
            .map(|s| s.lines.len()).sum();
        assert!(count >= min_segments, "{constraint:?} only drew {count} segments");
    }
}

#[test]
fn dimension_labels_follow_the_length_radius_angle_and_distances_in_the_placed_plane() {
    use Constraint::*;
    let (mut s, id) = rectangle();
    s.doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [15., 15.],
                radius: 5.,
            },
        )
        .unwrap();
    let sk = features::sketch(&s.doc, id).unwrap();
    let mut g = s.doc.sketch_geometry(id).unwrap();
    g.constraints = vec![
        (1, Length(1, 60.)),
        (2, Radius(5, 5.)),
        (3, Distance(1, 3, 72.111)),
        (4, DistanceToLine(5, 4, 15.)),
        (5, Angle(1, 2, 90.)),
        (6, Diameter(5, 10.)),
    ];
    let mut m = solid_viewport::math::IDENTITY;
    m[0][3] = 100.;
    let scene = display::compose(id, sk, &g, &s.doc.sketch_state(id).unwrap(), &[], m, true);
    let at = |i: usize| scene.labels[i].at;
    assert_eq!(
        scene.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
        ["60", "R5", "72.111", "15", "90°", "Ø10"]
    );
    assert!((at(0)[0] - 130.).abs() < 1e-6 && at(0)[1] < 0.); // outside the CCW loop
    assert!(at(1)[0] > 115. && at(1)[1] > 15.);
    assert_eq!(at(2), [130., 20., 0.]);
    assert_eq!(at(3), [107.5, 15., 0.]);
    assert!(length(sub([at(4)[0], at(4)[1]], [160., 0.])) < 10.);
    let guides: Vec<_> = scene
        .pieces
        .iter()
        .filter(|s| s.look == solid_viewport::SketchLook::Guide)
        .flat_map(|s| s.lines.iter().copied())
        .collect();
    // Each linear dimension keeps its two measured points as the witness starts.
    // Length and radius each contribute their own strokes before the distances.
    assert_eq!([guides[11][0], guides[12][0]], [[0., 0., 0.], [60., 40., 0.]]);
    assert_eq!([guides[18][0], guides[19][0]], [[15., 15., 0.], [0., 15., 0.]]);
    for at in [0, 11, 18] {
        assert_eq!(guides[at + 2], [guides[at][1], guides[at + 1][1]]);
        assert_eq!(guides[at + 3][0], guides[at][1]);
        assert_eq!(guides[at + 5][0], guides[at + 1][1]);
    }
}

#[test]
fn every_relation_has_an_ascii_mark_and_marks_on_one_curve_share_an_ordered_row() {
    use Constraint::*;
    let (mut s, id) = rectangle();
    s.doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [15., 15.],
                radius: 5.,
            },
        )
        .unwrap();
    let sk = features::sketch(&s.doc, id).unwrap();
    let mut g = s.doc.sketch_geometry(id).unwrap();
    g.constraints = [
        Horizontal(1),
        Vertical(2),
        Parallel(1, 3),
        Perpendicular(1, 2),
        Tangent(5, 2),
        Equal(1, 2),
        Fix(3),
        Coincident(1, 4),
        PointOn(4, 1),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, c)| (i as u32 + 1, c))
    .collect();
    let scene = display::compose(
        id,
        sk,
        &g,
        &s.doc.sketch_state(id).unwrap(),
        &[],
        solid_viewport::math::IDENTITY,
        true,
    );
    assert_eq!(
        scene.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
        ["H", "V", "Par", "Perp", "Tan", "Eq", "Fix", "On", "On"]
    );
    assert!(scene.relation_rows.contains(&vec![1, 3, 4, 6, 9]));
    assert_eq!(scene.labels[0].at, [30., 0., 0.]);
    assert_eq!(scene.labels[1].at, [60., 20., 0.]);
    assert_eq!(scene.labels[6].at, [60., 40., 0.]);
    assert_eq!(scene.labels[7].at, [0., 20., 0.]);
}

#[test]
fn retyping_the_outline_of_a_fixed_circle_explains_why_its_center_stayed() {
    let (mut s, id) = rectangle();
    let outline = s
        .doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [15., 15.],
                radius: 5.,
            },
        )
        .unwrap();
    press(&mut s, Command::Fix, &[P(5)]);
    let before = s.doc.revision();
    let msg = features::edit_outline(&mut s.doc, id, outline, 0, "30");
    assert!(msg.contains("constraints"), "{msg}");
    assert_eq!(s.doc.revision(), before);
}

#[test]
fn repeated_relations_keep_distinct_button_names_in_the_panel() {
    let (mut s, id) = rectangle();
    press(&mut s, Command::Horizontal, &[C(1)]);
    let panel = s.sketch_panel(id);
    let unique: std::collections::HashSet<_> = panel.rows.iter().map(|(_, name)| name).collect();
    assert_eq!(unique.len(), panel.rows.len());
}

#[test]
fn the_properties_panel_scrolls_to_the_end_of_a_long_constraint_list() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, id) = rectangle();
    for n in 0..8 {
        let point = s.doc.sketch_add_point(id, [10. + n as f64 * 5., 70.], &[]).unwrap();
        s.doc.sketch_constrain(id, Constraint::Fix(point)).unwrap();
    }
    app.s = s;
    app.document_changed(&mut cx);
    let panel = app.ui.widget(&cx, ids!(property_scroll));
    let size = dvec2(250., 400.);
    let pass = DrawPass::new(&mut cx);
    pass.set_size(&mut cx, size);
    let mut list = DrawList2d::new(&mut cx);
    for _ in 0..2 {
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(&mut cx, &event);
        let mut cx2d = Cx2d::new(&mut draw);
        cx2d.begin_pass(&pass, None);
        list.begin_always(&mut cx2d);
        cx2d.begin_root_turtle(size, Layout::flow_down());
        panel.draw_walk_all(&mut cx2d, &mut Scope::empty(), Walk::fixed(size.x, size.y));
        cx2d.end_pass_sized_turtle();
        list.end(&mut cx2d);
        cx2d.end_pass(&pass);
    }
    let view = panel.as_view();
    let extent = view.scroll_extent().unwrap();
    assert!(extent.max().y > 100. && extent.max().x == 0., "{extent:?}");
    let bar = view.borrow().unwrap().pointer_areas()[2];
    let mut vars = cx.with_vm(DrawVars::script_new);
    let instance = bar.valid_instance(&cx).unwrap();
    let item = &cx.draw_lists[instance.draw_list_id].draw_items[instance.draw_item_id];
    vars.area = bar;
    vars.draw_shader_id = Some(item.draw_call().unwrap().draw_shader_id);
    let mut opacity = [0.];
    assert!(vars.get_instance_on_area(&cx, live_id!(opacity), &mut opacity));
    assert_eq!(opacity, [1.], "the overflowing panel should show its scrollbar before a scroll");
    view.set_scroll_pos(&mut cx, extent.max());
    assert_eq!(view.scroll_extent().unwrap().pos, extent.max());
    assert_eq!(app.s.sketch_panel(id).rows.len(), 12);
}

#[test]
fn an_arc_radius_uses_its_center_and_point_on_arc_reports_the_document_refusal() {
    let (mut s, id) = rectangle();
    let arc = sketch_tools::parse_path("15,15; 20,10 ~ 25,15; 25,20; 15,20").unwrap();
    s.doc.sketch_add(id, arc).unwrap();
    let before = s.doc.sketch_geometry(id).unwrap();
    press(&mut s, Command::Dimension, &[C(5)]);
    let g = s.doc.sketch_geometry(id).unwrap();
    assert_eq!(before.points, g.points);
    assert_eq!(g.constraints.last().unwrap().1, Constraint::Radius(5, 5.));
    let rev = s.doc.revision();
    // A point and an arc: on the arc's circle, as on a line extended (N-095, review I finding 3).
    let msg = press(&mut s, Command::Coincident, &[P(1), C(5)]);
    assert!(!msg.contains("Point on needs a line or circle"), "{msg}");
    assert!(s.doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_, c)| *c == Constraint::PointOn(1, 5)), "{msg}");
    assert_ne!(rev, s.doc.revision());
}

#[test]
fn finishing_a_sketch_with_only_loose_geometry_preserves_its_points_and_dimensions() {
    let mut s = State::default();
    s.doc=Document::from_json(r#"{"format":"solid-document","version":5,"items":[{"id":1,"name":"Sketch 1",
      "sketch":{"plane":"xy","points":[{"id":1,"at":[0,0]},{"id":2,"at":[10,0]}],
      "curves":[{"id":1,"type":"line","a":1,"b":2}],"constraints":[{"id":1,"type":"length","curve":1,"value":10}],"outlines":[]},
      "position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}]}"#).unwrap();
    s.set_input_rows(vec![1]);
    s.edit_sketch();
    let before = s.doc.to_json();
    assert!(s.finish_sketch().contains("no closed outline"));
    assert_eq!(s.doc.to_json(), before);
}

#[test]
fn widget_drag_actions_show_the_solved_pose_and_fixed_point_feedback_before_release() {
    use solid_viewport::{SketchLook, Snap};
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, id) = rectangle();
    s.edit_sketch();
    press(&mut s, Command::Fix, &[P(1)]);
    s.doc.extrude(id, 10.).unwrap();
    app.s = s;
    app.document_changed(&mut cx);
    let send = |cx: &mut Cx, app: &mut App, action| {
        let view = app.ui.solid_viewport(cx, ids!(viewport));
        let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
        app.handle_actions(cx, &actions);
    };
    let rev = app.s.doc.revision();
    for (index, target) in [(0, [10., 5.]), (2, [72., 48.])] {
        send(&mut cx, &mut app, ViewportAction::SketchDragBegin { index });
        send(
            &mut cx,
            &mut app,
            ViewportAction::SketchDrag {
                point: target,
                snap: Snap::Free,
                reach: 1.,
            },
        );
        assert_eq!(app.s.doc.revision(), rev);
        if index == 0 {
            assert!(app
                .ui
                .label(&cx, ids!(status))
                .text()
                .starts_with("Point 1 is fully constrained"));
        } else {
            let points = app
                .committed_sketches
                .iter()
                .filter(|p| p.look == SketchLook::Active)
                .flat_map(|p| p.points.iter());
            assert!(points.into_iter().any(|p| *p == [72., 48., 0.]));
        }
        send(&mut cx, &mut app, ViewportAction::SketchDragEnd);
    }
    assert!(app.s.doc.undo());
    assert_eq!(point(&app.s.doc.sketch_geometry(id).unwrap(), 3), [60., 40.]);
}

#[test]
fn returning_the_value_field_commits_or_restores_the_document_value_and_reports_freedom() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (mut s, id) = rectangle();
    press(&mut s, Command::Dimension, &[C(1)]);
    app.s = s;
    app.document_changed(&mut cx);
    let enter = |cx: &mut Cx, app: &mut App, text: &str| {
        let field = app.ui.text_input(cx, ids!(param0));
        app.type_into_field(&field, cx, text);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(
                field.widget_uid(),
                TextInputAction::Returned(text.into(), Default::default()),
            )
        });
        app.handle_actions(cx, &actions);
    };
    enter(&mut cx, &mut app, "80");
    assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "80");
    assert!(app.s.sketch_panel(id).rows.last().unwrap().1.contains("80 mm"));
    let saved = app.s.doc.to_json();
    for (bad, reason) in [("-4", "positive"), ("many", "not a number")] {
        enter(&mut cx, &mut app, bad);
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "80");
        let msg = app.ui.label(&cx, ids!(status)).text();
        assert!(
            msg.contains(reason) && msg.ends_with("3 degrees of freedom left. Point 1 can still move"),
            "{msg}"
        );
        assert_eq!(app.s.doc.to_json(), saved);
    }
    let view = app.ui.solid_viewport(&cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| {
        cx.widget_action(view.widget_uid(), ViewportAction::LabelClick { id: 2, additive: true, plane_hit: None })
    });
    app.handle_actions(&mut cx, &actions);
    assert_eq!(app.s.editor.as_ref().unwrap().picked, [K(5), K(2)]);
    assert!(!app.ui.widget(&cx, ids!(param0_row)).visible());
}

/// Tangent with the point clicked first (trim2): the Tangent at that point alone, which holds
/// the point on both curves itself; a point off a curve is refused.
#[test]
fn tangent_with_a_point_first_holds_the_tangency_at_that_point() {
    let (s, id) = rectangle();
    let mut g = s.doc.sketch_geometry(id).unwrap();
    let (a, b) = g.curves.iter().find(|c| c.0 == 1).unwrap().1.ends().unwrap();
    g.curves.push((6, Curve::Arc { center: 3, start: a, end: b, clockwise: false }));
    g.curves.push((7, Curve::Circle { center: b, radius: 5. }));
    let cmd = Command::Tangent;
    // An end of both: the relation alone.
    assert_eq!(cmd.constraints(&g, &[P(a), C(6), C(1)]), Ok(vec![Constraint::TangentAt(6, 1, a)]));
    // A point on the second only by its end, and off the circle: refused.
    assert_eq!(
        cmd.constraints(&g, &[P(a), C(1), C(7)]),
        Err("Tangent at a point needs a point both curves pass through".into())
    );
    // Two lines: not a tangency.
    let other = g.curves.iter().find(|c| c.0 != 1 && c.1.ends().is_some_and(|(p, q)| p == a || q == a)).unwrap().0;
    assert_eq!(cmd.constraints(&g, &[P(a), C(1), C(other)]), Err("Tangent needs a line and a round curve, or two round curves".into()));
}

#[test]
fn pressing_each_relation_button_checks_the_selection_then_commits_the_named_relation() {
    use Constraint::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    for (button, picks, expected) in [
        ("Horizontal", vec![C(1)], Horizontal(1)),
        ("Vertical", vec![C(2)], Vertical(2)),
        ("Parallel", vec![C(1), C(3)], Parallel(1, 3)),
        ("Perpendicular", vec![C(1), C(2)], Perpendicular(1, 2)),
        ("Tangent", vec![C(5), C(1)], Tangent(5, 1)),
        ("Equal", vec![C(1), C(2)], Equal(1, 2)),
        ("Coincident", vec![P(1), P(5)], Coincident(1, 5)),
        ("Fix", vec![P(2)], Fix(2)),
    ] {
        let (mut s, id) = rectangle();
        let release = match expected {
            Horizontal(_) | Parallel(..) => Some(1),
            Vertical(_) | Perpendicular(..) => Some(2),
            _ => None,
        };
        if let Some(release) = release { assert!(s.doc.sketch_unconstrain(id, release)); }
        s.doc
            .sketch_add(
                id,
                Outline::Circle {
                    center: [15., 5.],
                    radius: 5.,
                },
            )
            .unwrap();
        s.edit_sketch();
        app.s = s;
        app.document_changed(&mut cx);
        let view = app
            .ui
            .button(&cx, &[LiveId::from_str(&format!("sketch_{}", button.to_lowercase()))]);
        let click = |cx: &mut Cx, app: &mut App| {
            let actions =
                cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
            app.ui.label(cx, ids!(status)).text()
        };
        let before = app.s.doc.sketch_geometry(id).unwrap();
        let rev = app.s.doc.revision();
        let hint = match button {
            "Horizontal" => "Click a line to make it horizontal, or click two points to put them level.",
            "Vertical" => "Click a line to make it vertical, or click two points to put one above the other.",
            "Parallel" | "Perpendicular" => "Click the first of two lines.",
            "Tangent" => "Click a line or a round curve for the Tangent relation, or first the point where they touch.",
            "Equal" => "Click the first of two lines or two round curves.",
            "Coincident" => "Click a point or a curve for the Coincident relation.",
            // Fix works command first too (N-093).
            "Fix" => "Click a point or a curve to fix it where it is.",
            _ => unreachable!(),
        };
        let first = click(&mut cx, &mut app);
        assert_eq!(first, hint);
        assert!(app.s.editor.as_ref().unwrap().gathering_picks());
        assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
        assert_eq!(app.s.doc.revision(), rev);
        app.s.editor.as_mut().unwrap().picked = picks;
        let status = click(&mut cx, &mut app);
        assert!(status.starts_with(&format!("{button} added.")), "{status}");
        assert_eq!(
            app.s.doc.sketch_geometry(id).unwrap().constraints.last().unwrap().1,
            expected
        );
        assert!(app.s.doc.undo());
        assert_eq!(app.s.doc.sketch_geometry(id).unwrap(), before);
    }
}

#[test]
fn snap_targets_follow_the_preview_and_keep_sketch_point_indices_ahead_of_face_targets() {
    let (mut s, _) = rectangle();
    s.edit_sketch();
    press(&mut s, Command::Fix, &[P(1)]);
    s.editor.as_mut().unwrap().face_snaps.push([97., 100.]);
    s.begin_point_drag(2);
    s.preview_point_drag([72., 48.]);
    let targets = s.editor.as_ref().unwrap().snap_points(&s.doc);
    for (p, q) in targets.iter().zip([[0., 0.], [72., 0.], [72., 48.], [0., 48.]]) {
        assert!(length(sub(*p, q)) < 1e-6, "{targets:?}");
    }
    assert_eq!(targets.last(), Some(&[97., 100.]));
}

#[test]
fn sketch_fillet_uses_size_or_one_fifth_of_the_shorter_side_and_selects_the_radius() {
    for (width, size, want) in [(60., "", 8.), (3., "", 1.), (39., "", 8.), (60., "2.5", 2.5), (60., "2.51234567", 2.512346)] {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        s.doc.sketch_add(id, Outline::Rect { center: [0., 0.], size: [width, 40.] }).unwrap();
        s.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
        s.select_sketch(Some(P(1)), false);
        let before = s.doc.sketch_geometry(id);
        let msg = s.sketch_fillet(size);
        assert_eq!(msg, format!("Corner rounded at {want} mm. Change Value to resize it"));
        assert_eq!(s.sketch_panel(id).fields, [("Value", want.to_string())]);
        assert!(s.doc.undo());
        assert_eq!(s.doc.sketch_geometry(id), before);
    }
}

#[test]
fn sketch_fillet_preserves_the_pick_and_document_on_a_bad_radius_even_at_a_held_corner() {
    let (mut s, id) = rectangle();
    assert!(s.sketch_fillet("").contains("Pick"));
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
    s.select_sketch(Some(C(1)), false);
    assert!(s.sketch_fillet("").contains("corner"));
    s.select_sketch(Some(P(1)), false);
    for (size, fixed) in [("80", false), ("80", true)] {
        if fixed { s.doc.sketch_constrain(id, Constraint::Fix(1)).unwrap(); }
        let expected = s.doc.sketch_fillet(id, 1, size.parse().unwrap()).unwrap_err();
        let rev = s.doc.revision();
        assert_eq!(s.sketch_fillet(size), expected);
        assert_eq!(s.doc.revision(), rev);
        assert_eq!(s.editor.as_ref().unwrap().picked, [P(1)]);
    }
}

#[test]
fn the_sketch_tool_buttons_dispatch_by_their_exact_names_and_a_keeps_the_line_chain() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    app.document_changed(&mut cx);
    for (path, name) in [(ids!(sketch_slot), "Slot"), (ids!(sketch_centreline), "Centreline"),
        (ids!(sketch_line), "Line"), (ids!(sketch_arc), "Arc"), (ids!(sketch_fillet), "Sketch Fillet")] {
        let b = app.ui.button(&cx, path);
        assert_eq!(b.text(), name);
        let actions = cx.capture_actions(|cx| cx.widget_action(b.widget_uid(), ButtonAction::Clicked(Default::default())));
        app.handle_actions(&mut cx, &actions);
        let status = app.ui.label(&cx, ids!(status)).text();
        assert!(status.starts_with(if name == "Sketch Fillet" { "Pick" } else { name }), "{status}");
    }
    let e = app.s.editor.as_mut().unwrap();
    e.drawing.choose(SketchTool::Line);
    e.drawing.click([0., 0.], 1.);
    assert!(app.sketch_key(&mut cx, KeyCode::KeyA, false));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Arc: click the end (three-point arc)");
}

#[test]
fn loose_lines_are_guides_idle_and_editing_and_take_the_pick_colour_when_selected() {
    use solid_viewport::SketchLook::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.inputs().rows()[0];
    app.s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line {
        a: solid_model::SketchPoint::At([0., 0.]), b: solid_model::SketchPoint::At([10., 0.]),
    }).unwrap();
    for (editing, picked, expected) in [(true, false, Construction), (true, true, PickedConstruction), (false, false, Construction)] {
        if picked { app.s.select_sketch(Some(C(1)), false); }
        if !editing { app.s.finish_sketch(); }
        app.document_changed(&mut cx);
        let pieces = &app.committed_sketches;
        assert!(pieces.iter().any(|p| p.look == expected && p.lines.len() == 1));
        assert!(pieces.iter().all(|p| p.fill_indices.is_empty()));
    }
    app.s.edit_sketch();
    app.s.pick_sketch_at([5., 0.], 0.1, false);
    assert_eq!(app.s.delete_sketch_picks(), "Deleted Line 1");
    assert!(app.s.doc.sketch_geometry(id).unwrap().points.is_empty());
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.sketch_geometry(id).unwrap().curves.len(), 1);
}

#[test]
fn a_circle_with_a_fixed_centre_stays_blue_until_its_radius_is_dimensioned() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    s.doc.sketch_add(id, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    s.doc.sketch_constrain(id, Constraint::Fix(1)).unwrap();
    for fixed in [false, true] {
        if fixed { s.doc.sketch_constrain(id, Constraint::Radius(1, 5.)).unwrap(); }
        let sk = features::sketch(&s.doc, id).unwrap();
        let display = display::compose(id, sk, &s.doc.sketch_geometry(id).unwrap(), &s.doc.sketch_state(id).unwrap(),
            &[], solid_viewport::math::IDENTITY, true);
        let look = if fixed { solid_viewport::SketchLook::Defined } else { solid_viewport::SketchLook::Active };
        assert!(display.pieces.iter().any(|p| p.look == look && !p.lines.is_empty()));
    }
}

#[test]
fn an_empty_sketch_has_its_own_state_and_a_shared_corner_displays_its_inside_angle() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    assert_eq!(s.sketch_panel(id).state, "Empty sketch");
    assert_eq!(state_note(&s.doc, id), "Empty sketch");
    s.doc.sketch_add(id, sketch_tools::parse_path("0,0; 10,0; 5,5").unwrap()).unwrap();
    press(&mut s, Command::Dimension, &[C(1), C(2)]);
    assert_eq!(s.sketch_panel(id).picked, "Angle 1 = 45°");
    let sk = features::sketch(&s.doc, id).unwrap();
    let display = display::compose(id, sk, &s.doc.sketch_geometry(id).unwrap(), &s.doc.sketch_state(id).unwrap(),
        &[], solid_viewport::math::IDENTITY, true);
    assert_eq!(display.labels[0].text, "45°");
}

#[test]
fn picking_a_centreline_can_dimension_it_and_delete_it_together_with_a_second_line() {
    use solid_model::{LooseCurve, SketchPoint::At};
    let (mut s, id) = rectangle();
    s.edit_sketch();
    let initial = s.doc.profile_of(id);
    let mut lines = vec![];
    for x in [75., 92.] {
        lines.push(s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([x, 2.]), b: At([x, 12.]) }).unwrap());
    }
    assert_eq!(s.pick_sketch_at([75., 7.], 0.1, false), "Selected centreline. Press Delete to remove it");
    assert!(s.constrain_picked(Command::Dimension).starts_with("Dimension added"));
    let [K(k)] = s.editor.as_ref().unwrap().picked[..] else { panic!("missing dimension") };
    apply_field(&mut s.doc, id, Field::Dimension(k), "14");
    assert_eq!(s.doc.sketch_constraint_name(id, k).unwrap(), "Length 1 = 14 mm");
    s.select_sketch(Some(C(lines[0])), false);
    s.select_sketch(Some(C(lines[1])), true);
    let before = s.doc.sketch_geometry(id);
    s.delete_sketch_picks();
    assert_eq!(s.doc.sketch_geometry(id).unwrap().curves.len(), 4);
    assert!(s.doc.sketch_constraint_name(id, k).is_none());
    assert_eq!(s.doc.profile_of(id), initial);
    assert!(s.doc.undo());
    assert_eq!(s.doc.sketch_geometry(id), before);
}

#[test]
fn the_arc_button_and_shortcut_can_switch_tools_during_a_sketch_point_press() {
    for shortcut in [false, true] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let (s, _) = rectangle();
        app.s = s;
        app.s.edit_sketch();
        app.s.begin_point_drag(0);
        assert!(!app.s.accepts_commands());
        let changed = if shortcut {
            app.sketch_key(&mut cx, KeyCode::KeyA, false)
        } else {
            app.command(&mut cx, crate::Command::Sketch(SketchCommand::Arc))
        };
        assert!(changed);
        assert_eq!(app.s.editor.as_ref().unwrap().drawing.status(), "Arc: click the start (three-point arc)");
    }
}

#[test]
fn deleting_the_height_row_then_dragging_point_three_updates_the_plate() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add_sketch(Plane::Xz);
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [40., 20.], size: [80., 40.] }).unwrap();
    app.s.doc.try_sketch_add(id, Outline::Circle { center: [15., 15.], radius: 5. }).unwrap();
    app.s.doc.sketch_constrain(id, Constraint::Length(1, 80.)).unwrap();
    let height = app.s.doc.sketch_constrain(id, Constraint::Length(2, 40.)).unwrap();
    for c in [Constraint::Fix(1), Constraint::Radius(5, 5.),
        Constraint::DistanceToLine(5, 4, 15.), Constraint::DistanceToLine(5, 1, 15.)] {
        app.s.doc.sketch_constrain(id, c).unwrap();
    }
    let body = app.s.doc.extrude(id, 10.).unwrap();
    app.s.accept_body(body, MeshEngine::new().build(&app.s.doc.solid_of(body).unwrap()));
    app.s.set_input_rows(vec![id]);
    app.s.edit_sketch();
    app.document_changed(&mut cx);

    let row = app.ui.widget(&cx, ids!(constraint_rows)).child(LiveId(height.into()));
    assert_eq!(row.text(), "Length 2 = 40 mm");
    let actions = cx.capture_actions(|cx| cx.widget_action(row.widget_uid(), ButtonAction::Clicked(Default::default())));
    app.handle_actions(&mut cx, &actions);
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::Delete, modifiers: Default::default(), is_repeat: false, time: 0.,
    }));
    let status = app.ui.label(&cx, ids!(status));
    assert_eq!(status.text(), "Removed Length 2. Sketch 1 has 1 degree of freedom left. Point 3 can still move");

    // Lay out the viewport to hit-test real mouse events without a native window.
    let view = app.ui.widget(&cx, ids!(viewport));
    let size = dvec2(838., 738.);
    let pass = DrawPass::new(&mut cx);
    pass.set_size(&mut cx, size);
    let mut list = DrawList2d::new(&mut cx);
    {
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(&mut cx, &event);
        let mut canvas = Cx2d::new(&mut draw);
        canvas.begin_pass(&pass, None);
        list.begin_always(&mut canvas);
        canvas.begin_root_turtle(size, Layout::flow_down());
        view.draw_walk_all(&mut canvas, &mut Scope::empty(), Walk::fixed(size.x, size.y));
        canvas.end_pass_sized_turtle();
        list.end(&mut canvas);
        canvas.end_pass(&pass);
    }
    // Same projection and pointer positions as demos/v0.5.sh step 8.
    let at = |y| size * 0.5 + dvec2(40., 20. - y) * (size.y * 0.00962);
    let window_id = WindowId(0, 0);
    let button = MouseButton::PRIMARY;
    let modifiers = KeyModifiers::default();
    let moved = |y| Event::MouseMove(MouseMoveEvent { abs: at(y), window_id, modifiers, time: y,
        lock_delta: Default::default(), handled: Default::default() });
    let send = |cx: &mut Cx, app: &mut App, e| {
        let actions = cx.capture_actions(|cx| view.handle_event(cx, &e, &mut Scope::empty()));
        app.handle_actions(cx, &actions);
    };
    send(&mut cx, &mut app, moved(40.));
    use makepad_widgets::makepad_platform::studio::{RemoteMouseDown, StudioToApp};
    cx.dispatch_studio_msg(StudioToApp::MouseDown(RemoteMouseDown {
        x: at(40.).x, y: at(40.).y, time: 40., button_raw_bits: button.bits(), ..Default::default()
    }), window_id, DVec2::default());
    send(&mut cx, &mut app, Event::MouseDown(MouseDownEvent { abs: at(40.), button, window_id, modifiers,
        time: 40., handled: Default::default() }));
    for y in [41., 43., 46., 49., 50.] { send(&mut cx, &mut app, moved(y)); }
    let expected = "Point 3 at (80, 50). Sketch 1 has 1 degree of freedom left. Point 3 can still move";
    assert_eq!(status.text(), expected);
    assert_eq!(point(&app.s.doc.sketch_geometry(id).unwrap(), 3), [80., 40.]);
    send(&mut cx, &mut app, Event::MouseUp(MouseUpEvent { abs: at(50.), button, window_id, modifiers, time: 51. }));
    assert_eq!(status.text(), expected);
    assert_eq!(point(&app.s.doc.sketch_geometry(id).unwrap(), 3), [80., 50.]);
}

#[test]
fn an_axis_centreline_has_its_own_construction_style_and_is_pickable() {
    let s = &mut State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line {
        a: solid_model::SketchPoint::At([0., 0.]), b: solid_model::SketchPoint::At([10., 0.]),
    }).unwrap();
    let sk = features::sketch(&s.doc, id).unwrap();
    let display = display::compose(id, sk, &s.doc.sketch_geometry(id).unwrap(),
        &s.doc.sketch_state(id).unwrap(), &[], solid_viewport::math::IDENTITY, true);
    let piece = display.pieces.iter().find(|p| !p.lines.is_empty()).unwrap();
    assert_ne!(piece.look, solid_viewport::SketchLook::Guide);
    s.pick_sketch_at([5., 0.], 0.1, false);
    let picked = &s.editor.as_ref().unwrap().picked;
    assert_eq!(picked, &[C(1)]);
    let display = display::compose(id, features::sketch(&s.doc, id).unwrap(), &s.doc.sketch_geometry(id).unwrap(),
        &s.doc.sketch_state(id).unwrap(), picked, solid_viewport::math::IDENTITY, true);
    assert_ne!(display.pieces.iter().find(|p| !p.lines.is_empty()).unwrap().look, solid_viewport::SketchLook::Preview);
}

#[test]
fn marks_start_checked_and_can_be_hidden_without_removing_panel_relations() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.inputs().rows()[0];
    app.s.doc.try_sketch_add(id, Outline::Rect { center: [0.; 2], size: [8., 4.] }).unwrap();
    app.document_changed(&mut cx);
    let marks = app.ui.check_box(&cx, ids!(sketch_marks));
    assert_eq!(marks.text(), "Marks");
    assert!(marks.active(&cx));
    let actions = cx.capture_actions(|cx| cx.widget_action(marks.widget_uid(), CheckBoxAction::Change(false)));
    app.handle_actions(&mut cx, &actions);
    assert!(!marks.active(&cx));
    assert_eq!(app.s.sketch_panel(id).rows.len(), 4);
    let dim = app.s.doc.sketch_constrain(id, Constraint::Length(1, 8.)).unwrap();
    let sk = features::sketch(&app.s.doc, id).unwrap();
    for (show, count) in [(app.s.show_marks, 1), (true, 5)] {
        let display = display::compose(id, sk, &app.s.doc.sketch_geometry(id).unwrap(),
            &app.s.doc.sketch_state(id).unwrap(), &[K(1)], solid_viewport::math::IDENTITY, show);
        assert_eq!(display.labels.len(), count);
        assert!(display.labels.iter().any(|l| l.id == u64::from(dim)));
        assert_eq!(display.relation_rows.is_empty(), !show);
    }
}

#[test]
fn crossing_or_touching_outlines_explain_the_extrude_refusal_in_properties_and_on_finish() {
    for (x, warning) in [
        (4., "Two outlines overlap: Extrude will refuse this sketch"),
        (8., "Two outlines share a side: Extrude will refuse this sketch"),
    ] {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        for center in [[0.; 2], [x, 1.]] {
            s.doc.sketch_add(id, Outline::Rect { center, size: [8., 4.] }).unwrap();
        }
        assert_eq!(s.measure(s.doc.item(id).unwrap()), warning);
        // The sketch's state line says it too, after any edit (relations can make outlines touch).
        assert!(state_note(&s.doc, id).ends_with(warning));
        assert!(s.finish_sketch().contains(warning));
    }
}

#[test]
fn removing_sketch_picks_names_the_dimension_outline_or_relations() {
    let (mut s, id) = rectangle();
    let dim = s.doc.sketch_constrain(id, Constraint::Length(1, 60.)).unwrap();
    s.editor.as_mut().unwrap().picked = vec![K(dim)];
    assert!(s.delete_sketch_picks().starts_with("Removed Length 1."));
    s.editor.as_mut().unwrap().picked = vec![K(1), K(2)];
    assert!(s.delete_sketch_picks().starts_with("Removed 2 relations."));
    s.editor.as_mut().unwrap().picked = vec![C(3)];
    assert_eq!(s.delete_sketch_picks(), "Deleted Line 3 and 1 relation. The outline is open at 2 points");
}

#[test]
fn dragging_a_tangent_circle_through_a_fixed_line_names_the_circle_that_would_collapse() {
    let (mut s, id) = rectangle();
    for p in [1, 2] { s.doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
    s.doc.sketch_add(id, Outline::Circle { center: [30., 5.], radius: 5. }).unwrap();
    s.doc.sketch_constrain(id, Constraint::Tangent(1, 5)).unwrap();
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Pick);
    s.begin_point_drag(4);
    let message = s.preview_point_drag([30., -8.]).unwrap();
    assert!(message.starts_with("That would shrink Circle 1 to nothing"), "{message}");
    assert!(s.end_point_drag().unwrap().starts_with("That would shrink Circle 1 to nothing"));
}

#[test]
fn opening_a_loft_section_deletes_the_selected_relation_in_the_same_step() {
    let (mut s, id) = rectangle();
    let other = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(other, Outline::Circle { center: [0.; 2], radius: 3. }).unwrap();
    s.doc.set_position(other, [0., 0., 10.]);
    s.doc.loft(&[id, other]).unwrap();
    let before = s.doc.to_json();
    s.editor.as_mut().unwrap().picked = vec![C(3), K(1)];
    let message = s.delete_sketch_picks();
    assert!(message.contains("Deleted Line 3") && message.contains("open at 2 points"));
    assert!(s.editor.as_ref().unwrap().picked.is_empty());
    let reopened = Document::from_json(&s.doc.to_json()).unwrap();
    let error = solid_engine::Engine::build(&mut solid_engine::MeshEngine::new(), &reopened.solid_of(reopened.roots()[0].id).unwrap()).unwrap_err();
    assert!(error.message.contains("Sketch 1 has no closed outline"));
    assert!(s.doc.undo());
    assert_eq!(s.doc.to_json(), before);
}

#[test]
fn a_retraced_outline_in_an_older_file_also_explains_why_extrude_will_refuse_it() {
    let mut s = State::default();
    s.doc = Document::from_json(r#"{"format":"solid-document","version":3,"items":[
        {"id":1,"name":"Sketch 1","position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true,
        "sketch":{"plane":"xy","outlines":[{"id":1,"type":"path","start":[0,0],"segments":[
        {"type":"line","to":[10,0]},{"type":"line","to":[6,0]},
        {"type":"line","to":[6,8]},{"type":"line","to":[0,8]}]}]}}]}"#).unwrap();
    s.set_input_rows(vec![1]);
    s.edit_sketch();
    let warning = "Two sides of the outline overlap: Extrude will refuse this sketch";
    assert_eq!(s.measure(s.doc.item(1).unwrap()), warning);
    assert!(s.finish_sketch().contains(warning));
}

#[test]
fn a_refused_dimension_keeps_the_point_its_fields_and_the_size_entry() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (s, id) = rectangle();
    app.s = s;
    app.s.edit_sketch();
    app.s.select_sketch(Some(P(1)), false);
    app.document_changed(&mut cx);
    app.ui.text_input(&cx, ids!(sketch_size)).set_text(&mut cx, "60");
    app.command(&mut cx, crate::Command::Sketch(SketchCommand::Constrain(Command::Dimension)));
    assert_eq!(app.s.inputs().rows(), [id]);
    assert_eq!(app.s.editor.as_ref().unwrap().picked, [P(1)]);
    assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "U");
    assert_eq!(app.ui.text_input(&cx, ids!(sketch_size)).text(), "60");
}

#[test]
fn a_refused_extrude_cut_keeps_both_picks_and_the_document() {
    let (mut s, id) = rectangle();
    s.finish_sketch();
    let body = s.doc.add(ShapeKind::Box);
    s.set_input_rows(vec![body, id]);
    let revision = s.doc.revision();
    s.pending_extrusion = Some(crate::features::PendingExtrusion {
        revision, pick_intent: s.pick_intent, mode: CombineMode::Cut, feature: crate::features::Feature::Cut,
        rollback: None, omitted: Default::default(),
    });
    let result = Err(solid_engine::BuildError::new("Invalid cut"));
    let message = s.finish_extrusion(crate::features::ExtrusionReply { revision, result }).unwrap();
    assert!(message.contains("Invalid cut"));
    assert_eq!(s.inputs().rows(), [body, id]);
    assert_eq!(s.doc.revision(), revision);
}

#[test]
fn the_origin_wins_over_a_crossing_line_and_can_be_its_midpoint() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    let line = s.doc.sketch_add_path(id, [-12., 0.], &[solid_engine::Segment::Line { to: [12., 0.] }], &[]).unwrap()[0];
    let horizontal = s.doc.sketch_constrain(id, Constraint::Horizontal(line)).unwrap();
    assert_eq!(s.pick_sketch_at([0., 0.], 0.1, false), "Selected Origin");
    assert_eq!(s.pick_sketch_label(horizontal, Some(([0., 0.], 0.1)), false).unwrap(), "Selected Origin");
    assert_eq!(s.pick_sketch_at([12., 0.], 0.1, false), "Selected Point 2");
    assert!(s.pick_sketch_at([6., 0.], 0.1, false).starts_with("Selected Line"));
    s.pick_sketch_at([0., 0.], 0.1, true);
    let status = s.constrain_picked(Command::Midpoint);
    assert!(status.contains("Midpoint"), "{status}");
    let sketch = features::sketch(&s.doc, id).unwrap();
    assert!(sketch.constraints.iter().any(|(_, c)| matches!(*c, Constraint::Midpoint(p, c) if sketch.is_datum_point(p) && c == line)));
}

#[test]
fn two_point_alignment_can_use_the_fixed_sketch_origin() {
    for (command, expected) in [(Command::Horizontal, [18., 0.]), (Command::Vertical, [0., 7.])] {
        let mut state = State::default();
        state.new_sketch(Plane::Xy);
        let sketch = state.inputs().rows()[0];
        let point = state.doc.sketch_add_point(sketch, [18., 7.], &[]).unwrap();
        state.select_sketch(Some(Pick::Point(point)), false);
        state.select_sketch(Some(Pick::Datum(SketchDatum::Origin)), true);
        assert!(state.constrain_picked(command).contains("added"));
        let geometry = state.doc.sketch_geometry(sketch).unwrap();
        let actual = lookup(&geometry.points, point).unwrap();
        assert!((actual[0] - expected[0]).hypot(actual[1] - expected[1]) < 1e-6);
        assert_eq!(state.doc.sketch_state(sketch).unwrap().freedom, 1);
    }
}

#[test]
fn geometry_wins_over_a_label_and_the_label_can_be_selected_directly() {
    let (mut s, _) = rectangle();
    press(&mut s, Command::Dimension, &[C(1)]);
    for (label, point, want) in [(1, [0., 0.], P(1)), (1, [30., 0.], C(1)),
        (1, [30., 2.], K(1)), (5, [0., 0.], P(1)), (5, [30., 0.], C(1)),
        (5, [30., 2.], K(5))] {
        s.pick_sketch_label(label, Some((point, 1.)), false).unwrap();
        assert_eq!(s.editor.as_ref().unwrap().picked, [want]);
    }
    s.pick_sketch_label(5, None, false).unwrap();
    assert_eq!(s.editor.as_ref().unwrap().picked, [K(5)]);
}

#[test]
fn the_next_fillet_uses_the_last_edited_radius_until_size_overrides_it_or_the_session_ends() {
    let (mut s, id) = rectangle();
    s.edit_sketch();
    for (corner, size, want) in [(1, "", 8.), (2, "", 3.5), (3, "5", 5.)] {
        s.select_sketch(Some(P(corner)), false);
        let msg = s.sketch_fillet(size);
        assert_eq!(s.sketch_panel(id).fields, [("Value", show_number(want))], "{msg}");
        if corner == 1 {
            let [K(k)] = s.editor.as_ref().unwrap().picked[..] else { panic!() };
            s.doc.sketch_set_dimension(id, k, 3.5).unwrap();
        }
    }
    s.finish_sketch();
    s.edit_sketch();
    s.select_sketch(Some(P(4)), false);
    assert_eq!(s.sketch_fillet(""), "Corner rounded at 7 mm. Change Value to resize it");
}

#[test]
fn a_boss_selects_its_depth_and_a_cut_names_the_extrusion_while_keeping_its_measurement() {
    for (feature, name) in [(Feature::Extrude, "Union 1"), (Feature::Cut, "Cut 1")] {
        let (mut s, sketch) = rectangle();
        s.finish_sketch();
        let body = s.doc.add(ShapeKind::Box);
        s.set_input_rows(vec![body, sketch]);
        let status = s.build_extrusion_for_test(feature);
        let selected = s.doc.item(s.inputs().rows()[0]).unwrap();
        if feature == Feature::Cut {
            assert_eq!(status, format!("{name} is Blind at 10 mm. Change End or Depth on the right"));
            assert_eq!(selected.name, name);
        } else {
            assert_eq!(status, format!("{name} made from Extrude 1. Change Depth on the right"));
            assert_eq!(selected.name, "Extrude 1");
            assert_eq!(s.doc.item(s.doc.parent_of(selected.id).unwrap()).unwrap().name, name);
            assert_eq!(sketch_ui::params(selected, None)[0], ("Depth", "10".into()));
        }
    }
}

#[test]
fn only_the_current_sketch_tool_is_highlighted_while_editing() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.set_tool(&mut cx, Tool::Move);
    app.command(&mut cx, crate::Command::Sketch(SketchCommand::New(Plane::Xy)));
    let tools = [(SketchTool::Line, ids!(sketch_line)), (SketchTool::Rectangle, ids!(sketch_rectangle)),
        (SketchTool::Circle, ids!(sketch_circle)), (SketchTool::Centreline, ids!(sketch_centreline)),
        (SketchTool::Slot, ids!(sketch_slot)), (SketchTool::Path, ids!(sketch_path)), (SketchTool::Pick, ids!(sketch_pick))];
    for (tool, _) in tools {
        app.command(&mut cx, crate::Command::Sketch(SketchCommand::Tool(tool)));
        assert!(!app.ui.button(&cx, ids!(tool_move)).open());
        for (other, path) in tools { assert_eq!(app.ui.button(&cx, path).open(), tool == other); }
    }
    app.command(&mut cx, crate::Command::Sketch(SketchCommand::Arc));
    assert!(app.ui.button(&cx, ids!(sketch_arc)).open());
    assert!(!app.ui.button(&cx, ids!(sketch_line)).open());
    app.command(&mut cx, crate::Command::Sketch(SketchCommand::Finish));
    assert!(app.ui.button(&cx, ids!(tool_move)).open());
}

#[test]
fn a_point_to_line_dimension_names_the_point_and_actual_line_in_the_panel() {
    let (mut s, id) = rectangle();
    s.doc.sketch_add(id, Outline::Circle { center: [15., 15.], radius: 4. }).unwrap();
    for (line, name) in [(4, "Line 4"), (1, "Line 1")] {
        press(&mut s, Command::Dimension, &[P(5), C(line)]);
        assert_eq!(s.sketch_panel(id).picked, format!("Distance Point 5 to {name} = 15 mm"));
    }
}

#[test]
fn the_section_commands_explain_shift_click_and_an_implied_relation_says_so() {
    let (mut s, _) = rectangle();
    s.finish_sketch();
    let sketch = s.inputs().rows()[0];
    for id in [sketch, s.doc.add(ShapeKind::Box)] {
        s.set_input_rows(vec![id]);
        assert_eq!(s.start_sections(crate::sections::Sections::Loft), "Loft needs two or more sketches: Shift-click them in the list");
        assert_eq!(s.start_sections(crate::sections::Sections::Sweep), "Sweep needs a profile sketch and a path sketch: Shift-click them in the list");
    }
    s.set_input_rows(vec![sketch]);
    s.edit_sketch();
    let before = s.doc.to_json();
    let note = press(&mut s, Command::Parallel, &[C(1), C(3)]);
    assert!(note.starts_with("The relation is redundant") && note.contains("4 degrees of freedom left"), "{note}");
    assert_eq!(s.doc.to_json(), before);
}

#[test]
fn extrude_and_body_tools_explain_the_required_selection_in_plain_words() {
    let mut s = State::default();
    assert_eq!(s.make_feature(Feature::Extrude), "Select an unused sketch with a closed outline");
    assert_eq!(s.make_feature(Feature::Cut), "For Extrude Cut, select an unused sketch with a closed outline and a part of its own");
    assert_eq!(s.start_pattern(crate::patterns::PatternTool::Linear), "For Linear Pattern, select a part of its own");
}

#[test]
fn a_label_removed_before_its_click_arrives_preserves_the_current_sketch_pick() {
    let (mut s, _) = rectangle();
    s.select_sketch(Some(P(2)), false);
    assert!(s.pick_sketch_label(999, Some(([10., 12.], 0.1)), false).is_err());
    assert_eq!(s.editor.as_ref().unwrap().picked, [P(2)]);
}

#[test]
fn fixing_several_points_skips_the_fixed_origin_and_undo_restores_the_free_corner() {
    let (mut state, id) = rectangle();
    state.doc.sketch_constrain(id, Constraint::Fix(1)).unwrap();
    let before = state.doc.sketch_geometry(id).unwrap().constraints;
    let freedom = state.doc.sketch_state(id).unwrap().freedom;
    press(&mut state, Command::Fix, &[P(1), P(2)]);
    let fixed_points = |doc: &Document| {
        doc.sketch_geometry(id).unwrap().constraints.into_iter().filter_map(|(_, c)| {
            if let Constraint::Fix(p) = c { Some(p) } else { None }
        }).collect::<Vec<_>>()
    };
    assert_eq!(fixed_points(&state.doc), [1, 2]);
    assert_eq!(fixed_points(&Document::from_json(&state.doc.to_json()).unwrap()), [1, 2]);
    let revision = state.doc.revision();
    assert!(press(&mut state, Command::Fix, &[P(1), P(2)]).contains("already fixed"));
    assert_eq!(state.doc.revision(), revision);
    assert!(state.doc.undo());
    assert_eq!(state.doc.sketch_geometry(id).unwrap().constraints, before);
    assert_eq!(state.doc.sketch_state(id).unwrap().freedom, freedom);
}

#[test]
fn four_picked_corners_share_one_driving_radius_and_refusal_keeps_the_picks() {
    let (mut s, id) = rectangle();
    s.edit_sketch();
    let picks = vec![P(1), P(2), P(3), P(4)];
    s.editor.as_mut().unwrap().picked = picks.clone();
    let before = s.doc.items().to_vec();
    let msg = s.sketch_fillet("25");
    assert!(msg.contains("Corner 3") || msg.contains("Corner 4"), "{msg}");
    assert_eq!(s.editor.as_ref().unwrap().picked, picks);
    assert_eq!(s.doc.items(), before);
    assert_eq!(s.sketch_fillet("5"), "4 corners rounded at 5 mm. Change Value to resize them");
    let [K(k)] = s.editor.as_ref().unwrap().picked[..] else { panic!("expected the radius") };
    let g = s.doc.sketch_geometry(id).unwrap();
    assert_eq!(g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Equal(..))).count(), 3);
    assert_eq!(g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Radius(..))).count(), 1);
    s.doc.sketch_set_dimension(id, k, 8.).unwrap();
    let g = s.doc.sketch_geometry(id).unwrap();
    for (_, curve) in &g.curves {
        if let Curve::Arc { center, start, .. } = *curve {
            assert!((length(sub(point(&g, start), point(&g, center))) - 8.).abs() < 1e-6);
        }
    }
    for (axis, extent) in [(0, 60.), (1, 40.)] {
        let min = g.points.iter().map(|(_, p)| p[axis]).fold(f64::INFINITY, f64::min);
        let max = g.points.iter().map(|(_, p)| p[axis]).fold(f64::NEG_INFINITY, f64::max);
        assert!(min.abs() < 1e-6 && (max - extent).abs() < 1e-6, "{min}..{max}");
    }
    assert!(s.doc.undo());
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), before);
}

#[test]
fn sketch_fillet_with_no_picks_switches_to_picking_corners() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    assert!(s.sketch_fillet("").contains("Pick corners"));
    assert_eq!(s.editor.unwrap().drawing.tool, SketchTool::Pick);
}

#[test]
fn escape_cancels_the_gesture_then_clears_picks_then_returns_to_pick_and_keeps_editing() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (s, sketch) = rectangle();
    app.s = s;
    let e = app.s.editor.as_mut().unwrap();
    e.drawing.click([10., 10.], 1.);
    e.picked.push(P(1));
    for (selected, tool) in [(true, SketchTool::Line), (false, SketchTool::Line),
                              (false, SketchTool::Pick), (false, SketchTool::Pick)] {
        assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
        let e = app.s.editor.as_ref().expect("Escape must keep editing");
        assert_eq!(e.id, sketch);
        assert!(!e.drawing.in_progress());
        assert_eq!(!e.picked.is_empty(), selected);
        assert_eq!(e.drawing.tool, tool);
    }
}

#[test]
fn an_overall_plate_dimension_and_a_shared_radius_work_in_either_order() {
    for first in [true, false] {
        for corners in [vec![1], vec![1, 2, 3, 4]] {
            let mut s = State::default();
            s.new_sketch(Plane::Xy);
            let id = s.inputs().rows()[0];
            s.doc.sketch_add(id, Outline::Rect { center: [0., 0.], size: [90., 60.] }).unwrap();
            let original = s.doc.sketch_geometry(id).unwrap().points;
            s.doc.sketch_constrain(id, Constraint::Fix(1)).unwrap();
            let dimension = |s: &mut State| {
                for (side, width) in [(1, 90.), (2, 60.)] {
                    let msg = press(s, Command::Dimension, &[C(side)]);
                    assert!(s.doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_, c)| *c == Constraint::Length(side, width)), "{msg}");
                }
            };
            if first { dimension(&mut s); }
            let arc = s.doc.sketch_fillet_corners(id, &corners, 12.).unwrap();
            if !first { dimension(&mut s); }
            let (driver, _) = s.doc.sketch_geometry(id).unwrap().constraints.into_iter().find(|(_, c)| *c == Constraint::Radius(arc, 12.)).unwrap();
            s.doc = Document::from_json(&s.doc.to_json()).unwrap();
            for r in [6., 10., 11.9, 12.5, 15.] {
                s.doc.sketch_set_dimension(id, driver, r).unwrap();
                let g = s.doc.sketch_geometry(id).unwrap();
                for &(k, xy) in &original { assert!(length(sub(point(&g,k), xy)) < 1e-5); }
                for (_, curve) in &g.curves {
                    if matches!(curve, Curve::Arc { .. }) { assert!((radius(&g, *curve).unwrap()-r).abs() < 1e-5); }
                }
            }
        }
    }
}

#[test]
fn two_retained_corners_dimension_the_width_after_rounding() {
    let (mut s, id) = rectangle();
    let arc = s.doc.sketch_fillet_corners(id, &[1, 2, 3, 4], 4.).unwrap();
    let radius_id = s.doc.sketch_geometry(id).unwrap().constraints.into_iter().find(|(_, c)| *c == Constraint::Radius(arc, 4.)).unwrap().0;
    let msg = press(&mut s, Command::Dimension, &[P(1), P(2)]);
    let [K(width)] = s.editor.as_ref().unwrap().picked[..] else { panic!("{msg}") };
    s.doc.sketch_set_dimension(id, width, 90.).unwrap();
    s.doc.sketch_set_dimension(id, radius_id, 10.).unwrap();
    let g = s.doc.sketch_geometry(id).unwrap();
    assert!((length(sub(point(&g, 1), point(&g, 2))) - 90.).abs() < 1e-6);
}

#[test]
fn a_fillet_radius_label_leaves_its_construction_corner_free_to_pick() {
    let (mut s, id) = rectangle();
    s.doc.sketch_fillet(id, 1, 8.).unwrap();
    let sk = features::sketch(&s.doc, id).unwrap();
    let g = s.doc.sketch_geometry(id).unwrap();
    let scene = display::compose(id, sk, &g, &s.doc.sketch_state(id).unwrap(), &[], solid_viewport::math::IDENTITY, true);
    let radius = scene.labels.iter().find(|l| l.text == "R8").unwrap();
    assert!(radius.clear_of.is_some_and(|ends| ends.contains(&[0.; 3])));
}

#[test]
fn a_row_direction_can_be_picked_where_a_ring_guide_doubles_back_over_it() {
    let mut g = SketchGeometry::default();
    g.points = vec![(1, [0., 0.]), (2, [30., 40.]), (3, [15., 20.]), (4, [-15., -20.])];
    g.curves = vec![(1, Curve::Line { a: 1, b: 2 }), (2, Curve::Line { a: 3, b: 4 })];
    let project = |p: P2| Some(p.map(|x| (x * 3.293_837 + 235.18) as f32 as f64));
    for (at, expected) in [([6.02, 8.], C(1)), ([-6.02, -8.], C(2))] {
        assert_eq!(hit(&g, at, 0.2), Some(expected));
        assert_eq!(hit_projected(&g, project(at).unwrap(), project), Some(expected));
    }
    g.points[2].1[0] += 0.5;
    g.points[3].1[0] += 0.5;
    assert_eq!(hit(&g, [6.5, 8.], 1.), Some(C(2)));
    assert_eq!(hit_projected(&g, project([6.5, 8.]).unwrap(), project), Some(C(2)));
}

#[test]
fn picking_an_oblique_circle_uses_eight_layout_points_for_the_curve_and_three_for_its_centre() {
    let mut g = SketchGeometry::default();
    g.points.push((1, [0., 0.]));
    g.curves.push((1, Curve::Circle { center: 1, radius: 100. }));
    let project = |p: P2| Some([p[0], 0.1 * p[1]]);
    for (at, want) in [([40., 30.], None), ([2., 2.], Some(P(1))), ([2., 7.], Some(C(1))),
        ([40., 0.], None), ([40., 10.], Some(C(1))), ([108.1, 0.], None)] {
        assert_eq!(hit_projected(&g, at, project), want, "{at:?}");
    }
}

#[test]
fn the_bare_extrude_keeps_its_mesh_while_the_profile_is_open_and_undo_rebuilds_it() {
    use solid_engine::{Engine, MeshEngine};
    let (mut state, sketch) = rectangle();
    let root = state.doc.extrude(sketch, 10.).unwrap();
    let mut engine = MeshEngine::new();
    let build = |state: &mut State, engine: &mut MeshEngine| {
        let recipe = state.next_job().unwrap().bodies.pop().unwrap().1;
        state.accept_body(root, engine.build(&recipe))
    };
    build(&mut state, &mut engine);
    let mesh = state.bodies[&root].mesh.clone();
    state.doc.sketch_remove_curve(sketch, 1).unwrap();
    build(&mut state, &mut engine);
    assert!(!state.bodies[&root].current);
    assert!(std::sync::Arc::ptr_eq(&state.bodies[&root].mesh, &mesh));
    let reason = state.failure_text(root).unwrap();
    assert!(reason.contains("Sketch 1 has no closed outline"));
    // While the sketch is open its part is not said; finished, it is (status1).
    assert!(state.health(&state.marked_rows(), Default::default()).is_empty());
    state.finish_sketch();
    assert!(!state.health(&state.marked_rows(), Default::default()).is_empty());
    state.doc.undo();
    build(&mut state, &mut engine);
    assert!(state.bodies[&root].current);
    assert_eq!(state.bodies[&root].mesh.volume, mesh.volume);
}

#[test]
fn a_dimension_value_uses_angle_or_length_units_based_on_the_dimension() {
    use solid_model::{LooseCurve, SketchPoint};
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let at = SketchPoint::At;
    let a = doc.sketch_add_curve(id, LooseCurve::Line { a: at([0., 0.]), b: at([25., 0.]) }).unwrap();
    let b = doc.sketch_add_curve(id, LooseCurve::Line { a: at([0., 0.]), b: at([0., 25.]) }).unwrap();
    let length = doc.sketch_constrain(id, Constraint::Length(a, 25.)).unwrap();
    let angle = doc.sketch_constrain(id, Constraint::Angle(a, b, 90.)).unwrap();
    apply_field(&mut doc, id, Field::Dimension(length), "1in + 2mm");
    apply_field(&mut doc, id, Field::Dimension(angle), "1.5708rad");
    let g = doc.sketch_geometry(id).unwrap();
    assert_eq!(lookup(&g.constraints, length), Some(Constraint::Length(a, 27.4)));
    assert_eq!(lookup(&g.constraints, angle), Some(Constraint::Angle(a, b, 1.5708_f64.to_degrees())));
    let revision = doc.revision();
    let error = apply_field(&mut doc, id, Field::Dimension(length), "2rad");
    assert!(error.contains("2rad is an angle, not a length"));
    assert_eq!(doc.revision(), revision);
}

#[test]
fn dimension_with_an_empty_selection_stops_the_drawing_tool() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (s, _) = rectangle();
    app.s = s;
    app.s.editor.as_mut().unwrap().drawing.choose(SketchTool::Circle);
    app.sketch_command(&mut cx, SketchCommand::Constrain(Command::Dimension));
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Dimension: click"));
    assert!(!app.s.editor.as_ref().unwrap().drawing.in_progress());
}

#[test]
fn the_dimension_tool_pairs_points_and_parallel_lines_and_stays_active() {
    let (mut s, _) = rectangle();
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Dimension);
    let prior = s.doc.revision();
    assert!(s.dimension_click(Some(C(1)), None, None, false).contains("empty space for length"));
    assert_eq!(s.doc.revision(), prior);
    assert!(s.dimension_click(None, None, None, false).starts_with("Dimension added"));
    assert_eq!(s.editor.as_ref().unwrap().drawing.tool, SketchTool::Dimension);

    let (mut s, id) = rectangle();
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Dimension);
    assert!(s.dimension_click(Some(C(1)), None, None, false).contains("another line"));
    assert!(s.dimension_click(Some(C(3)), None, None, false).starts_with("Dimension added"));
    assert!(s.doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_, c)|
        matches!(c, Constraint::DistanceToLine(_, 3, v) if (*v - 40.).abs() < 1e-7)));
    assert!(s.dimension_click(Some(P(1)), None, None, false).contains("another point"));
    assert!(s.dimension_click(Some(P(3)), None, None, false).starts_with("Dimension added"));
    assert!(s.doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_, c)| matches!(c, Constraint::Distance(1,3,_))));
}

#[test]
fn an_axis_dimension_uses_the_label_side_and_offers_radius_or_diameter() {
    use solid_model::{LooseCurve, SketchPoint::At};
    for far in [false, true] {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        let guide = s.doc.sketch_add_curve(id, LooseCurve::Line {
            a: At([0., -10.]), b: At([0., 20.]),
        }).unwrap();
        s.doc.sketch_constrain(id, Constraint::Vertical(guide)).unwrap();
        let p = s.doc.sketch_add_point(id, [12., 3.], &[]).unwrap();
        s.editor.as_mut().unwrap().drawing.choose(SketchTool::Dimension);
        assert!(s.dimension_click(Some(P(p)), None, None, false).contains("another point"));
        let revision = s.doc.revision();
        assert!(s.dimension_click(Some(C(guide)), None, None, false).contains("Click to place"));
        assert_eq!(s.doc.revision(), revision);
        let at = [if far { -8. } else { 8. }, 5.];
        s.dimension_click(None, Some((at, 0.1)), None, false);
        let [K(key)] = s.editor.as_ref().unwrap().picked[..] else { panic!("no dimension selected") };
        let measure = |s: &State| s.doc.sketch_axis_measure(id, key);
        assert_eq!(measure(&s), Some(far));
        assert_eq!(s.sketch_panel(id).fields, [
            ("Value", if far { "24" } else { "12" }.into()),
            ("Measure as", if far { "Diameter" } else { "Radius" }.into()),
        ]);
        let points = s.doc.sketch_geometry(id).unwrap().points;
        fields::apply_field(&mut s.doc, id, Field::AxisMeasure(key), if far { "Radius" } else { "Diameter" });
        assert_eq!(measure(&s), Some(!far));
        assert_eq!(s.doc.sketch_geometry(id).unwrap().points, points);
    }
}

#[test]
fn dimension_picks_the_origin_without_allocating_it_until_the_dimension_commits() {
    let (mut s, id) = rectangle();
    s.editor.as_mut().unwrap().drawing.choose(SketchTool::Dimension);
    let prior = s.doc.to_json();
    assert!(s.dimension_click(None, None, Some(Pick::Datum(SketchDatum::Origin)), false).contains("another point"));
    assert_eq!(s.doc.to_json(), prior);
    let message = s.dimension_click(Some(C(2)), None, None, false);
    assert!(message.starts_with("Dimension added"), "{message}");
    assert!(s.doc.to_json().contains("\"datums\""));
    assert!(s.doc.undo());
    assert!(!s.doc.to_json().contains("\"datums\""));
    assert_eq!(s.doc.profile_of(id).unwrap().outlines.len(), 1);
}

#[test]
fn the_sketch_axes_take_relations_and_keep_their_fixed_coordinates() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    let a = s.doc.sketch_add_curve(id, solid_model::LooseCurve::Circle {
        center: solid_model::SketchPoint::At([17., 11.]), radius: 2.,
    }).unwrap();
    let point = lookup(&s.doc.sketch_geometry(id).unwrap().curves, a).unwrap().center().unwrap();
    let horizontal = Pick::Datum(SketchDatum::HorizontalAxis);
    let vertical = Pick::Datum(SketchDatum::VerticalAxis);
    assert!(press(&mut s, Command::Horizontal, &[P(point), horizontal]).starts_with("Horizontal added"));
    assert!(lookup(&features::sketch(&s.doc, id).unwrap().points, point).unwrap()[1].abs() < 1e-8);
    assert!(press(&mut s, Command::Coincident, &[P(point), vertical]).starts_with("Coincident added"));
    let center = lookup(&features::sketch(&s.doc, id).unwrap().points, point).unwrap();
    assert!(length(center) < 1e-8);
    assert!(s.doc.undo());
    assert!(press(&mut s, Command::Midpoint, &[P(point), vertical]).starts_with("Midpoint added"));
    assert!(length(lookup(&features::sketch(&s.doc, id).unwrap().points, point).unwrap()) < 1e-8);
    assert!(s.doc.to_json().contains(r#""version": 26"#));
    use solid_model::{LooseCurve, SketchPoint::At};
    let line = s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([8., 5.]), b: At([10., 28.]) }).unwrap();
    assert!(press(&mut s, Command::Vertical, &[C(line), vertical]).starts_with("Vertical added"));
    let geometry = s.doc.sketch_geometry(id).unwrap();
    let [a, b] = ends(&geometry, lookup(&geometry.curves, line).unwrap()).unwrap();
    assert!((a[0] - b[0]).abs() < 1e-8);
}

#[test]
fn a_free_point_and_a_line_picked_together_go_in_one_delete_and_come_back_in_one_undo() {
    // Review F, finding 8: the point stayed and went on supplying a hole position.
    let (mut s, id) = rectangle();
    let point = s.doc.sketch_add_point(id, [12., -4.], &[]).unwrap();
    s.edit_sketch();
    let line = s.doc.sketch_geometry(id).unwrap().curves[0].0;
    s.editor.as_mut().unwrap().picked = vec![P(point), C(line)];
    let before = s.doc.sketch_geometry(id).unwrap();
    let message = s.delete_sketch_picks();
    // The point is called by the name Edit Sketch gives it, its id (N-367): the rectangle's
    // corners are points 1 to 4, so the free point is Point 5.
    assert_eq!(point, 5);
    assert!(message.contains("Point 5") && !message.contains("Point 1"), "{message}");
    let after = s.doc.sketch_geometry(id).unwrap();
    assert!(s.doc.sketch_hole_points(id).is_empty(), "the point is gone");
    assert!(!after.curves.iter().any(|c| c.0 == line), "the line is gone");
    assert!(s.doc.undo());
    let back = s.doc.sketch_geometry(id).unwrap();
    assert_eq!(back.curves.len(), before.curves.len());
    assert_eq!(s.doc.sketch_hole_points(id).len(), 1, "one Undo brings both back");
}

#[test]
fn picked_point_and_circle_repeat_their_editable_numbers() {
    // Convert first: the radian cell supplies its value in degrees as a
    // coordinate/diameter. Neither length control itself accepts radians.
    let mut wrong = vec![];
    for (typed, want) in [
        ("0.3in", "7.62"), ("0.7 in", "17.78"), ("0.1+0.2", "0.3"),
        ("1in/3", "8.466667"), ("1rad", "57.29578"), ("12.3456789", "12.345679"),
        ("0.000001", "0.000001"), ("0.0000009", "0"), ("2.123456789", "2.123457"),
    ] {
        let number = read_value(typed, if typed == "1rad" { Quantity::Angle } else { Quantity::Length }).unwrap();
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        let p = s.doc.sketch_add_point(id, [number, -20.], &[]).unwrap();
        s.select_sketch(Some(P(p)), false);
        let panel = s.sketch_panel(id);
        assert_eq!(panel.fields[0].1, want);
        if panel.picked != format!("Point 1 at ({want}, -20)") {
            wrong.push(format!("{typed} field {want}: {}", panel.picked));
        }
        if let Err(reason) = s.doc.try_sketch_add(id, Outline::Circle { center: [0., 0.], radius: number * 0.5 }) {
            assert!(number <= 0.000001, "{typed}: {reason}");
            assert_eq!(reason, "The outline encloses no usable area");
            eprintln!("{typed} circle refused: {reason}");
            continue;
        }
        s.select_sketch(Some(C(1)), false);
        let panel = s.sketch_panel(id);
        assert!(panel.fields.contains(&("Diameter", want.into())), "{:?}", panel.fields);
        if panel.picked != format!("Circle 1, diameter {want} mm") {
            wrong.push(format!("{typed} field {want}: {}", panel.picked));
        }
    }
    eprintln!("picked fields: 18 cells, {} faults", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
