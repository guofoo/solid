#[path = "support/trim_check.rs"]
mod trim_check;
#[allow(unused_imports)]
use trim_check::Checked;
use solid_engine::{Constraint::*, Curve, Outline, Plane, Segment, P2};
use solid_model::{Document, ItemId, LooseCurve, SketchPoint::At, SketchRowDirection::*};
use std::f64::consts::PI;

fn part() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    (d, s)
}
fn drawing(d: &Document, s: ItemId) -> &solid_model::Sketch {
    let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else {
        panic!()
    };
    sk
}
fn xy(d: &Document, s: ItemId, p: u32) -> P2 {
    d.sketch_geometry(s)
        .unwrap()
        .points
        .into_iter()
        .find(|(id, _)| *id == p)
        .unwrap()
        .1
}
fn entity(d: &Document, s: ItemId, c: u32) -> Curve {
    d.sketch_geometry(s)
        .unwrap()
        .curves
        .into_iter()
        .find(|(id, _)| *id == c)
        .unwrap()
        .1
}
fn outline(d: &mut Document, s: ItemId, o: Outline) -> Vec<u32> {
    let id = d.try_sketch_add(s, o).unwrap();
    drawing(&d, s)
        .outlines
        .iter()
        .find(|(k, _)| *k == id)
        .unwrap()
        .1
        .clone()
}
fn circle(d: &mut Document, s: ItemId, center: P2, radius: f64) -> u32 {
    outline(d, s, Outline::Circle { center, radius })[0]
}
fn line(d: &mut Document, s: ItemId, a: P2, b: P2) -> u32 {
    d.sketch_add_path(s, a, &[Segment::Line { to: b }], &[]).unwrap()[0]
}
fn guide(d: &mut Document, s: ItemId, a: P2, b: P2) -> u32 {
    let c = d.sketch_add_curve(s, LooseCurve::Line { a: At(a), b: At(b) }).unwrap();
    let (a, b) = entity(d, s, c).ends().unwrap();
    d.sketch_constrain_many(s, &[Fix(a), Fix(b)]).unwrap();
    c
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} vs {b}");
}
fn point_near(a: P2, b: P2) {
    near(a[0], b[0]);
    near(a[1], b[1]);
}
fn roundtrip(d: &Document) {
    let opened = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(opened.to_json(), d.to_json());
}
fn history(d: &mut Document, before: &[solid_model::Item], name: &str) {
    let after = d.items().to_vec();
    assert_eq!(d.undo_description().as_deref(), Some(name));
    assert!(d.undo());
    assert_eq!(d.items(), before);
    assert_eq!(d.redo_description().as_deref(), Some(name));
    assert!(d.redo());
    assert_eq!(d.items(), after);
}

#[test]
fn diameter_is_a_driver_and_a_legacy_radius_stays_a_radius() {
    let (mut d, s) = part();
    let a = circle(&mut d, s, [1., 2.], 5.);
    let b = circle(&mut d, s, [22., 3.], 2.);
    let legacy = d.sketch_constrain(s, Radius(b, 2.)).unwrap();
    let legacy_file = d.to_json();
    let before = d.items().to_vec();
    let dim = d.sketch_constrain(s, Diameter(a, 10.)).unwrap();
    history(&mut d, &before, "Diameter");
    d.sketch_set_dimension(s, dim, 30.).unwrap();
    assert!(matches!(entity(&d,s,a),Curve::Circle{radius,..} if (radius-15.).abs()<1e-6));
    let revision = d.revision();
    assert!(d.sketch_constrain(s, Radius(a, 9.)).is_err());
    assert!(d.sketch_set_dimension(s, dim, -1.).is_err());
    assert_eq!(d.revision(), revision);
    roundtrip(&d);
    let old = Document::from_json(&legacy_file).unwrap();
    assert_eq!(old.sketch_constraint_name(s, legacy).unwrap(), "Radius 1 = 2 mm");
    assert_eq!(old.to_json(), legacy_file);
}

