use solid_engine::{Constraint::*, Curve, Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::{Document, ItemId};
fn sketch() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    (d, s)
}
#[test]
fn the_clevis_keeps_its_free_arc_end_and_refuses_implied_edits() {
    let mut d = Document::from_json(include_str!("../../../docs/notes/2026-12-03/by-hand-6/clevis-v1.solid")).unwrap();
    let freedom = d.sketch_state(3).unwrap().freedom;
    assert_eq!(freedom, 1);
    assert!(d.sketch_free_motion(3).unwrap().contains("Arc 1"));
    let before = d.to_json();
    let revision = d.revision();
    for c in [Tangent(6, 5), Tangent(5, 6), Length(5, 20.)] {
        let attempt = d.sketch_constrain(3, c);
        assert!(matches!(attempt, Err(ref message) if message.contains("redundant")), "{c:?}: {attempt:?}");
        assert_eq!(d.revision(), revision);
        assert_eq!(d.to_json(), before);
        assert_eq!(d.sketch_state(3).unwrap().freedom, freedom);
    }
    d.sketch_constrain(3, Tangent(6, 3)).unwrap();
    assert_eq!(d.sketch_state(3).unwrap().freedom, 0);
    assert!(d.undo());
    assert_eq!(d.sketch_state(3).unwrap().freedom, freedom);
}

