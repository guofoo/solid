use solid_engine::{Constraint::*, Curve, Engine, MeshEngine, Outline, Plane, Segment, SketchState};
use solid_model::*;
fn rect(w: f64, h: f64) -> Outline {
    Outline::Rect { center: [w / 2., h / 2.], size: [w, h] }
}
fn circle() -> Outline {
    Outline::Circle { center: [10., 10.], radius: 4. }
}
fn bracket(w: f64) -> Outline {
    Outline::Path {
        start: [0., 0.],
        segments: [[w, 0.], [w, 20.], [20., 20.], [20., 40.], [0., 40.]].map(|to| Segment::Line { to }).to_vec(),
    }
}
fn setup() -> (Document, ItemId, OutlineId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    let o = d.sketch_add(s, rect(60., 40.)).unwrap();
    (d, s, o)
}
fn near(v: f64, w: f64) {
    assert!((v - w).abs() < 1e-5, "{v} vs {w}");
}
#[test]
fn the_tools_expand_outlines_into_shared_points_and_one_ordered_loop_each() {
    let (mut d, s, o) = setup();
    let g = d.sketch_geometry(s).unwrap();
    assert_eq!(g.points, [(1, [0., 0.]), (2, [60., 0.]), (3, [60., 40.]), (4, [0., 40.])]);
    assert_eq!(g.constraints, [(1, Horizontal(1)), (2, Vertical(2)), (3, Horizontal(3)), (4, Vertical(4))]);
    for i in 1..=4 {
        assert_eq!(g.curves[(i - 1) as usize], (i, Curve::Line { a: i, b: i % 4 + 1 }));
    }
    let c = d.sketch_add(s, circle()).unwrap();
    let path = Outline::Path {
        start: [0., 0.],
        segments: vec![Segment::Arc { through: [1., -1.], to: [2., 0.] }, Segment::Line { to: [1., 2.] }],
    };
    let p = d.sketch_add(s, path).unwrap();
    let Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
    assert_eq!(sk.outlines, [(o, vec![1, 2, 3, 4]), (c, vec![5]), (p, vec![6, 7, 8])]);
    assert_eq!((sk.points.len(), sk.curves.len(), sk.constraints.len()), (9, 8, 4));
    assert_eq!(sk.curves[4].1, Curve::Circle { center: 5, radius: 4. });
    let Curve::Arc { center, start, end, clockwise } = sk.curves[5].1 else { panic!() };
    assert!(!clockwise);
    assert_eq!(sk.points.iter().find(|(id, _)| *id == center).unwrap().1, [1., 0.]);
    let Curve::Line { a, b } = sk.curves[6].1 else { panic!() };
    assert_eq!(a, end);
    assert_eq!(sk.curves[7].1, Curve::Line { a: b, b: start });
}
#[test]
fn editing_width_rebuilds_the_extrude_and_a_conflict_preserves_history() {
    let (mut d, s, _) = setup();
    let f = d.extrude(s, 10.).unwrap();
    let mut engine = MeshEngine::new();
    d.sketch_constrain(s, Fix(1)).unwrap();
    d.sketch_constrain(s, Length(2, 40.)).unwrap();
    let w = d.sketch_constrain(s, Length(1, 60.)).unwrap();
    near(engine.build(&d.solid_of(f).unwrap()).unwrap().volume, 24000.);
    d.sketch_set_dimension(s, w, 80.).unwrap();
    assert_eq!(d.sketch_state(s).unwrap().state, SketchState::Full);
    near(d.sketch_geometry(s).unwrap().points[2].1[0], 80.);
    near(engine.build(&d.solid_of(f).unwrap()).unwrap().volume, 32000.);
    assert_eq!(d.sketch_curve_name(s, 1).unwrap(), "Line 1");
    assert_eq!(d.sketch_constraint_name(s, w).unwrap(), "Length 2 = 80 mm");
    assert_eq!(d.sketch_constraint_name(s, 1).unwrap(), "Horizontal: Line 1");
    let before = d.to_json();
    let rev = d.revision();
    let e = d.sketch_constrain(s, Length(1, 70.)).unwrap_err();
    assert!(e.contains("Length 2") && e.contains("80 mm"), "{e}");
    assert_eq!(d.revision(), rev);
    assert_eq!(d.to_json(), before);
    assert!(d.sketch_set_dimension(s, 1, 20.).is_err());
    assert_eq!(d.revision(), rev);
    assert!(d.undo());
    near(d.volume_of(f).unwrap(), 24000.);
}
#[test]
fn widening_the_constrained_demo_bracket_matches_retyping_its_corners() {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    let o = d.sketch_add(s, bracket(60.)).unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    let hole = d.add_sketch(Plane::Xz);
    d.sketch_add(hole, circle()).unwrap();
    let tool = d.extrude(hole, 10.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[plate, tool]).unwrap();
    let mut engine = MeshEngine::new();
    let volume = |engine: &mut MeshEngine, d: &Document| engine.build(&d.solid_of(cut).unwrap()).unwrap().volume;
    let before = volume(&mut engine, &d);
    assert!((before - (16000. - 160. * std::f64::consts::PI)).abs() < 2.);
    d.sketch_set(s, o, bracket(80.));
    let typed = volume(&mut engine, &d);
    assert!(d.undo());
    for p in [1, 4, 5, 6] {
        d.sketch_constrain(s, Fix(p)).unwrap();
    }
    for c in [Horizontal(1), Vertical(2), Horizontal(3)] {
        d.sketch_constrain(s, c).unwrap();
    }
    let w = d.sketch_constrain(s, Length(1, 60.)).unwrap();
    d.sketch_set_dimension(s, w, 80.).unwrap();
    near(volume(&mut engine, &d), typed);
    near(typed - before, 4000.);
}
#[test]
fn moves_retypes_replacements_and_removals_undo_and_redo_exactly() {
    let (mut d, s, o) = setup();
    let mut states = vec![d.items().to_vec()];
    let fix = d.sketch_constrain(s, Fix(1)).unwrap();
    states.push(d.items().to_vec());
    let rev = d.revision();
    d.sketch_move_point(s, 1, [17., 10.]).unwrap();
    assert_eq!(rev, d.revision());
    d.sketch_move_point(s, 3, [75., 48.]).unwrap();
    states.push(d.items().to_vec());
    near(d.sketch_geometry(s).unwrap().points[2].1[0], 75.);
    let w = d.sketch_constrain(s, Length(1, 75.)).unwrap();
    states.push(d.items().to_vec());
    d.sketch_set_dimension(s, w, 80.).unwrap();
    states.push(d.items().to_vec());
    let before = d.sketch_geometry(s).unwrap();
    assert!(d.sketch_set(s, o, Outline::Rect { center: [35., 40.], size: [60., 60.] }));
    states.push(d.items().to_vec());
    let after = d.sketch_geometry(s).unwrap();
    assert_eq!(before.curves, after.curves);
    assert_eq!(before.constraints, after.constraints);
    near(after.points[0].1[0], 0.);
    near(after.points[0].1[1], 0.);
    near(after.points[1].1[0], 80.);
    assert!(d.sketch_unconstrain(s, fix));
    states.push(d.items().to_vec());
    assert!(d.sketch_set(s, o, bracket(60.)));
    states.push(d.items().to_vec());
    let g = d.sketch_geometry(s).unwrap();
    assert!(g.constraints.is_empty());
    assert_eq!(g.curves.len(), 6);
    assert!(g.curves.iter().all(|(id, _)| *id > 4));
    assert!(d.sketch_remove(s, o));
    states.push(d.items().to_vec());
    assert_eq!(d.sketch_geometry(s).unwrap(), Default::default());
    for state in states.iter().rev().skip(1) {
        assert!(d.undo());
        assert_eq!(d.items(), state);
    }
    for state in states.iter().skip(1) {
        assert!(d.redo());
        assert_eq!(d.items(), state);
    }
}
#[test]
fn ids_survive_deleting_the_last_entity_undo_branching_and_reopening() {
    let (mut d, s, o) = setup();
    let first = d.sketch_constrain(s, Fix(1)).unwrap();
    assert!(d.undo());
    let second = d.sketch_constrain(s, Fix(2)).unwrap();
    assert!(second > first);
    assert!(d.sketch_remove(s, o));
    let mut d = Document::from_json(&d.to_json()).unwrap();
    d.sketch_add(s, rect(5., 5.)).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    assert!(g.points[0].0 > 4 && g.curves[0].0 > 4 && g.constraints[0].0 > second);
}
fn file(version: u8, payload: &str) -> String {
    format!(
        r#"{{"format":"solid-document","version":{version},"items":[{{"id":1,"name":"Sketch","sketch":{payload},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}]}}"#
    )
}
#[test]
fn version_three_and_four_sketches_expand_like_the_tools_and_keep_outline_ids() {
    let sketch = r#"{"plane":"xy","outlines":[{"id":56,"type":"rect","center":[30,20],"size":[60,40]},{"id":20,"type":"circle","center":[10,10],"radius":4}]}"#;
    let (mut fresh, s, _) = setup();
    fresh.sketch_add(s, circle()).unwrap();
    for version in [3, 4] {
        let mut d = Document::from_json(&file(version, sketch)).unwrap();
        assert_eq!(d.sketch_geometry(1), fresh.sketch_geometry(s));
        assert_eq!(d.profile_of(1), fresh.profile_of(s));
        assert!(d.sketch_remove(1, 56));
        assert_eq!(d.profile_of(1).unwrap().outlines, [circle()]);
        assert!(d.sketch_remove(1, 20));
    }
}
#[test]
fn every_constraint_kind_round_trips_with_its_ids_values_and_geometry() {
    let (mut d, s, _) = setup();
    let circle = Outline::Circle { center: [10., 10.], radius: 10. };
    d.sketch_add(s, circle).unwrap();
    // The second circle centre is a separate point at the first corner.
    d.sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
    // A free line supplies an independent angle and length. Release the
    // rectangle's bottom and right orientation before adding relations to them.
    let angled = d
        .sketch_add_curve(s, LooseCurve::Line { a: SketchPoint::At([80., 10.]), b: SketchPoint::At([80., 15.]) })
        .unwrap();
    let p = d.sketch_add_point(s, [80., 0.], &[]).unwrap();
    assert!(d.sketch_unconstrain(s, 1));
    assert!(d.sketch_unconstrain(s, 2));
    for c in [
        Fix(1),
        Coincident(1, 6),
        PointOn(p, 1),
        Parallel(1, 3),
        Perpendicular(1, 2),
        Equal(2, angled),
        Length(1, 60.),
        Distance(1, 4, 40.),
        DistanceToLine(5, 4, 10.),
        Radius(5, 10.),
        Tangent(1, 5),
        Angle(1, angled, 90.),
    ] {
        d.sketch_constrain(s, c).unwrap_or_else(|why| panic!("{c:?}: {why}"));
    }
    let f = d.to_json();
    assert!(f.contains(r#""version": 10"#));
    let opened = Document::from_json(&f).unwrap();
    assert_eq!(opened.items(), d.items());
    assert_eq!(opened.to_json(), f);
}
#[test]
fn open_names_missing_references_broken_loops_and_conflicting_dimensions() {
    let (mut d, s, _) = setup();
    d.sketch_constrain(s, Length(1, 60.)).unwrap();
    let original = d.to_json();
    for (old, new, words) in [
        (r#""a": 1"#, r#""a": 99"#, "point 99"),
        (r#""type": "length", "curve": 1"#, r#""type": "length", "curve": 99"#, "curve 99"),
        ("[1, 2, 3, 4]", "[1, 2, 3, 99]", "curve 99"),
        ("[1, 2, 3, 4]", "[1, 2, 3]", "closed"),
        ("[1, 2, 3, 4]", "[1, 3, 2, 4]", "order"),
        (r#""value": 60.0}"#, r#""value": 60.0}, {"id": 98, "type": "length", "curve": 1, "value": 70.0}"#, "Length 2"),
    ] {
        assert!(original.contains(old), "{old} in {original}");
        let e = Document::from_json(&original.replace(old, new)).err().unwrap();
        assert!(e.to_lowercase().contains(&words.to_lowercase()), "{e}");
    }
}
#[test]
fn checked_outline_edits_return_the_problem_without_consuming_ids_or_history() {
    let (mut d, s, o) = setup();
    let rev = d.revision();
    let snapshot = d.to_json();
    assert!(d.try_sketch_set(s, o, rect(-2., 2.)).unwrap_err().contains("width"));
    assert!(d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 0. }).unwrap_err().contains("The circle is too small to draw"));
    assert!(d.try_sketch_remove(s, o + 1).unwrap_err().contains("outline"));
    assert_eq!(d.revision(), rev);
    assert_eq!(d.to_json(), snapshot);
    assert_eq!(d.try_sketch_add(s, circle()).unwrap(), o + 1);
}
#[test]
fn a_loose_line_preserves_its_shared_vertex_and_relations_when_the_loop_is_removed() {
    let sketch = r#"{"plane":"xy","points":[{"id":1,"at":[0,0]},{"id":2,"at":[3,0]},{"id":3,"at":[0,4]},{"id":4,"at":[-5,0]}],"curves":[{"id":1,"type":"line","a":1,"b":2},{"id":2,"type":"line","a":2,"b":3},{"id":3,"type":"line","a":3,"b":1},{"id":4,"type":"line","a":1,"b":4}],"constraints":[{"id":1,"type":"fix","point":1},{"id":2,"type":"equal","a":1,"b":1},{"id":3,"type":"horizontal","curve":4}],"outlines":[{"id":12,"curves":[1,2,3]}]}"#;
    let mut d = Document::from_json(&file(5, sketch)).unwrap();
    let s = d.sketch_geometry(1).unwrap();
    assert_eq!(s.curve_segments(4).unwrap(), [[[0., 0.], [-5., 0.]]]);
    near(solid_engine::sketch_mesh(&d.profile_of(1).unwrap(), Plane::Xy).unwrap().area, 6.);
    assert!(d.try_sketch_remove(1, 12).unwrap());
    assert!(d.profile_of(1).unwrap().outlines.is_empty());
    let g = d.sketch_geometry(1).unwrap();
    assert_eq!(g.points, [(1, [0., 0.]), (4, [-5., 0.])]);
    assert_eq!(g.curves, [(4, Curve::Line { a: 1, b: 4 })]);
    assert_eq!(g.constraints, [(1, Fix(1)), (3, Horizontal(4))]);
}
#[test]
fn the_typed_rectangle_editor_keeps_its_fields_and_replacing_it_with_a_path_drops_old_relations() {
    let (mut d, s, o) = setup();
    assert_eq!(d.sketch_outline(s, o), Some(rect(60., 40.)));
    let path = Outline::Path {
        start: [0., 0.],
        segments: [[65., 0.], [55., 30.], [5., 25.]].map(|to| Segment::Line { to }).to_vec(),
    };
    assert!(d.try_sketch_set(s, o, path.clone()).unwrap());
    assert!(d.sketch_geometry(s).unwrap().constraints.is_empty());
    assert_eq!(d.sketch_outline(s, o), Some(path));
}

#[test]
fn a_version_four_finishing_feature_keeps_its_migrated_sketch_input() {
    let v4 = r#"{"format":"solid-document","version":4,"units":"mm","items":[
      {"id":1,"name":"Base","sketch":{"plane":"xz","outlines":[{"id":71,"type":"rect","center":[5,5],"size":[10,10]}]},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true},
      {"id":2,"name":"Plate","extrude":{"sketch":1,"height":10,"both":false},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true},
      {"id":3,"name":"Finish","fillet":{"source":2,"radius":1,"edges":[]},"suppressed":true,"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}]}"#;
    let d = Document::from_json(v4).unwrap();
    assert_eq!(d.sketch_outline(1, 71), Some(rect(10., 10.)));
    assert_eq!(d.sketch_geometry(1).unwrap().constraints.len(), 4);
    assert_eq!(d.roots()[0].id, 3);
    assert!(d.item(3).unwrap().suppressed);
    near(MeshEngine::new().build(&d.solid_of(3).unwrap()).unwrap().volume, 1000.);
}

#[test]
fn retyping_a_rectangle_that_has_become_a_path_keeps_its_surviving_constraints() {
    let (mut d, s, o) = setup();
    assert!(d.sketch_unconstrain(s, 2));
    d.sketch_move_point(s, 3, [70., 45.]).unwrap();
    let mut path = d.sketch_outline(s, o).unwrap();
    let Outline::Path { segments, .. } = &mut path else { panic!("the side should be slanted") };
    let Segment::Line { to } = &mut segments[1] else { panic!() };
    to[0] += 4.;
    let old = d.sketch_geometry(s).unwrap();
    assert!(d.try_sketch_set(s, o, path).unwrap());
    let new = d.sketch_geometry(s).unwrap();
    assert_eq!(new.curves, old.curves);
    assert_eq!(new.constraints, old.constraints);
}
#[test]
fn a_dimension_is_named_with_its_value_as_the_panels_show_numbers_and_a_conflict_names_no_ids() {
    let (mut d, s, _) = setup();
    // The diagonal of the 60 x 40 rectangle: 72.11102550927978 mm.
    let k = d.sketch_constrain(s, Distance(1, 3, 60f64.hypot(40.))).unwrap();
    assert_eq!(d.sketch_constraint_name(s, k).unwrap(), "Distance 1 = 72.111026 mm");
    // A rectangle's right side is already vertical. Free its angle before dimensioning it.
    assert!(d.sketch_constrain(s, Angle(1, 2, 90.)).unwrap_err().contains("redundant"));
    assert!(d.sketch_unconstrain(s, 2));
    let a = d.sketch_constrain(s, Angle(1, 2, 90.)).unwrap();
    assert_eq!(d.sketch_constraint_name(s, a).unwrap(), "Angle 1 = 90°");
    d.sketch_constrain(s, Fix(1)).unwrap();
    d.sketch_constrain(s, Length(2, 40.)).unwrap();
    let e = d.sketch_constrain(s, Length(1, 70.)).unwrap_err();
    assert_eq!(e, concat!("Refused: the constraints cannot all hold. Conflicts with ",
        "Distance 1 = 72.111026 mm, Angle 1 = 90°, Length 1 = 40 mm, Length 2 = 70 mm."));
}
