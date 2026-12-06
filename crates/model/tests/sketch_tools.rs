use solid_engine::{
    sketch_mesh, Constraint::*, Curve, CurveId, Engine, MeshEngine, Outline, Plane, PointId, Segment, P2,
};
use solid_model::{
    CombineMode, Document, DrawRelation as R, ItemId, LooseCurve,
    SketchPoint::{At, Existing},
};
use std::f64::consts::PI;

fn part() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    (d, s)
}
fn rect() -> Outline {
    Outline::Rect { center: [10., 5.], size: [20., 10.] }
}
fn line(a: P2, b: P2) -> LooseCurve {
    LooseCurve::Line { a: At(a), b: At(b) }
}
fn area(d: &Document, s: ItemId) -> f64 {
    sketch_mesh(&d.profile_of(s).unwrap(), Plane::Xy).unwrap().area
}
fn volume(d: &Document, f: ItemId) -> f64 {
    MeshEngine::new().build(&d.solid_of(f).unwrap()).unwrap().volume
}
fn near(v: f64, w: f64, t: f64) {
    assert!((v - w).abs() < t, "{v} vs {w}");
}
fn point(d: &Document, s: ItemId, p: PointId) -> P2 {
    d.sketch_geometry(s).unwrap().points.iter().find(|(id, _)| *id == p).unwrap().1
}
fn curve(d: &Document, s: ItemId, c: CurveId) -> Curve {
    d.sketch_geometry(s).unwrap().curves.iter().find(|(id, _)| *id == c).unwrap().1
}
fn step<T>(d: &mut Document, edit: impl FnOnce(&mut Document) -> T) -> T {
    let before = d.items().to_vec();
    let result = edit(d);
    let after = d.items().to_vec();
    assert_ne!(before, after);
    assert!(d.undo());
    assert_eq!(d.items(), before);
    assert!(d.redo());
    assert_eq!(d.items(), after);
    result
}

#[test]
fn loose_curves_share_only_requested_points_and_do_not_fill_or_extrude() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    let f = d.extrude(s, 3.).unwrap();
    let profile = d.profile_of(s);
    let l = step(&mut d, |d| {
        d.sketch_add_curve_with(s, LooseCurve::Line { a: Existing(1), b: At([-4., 0.]) }, &[R::Horizontal(0)]).unwrap()
    });
    let (a, b) = curve(&d, s, l).ends().unwrap();
    assert_eq!(a, 1);
    let circle = d.sketch_add_curve(s, LooseCurve::Circle { center: Existing(b), radius: 1. }).unwrap();
    let arc = d
        .sketch_add_curve(
            s,
            LooseCurve::Arc { center: At([-5., 5.]), start: At([-5., 6.]), end: At([-4., 5.]), clockwise: true },
        )
        .unwrap();
    assert!(d.sketch_geometry(s).unwrap().curve_segments(arc).unwrap().len() > 2);
    d.sketch_constrain_many(s, &[Radius(circle, 1.), Fix(b)]).unwrap();
    assert_eq!(d.profile_of(s), profile);
    near(volume(&d, f), 600., 1e-6);
    let before = d.profile_of(s);
    step(&mut d, |d| d.sketch_remove_curve(s, l).unwrap());
    assert!(d.sketch_geometry(s).unwrap().constraints.iter().any(|(_, c)| *c == Fix(b)));
    step(&mut d, |d| d.sketch_remove_curve(s, circle).unwrap());
    step(&mut d, |d| d.sketch_remove_curve(s, arc).unwrap());
    assert_eq!(d.profile_of(s), before);
    let g = d.sketch_geometry(s).unwrap();
    assert_eq!((g.points.len(), g.curves.len(), g.constraints.len()), (4, 4, 4));
    near(volume(&d, f), area(&d, s) * 3., 1e-5);
    let snapshot = d.to_json();
    d.sketch_remove_curve(s, 1).unwrap();
    assert!(d.profile_of(s).unwrap().outlines.is_empty());
    assert!(d.undo());
    assert!(d.sketch_remove_curve(s, 99).is_err());
    for bad in [
        line([0.; 2], [0.; 2]),
        LooseCurve::Line { a: Existing(99), b: At([0., 0.]) },
        LooseCurve::Circle { center: At([0.; 2]), radius: -1. },
        LooseCurve::Arc { center: Existing(1), start: Existing(1), end: Existing(2), clockwise: false },
    ] {
        assert!(d.sketch_add_curve(s, bad).is_err());
    }
    assert_eq!(d.to_json(), snapshot);
}

#[test]
fn a_dimension_from_a_fixed_centreline_drives_the_profile_and_its_extrusion() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    let f = d.extrude(s, 2.).unwrap();
    let l = d.sketch_add_curve(s, line([-5., 0.], [-5., 10.])).unwrap();
    near(volume(&d, f), 400., 1e-6);
    let (a, b) = curve(&d, s, l).ends().unwrap();
    d.sketch_constrain_many(s, &[Fix(a), Fix(b), Fix(2)]).unwrap();
    let dim = d.sketch_constrain(s, DistanceToLine(1, l, 5.)).unwrap();
    step(&mut d, |d| d.sketch_set_dimension(s, dim, 8.).unwrap());
    near(point(&d, s, 1)[0], 3., 1e-6);
    near(volume(&d, f), 17. * 10. * 2., 1e-4);
}

#[test]
fn outline_relations_bind_the_new_segments_and_refusals_leave_no_history_or_ids() {
    let (mut d, s) = part();
    let l = d.sketch_add_curve(s, line([0., 0.], [7., 3.])).unwrap();
    let (a, b) = curve(&d, s, l).ends().unwrap();
    d.sketch_constrain_many(s, &[Fix(a), Fix(b)]).unwrap();
    let p = Outline::Path {
        start: [0.01, 0.],
        segments: vec![Segment::Line { to: [8., 0.1] }, Segment::Line { to: [8.1, 5.] }],
    };
    let before = d.to_json();
    let rev = d.revision();
    for rel in [
        vec![R::Horizontal(0), R::Coincident(0, a), R::Coincident(1, b)],
        vec![R::Vertical(3)],
        vec![R::Coincident(0, 99)],
        vec![R::Tangent(0, 1)],
    ] {
        assert!(d.sketch_add_with(s, p.clone(), &rel).is_err());
    }
    assert!(d
        .sketch_add_curve_with(s, LooseCurve::Line { a: Existing(a), b: Existing(b) }, &[R::Horizontal(0)])
        .is_err());
    assert_eq!(d.to_json(), before);
    assert_eq!(d.revision(), rev);
    step(&mut d, |d| d.sketch_add_with(s, p, &[R::Horizontal(0), R::Vertical(1), R::Coincident(0, a)]).unwrap());
    let g = d.sketch_geometry(s).unwrap();
    assert!(g.constraints.iter().any(|(_, c)| *c == Coincident(3, a)));
    near(point(&d, s, 3)[0], 0., 1e-6);
    near(point(&d, s, 4)[1], 0., 1e-6);
    near(point(&d, s, 4)[0], point(&d, s, 5)[0], 1e-6);
}