#[test]
fn centre_rectangle_preserves_its_centre_on_width_height_and_field_edits() {
    for center in [[0., 0.], [17., -9.]] {
        let (mut d, s) = part();
        let before = d.items().to_vec();
        let id = d
            .sketch_centre_rectangle(s, center, [100., 70.], None, true, &[])
            .unwrap();
        history(&mut d, &before, "Centre Rectangle");
        for (edge, initial, new) in [(1, 100., 120.), (2, 70., 85.)] {
            let dim = d.sketch_constrain(s, Length(edge, initial)).unwrap();
            d.sketch_set_dimension(s, dim, new).unwrap();
            point_near(xy(&d, s, 1), center);
            let bounds = d.sketch_outline(s, id).unwrap().bounds();
            point_near(std::array::from_fn(|j| (bounds[0][j] + bounds[1][j]) / 2.), center);
        }
        roundtrip(&d);
    }
    let (mut d, s) = part();
    let pin = circle(&mut d, s, [12., 13.], 2.);
    let shared = entity(&d, s, pin).center().unwrap();
    let o = d
        .sketch_centre_rectangle(s, [12., 13.], [4., 7.], Some(shared), false, &[])
        .unwrap();
    assert!(d.sketch_set(
        s,
        o,
        Outline::Rect {
            center: [12., 13.],
            size: [11., 6.]
        }
    ));
    point_near(xy(&d, s, shared), [12., 13.]);
    assert_eq!(d.sketch_geometry(s).unwrap().points.len(), 5);
}

#[test]
fn midpoint_on_a_sloped_line_works_in_a_regular_sketch_and_rejects_a_round() {
    let (mut d, s) = part();
    let c = circle(&mut d, s, [1., 1.], 1.);
    let p = entity(&d, s, c).center().unwrap();
    let l = guide(&mut d, s, [0., 0.], [12., 8.]);
    let before = d.items().to_vec();
    d.sketch_constrain(s, Midpoint(p, l)).unwrap();
    point_near(xy(&d, s, p), [6., 4.]);
    history(&mut d, &before, "Midpoint");
    assert!(d.sketch_constrain(s, Midpoint(p, c)).is_err());
}

#[test]
fn two_mirrors_produce_four_bosses_that_follow_a_move_and_diameter_edit() {
    let (mut d, s) = part();
    let c = circle(&mut d, s, [12., 7.], 2.);
    let x = guide(&mut d, s, [0., -20.], [0., 20.]);
    let y = guide(&mut d, s, [-20., 0.], [20., 0.]);
    let before = d.items().to_vec();
    let other = d.sketch_mirror(s, &[c], x).unwrap()[0];
    history(&mut d, &before, "Sketch Mirror");
    let lower = d.sketch_mirror(s, &[c, other], y).unwrap();
    let p = entity(&d, s, c).center().unwrap();
    d.sketch_move_point(s, p, [15., 8.]).unwrap();
    d.sketch_constrain(s, Diameter(c, 6.)).unwrap();
    for (k, at) in [c, other, lower[0], lower[1]]
        .into_iter()
        .zip([[15., 8.], [-15., 8.], [15., -8.], [-15., -8.]])
    {
        let Curve::Circle { center, radius } = entity(&d, s, k) else {
            panic!()
        };
        point_near(xy(&d, s, center), at);
        near(radius, 3.);
    }
    assert!(d.sketch_mirror(s, &[c], c).is_err());
    roundtrip(&d);
}

#[test]
fn a_mirrored_half_chain_shares_its_axis_endpoints_and_flips_its_arc() {
    let (mut d, s) = part();
    let axis = guide(&mut d, s, [0., -30.], [0., 30.]);
    let original = d
        .sketch_add_path(
            s,
            [0., -10.],
            &[
                Segment::Line { to: [8., -4.] },
                Segment::Arc {
                    through: [12., 2.],
                    to: [8., 8.],
                },
                Segment::Line { to: [0., 10.] },
            ],
            &[],
        )
        .unwrap();
    let mirror = d.sketch_mirror(s, &original, axis).unwrap();
    assert_eq!(mirror.len(), 3);
    assert_eq!(d.profile_of(s).unwrap().outlines.len(), 1);
    assert_eq!(drawing(&d, s).outline_marks(), (vec![], vec![]));
    roundtrip(&d);
}