#[test]
fn independent_hub_diameters_round_trip_and_the_bore_can_change_without_the_flange() {
    let mut d = Document::from_json(include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub-v1.solid")).unwrap();
    let s = 1;
    let original = d.sketch_geometry(s).unwrap();
    assert!(original.constraints.contains(&(14, DistanceToLine(7, 6, 10.))));
    let older = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(older.sketch_geometry(s).unwrap(), original);
    for key in [7, 9, 14] { assert!(d.sketch_unconstrain(s, key)); }
    let bore = d.sketch_constrain(s, DiameterToLine(1, 7, 20.)).unwrap();
    let flange = d.sketch_constrain(s, DiameterToLine(2, 7, 90.)).unwrap();
    d.sketch_constrain(s, DiameterToLine(4, 7, 45.)).unwrap();
    let original = d.profile_of(s).unwrap();
    d.sketch_set_axis_measure(s, flange, false).unwrap();
    assert_eq!(d.sketch_axis_measure(s, flange), Some(false));
    assert_eq!(d.profile_of(s).unwrap(), original);
    d.sketch_set_axis_measure(s, flange, true).unwrap();
    assert_eq!(d.profile_of(s).unwrap(), original);
    let json = d.to_json();
    let mut opened = Document::from_json(&json).unwrap();
    assert_eq!(opened.to_json(), json);
    assert!(json.contains("\"diameter_to_line\""));
    opened.sketch_set_dimension(s, bore, 25.).unwrap();
    let g = opened.sketch_geometry(s).unwrap();
    for (id, radius) in [(1, 12.5), (2, 45.), (3, 45.), (4, 22.5), (5, 22.5), (6, 12.5)] {
        assert!((g.points.iter().find(|r| r.0 == id).unwrap().1[0] - radius).abs() < 1e-6);
    }
    assert!(opened.undo());
    assert_eq!(opened.profile_of(s).unwrap(), original);
}
fn polygon(p: &[[f64; 2]]) -> Outline {
    Outline::Path { start: p[0], segments: p[1..].iter().map(|&to| Segment::Line { to }).collect() }
}
fn circle(x: f64, radius: f64) -> Outline {
    Outline::Circle { center: [x, 0.], radius }
}
#[test]
fn inserting_and_removing_a_corner_keeps_the_untouched_sides_and_their_driving_dimensions() {
    let (mut d, s) = sketch();
    let four = polygon(&[[0., 0.], [10., 0.], [10., 10.], [0., 10.]]);
    let o = d.try_sketch_add(s, four.clone()).unwrap();
    let dim = d.sketch_constrain(s, Length(1, 10.)).unwrap();
    d.sketch_constrain(s, Fix(4)).unwrap();
    let before = d.items().to_vec();
    d.try_sketch_set(s, o, polygon(&[[0., 0.], [10., 0.], [10., 10.], [5., 12.], [0., 10.]])).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    assert_eq!(g.curves.iter().find(|(id, _)| *id == 1), Some(&(1, Curve::Line { a: 1, b: 2 })));
    assert!(g.constraints.contains(&(dim, Length(1, 10.))));
    for edge in [1, 2, 4] {
        assert!(g.curves.iter().any(|(id, _)| *id == edge));
    }
    assert_eq!(g.points.len(), 5);
    let after = d.items().to_vec();
    assert_eq!(Document::from_json(&d.to_json()).unwrap().items(), after);
    assert!(d.undo());
    assert_eq!(d.items(), before);
    assert!(d.redo());
    assert_eq!(d.items(), after);
    d.try_sketch_set(s, o, four).unwrap();
    d.sketch_set_dimension(s, dim, 12.).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    let [a, b] = g.curve_segments(1).unwrap()[0];
    assert!(((b[0] - a[0]).hypot(b[1] - a[1]) - 12.).abs() < 1e-6);
    assert_eq!(g.points.len(), 4);
}
#[test]
fn opening_an_inconsistent_radius_reports_the_repair_until_it_is_saved() {
    let (mut d, s) = sketch();
    d.try_sketch_add(s, circle(0., 5.)).unwrap();
    d.sketch_constrain(s, Radius(1, 5.)).unwrap();
    let json = d.to_json().replace("\"value\": 5.0", "\"value\": 10.0");
    let dir = std::env::temp_dir().join(format!("solid-sketch-repair-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("repair.solid");
    std::fs::write(&path, json).unwrap();
    let mut repaired = Document::open(&path).unwrap();
    let Curve::Circle { radius, .. } = repaired.sketch_geometry(s).unwrap().curves[0].1 else { panic!() };
    assert!((radius - 10.).abs() < 1e-6);
    assert!(repaired.is_modified());
    assert_eq!(repaired.open_notes(), ["Sketch 1 was adjusted to meet its dimensions. It moved by at most 5 mm"]);
    assert!(repaired.save(&dir.join("missing/repair.solid")).is_err());
    assert!(repaired.is_modified());
    repaired.save(&path).unwrap();
    assert!(!repaired.is_modified() && repaired.open_notes().is_empty());
    let reopened = Document::open(&path).unwrap();
    assert_eq!(reopened.items(), repaired.items());
    assert!(!reopened.is_modified() && reopened.open_notes().is_empty());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn the_vertical_axis_builds_the_same_torus_on_either_side_and_rechecks_edits() {
    for x in [-10., 10.] {
        let (mut d, s) = sketch();
        let o = d.try_sketch_add(s, circle(x, 2.)).unwrap();
        let f = d.revolve(s, 360.).expect("profile is entirely on one side");
        let opened = Document::from_json(&d.to_json()).unwrap();
        let m = MeshEngine::new().build(&opened.solid_of(f).unwrap()).unwrap();
        assert!((m.volume - 80. * std::f64::consts::PI.powi(2)).abs() < 6.);
        assert!(d.try_sketch_set(s, o, circle(0., 2.)).is_err());
    }
}
#[test]
fn adding_an_implied_dimension_or_relation_refuses_the_whole_edit() {
    let (mut d, s) = sketch();
    d.try_sketch_add(s, Outline::Rect { center: [5., 5.], size: [10., 10.] }).unwrap();
    let before_relation = d.to_json();
    assert!(d.sketch_constrain(s, Parallel(1, 3)).unwrap_err().contains("redundant"));
    assert_eq!(d.to_json(), before_relation);
    d.sketch_constrain(s, Length(1, 10.)).unwrap();
    let before = d.to_json();
    let rev = d.revision();
    for dims in [vec![Length(1, 10.)], vec![Length(3, 10.)], vec![Length(2, 10.), Length(4, 10.)]] {
        assert!(d.sketch_constrain_many(s, &dims).unwrap_err().to_lowercase().contains("redundant"));
        assert_eq!(d.to_json(), before);
        assert_eq!(d.revision(), rev);
    }
}
#[test]
fn human_names_count_earlier_entities_of_the_same_kind() {
    let (mut d, s) = sketch();
    d.try_sketch_add(s, Outline::Rect { center: [5., 5.], size: [10., 10.] }).unwrap();
    d.try_sketch_add(s, circle(3., 1.)).unwrap();
    let dim = d.sketch_constrain(s, Length(2, 10.)).unwrap();
    assert_ne!(dim, 1);
    assert_eq!(d.sketch_constraint_name(s, dim).as_deref(), Some("Length 1 = 10 mm"));
    assert_eq!(d.sketch_curve_name(s, 5).as_deref(), Some("Circle 1"));
}
#[test]
fn legacy_directed_angles_open_as_the_same_triangle_with_an_interior_dimension() {
    let json = r#"{"format":"solid-document","version":5,"items":[{"id":1,"name":"Triangle","position":[0,0,0],"rotation":[0,0,0],"visible":true,"color":[0,0,0],"sketch":{"plane":"xy","points":[{"id":1,"at":[3,0]},{"id":2,"at":[0,0]},{"id":3,"at":[3,3]}],"curves":[{"id":1,"type":"line","a":1,"b":2},{"id":2,"type":"line","a":2,"b":3},{"id":3,"type":"line","a":3,"b":1}],"constraints":[{"id":1,"type":"angle","a":1,"b":2,"value":-135}],"outlines":[{"id":1,"curves":[1,2,3]}]}}]}"#;
    let d = Document::from_json(json).unwrap();
    let g = d.sketch_geometry(1).unwrap();
    assert_eq!(g.points, [(1, [3., 0.]), (2, [0., 0.]), (3, [3., 3.])]);
    assert_eq!(g.constraints, [(1, Angle(1, 2, 45.))]);
    assert!(!d.is_modified());
    assert_eq!(Document::from_json(&d.to_json()).unwrap().items(), d.items());
}
#[test]
fn a_snapped_outline_uses_the_existing_vertex_and_both_loops_follow_its_drag() {
    use solid_model::DrawRelation::Shared;
    let (mut d, s) = sketch();
    d.try_sketch_add(s, polygon(&[[0., 0.], [10., 0.], [0., 10.]])).unwrap();
    let tri = polygon(&[[0., 0.], [-10., 0.], [0., -10.]]);
    d.sketch_add_with(s, tri.clone(), &[Shared(0, 1)]).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    assert_eq!(g.points.len(), 5);
    assert_eq!(g.curves[3].1.ends().unwrap().0, 1);
    d.sketch_move_point(s, 1, [2., 2.]).unwrap();
    for o in d.profile_of(s).unwrap().outlines {
        let Outline::Path { start, .. } = o else { panic!() };
        assert!((start[0] - 2.).abs() < 1e-6);
    }
    let before = d.to_json();
    for rel in [Shared(0, 999), Shared(5, 1)] {
        assert!(d.sketch_add_with(s, tri.clone(), &[rel]).is_err());
    }
    assert_eq!(d.to_json(), before);
}

#[test]
fn inserting_a_vertex_beside_a_filleted_outline_keeps_the_untouched_arc_and_tangencies() {
    let (mut d, s) = sketch();
    let o = d.try_sketch_add(s, Outline::Rect { center: [7., 8.], size: [14., 16.] }).unwrap();
    let arc = d.sketch_fillet(s, 3, 2.3).unwrap();
    let old = d.sketch_geometry(s).unwrap();
    let Outline::Path { start, mut segments } = d.sketch_outline(s, o).unwrap() else { panic!() };
    segments.insert(0, Segment::Line { to: [7., -1.] });
    d.try_sketch_set(s, o, Outline::Path { start, segments }).unwrap();
    let new = d.sketch_geometry(s).unwrap();
    assert_eq!(old.curves.iter().find(|(id, _)| *id == arc), new.curves.iter().find(|(id, _)| *id == arc));
    for c in &old.constraints {
        if matches!(c.1, Radius(..) | Tangent(..)) {
            assert!(new.constraints.contains(c));
        }
    }
}

#[test]
fn retyping_cannot_hide_an_out_of_range_coordinate_behind_a_fixed_point() {
    let (mut d, s) = sketch();
    let o = d.try_sketch_add(s, polygon(&[[0., 0.], [2., 0.], [0., 3.]])).unwrap();
    d.sketch_constrain(s, Fix(1)).unwrap();
    let before = d.to_json();
    assert!(d.try_sketch_set(s, o, polygon(&[[-1e12, 0.], [2., 0.], [0., 3.]])).is_err());
    assert_eq!(d.to_json(), before);
}

#[test]
fn an_inconsistent_legacy_angle_is_repaired_on_its_original_directed_branch() {
    // The stored free ray points above the X axis; the old dimension asks for the ray below it.
    let text = r#"{"format":"solid-document","version":7,"items":[{"id":1,"name":"Profile","position":[0,0,0],"rotation":[0,0,0],"visible":true,"color":[1,2,3],"sketch":{"plane":"xy","points":[{"id":1,"at":[3,0]},{"id":2,"at":[0,0]},{"id":3,"at":[3,3]}],"curves":[{"id":1,"type":"line","a":1,"b":2},{"id":2,"type":"line","a":2,"b":3}],"constraints":[{"id":1,"type":"fix","point":1},{"id":2,"type":"fix","point":2},{"id":3,"type":"angle","a":1,"b":2,"value":135}],"outlines":[]}}]}"#;
    let d = Document::from_json(text).unwrap();
    let g = d.sketch_geometry(1).unwrap();
    assert!(g.points[2].1[1] < 0.);
    assert_eq!(g.constraints[2].1, Angle(1, 2, 45.));
    assert!(d.is_modified());
    assert_eq!(d.open_notes(), ["Profile was adjusted to meet its dimensions. It moved by at most 10.034348 mm"]);
    assert_eq!(Document::from_json(&d.to_json()).unwrap().items(), d.items());
}

#[test]
fn a_surviving_dimension_and_curve_keep_their_names_after_deletion_and_reopening() {
    let (mut d, s) = sketch();
    let first = d.try_sketch_add(s, circle(0., 2.)).unwrap();
    d.try_sketch_add(s, circle(10., 3.)).unwrap();
    d.sketch_constrain(s, Radius(1, 2.)).unwrap();
    let dim = d.sketch_constrain(s, Radius(2, 3.)).unwrap();
    assert_eq!(d.sketch_constraint_name(s, dim).as_deref(), Some("Radius 2 = 3 mm"));
    assert!(d.sketch_remove(s, first));
    let reopened = Document::from_json(&d.to_json()).unwrap();
    for doc in [&d, &reopened] {
        assert_eq!(doc.sketch_curve_name(s, 2).as_deref(), Some("Circle 2"));
        assert_eq!(doc.sketch_constraint_name(s, dim).as_deref(), Some("Radius 2 = 3 mm"));
    }
}

#[test]
fn filleting_a_dimensioned_corner_keeps_its_interior_angle_in_both_pick_orders() {
    for reverse in [false, true] {
        let (mut d, s) = sketch();
        d.try_sketch_add(s, polygon(&[[0., 0.], [4., 0.], [7., 3.], [0., 3.]])).unwrap();
        let (a, b) = if reverse { (2, 1) } else { (1, 2) };
        let dim = d.sketch_constrain(s, Angle(a, b, 135.)).unwrap();
        d.sketch_fillet(s, 2, 0.5).unwrap();
        let g = d.sketch_geometry(s).unwrap();
        let expected = 135.;
        assert!((g.line_angle(a, b).unwrap() - expected).abs() < 1e-6);
        assert!(g.constraints.contains(&(dim, Angle(a, b, expected))));
        assert_eq!(g.points.iter().find(|(id, _)| *id == 3).unwrap().1, [7., 3.]);
    }
}

#[test]
fn retyping_corners_in_reverse_order_preserves_the_same_sides_and_their_dimensions() {
    let (mut d, s) = sketch();
    let o = d.try_sketch_add(s, polygon(&[[0., 0.], [10., 0.], [10., 10.], [0., 10.]])).unwrap();
    let l = d
        .sketch_add_curve(
            s,
            solid_model::LooseCurve::Line {
                a: solid_model::SketchPoint::At([20., 0.]),
                b: solid_model::SketchPoint::At([20., 3.]),
            },
        )
        .unwrap();
    let dim = d.sketch_constrain(s, Length(1, 10.)).unwrap();
    let angle = d.sketch_constrain(s, Angle(1, l, 90.)).unwrap();
    d.try_sketch_set(s, o, polygon(&[[0., 10.], [5., 12.], [10., 10.], [10., 0.], [0., 0.]])).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    assert!(g.curves.contains(&(1, Curve::Line { a: 2, b: 1 })));
    assert!(g.constraints.contains(&(dim, Length(1, 10.))));
    assert!(g.constraints.contains(&(angle, Angle(1, l, 270.))));
    assert_eq!(g.line_angle(1, l).unwrap(), 270.);
}

#[test]
fn far_legacy_circle_opens_edits_and_round_trips() {
    let json = r#"{"format":"solid-document","version":5,"items":[{"id":1,"name":"Offset","position":[0,0,0],"rotation":[0,0,0],"visible":true,"color":[0,0,0],"sketch":{"plane":"xy","points":[{"id":1,"at":[100000100,0]}],"curves":[{"id":1,"type":"circle","center":1,"radius":10}],"constraints":[],"outlines":[{"id":1,"curves":[1]}]}}]}"#;
    let mut doc = Document::from_json(json).unwrap();
    doc.sketch_constrain(1, Radius(1, 12.)).unwrap();
    doc.try_sketch_set(1, 1, Outline::Circle { center: [100000100., 4.], radius: 12. }).unwrap();
    doc.sketch_move_point(1, 1, [100000100., 7.]).unwrap();
    assert!(doc.sketch_move_point(1, 1, [100000101., 7.]).is_err());
    assert_eq!(Document::from_json(&doc.to_json()).unwrap().items(), doc.items());
}

#[test]
fn cyclic_and_reversed_corners_keep_the_driven_physical_edge() {
    let corners = [[0., 0.], [10., 0.], [10., 10.], [0., 10.]];
    for order in [[1, 2, 3, 0], [2, 1, 0, 3]] {
        let (mut d, s) = sketch();
        let outline = d.try_sketch_add(s, polygon(&corners)).unwrap();
        let dim = d.sketch_constrain(s, Length(1, 10.)).unwrap();
        d.try_sketch_set(s, outline, polygon(&order.map(|i| corners[i]))).unwrap();
        let mut d = Document::from_json(&d.to_json()).unwrap();
        let before = d.items().to_vec();
        d.sketch_set_dimension(s, dim, 12.).unwrap();
        let edge = d.sketch_geometry(s).unwrap().curve_segments(1).unwrap()[0];
        assert!(edge.iter().all(|p| p[1].abs() < 1e-7), "{edge:?}");
        assert!(((edge[1][0] - edge[0][0]).abs() - 12.).abs() < 1e-7);
        d.undo();
        assert_eq!(d.items(), before);
    }
}

#[test]
fn a_retyped_path_cannot_traverse_the_same_side_twice() {
    let (mut d, s) = sketch();
    let o = d.try_sketch_add(s, polygon(&[[30., 0.], [40., 0.], [30., 10.]])).unwrap();
    for corners in [
        vec![[0.,0.], [10.,0.], [10.,10.], [0.,10.], [0.,0.], [10.,0.], [10.,10.], [0.,10.]],
        vec![[0.,0.], [10.,0.], [5.,0.], [5.,10.], [0.,10.]],
    ] {
        let revision = d.revision();
        assert!(d.try_sketch_set(s, o, polygon(&corners)).unwrap_err().contains("overlap"));
        assert_eq!(d.revision(), revision);
    }
}

#[test]
fn snapped_centrelines_dimension_the_inside_angle() {
    use solid_model::{DrawRelation, LooseCurve, SketchPoint::At};
    let (mut d, s) = sketch();
    let a = d.sketch_add_curve(s, LooseCurve::Line { a: At([10., 0.]), b: At([0., 0.]) }).unwrap();
    let b = d.sketch_add_curve_with(s, LooseCurve::Line { a: At([0., 0.]), b: At([10., 10.]) },
        &[DrawRelation::Coincident(0, 2)]).unwrap();
    let measured = |d: &Document| d.sketch_geometry(s).unwrap().line_angle(a, b).unwrap();
    assert!((measured(&d) - 45.).abs() < 1e-8);
    let dim = d.sketch_constrain(s, Angle(a, b, 45.)).unwrap();
    d.sketch_set_dimension(s, dim, 60.).unwrap();
    assert!((measured(&d) - 60.).abs() < 1e-6);
    let saved = d.to_json();
    assert_eq!(Document::from_json(&saved).unwrap().items(), d.items());
    let directed = saved.replace(r#", "coincident_corner_angles": true"#, "")
        .replace(r#""value": 60.0"#, r#""value": 240.0"#);
    for text in [saved, directed] {
        for version in [8, 9, 10] {
            let file = text.replace(r#""version": 10"#, &format!(r#""version": {version}"#));
            assert_eq!(Document::from_json(&file).unwrap().items(), d.items());
        }
    }
}

#[test]
fn reindexing_a_mixed_arc_loop_keeps_its_radius_length_and_pinned_corner() {
    use Segment::{Arc, Line};
    let a = [0., 0.];
    let b = [10., 0.];
    let c = [10., 10.];
    let e = [0., 10.];
    let through = [15., 5.];
    let original = Outline::Path { start: a, segments: vec![Line { to: b }, Arc { through, to: c }, Line { to: e }] };
    for segments in [
        vec![Line { to: e }, Line { to: a }, Line { to: b }, Arc { through, to: c }],
        vec![Arc { through, to: b }, Line { to: a }, Line { to: e }],
    ] {
        let (mut d, s) = sketch();
        let id = d.try_sketch_add(s, original.clone()).unwrap();
        let dim = d.sketch_constrain(s, Length(1, 10.)).unwrap();
        d.sketch_constrain(s, Radius(2, 5.)).unwrap();
        d.sketch_constrain(s, Fix(1)).unwrap();
        let before = d.sketch_geometry(s).unwrap();
        d.try_sketch_set(s, id, Outline::Path { start: c, segments }).unwrap();
        let mut d = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(d.sketch_geometry(s).unwrap().constraints, before.constraints);
        let saved = d.items().to_vec();
        d.sketch_set_dimension(s, dim, 12.).unwrap();
        let g = d.sketch_geometry(s).unwrap();
        let edge = g.curves.iter().find(|(k, _)| *k == 1).unwrap().1.ends().unwrap();
        assert!(edge == (1, 2) || edge == (2, 1));
        assert_eq!(g.points.iter().find(|(k, _)| *k == 1).unwrap().1, a);
        d.undo();
        assert_eq!(d.items(), saved);
    }
}

#[test]
fn an_old_doubled_outline_can_be_opened_for_repair_but_cannot_build() {
    let corners = [[10,0], [10,10], [0,10], [0,0], [10,0], [10,10], [0,10]];
    let lines = corners.map(|to| format!(r#"{{"type":"line","to":{to:?}}}"#)).join(",");
    let json = format!(r#"{{"format":"solid-document","version":4,"items":[{{"id":1,"name":"Sketch","position":[0,0,0],"rotation":[0,0,0],"color":[0,0,0],"visible":true,"sketch":{{"plane":"xy","outlines":[{{"id":1,"type":"path","start":[0,0],"segments":[{lines}]}}]}}}}]}}"#);
    let mut d = Document::from_json(&json).unwrap();
    let mixed = json.replace(r#""outlines":["#, r#""outlines":[{"id":2,"type":"circle","center":[40,0],"radius":1},"#);
    let mut mixed = Document::from_json(&mixed).unwrap();
    let f = mixed.extrude(1, 1.).unwrap();
    assert_eq!(mixed.volume_of(f), None, "a valid companion loop must not give an unbuildable part a volume");
    let rail = d.add_sketch(Plane::Xy);
    d.sketch_add_path(rail, [0.; 2], &[Segment::Line { to: [20., 0.] }], &[]).unwrap();
    let other = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
    d.try_sketch_add(other, Outline::Circle { center: [0.; 2], radius: 1. }).unwrap();
    let rev = d.revision();
    assert!(d.sweep(1, rail).unwrap_err().contains("overlap"));
    assert!(d.loft(&[1, other]).unwrap_err().contains("overlap"));
    assert_eq!(d.revision(), rev);
    let f = d.extrude(1, 1.).unwrap();
    assert!(MeshEngine::new().build(&d.solid_of(f).unwrap()).unwrap_err().message.contains("overlap"));
    assert_eq!(d.volume_of(f), None);
    d.try_sketch_set(1, 1, polygon(&[[0.,0.], [10.,0.], [10.,10.], [0.,10.]])).unwrap();
    assert_eq!(d.volume_of(f), Some(100.));
}