#[test]
fn all_arc_and_stadium_paths_keep_their_geometry_after_saving() {
    for (path, expected, rel) in [
        (
            Outline::Path {
                start: [0., 2.],
                segments: vec![
                    Segment::Arc { through: [2., 0.], to: [0., -2.] },
                    Segment::Arc { through: [-2., 0.], to: [0., 2.] },
                ],
            },
            4. * PI,
            vec![],
        ),
        (
            Outline::Path {
                start: [0., 2.],
                segments: vec![
                    Segment::Line { to: [10., 2.] },
                    Segment::Arc { through: [12., 0.], to: [10., -2.] },
                    Segment::Line { to: [0., -2.] },
                    Segment::Arc { through: [-2., 0.], to: [0., 2.] },
                ],
            },
            40. + 4. * PI,
            vec![R::Tangent(3, 0), R::Tangent(1, 2)],
        ),
    ] {
        let (mut d, s) = part();
        d.sketch_add_with(s, path, &rel).unwrap();
        near(area(&d, s), expected, 1e-7);
        let reopened = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(d.items(), reopened.items());
        assert_eq!(d.profile_of(s), reopened.profile_of(s));
    }
}

#[test]
fn a_slanted_slot_follows_its_arc_radius_and_centre_distance() {
    let (mut d, s) = part();
    for (end, width) in [([0., 0.], 2.), ([4., 0.], 0.), ([4., 0.], f64::NAN), ([f64::INFINITY, 0.], 2.)] {
        assert!(d.sketch_slot(s, [0., 0.], end, width).is_err());
    }
    let o = step(&mut d, |d| d.sketch_slot(s, [1., 2.], [7., 10.], 4.).unwrap());
    let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
    let edges = &sk.outlines.iter().find(|(id, _)| *id == o).unwrap().1;
    let (a, b) = (edges[1], edges[3]);
    assert!(sk.constraints.iter().any(|(_, c)| *c == Parallel(edges[0], edges[2])));
    for i in 0..4 {
        assert!(sk.constraints.iter().any(|(_, c)| *c == Tangent(edges[i], edges[(i + 1) % 4])));
    }
    near(area(&d, s), 40. + 4. * PI, 1e-7);
    let dims = d
        .sketch_constrain_many(
            s,
            &[Radius(a, 2.), Distance(curve(&d, s, a).center().unwrap(), curve(&d, s, b).center().unwrap(), 10.)],
        )
        .unwrap();
    step(&mut d, |d| d.sketch_set_dimension(s, dims[0], 3.).unwrap());
    step(&mut d, |d| d.sketch_set_dimension(s, dims[1], 14.).unwrap());
    near(area(&d, s), 84. + 9. * PI, 1e-5);
}

#[test]
fn two_rounded_corners_keep_the_lines_dimensions_and_rebuild_the_extrusion() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    let f = d.extrude(s, 3.).unwrap();
    let arc = step(&mut d, |d| d.sketch_fillet(s, 2, 2.).unwrap());
    step(&mut d, |d| d.sketch_fillet(s, 4, 2.).unwrap());
    let loss = (4. - PI) * 2. * 2. / 4.;
    near(area(&d, s), 200. - 2. * loss, 1e-6);
    let h = d.sketch_constrain(s, Length(2, 10.)).unwrap();
    let w = d.sketch_constrain(s, Length(1, 20.)).unwrap();
    step(&mut d, |d| d.sketch_set_dimension(s, w, 24.).unwrap());
    let g = d.sketch_geometry(s).unwrap();
    assert!(g.constraints.contains(&(h, Length(2, 10.))));
    let Curve::Arc { center, start, end, .. } = curve(&d, s, arc) else { panic!() };
    let c = point(&d, s, center);
    near(point(&d, s, start)[0], c[0], 1e-6);
    near(point(&d, s, end)[1], c[1], 1e-6);
    near(area(&d, s), 240. - 2. * loss, 1e-5);
    near(volume(&d, f), (240. - 2. * loss) * 3., 0.05);
}

#[test]
fn a_fillet_preserves_shared_and_constrained_corners_and_refuses_an_unusable_radius_or_non_line_join() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    for r in [0., -1., 10., 11., f64::NAN] {
        let before = d.to_json();
        assert!(d.sketch_fillet(s, 2, r).is_err());
        assert_eq!(d.to_json(), before);
    }
    for (constraint, name) in [(Fix(2), "Fix: Point 2"), (Distance(2, 3, 10.), "Distance 1 = 10 mm")] {
        let c = d.sketch_constrain(s, constraint).unwrap();
        let before = d.items().to_vec();
        let xy = point(&d, s, 2);
        d.sketch_fillet(s, 2, 1.).unwrap();
        assert_eq!(point(&d, s, 2), xy);
        assert!(d.sketch_geometry(s).unwrap().constraints.contains(&(c, constraint)));
        assert_eq!(d.sketch_constraint_name(s, c).as_deref(), Some(name));
        assert!(d.undo());
        assert_eq!(before, d.items());
        d.sketch_unconstrain(s, c);
    }
    let loose = d.sketch_add_curve(s, LooseCurve::Line { a: Existing(2), b: At([30., 4.]) }).unwrap();
    let shared = curve(&d, s, loose);
    d.sketch_fillet(s, 2, 1.).unwrap();
    assert_eq!(curve(&d, s, loose), shared);
    assert_eq!(point(&d, s, 2), [20., 0.]);
    assert!(d.undo());
    d.sketch_remove_curve(s, loose).unwrap();
    let dim = d.sketch_constrain(s, Length(1, 20.)).unwrap();
    let arc = d.sketch_fillet(s, 2, 1.).unwrap();
    assert!(d.sketch_geometry(s).unwrap().constraints.contains(&(dim, Length(1, 20.))));
    assert!(d.sketch_fillet(s, curve(&d, s, arc).ends().unwrap().0, 1.).is_err());
    assert!(d.sketch_fillet(s, 99, 1.).is_err());
}