#[test]
fn patterned_slots_share_each_instances_ends_and_follow_the_seed() {
    let (mut d, s) = part();
    let o = d.sketch_slot(s, [0., 0.], [10., 0.], 2.).unwrap();
    let edges = drawing(&d, s).outlines.iter().find(|(k, _)| *k == o).unwrap().1.clone();
    let before = d.items().to_vec();
    let copies = d.sketch_row(s, &edges, 5, 8., Y).unwrap();
    assert_eq!(copies.len(), 16);
    history(&mut d, &before, "Sketch Row");
    assert_eq!(d.profile_of(s).unwrap().outlines.len(), 5);
    let dim = d.sketch_constrain(s, Radius(edges[1], 1.)).unwrap();
    d.sketch_set_dimension(s, dim, 1.5).unwrap();
    for k in std::iter::once(edges[1]).chain(copies.iter().skip(1).step_by(4).copied()) {
        let Curve::Arc { center, start, .. } = entity(&d, s, k) else {
            panic!()
        };
        let (a, b) = (xy(&d, s, start), xy(&d, s, center));
        near((a[0] - b[0]).hypot(a[1] - b[1]), 1.5);
    }
    roundtrip(&d);
}

#[test]
fn row_directions_and_even_and_odd_rings_use_the_picked_geometry() {
    for direction in [X, Y, Line(2)] {
        let (mut d, s) = part();
        let c = circle(&mut d, s, [2., 3.], 1.);
        let axis = guide(&mut d, s, [0., 0.], [3., 4.]);
        assert_eq!(axis, 2);
        let copy = d.sketch_row(s, &[c], 2, -10., direction).unwrap()[0];
        let expected = match direction {
            X => [-8., 3.],
            Y => [2., -7.],
            Line(_) => [-4., -5.],
        };
        point_near(xy(&d, s, entity(&d, s, copy).center().unwrap()), expected);
        roundtrip(&d);
        assert!(d.sketch_row(s, &[c], 1, 10., X).is_err());
        assert!(d.sketch_row(s, &[c], 3, 0., X).is_err());
    }
    for n in [2, 3, 4, 5] {
        let (mut d, s) = part();
        let base = circle(&mut d, s, [12., 0.], 1.);
        let axis = guide(&mut d, s, [0., 0.], [0., 1.]);
        let p = entity(&d, s, axis).ends().unwrap().0;
        let copies = d.sketch_ring(s, &[base], n, p).unwrap();
        d.sketch_move_point(s, 1, [16., 0.]).unwrap();
        for (i, id) in copies.into_iter().enumerate() {
            let (sin, cos) = (2. * PI * (i + 1) as f64 / n as f64).sin_cos();
            point_near(xy(&d, s, entity(&d, s, id).center().unwrap()), [16. * cos, 16. * sin]);
        }
        roundtrip(&d);
    }
}

// Review E, S5: a spacing too small to tell the copies apart is refused like 0, in words,
// and leaves the sketch as it was. The solver's own tolerance (0.000001 mm) is the limit.
#[test]
fn a_row_spacing_too_small_to_tell_the_copies_apart_is_refused_like_zero() {
    for direction in [X, Y, Line(2)] {
        let (mut d, s) = part();
        let c = circle(&mut d, s, [2., 3.], 1.);
        guide(&mut d, s, [0., 0.], [3., 4.]);
        let before = d.items().to_vec();
        for spacing in [0., -0., 1e-300, -1e-300, 5e-7, -9.99e-7] {
            let error = d.sketch_row(s, &[c], 3, spacing, direction).unwrap_err();
            assert!(error.contains("0.000001 mm"), "{spacing}: {error}");
            assert_eq!(d.items(), before, "{spacing}");
        }
        for spacing in [1e-6, -1e-6, 0.001] {
            assert_eq!(d.sketch_row(s, &[c], 2, spacing, direction).unwrap().len(), 1, "{spacing}");
        }
    }
}

#[test]
fn trim_builds_the_keyhole_in_either_order_and_preserves_the_larger_piece() {
    for circle_first in [true, false] {
        let (mut d, s) = part();
        let c = circle(&mut d, s, [0., 0.], 10.);
        let edges = outline(
            &mut d,
            s,
            Outline::Rect {
                center: [14., 0.],
                size: [12., 24.],
            },
        );
        let left = edges[3];
        let cut = if circle_first { (c, [10., 0.]) } else { (left, [8., 0.]) };
        let before = d.items().to_vec();
        d.trim_checked(s, cut.0, cut.1).unwrap();
        history(&mut d, &before, "Trim");
        // Trim changes only the clicked curve (trim2, ruling C): the curve met stays whole
        // until its own overhang is clicked. Two clicks in either order.
        let second = if circle_first { left } else { c };
        d.trim_checked(s, second, if circle_first { [8., 0.] } else { [10., 0.] })
            .unwrap();
        assert!(matches!(entity(&d, s, c), Curve::Arc { .. }));
        assert_eq!(drawing(&d, s).outline_marks(), (vec![], vec![]));
        let f = d.extrude(s, 10.).unwrap();
        let area = 100. * PI + 288. - (100. * 0.8_f64.acos() - 48.);
        near(d.volume_of(f).unwrap(), area * 10.);
        roundtrip(&d);
    }
}

#[test]
fn trim_reports_lost_drivers_refuses_tangencies_and_splits_multiple_lines() {
    let (mut d, s) = part();
    let base = line(&mut d, s, [0., 0.], [30., 0.]);
    let cut1 = line(&mut d, s, [5., -2.], [5., 2.]);
    let cut2 = line(&mut d, s, [20., -3.], [20., 3.]);
    d.sketch_constrain_many(
        s,
        &[Length(base, 30.), Horizontal(base), Vertical(cut1), Vertical(cut2)],
    )
    .unwrap();
    let result = d.trim_checked(s, base, [10., 0.]).unwrap();
    assert_eq!(result, "Trimmed Line 1 between Line 2 and Line 3. Removed Length 1 = 30 mm (the length of Line 1, which was cut).");
    let (a, b) = entity(&d, s, base).ends().unwrap();
    point_near(xy(&d, s, a), [20., 0.]);
    point_near(xy(&d, s, b), [30., 0.]);
    roundtrip(&d);
    let (mut d, s) = part();
    let c = circle(&mut d, s, [0., 0.], 10.);
    line(&mut d, s, [-20., 10.], [20., 10.]);
    let before = d.to_json();
    // A touch is a meeting now (trim2), but a circle met at one place only has no piece to cut.
    let why = d.trim_checked(s, c, [5., 8.]).unwrap_err();
    assert!(why.contains("at one place only"), "{why}");
    assert_eq!(before, d.to_json());
}

#[test]
fn offset_rounds_share_a_centre_and_keep_their_signed_gap_after_resizing() {
    for distance in [3., -3.] {
        let (mut d, s) = part();
        let c = circle(&mut d, s, [10., -3.], 10.);
        let dim = d.sketch_constrain(s, Diameter(c, 20.)).unwrap();
        let before = d.items().to_vec();
        let copy = d.sketch_offset(s, &[c], distance).unwrap()[0];
        history(&mut d, &before, "Sketch Offset");
        d.sketch_set_dimension(s, dim, 28.).unwrap();
        let Curve::Circle { center, radius } = entity(&d, s, copy) else {
            panic!()
        };
        near(radius, 14. + distance);
        assert_eq!(center, entity(&d, s, c).center().unwrap());
        roundtrip(&d);
        if distance < 0. {
            let before = d.to_json();
            assert!(d.sketch_set_dimension(s, dim, 2.).is_err());
            assert_eq!(d.to_json(), before);
        }
        assert!(d.sketch_offset(s, &[c], -100.).is_err());
    }
}

#[test]
fn offset_polygons_and_open_chains_keep_mitres_and_square_ends() {
    let (mut d, s) = part();
    let rect = outline(
        &mut d,
        s,
        Outline::Rect {
            center: [0., 0.],
            size: [20., 10.],
        },
    );
    let dim = d.sketch_constrain(s, Length(rect[0], 20.)).unwrap();
    let outer = d.sketch_offset(s, &rect, 2.).unwrap();
    assert_eq!(d.profile_of(s).unwrap().outlines.len(), 2);
    d.sketch_set_dimension(s, dim, 24.).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    let [[l, b], [r, t]] = g.outline(&outer).unwrap().bounds();
    near(r - l, 28.);
    near(t - b, 14.);
    roundtrip(&d);
    let (mut d, s) = part();
    let edges = d
        .sketch_add_path(
            s,
            [0., 0.],
            &[Segment::Line { to: [20., 0.] }, Segment::Line { to: [20., 10.] }],
            &[],
        )
        .unwrap();
    let copies = d.sketch_offset(s, &edges, 2.).unwrap();
    let (a, joint) = entity(&d, s, copies[0]).ends().unwrap();
    let (same, b) = entity(&d, s, copies[1]).ends().unwrap();
    assert_eq!(same, joint);
    point_near(xy(&d, s, a), [0., 2.]);
    point_near(xy(&d, s, joint), [18., 2.]);
    point_near(xy(&d, s, b), [18., 10.]);
    assert!(d.sketch_offset(s, &[edges[0], copies[0]], 2.).is_err());
    roundtrip(&d);
}