#[test]
fn rounding_the_demo_bracket_rebuilds_the_cut_above_it() {
    let (mut d, s) = part();
    let l = Outline::Path {
        start: [0., 0.],
        segments: [[60., 0.], [60., 20.], [20., 20.], [20., 40.], [0., 40.]].map(|to| Segment::Line { to }).to_vec(),
    };
    d.sketch_add(s, l).unwrap();
    let base = d.extrude(s, 10.).unwrap();
    let t = d.add_sketch(Plane::Xy);
    d.sketch_add(t, Outline::Circle { center: [10., 10.], radius: 4. }).unwrap();
    let tool = d.extrude(t, 10.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[base, tool]).unwrap();
    let old = volume(&d, cut);
    step(&mut d, |d| d.sketch_fillet(s, 4, 3.).unwrap());
    // This is the re-entrant corner of the L: rounding it adds material.
    near(volume(&d, cut) - old, 10. * (4. - PI) * 9. / 4., 0.2);
}

#[test]
fn a_saved_revolve_keeps_its_axis_slot_fillet_and_all_loose_geometry() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    d.sketch_fillet(s, 1, 1.).unwrap();
    d.sketch_slot(s, [5., 5.], [14., 5.], 2.).unwrap();
    let axis = d.sketch_add_curve(s, line([-2., 0.], [-2., 10.])).unwrap();
    let circ = d.sketch_add_curve(s, LooseCurve::Circle { center: At([0., 0.]), radius: 2. }).unwrap();
    let crossed = d.sketch_add_curve(s, line([5., 0.], [5., 3.])).unwrap();
    let f = step(&mut d, |d| d.revolve_about(s, axis, 360.).unwrap());
    let json = d.to_json();
    let opened = Document::from_json(&json).unwrap();
    assert_eq!(opened.items(), d.items());
    near(volume(&opened, f), volume(&d, f), 1e-7);
    for (bad, why) in [(99, "missing"), (circ, "line"), (1, "outline"), (crossed, "side")] {
        let field = format!(r#""axis": {axis}"#);
        assert!(json.contains(&field));
        let e = Document::from_json(&json.replace(&field, &format!(r#""axis": {bad}"#))).err().unwrap();
        assert!(e.to_lowercase().contains(why), "{e}");
        assert!(d.set_revolve_axis(f, Some(bad)).is_err());
    }
    let error = d.sketch_remove_curve(s, axis).unwrap_err();
    assert!(error.contains("used") && error.contains("axis"), "{error}");
    let (a, _) = curve(&d, s, axis).ends().unwrap();
    assert!(d.sketch_move_point(s, a, [8., 0.]).is_err());
    assert_eq!(d.to_json(), json);
    step(&mut d, |d| d.set_revolve_axis(f, None).unwrap());
    assert!(volume(&d, f) < volume(&opened, f));
    step(&mut d, |d| d.set_revolve_axis(f, Some(axis)).unwrap());
    assert_eq!(d.items(), opened.items());
}

#[test]
fn only_a_loose_line_and_a_nonempty_root_sketch_can_start_an_axis_revolve() {
    let (mut d, s) = part();
    let c = d.sketch_add_curve(s, line([-1., 0.], [-1., 1.])).unwrap();
    assert!(d.revolve_about(s, c, 360.).is_err());
    d.sketch_add(s, rect()).unwrap();
    assert!(d.revolve_about(s, c, 361.).is_err());
    assert!(d.revolve_about(s, 2, 360.).is_err());
    let f = d.extrude(s, 3.).unwrap();
    assert!(d.revolve_about(s, c, 360.).is_err());
    assert!(d.set_revolve_axis(f, Some(c)).is_err());
}

#[test]
fn a_version_six_revolve_and_its_loose_line_open_about_the_original_vertical_axis() {
    let text = r#"{"format":"solid-document","version":6,"items":[
    {"id":1,"name":"Sketch","position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true,"sketch":{"plane":"xy","points":[{"id":1,"at":[6,0]},{"id":2,"at":[11,4]}],"curves":[{"id":1,"type":"circle","center":1,"radius":2},{"id":2,"type":"line","a":1,"b":2}],"constraints":[],"outlines":[{"id":42,"curves":[1]}]}},
    {"id":2,"name":"Turn","position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true,"revolve":{"sketch":1,"angle":360}}]}"#;
    let d = Document::from_json(text).unwrap();
    assert!(matches!(d.item(2).unwrap().kind, solid_model::Kind::Revolve { axis: None, .. }));
    near(volume(&d, 2), 48. * PI * PI, 4.);
}

#[test]
fn conflicting_or_misindexed_drawing_relations_never_commit_a_collapsed_or_unrelated_edge() {
    let (mut d, s) = part();
    let before = d.to_json();
    let conflict = d.sketch_add_curve_with(s, line([2.3, 4.8], [7.1, 1.2]), &[R::Horizontal(0), R::Vertical(0)]);
    assert!(conflict.is_err(), "{conflict:?} {:?}", d.sketch_geometry(s));
    let square = Outline::Path {
        start: [0., 0.],
        segments: [[4., 0.], [4., 4.], [0., 4.]].map(|to| Segment::Line { to }).to_vec(),
    };
    assert!(d.sketch_add_with(s, square, &[R::Tangent(0, 2)]).unwrap_err().contains("neighbour"));
    let repeated = Outline::Path {
        start: [0., 0.],
        segments: [[4., 0.], [4., 0.], [4., 4.]].map(|to| Segment::Line { to }).to_vec(),
    };
    assert!(d.sketch_add_with(s, repeated, &[R::Vertical(2)]).is_err());
    assert_eq!(d.to_json(), before);
}

#[test]
fn the_line_tools_through_click_and_explicit_closing_segment_round_trip_exactly() {
    use Segment::{Arc, Line};
    let stadium = Outline::Path {
        start: [0., 5.],
        segments: vec![
            Line { to: [10., 5.] },
            Arc { through: [14., 3.], to: [10., -5.] },
            Line { to: [0., -5.] },
            Arc { through: [-4., -3.], to: [0., 5.] },
        ],
    };
    let all_arcs = Outline::Path {
        start: [0., 5.],
        segments: vec![Arc { through: [4., 3.], to: [0., -5.] }, Arc { through: [-3., -4.], to: [0., 5.] }],
    };
    let closed = Outline::Path {
        start: [10., 5.],
        segments: vec![
            Arc { through: [14., 3.], to: [10., -5.] },
            Line { to: [0., -5.] },
            Arc { through: [-4., -3.], to: [0., 5.] },
            Line { to: [10., 5.] },
        ],
    };
    let (mut d, s) = part();
    let o = d.sketch_add(s, stadium.clone()).unwrap();
    for shape in [stadium, closed, all_arcs] {
        d.try_sketch_set(s, o, shape.clone()).unwrap();
        assert_eq!(d.sketch_outline(s, o).as_ref(), Some(&shape));
        assert_eq!(d.profile_of(s).unwrap().outlines, std::slice::from_ref(&shape));
        let opened = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(opened.sketch_outline(s, o), Some(shape));
        assert_eq!(opened.items(), d.items());
    }
}

#[test]
fn outlines_and_slots_can_use_the_last_file_id_once() {
    let (d, s) = part();
    let last = i64::MAX as u64 - 2;
    let file = d.to_json().replace(r#""items": ["#, &format!(r#""next_outline_id": {last}, "items": ["#));
    for slot_first in [true, false] {
        let mut d = Document::from_json(&file).unwrap();
        let add_slot = |d: &mut Document| d.sketch_slot(s, [30., 0.], [40., 0.], 4.);
        let add_outline = |d: &mut Document| d.sketch_add_with(s, rect(), &[R::Horizontal(0)]);
        assert!(d.can_add_outline());
        assert_eq!(if slot_first { add_slot(&mut d) } else { add_outline(&mut d) }.unwrap(), last);
        let saved = d.to_json();
        let mut d = Document::from_json(&saved).unwrap();
        let revision = d.revision();
        assert!(!d.can_add_outline());
        assert_eq!(add_slot(&mut d).unwrap_err(), "No outline ids left.");
        assert_eq!(d.sketch_slot_with(s, [30., 0.], [40., 0.], 4., true, &[R::Horizontal(0)]).unwrap_err(),
            "No outline ids left.");
        assert_eq!(add_outline(&mut d).unwrap_err(), "No outline ids left.");
        assert_eq!(d.to_json(), saved);
        assert_eq!(d.revision(), revision);
        assert!(!d.can_undo());
    }
}

#[test]
fn exhausting_a_sketch_id_during_a_drawing_edit_preserves_the_whole_document() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    let last = u64::from(u32::MAX);
    // One point remains, or no curve IDs remain, or no constraint IDs remain.
    for ids in [[last, 5, 5], [5, last + 1, 5], [5, 5, last + 1]] {
        let file = d.to_json().replace("\"next_ids\": [5, 5, 5]", &format!("\"next_ids\": {ids:?}"));
        let mut d = Document::from_json(&file).unwrap();
        let saved = d.to_json();
        let revision = d.revision();
        let errors = [
            d.sketch_add_curve_with(s, line([0., 20.], [10., 20.]), &[R::Horizontal(0)]).unwrap_err(),
            d.sketch_add_with(s, rect(), &[R::Horizontal(0)]).unwrap_err(),
            d.sketch_slot(s, [30., 0.], [40., 0.], 4.).unwrap_err(),
            d.sketch_fillet(s, 1, 1.).unwrap_err(),
        ];
        assert!(errors.iter().all(|err| err == "No sketch ids left."), "{errors:?}");
        assert_eq!(d.to_json(), saved);
        assert_eq!(d.revision(), revision);
        assert!(!d.can_undo());
    }
}

#[test]
fn a_drawn_axis_revolve_needs_an_available_feature_id() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    let axis = d.sketch_add_curve(s, line([-2., 0.], [-2., 1.])).unwrap();
    let last = i64::MAX as u64 - 2;
    for next in [last, last + 1] {
        let file = d.to_json().replace("\"next_id\": 2", &format!("\"next_id\": {next}"));
        let mut d = Document::from_json(&file).unwrap();
        let revision = d.revision();
        let result = d.revolve_about(s, axis, 90.);
        if next == last {
            assert_eq!(result.unwrap(), last);
            assert_eq!(Document::from_json(&d.to_json()).unwrap().remaining_item_ids(), 0);
        } else {
            assert!(result.unwrap_err().contains("item ids"));
            assert_eq!(d.revision(), revision);
            assert_eq!(d.to_json(), file);
            assert!(!d.can_undo());
        }
    }
}

fn plate() -> (Document, ItemId) {
    let (mut d, s) = part();
    d.sketch_add(s, Outline::Rect { center: [50., 30.], size: [100., 60.] }).unwrap();
    (d, s)
}

fn check_plate_sides(d: &Document, s: ItemId) {
    for (line, axis, expected) in [(1, 1, 0.), (2, 0, 100.), (3, 1, 60.), (4, 0, 0.)] {
        let (a, b) = curve(d, s, line).ends().unwrap();
        for p in [a, b] {
            near(point(d, s, p)[axis], expected, 1e-6);
        }
    }
}

fn radius_dimension(d: &Document, s: ItemId, arc: CurveId) -> u32 {
    d.sketch_geometry(s).unwrap().constraints.into_iter()
        .find(|(_, c)| matches!(c, Radius(id, _) if *id == arc)).unwrap().0
}

#[test]
fn editing_each_fillet_from_twelve_to_eight_keeps_the_plate_sides_and_extruded_volume() {
    let (mut d, s) = plate();
    for corner in [2, 3, 4, 1] {
        let arc = d.sketch_fillet(s, corner, 12.).unwrap();
        check_plate_sides(&d, s);
        let dim = radius_dimension(&d, s, arc);
        let state = d.sketch_state(s).unwrap().clone();
        d.sketch_set_dimension(s, dim, 8.).unwrap();
        check_plate_sides(&d, s);
        let after = d.sketch_state(s).unwrap();
        assert_eq!(after.freedom, 4);
        assert_eq!(after.free_points, state.free_points);
        assert_eq!(after.redundant, state.redundant);
        let Curve::Arc { center, start, end, .. } = curve(&d, s, arc) else { panic!() };
        let c = point(&d, s, center);
        // Each radius is perpendicular to its adjacent straight side.
        for (p, axis) in [(start, (corner % 2) as usize), (end, (1 - corner % 2) as usize)] {
            let p = point(&d, s, p);
            near(p[axis], c[axis], 1e-6);
            near((p[0] - c[0]).hypot(p[1] - c[1]), 8., 1e-6);
        }
    }
    assert_eq!(d.sketch_geometry(s).unwrap().constraints.len(), 4 + 4 * 5);
    let body = d.extrude(s, 10.).unwrap();
    let expected = (6000. - (4. - PI) * 64.) * 10.;
    near(d.volume_of(body).unwrap(), expected, 1e-4);
    // At 72 chords per full circle, a quarter uses 18 chords (19 when its computed
    // sweep rounds just above 90 degrees). Bound the mesh using the inscribed triangles.
    let meshed = |n: f64| (6000. - 4. * 64. + 2. * n * 64. * (PI / (2. * n)).sin()) * 10.;
    let actual = MeshEngine::mesh_only().build(&d.solid_of(body).unwrap()).unwrap().volume;
    assert!((meshed(18.) - 0.01..=meshed(19.) + 0.01).contains(&actual), "{actual}");
}

#[test]
fn a_fillet_that_outgrows_its_sides_uses_the_free_solution_or_refuses_the_edit_atomically() {
    for radius in [60., 60.1, 65., 80., 101.] {
        let (mut d, s) = plate();
        let arc = d.sketch_fillet(s, 2, 12.).unwrap();
        let dim = radius_dimension(&d, s, arc);
        let before = d.to_json();
        let mut free = d.sketch_geometry(s).unwrap();
        free.constraints.iter_mut().find(|(id, _)| *id == dim).unwrap().1 = Radius(arc, radius);
        let fallback = free.solve_in_place(None);
        if d.sketch_set_dimension(s, dim, radius).is_ok() {
            fallback.unwrap();
            // The edit is taken, so its pose is stored settled (N-119), as the free solution's is.
            free.settle_to_store(&[]);
            assert_eq!(d.sketch_geometry(s).unwrap(), free);
            assert!(area(&d, s) > 0.);
        } else {
            assert_eq!(d.to_json(), before);
        }
    }
}

#[test]
fn widening_a_free_rectangle_moves_its_right_side_and_keeps_its_left_side() {
    // A rectangle built from inferred lines has the same four H/V relations.
    let (mut drawn, sketch) = part();
    drawn.sketch_add_with(sketch, Outline::Path {
        start: [0.; 2],
        segments: [[100., 0.], [100., 60.], [0., 60.]].map(|to| Segment::Line { to }).to_vec(),
    }, &[R::Horizontal(0), R::Vertical(1), R::Horizontal(2), R::Vertical(3)]).unwrap();
    for (mut d, s) in [plate(), (drawn, sketch)] {
        let dim = d.sketch_constrain(s, Length(1, 100.)).unwrap();
        d.sketch_set_dimension(s, dim, 120.).unwrap();
        for (p, x) in [(1, 0.), (2, 120.), (3, 120.), (4, 0.)] {
            near(point(&d, s, p)[0], x, 1e-6);
            near(point(&d, s, p)[1], if p <= 2 { 0. } else { 60. }, 1e-6);
        }
    }
}

#[test]
fn changing_a_circle_radius_keeps_its_free_centre() {
    let (mut d, s) = part();
    let c = d.sketch_add_curve(s, LooseCurve::Circle { center: At([13., 7.]), radius: 4. }).unwrap();
    let dim = d.sketch_constrain(s, Radius(c, 4.)).unwrap();
    d.sketch_set_dimension(s, dim, 9.).unwrap();
    assert_eq!(point(&d, s, 1), [13., 7.]);
    near(d.sketch_state(s).unwrap().radii[0].1, 9., 1e-6);
    assert_eq!(d.sketch_state(s).unwrap().freedom, 2);
}

#[test]
fn a_free_length_moves_both_ends_and_a_two_point_distance_keeps_its_reference() {
    for length in [false, true] {
        let (mut d, s) = part();
        let l = d.sketch_add_curve(s, line([2., 7.], [12., 7.])).unwrap();
        let (a, b) = curve(&d, s, l).ends().unwrap();
        let dim = d.sketch_constrain(s, if length { Length(l, 10.) } else { Distance(a, b, 10.) }).unwrap();
        d.sketch_set_dimension(s, dim, 18.).unwrap();
        let (first, second) = if length { (-2., 16.) } else { (-6., 12.) };
        near(point(&d, s, a)[0], first, 1e-6);
        near(point(&d, s, b)[0], second, 1e-6);
        assert_eq!(point(&d, s, a)[1], 7.);
        assert_eq!(point(&d, s, b)[1], 7.);
    }
}

#[test]
fn editing_a_corner_angle_keeps_its_free_vertex_in_place() {
    let (mut d, s) = part();
    let l = d.sketch_add_curve(s, line([3., 5.], [23., 5.])).unwrap();
    let m = d.sketch_add_curve(s, LooseCurve::Line { a: Existing(1), b: At([3., 15.]) }).unwrap();
    let dim = d.sketch_constrain(s, Angle(l, m, 90.)).unwrap();
    d.sketch_set_dimension(s, dim, 60.).unwrap();
    assert_eq!(point(&d, s, 1), [3., 5.]);
    near(d.sketch_geometry(s).unwrap().line_angle(l, m).unwrap(), 60., 1e-6);
}

#[test]
fn adding_a_relation_leaves_the_neighbouring_line_in_place_when_one_end_can_move() {
    let (mut d, s) = part();
    let l = d.sketch_add_curve(s, line([0., 0.], [10., 4.])).unwrap();
    let m = d.sketch_add_curve(s, LooseCurve::Line { a: Existing(2), b: At([15., 4.]) }).unwrap();
    d.sketch_constrain(s, Horizontal(m)).unwrap();
    d.sketch_constrain(s, Horizontal(l)).unwrap();
    for (id, x) in [(1, 0.), (2, 10.), (3, 15.)] {
        near(point(&d, s, id)[0], x, 1e-6);
        near(point(&d, s, id)[1], 4., 1e-6);
    }
}

#[test]
fn widening_the_fully_constrained_demo_plates_keeps_the_hole_and_slot_in_place() {
    let (mut d, s) = part();
    d.sketch_add(s, Outline::Rect { center: [30., 20.], size: [60., 40.] }).unwrap();
    let base = d.to_json();
    d.sketch_add(s, Outline::Circle { center: [15., 15.], radius: 5. }).unwrap();
    let dims = d.sketch_constrain_many(s, &[
        Length(1, 60.), Length(2, 40.), Fix(1), Radius(5, 5.),
        DistanceToLine(5, 4, 15.), DistanceToLine(5, 1, 15.),
    ]).unwrap();
    let f = d.extrude(s, 10.).unwrap();
    near(d.volume_of(f).unwrap(), 23214.602, 0.0005);
    d.sketch_set_dimension(s, dims[0], 80.).unwrap();
    assert_eq!(d.sketch_state(s).unwrap().freedom, 0);
    near(d.volume_of(f).unwrap(), 31214.602, 0.0005);
    for coord in point(&d, s, 5) { near(coord, 15., 1e-6); }
    d.sketch_unconstrain(s, dims[1]);
    d.sketch_move_point(s, 3, [80., 50.]).unwrap();
    near(d.volume_of(f).unwrap(), 39214.602, 0.0005);

    let mut d = Document::from_json(&base).unwrap();
    for corner in [2, 3] { d.sketch_fillet(s, corner, 8.).unwrap(); }
    d.sketch_slot_with(s, [20., 20.], [40., 20.], 6., true, &[R::Horizontal(0), R::Horizontal(2)]).unwrap();
    let dims = d.sketch_constrain_many(s, &[
        Fix(1), Length(4, 40.), DistanceToLine(1, 2, 60.), Radius(8, 3.),
        Distance(16, 15, 20.), DistanceToLine(16, 4, 20.), DistanceToLine(16, 1, 20.),
    ]).unwrap();
    let f = d.extrude(s, 10.).unwrap();
    near(d.volume_of(f).unwrap(), 22242.566, 0.0005);
    d.sketch_set_dimension(s, dims[2], 70.).unwrap();
    assert_eq!(d.sketch_state(s).unwrap().freedom, 0);
    near(d.volume_of(f).unwrap(), 26242.566, 0.0005);
    for coord in point(&d, s, 16) { near(coord, 20., 1e-6); }
}

#[test]
fn extending_the_demo_sweep_keeps_its_start_and_bend_in_place() {
    let mut d = Document::new();
    let p = d.add_sketch(Plane::Yz);
    d.sketch_add(p, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let s = d.add_sketch(Plane::Xy);
    let edges = d.sketch_add_path(s, [0.; 2], &[
        Segment::Line { to: [20., 0.] }, Segment::Arc { through: [26., 2.], to: [30., 10.] },
        Segment::Line { to: [30., 30.] },
    ], &[R::Horizontal(0), R::Vertical(2), R::Tangent(0, 1), R::Tangent(1, 2)]).unwrap();
    d.sketch_constrain(s, Fix(3)).unwrap();
    let dim = d.sketch_constrain(s, Length(edges[2], 20.)).unwrap();
    let f = d.sweep(p, s).unwrap();
    near(volume(&d, f), 699.284, 1.);
    d.sketch_set_dimension(s, dim, 30.).unwrap();
    near(volume(&d, f), 824.788, 1.);
    assert_eq!(d.sketch_state(s).unwrap().freedom, 2);
    let mesh = MeshEngine::new().build(&d.solid_of(f).unwrap()).unwrap();
    for (axis, size) in [32., 42., 4.].into_iter().enumerate() {
        near(f64::from(mesh.max[axis] - mesh.min[axis]), size, 0.001);
    }
}

#[test]
fn resizing_a_fillet_between_sloping_sides_slides_both_contacts_along_the_original_lines() {
    let (mut d, s) = part();
    let corners = [[0., 0.], [100., 20.], [70., 80.]];
    d.sketch_add(s, Outline::Path {
        start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect(),
    }).unwrap();
    let arc = d.sketch_fillet(s, 2, 12.).unwrap();
    let dim = radius_dimension(&d, s, arc);
    d.sketch_set_dimension(s, dim, 8.).unwrap();
    let (a, b) = curve(&d, s, arc).ends().unwrap();
    for (p, fixed) in [(a, corners[0]), (b, corners[2])] {
        let [x, y] = point(&d, s, p);
        let v = [corners[1][0] - fixed[0], corners[1][1] - fixed[1]];
        near(((x - fixed[0]) * v[1] - (y - fixed[1]) * v[0]) / v[0].hypot(v[1]), 0., 1e-6);
    }
}

#[test]
fn inferring_horizontal_on_a_new_line_keeps_its_existing_joint_still() {
    let (mut d, s) = plate();
    let l = d.sketch_add_curve_with(s, LooseCurve::Line { a: Existing(2), b: At([120., 1.]) },
        &[R::Horizontal(0)]).unwrap();
    check_plate_sides(&d, s);
    let (_, b) = curve(&d, s, l).ends().unwrap();
    near(point(&d, s, b)[1], 0., 1e-6);
}

fn add_round(d: &mut Document, s: ItemId, center: P2, radius: f64) -> CurveId {
    let o = d.sketch_add(s, Outline::Circle { center, radius }).unwrap();
    let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
    sk.outlines.iter().find(|(id, _)| *id == o).unwrap().1[0]
}

fn circle_size(d: &Document, s: ItemId, c: CurveId) -> f64 {
    let Curve::Circle { radius, .. } = curve(d, s, c) else { panic!() };
    radius
}

#[test]
fn equal_circles_take_the_radius_of_the_first_pick_in_either_order() {
    for reverse in [false, true] {
        let (mut d, s) = part();
        let a = add_round(&mut d, s, [0., 0.], 4.);
        let b = add_round(&mut d, s, [15., 0.], 3.);
        let points = d.sketch_geometry(s).unwrap().points;
        let (first, second, expected) = if reverse { (b, a, 3.) } else { (a, b, 4.) };
        step(&mut d, |d| d.sketch_constrain(s, Equal(first, second)).unwrap());
        for c in [a, b] { near(circle_size(&d, s, c), expected, 1e-6); }
        let g = d.sketch_geometry(s).unwrap();
        assert_eq!(g.constraints.len(), 1);
        assert_eq!(g.points, points);
        let state = d.sketch_state(s).unwrap();
        assert_eq!(state.freedom, 5);
        assert_eq!(state.free_radii, vec![a, b]);
        assert!(state.redundant.is_empty());
    }
}

#[test]
fn equal_circles_follow_the_dimensioned_radius_whichever_circle_is_picked_first() {
    for reverse in [false, true] {
        let (mut d, s) = part();
        let a = add_round(&mut d, s, [0., 0.], 4.);
        let b = add_round(&mut d, s, [15., 0.], 3.);
        d.sketch_constrain(s, Radius(b, 3.)).unwrap();
        d.sketch_constrain(s, if reverse { Equal(b, a) } else { Equal(a, b) }).unwrap();
        for c in [a, b] { near(circle_size(&d, s, c), 3., 1e-6); }
        assert!(d.sketch_state(s).unwrap().free_radii.is_empty());
    }
}

#[test]
fn equal_lines_take_the_length_of_the_first_pick() {
    let (mut d, s) = part();
    let a = d.sketch_add_curve(s, line([0., 0.], [3., 4.])).unwrap();
    let b = d.sketch_add_curve(s, line([10., 0.], [12., 0.])).unwrap();
    d.sketch_constrain(s, Equal(a, b)).unwrap();
    for id in [a, b] {
        let (p, q) = curve(&d, s, id).ends().unwrap();
        let (p, q) = (point(&d, s, p), point(&d, s, q));
        near((q[0]-p[0]).hypot(q[1]-p[1]), 5., 1e-6);
    }
}

#[test]
fn a_free_circle_moves_to_the_picked_plate_side_without_resizing_either() {
    for reverse in [false, true] {
        let (mut d, s) = plate();
        let c = add_round(&mut d, s, [88., 20.], 4.);
        d.sketch_constrain(s, if reverse { Tangent(2, c) } else { Tangent(c, 2) }).unwrap();
        check_plate_sides(&d, s);
        near(circle_size(&d, s, c), 4., 1e-6);
        let center = point(&d, s, curve(&d, s, c).center().unwrap());
        near(center[0], 96., 1e-6);
        near(center[1], 20., 1e-6);
    }
}

#[test]
fn tangency_moves_a_free_line_to_a_fixed_centre_and_changes_radius_only_when_both_are_held() {
    for fixed_line in [false, true] {
        let (mut d, s) = part();
        let l = d.sketch_add_curve(s, line([0., -10.], [0., 10.])).unwrap();
        let c = add_round(&mut d, s, [9., 0.], 4.);
        let ctr = curve(&d, s, c).center().unwrap();
        d.sketch_constrain(s, Fix(ctr)).unwrap();
        if fixed_line { d.sketch_constrain_many(s, &[Fix(1), Fix(2)]).unwrap(); }
        d.sketch_constrain(s, Tangent(l, c)).unwrap();
        assert_eq!(point(&d, s, ctr), [9., 0.]);
        near(circle_size(&d, s, c), if fixed_line { 9. } else { 4. }, 1e-6);
        let (a, b) = (point(&d, s, 1), point(&d, s, 2));
        near((a[0]-b[0]).hypot(a[1]-b[1]), 20., 1e-6);
        near(a[0], if fixed_line { 0. } else { 5. }, 1e-6);
    }
}

#[test]
fn making_one_equal_circle_tangent_keeps_both_radii_and_reports_whether_the_outlines_touch() {
    for (y, touches) in [(70., false), (45., true)] {
        let (mut d, s) = plate();
        // The other hole has just 1 mm of clearance after Equal. Test contact with both
        // the extension of the right side and the finite outline itself.
        let a = add_round(&mut d, s, [88., y], 4.);
        let b = add_round(&mut d, s, [95., 30.], 3.);
        d.sketch_constrain(s, Equal(a, b)).unwrap();
        d.sketch_constrain(s, Tangent(a, 2)).unwrap();
        for c in [a, b] { near(circle_size(&d, s, c), 4., 1e-6); }
        near(point(&d, s, curve(&d, s, a).center().unwrap())[0], 96., 1e-6);
        assert_eq!(point(&d, s, curve(&d, s, b).center().unwrap()), [95., 30.]);
        check_plate_sides(&d, s);
        let f = d.extrude(s, 10.).unwrap();
        if touches {
            let reason = d.sketch_buildable(s).unwrap_err();
            // The circle touches the side exactly (N-119: the two radii are one number and the
            // pose is solved to the floor); it used to cross it by about 1.3e-9 mm and was
            // refused as two outlines that overlap.
            assert!(reason.contains("only touches the plate's edge"), "{reason}");
            assert_eq!(area(&d, s), 0.);
            assert_eq!(MeshEngine::new().build(&d.solid_of(f).unwrap()).unwrap_err().message, reason);
        } else {
            d.sketch_buildable(s).unwrap();
            near(area(&d, s), 6000., 1e-6);
            near(volume(&d, f), 60000., 0.01);
        }
    }
}

#[test]
fn making_two_lines_perpendicular_preserves_both_lengths() {
    let (mut d, s) = part();
    let a = d.sketch_add_curve(s, line([0., 0.], [12., 0.])).unwrap();
    let b = d.sketch_add_curve(s, line([0., 5.], [3., 9.])).unwrap();
    d.sketch_constrain(s, Perpendicular(a, b)).unwrap();
    for (id, size) in [(a, 12.), (b, 5.)] {
        let (p, q) = curve(&d, s, id).ends().unwrap();
        let (p, q) = (point(&d, s, p), point(&d, s, q));
        near((q[0]-p[0]).hypot(q[1]-p[1]), size, 1e-6);
    }
}

#[test]
fn sketch_buildability_reports_coincident_and_crossing_outlines_without_changing_the_document() {
    let rect = |x, y| Outline::Rect { center: [x, y], size: [10.; 2] };
    let circle = |x, y| Outline::Circle { center: [x, y], radius: 1. };
    let angle = PI / 72.;
    for (one, two, warning) in [
        (rect(10., 0.), rect(10., 0.), Some("two outlines overlap")),
        (rect(10., 0.), rect(14., 3.), Some("two outlines overlap")),
        (rect(10., 0.), rect(20., 0.), Some("two outlines share a side")),
        (circle(10., 0.), circle(10. + 1.9999 * angle.cos(), 1.9999 * angle.sin()), Some("two outlines overlap")),
        (circle(10., 0.), circle(12., 0.), None),
        (rect(10., 0.), circle(14., 0.), Some("the hole only touches the plate's edge, which would leave a wall of no thickness. move it in, or let it cross the edge")),
    ] {
        let (mut d, s) = part();
        d.sketch_add(s, one).unwrap();
        d.sketch_buildable(s).unwrap();
        d.sketch_add(s, two).unwrap();
        let rev = d.revision();
        let profile = d.profile_of(s).unwrap();
        assert_eq!(profile.overlap_reason().map(str::to_lowercase).as_deref(), warning);
        match warning {
            Some(reason) => assert!(d.sketch_buildable(s).unwrap_err().to_lowercase().contains(reason)),
            None => d.sketch_buildable(s).unwrap(),
        }
        assert_eq!(d.revision(), rev);
        assert!(d.undo());
        d.sketch_buildable(s).unwrap();
    }
}

#[test]
fn a_relation_that_makes_outlines_overlap_commits_and_undo_restores_buildability() {
    let (mut d, s) = plate();
    let a = add_round(&mut d, s, [30., 30.], 8.);
    let b = add_round(&mut d, s, [95., 30.], 3.);
    d.sketch_buildable(s).unwrap();
    let before = d.to_json();
    d.sketch_constrain(s, Equal(a, b)).unwrap();
    assert!(d.sketch_buildable(s).unwrap_err().contains("two outlines overlap"));
    assert_eq!(area(&d, s), 0.);
    assert!(d.undo());
    assert_eq!(d.sketch_geometry(s), Document::from_json(&before).unwrap().sketch_geometry(s));
    d.sketch_buildable(s).unwrap();
}

#[test]
fn tangency_keeps_the_radius_when_moving_the_line_requires_other_lengths_to_change() {
    let (mut d, s) = plate();
    let c = add_round(&mut d, s, [88., 20.], 4.);
    let ctr = curve(&d, s, c).center().unwrap();
    d.sketch_constrain_many(s, &[Fix(1), Fix(4), Fix(ctr)]).unwrap();
    d.sketch_constrain(s, Tangent(c, 2)).unwrap();
    near(circle_size(&d, s, c), 4., 1e-6);
    for p in [2, 3] { near(point(&d, s, p)[0], 92., 1e-6); }
    assert_eq!(point(&d, s, 1), [0.; 2]);
    assert_eq!(point(&d, s, 4), [0., 60.]);
}

#[test]
fn reopening_a_self_touching_sketch_keeps_one_drawn_path_and_extrudes_both_lobes() {
    let (mut d, s) = part();
    let outline = Outline::Path { start: [0.; 2], segments: [[2., 0.], [0., 2.], [0., 0.], [0., -2.], [-2., 0.]]
        .map(|to| Segment::Line { to }).to_vec() };
    d.try_sketch_add(s, outline.clone()).unwrap();
    let mut d = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(d.profile_of(s).unwrap().outlines, [outline]);
    d.sketch_buildable(s).unwrap();
    let f = d.extrude(s, 3.).unwrap();
    assert_eq!(d.volume_of(f), Some(12.));
    near(volume(&d, f), 12., 1e-8);
}

#[test]
fn the_exact_rounded_plate_uses_four_quarter_circles_after_a_radius_edit() {
    let (mut d,s)=plate();
    for corner in [2,3,4,1] {
        let arc=d.sketch_fillet(s,corner,12.).unwrap();
        let dim=radius_dimension(&d,s,arc);
        d.sketch_set_dimension(s,dim,8.).unwrap();
    }
    let id=d.extrude(s,10.).unwrap();
    let mesh=MeshEngine::new().build(&d.solid_of(id).unwrap()).unwrap();
    assert!(mesh.exact);
    near(mesh.volume,10.*(6000.-(4.-PI)*64.),1e-4);
}

#[test]
fn a_batch_fillet_names_the_corner_whose_trim_would_exhaust_a_dimensioned_side() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap();
    d.sketch_constrain(s, Length(2, 10.)).unwrap();
    let original = d.to_json();
    let rev = d.revision();
    let reason = d.sketch_fillet_corners(s, &[1, 4], 6.).unwrap_err();
    assert!(reason.contains("Corner 2 (Point 4)"), "{reason}");
    assert_eq!(d.to_json(), original);
    assert_eq!(d.revision(), rev);
}

#[test]
fn an_oversize_shared_radius_cannot_reverse_a_side_or_enlarge_the_rectangle() {
    let (mut d, s) = part();
    d.sketch_add(s, rect()).unwrap(); // 20 x 10; a shared radius of 6 cannot fit.
    let arc = d.sketch_fillet_corners(s, &[1, 2, 3, 4], 2.).unwrap();
    let (id, _) = d.sketch_geometry(s).unwrap().constraints.into_iter()
        .find(|(_, c)| matches!(c, Radius(a, _) if *a == arc)).unwrap();
    let before = d.to_json();
    assert!(d.sketch_set_dimension(s, id, 6.).is_err());
    assert_eq!(d.to_json(), before);
}

fn rounded_rectangle() -> (Document, ItemId, CurveId, u32) {
    let (mut doc, sketch) = part();
    doc.sketch_add(sketch, rect()).unwrap();
    let arc = doc.sketch_fillet_corners(sketch, &[1, 2, 3, 4], 2.).unwrap();
    let (driver, _) = doc.sketch_geometry(sketch).unwrap().constraints.into_iter()
        .find(|(_, c)| matches!(c, Radius(id, _) if *id == arc)).unwrap();
    (doc, sketch, arc, driver)
}

#[test]
fn a_second_radius_on_an_equal_arc_names_the_existing_driver_and_changes_nothing() {
    let (mut doc, sketch, arc, driver) = rounded_rectangle();
    let other = doc.sketch_geometry(sketch).unwrap().curves.into_iter()
        .find(|(id, curve)| *id != arc && matches!(curve, Curve::Arc { .. })).unwrap().0;
    let name = doc.sketch_constraint_name(sketch, driver).unwrap();
    let before = doc.to_json();
    let revision = doc.revision();
    let reason = doc.sketch_constrain(sketch, Radius(other, 2.)).unwrap_err();
    assert!(reason.contains("redundant") && reason.contains(&name), "{reason}");
    assert_eq!(doc.to_json(), before);
    assert_eq!(doc.revision(), revision);
    doc.sketch_set_dimension(sketch, driver, 3.).unwrap();
}

#[test]
fn a_shared_radius_resizes_an_equal_free_arc_along_with_the_rounded_corners() {
    let (mut doc, sketch, arc, driver) = rounded_rectangle();
    let other = doc.sketch_add_curve(sketch, LooseCurve::Arc {
        center: At([50., 0.]), start: At([52., 0.]), end: At([50., 2.]), clockwise: false,
    }).unwrap();
    doc.sketch_constrain(sketch, Equal(arc, other)).unwrap();
    doc.sketch_set_dimension(sketch, driver, 3.).unwrap();
    for (_, curve) in doc.sketch_geometry(sketch).unwrap().curves {
        if let Curve::Arc { center, start, end, .. } = curve {
            let c = point(&doc, sketch, center);
            for id in [start, end] {
                let p = point(&doc, sketch, id);
                near((c[0]-p[0]).hypot(c[1]-p[1]), 3., 1e-6);
            }
        }
    }
}

#[test]
fn an_equal_arc_can_take_its_coincident_endpoint_along_on_a_shared_radius_edit() {
    let (mut doc, sketch, driver_arc, driver) = rounded_rectangle();
    let arc = doc.sketch_add_curve(sketch, LooseCurve::Arc {
        center: At([50., 0.]), start: At([52., 0.]), end: At([50., 2.]), clockwise: false,
    }).unwrap();
    let line = doc.sketch_add_curve(sketch, line([52., 0.], [57., 0.])).unwrap();
    let Curve::Arc { center, start, .. } = curve(&doc, sketch, arc) else { unreachable!() };
    let Curve::Line { a, .. } = curve(&doc, sketch, line) else { unreachable!() };
    doc.sketch_constrain_many(sketch, &[Fix(center), Coincident(a, start), Equal(driver_arc, arc)]).unwrap();
    doc.sketch_set_dimension(sketch, driver, 3.).unwrap();
    let c = point(&doc, sketch, center);
    let p = point(&doc, sketch, a);
    near((c[0] - p[0]).hypot(c[1] - p[1]), 3., 1e-6);
}