#[test]
fn offset_accepts_a_slot_and_an_open_arc_and_refuses_a_collapsed_arc() {
    let (mut d, s) = part();
    d.sketch_slot(s, [0., 0.], [12., 0.], 6.).unwrap();
    let edges = drawing(&d, s).outlines[0].1.clone();
    let copies = d.sketch_offset(s, &edges, 2.).unwrap();
    let [[l, b], [r, t]] = d.sketch_geometry(s).unwrap().outline(&copies).unwrap().bounds();
    near(r - l, 22.);
    near(t - b, 10.);
    assert!(d.sketch_offset(s, &edges, -4.).is_err());
    roundtrip(&d);
    let (mut d, s) = part();
    let arc = d
        .sketch_add_path(
            s,
            [5., 0.],
            &[Segment::Arc {
                through: [3., 4.],
                to: [0., 5.],
            }],
            &[],
        )
        .unwrap();
    let c = d.sketch_offset(s, &arc, 1.).unwrap()[0];
    let (a, b) = entity(&d, s, c).ends().unwrap();
    point_near(xy(&d, s, a), [4., 0.]);
    point_near(xy(&d, s, b), [0., 4.]);
    roundtrip(&d);
}

#[test]
fn split_rounds_keep_contacts_on_the_surviving_arc_and_release_the_rest() {
    let (mut d, s) = part();
    let c = circle(&mut d, s, [0., 0.], 10.);
    let support = d
        .sketch_add_curve(
            s,
            LooseCurve::Line {
                a: At([-10., 0.]),
                b: At([10., 0.]),
            },
        )
        .unwrap();
    let (kept, lost) = entity(&d, s, support).ends().unwrap();
    let relations = d
        .sketch_constrain_many(s, &[PointOn(kept, c), PointOn(lost, c), Diameter(c, 20.)])
        .unwrap();
    line(&mut d, s, [8., -12.], [8., 12.]);
    // The construction line cuts as a drawn curve does (trim2, ruling D): its end at (10, 0)
    // is a place where the curves meet, so a click there is refused.
    assert!(d.trim_checked(s, c, [10., 0.]).unwrap_err().contains("away from the place where the curves meet"));
    let msg = d.trim_checked(s, c, [10. * 20f64.to_radians().cos(), 10. * 20f64.to_radians().sin()]).unwrap();
    assert_eq!(msg, format!("Trimmed Circle 1 between Line 1 and Line 2. Removed Point on: Point {lost}, Circle 1 (Point {lost} is now an end of the piece it lay on, which holds it there)."));
    let g = d.sketch_geometry(s).unwrap();
    // A point on the circle stays a point on it (trim2, finding 10: it was turned into a contact).
    assert!(g.constraints.contains(&(relations[0], PointOn(kept, c))));
    assert!(!g.constraints.iter().any(|(k, _)| *k == relations[1]));
    assert!(entity(&d, s, c).ends().is_some_and(|(a, b)| a == lost || b == lost));
    // A diameter stays a diameter on the arc (trim2; it was turned into a radius).
    assert!(g.constraints.contains(&(relations[2], Diameter(c, 20.))));
    roundtrip(&d);
}

#[test]
fn trim_two_intersecting_circles_into_one_extrudable_outline() {
    let (mut d, s) = part();
    let a = circle(&mut d, s, [0., 0.], 10.);
    let b = circle(&mut d, s, [12., 0.], 10.);
    d.trim_checked(s, a, [10., 0.]).unwrap();
    // The second circle stays whole until it is clicked (trim2, ruling C).
    assert!(matches!(entity(&d, s, b), Curve::Circle { .. }));
    d.trim_checked(s, b, [2., 0.]).unwrap();
    let f = d.extrude(s, 2.).unwrap();
    let area = 200. * PI - 2. * (100. * 0.6_f64.acos() - 6. * 8.);
    near(d.volume_of(f).unwrap(), 2. * area);
    roundtrip(&d);
}

#[test]
fn a_corner_angle_follows_the_short_piece_when_a_long_side_is_split() {
    use solid_model::DrawRelation::Shared;
    let (mut d, s) = part();
    let long = line(&mut d, s, [0., 0.], [40., 0.]);
    let p = entity(&d, s, long).ends().unwrap().0;
    let up = d
        .sketch_add_path(s, [0., 0.], &[Segment::Line { to: [0., 20.] }], &[Shared(0, p)])
        .unwrap()[0];
    let angle = d.sketch_constrain(s, Angle(long, up, 90.)).unwrap();
    line(&mut d, s, [5., -2.], [5., 3.]);
    line(&mut d, s, [12., -3.], [12., 4.]);
    d.trim_checked(s, long, [9., 0.]).unwrap();
    let (_, Angle(short, other, value)) = d
        .sketch_geometry(s)
        .unwrap()
        .constraints
        .into_iter()
        .find(|(k, _)| *k == angle)
        .unwrap()
    else {
        panic!()
    };
    assert_ne!(short, long);
    assert_eq!(other, up);
    near(value, 90.);
    assert_eq!(entity(&d, s, short).ends().unwrap().0, p);
    roundtrip(&d);
}

#[test]
fn mirroring_a_semicircle_about_its_diameter_closes_it() {
    let (mut d, s) = part();
    let axis = guide(&mut d, s, [-20., 0.], [20., 0.]);
    let half = d
        .sketch_add_path(
            s,
            [-5., 0.],
            &[Segment::Arc {
                through: [0., 5.],
                to: [5., 0.],
            }],
            &[],
        )
        .unwrap();
    d.sketch_mirror(s, &half, axis).unwrap();
    let f = d.extrude(s, 2.).unwrap();
    near(d.volume_of(f).unwrap(), 50. * PI);
}

#[test]
fn a_circle_field_edit_propagates_its_full_size_through_mirror_and_offset() {
    let (mut d, s) = part();
    let o = d
        .try_sketch_add(
            s,
            Outline::Circle {
                center: [9., 1.],
                radius: 2.,
            },
        )
        .unwrap();
    let c = drawing(&d, s).outlines[0].1[0];
    let axis = guide(&mut d, s, [0., -20.], [0., 20.]);
    let mirror = d.sketch_mirror(s, &[c], axis).unwrap()[0];
    let offset = d.sketch_offset(s, &[c], 1.5).unwrap()[0];
    assert!(d.sketch_set(
        s,
        o,
        Outline::Circle {
            center: [12., 3.],
            radius: 5.
        }
    ));
    for (k, p, r) in [(c, [12., 3.], 5.), (mirror, [-12., 3.], 5.), (offset, [12., 3.], 6.5)] {
        let Curve::Circle { center, radius } = entity(&d, s, k) else {
            panic!()
        };
        point_near(xy(&d, s, center), p);
        near(radius, r);
    }
    roundtrip(&d);
}

/// Trim joins nothing it did not cut (trim2, round four, ruling 3; review T's second replay,
/// finding 4): the ends that other lines merely start at where the piece went stay their own.
/// Main welded them into one point.
#[test]
fn trimming_a_line_joins_none_of_the_ends_drawn_at_its_boundary() {
    let (mut d, s) = part();
    let old = line(&mut d, s, [0., 0.], [20., 0.]);
    let other = line(&mut d, s, [0., 0.], [0., 5.]);
    let extra = line(&mut d, s, [-2., -2.], [0., 0.]);
    let (p, _) = entity(&d, s, old).ends().unwrap();
    let (q, r) = (entity(&d, s, other).ends().unwrap().0, entity(&d, s, extra).ends().unwrap().1);
    assert!(p != q && q != r && p != r);
    line(&mut d, s, [6., -5.], [6., 5.]);
    d.trim_checked(s, old, [3., 0.]).unwrap();
    assert_eq!(entity(&d, s, other).ends().unwrap().0, q);
    assert_eq!(entity(&d, s, extra).ends().unwrap().1, r);
    point_near(xy(&d, s, q), [0., 0.]);
    point_near(xy(&d, s, r), [0., 0.]);
    roundtrip(&d);
}

#[test]
fn sweep_uses_the_drawn_rail_even_beside_construction_guides_after_reopen() {
    let (mut d, s) = part();
    d.sketch_centre_rectangle(s, [10., 15.], [10., 8.], None, false, &[])
        .unwrap();
    assert!(d.sketch_paths(s).is_empty());
    let rail = line(&mut d, s, [20., 0.], [40., 0.]);
    assert_eq!(d.sketch_paths(s), [vec![rail]]);
    let opened = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(opened.sketch_paths(s), [vec![rail]]);
}

#[test]
fn sketch_more_on_a_reference_plane_writes_the_lowest_sufficient_file_version() {
    use solid_model::{PlaneSupport, ReferencePlane};
    let mut d = Document::new();
    let plane = d
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Base(Plane::Xy),
                offset: 12.,
            },
            vec![],
        )
        .unwrap();
    let s = d.add_sketch_on_plane(plane).unwrap();
    let circle = circle(&mut d, s, [0., 0.], 7.);
    let f = d.extrude(s, 4.).unwrap();
    let plain = d.to_json();
    let ver = |file: &str| -> u32 {
        file.lines()
            .find(|line| line.contains("\"version\":"))
            .unwrap()
            .split(':')
            .last()
            .unwrap()
            .trim()
            .trim_end_matches(',')
            .parse()
            .unwrap()
    };
    assert_eq!(ver(&plain), 19);
    let k = d.sketch_constrain(s, Diameter(circle, 14.)).unwrap();
    let saved = d.to_json();
    assert!(ver(&saved) > ver(&plain));
    let mut read = Document::from_json(&saved).unwrap();
    assert!(read.set_plane_offset(plane, 20.));
    read.sketch_set_dimension(s, k, 20.).unwrap();
    near(read.volume_of(f).unwrap(), 400. * PI);
    assert!(read.sketch_unconstrain(s, k));
    assert_eq!(ver(&read.to_json()), ver(&plain));
    roundtrip(&read);
}

#[test]
fn a_trimmed_side_keeps_its_named_face_on_the_longer_survivor() {
    use solid_engine::{Engine, MeshEngine};
    let (mut d, s) = part();
    let edges = outline(
        &mut d,
        s,
        Outline::Rect {
            center: [0., 0.],
            size: [60., 40.],
        },
    );
    let body = d.extrude(s, 10.).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&d.tagged_solid_of(body).unwrap()).unwrap();
    let position = [15., -20., 5.];
    let normal = [0., -1., 0.];
    let name = mesh
        .face_name(mesh.face_at(position, normal).unwrap() as usize)
        .unwrap()
        .clone();
    let replacement = d
        .sketch_add_path(
            s,
            [-20., -20.],
            &[Segment::Line { to: [-18., -25.] }, Segment::Line { to: [-10., -20.] }],
            &[],
        )
        .unwrap();
    d.trim_checked(s, edges[0], [-15., -20.]).unwrap();
    let mesh = engine.build(&d.tagged_solid_of(body).unwrap()).unwrap();
    assert!(mesh.exact);
    near(mesh.volume, 24250.);
    assert_eq!(
        mesh.named_face_index(&name).unwrap(),
        mesh.face_at(position, normal).unwrap() as usize
    );
    assert!(drawing(&d, s).outlines[0].1.contains(&replacement[0]));
    roundtrip(&d);
}

#[path = "sketch_more/pattern_direction.rs"]
mod pattern_direction;

#[test]
fn mirror_about_a_drawing_line_follows_the_seed_and_preserves_the_axis() {
    let (mut d, s) = part();
    let c = circle(&mut d, s, [12., 7.], 2.);
    let axis = line(&mut d, s, [2., 2.], [20., 20.]);
    let (u, v) = entity(&d, s, axis).ends().unwrap();
    d.sketch_constrain_many(s, &[Fix(u), Fix(v)]).unwrap();
    let rev = d.revision();
    for invalid in [(vec![c, axis], axis), (vec![axis], c)] {
        assert!(d.sketch_mirror(s, &invalid.0, invalid.1).is_err());
        assert_eq!(d.revision(), rev);
    }
    let before = d.items().to_vec();
    let copy = d.sketch_mirror(s, &[c], axis).unwrap()[0];
    history(&mut d, &before, "Sketch Mirror");
    let p = entity(&d, s, c).center().unwrap();
    d.sketch_move_point(s, p, [17., 9.]).unwrap();
    point_near(xy(&d, s, entity(&d, s, copy).center().unwrap()), [9., 17.]);
    assert!(!drawing(&d, s).is_construction(axis));
    roundtrip(&d);
}

#[path = "sketch_more/editable_patterns.rs"]
mod editable_patterns;
