use super::*;
use solid_model::{SketchDatum, SketchPatternLayout};

fn row(count: [usize; 2], spacing: P2) -> SketchPatternLayout {
    SketchPatternLayout::Row {
        direction: X,
        count,
        spacing,
    }
}

#[test]
fn point_rows_and_mixed_rings_keep_points_separate_from_curve_centres_and_guides() {
    use solid_model::SketchPatternMember::{Curve as C, Point as P};
    let (mut doc, sketch) = part();
    let point = doc.sketch_add_point(sketch, [12., -5.], &[]).unwrap();
    let seed = circle(&mut doc, sketch, [8., 7.], 1.5);
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let ring = |count| SketchPatternLayout::Ring { count, pivot };
    let copies = doc.create_sketch_pattern_members(sketch, &[P(point), C(seed)], ring(3)).unwrap();
    assert_eq!(doc.sketch_hole_points(sketch).len(), 3);
    assert_eq!(doc.profile_of(sketch).unwrap().outlines.len(), 3);
    let [C(_), P(rock), C(_), P(_)] = copies[..] else { panic!("{copies:?}"); };
    assert_eq!(drawing(&doc, sketch).pattern_for_member(P(rock)).unwrap().id(), copies[0]);
    let grown = doc.edit_sketch_pattern_members(sketch, copies[0], ring(4)).unwrap();
    assert_eq!(grown[..4], copies);
    assert_eq!(doc.sketch_hole_points(sketch).len(), 4);
    assert_eq!(doc.profile_of(sketch).unwrap().outlines.len(), 4);
    let revision = doc.revision();
    assert!(doc.sketch_remove_points(sketch, &[rock]).unwrap_err().contains("linked point pattern"));
    assert_eq!(doc.revision(), revision);
    roundtrip(&doc);

    let row_seed = doc.sketch_add_point(sketch, [33., 25.], &[]).unwrap();
    let copies = doc.create_sketch_pattern_members(sketch, &[P(row_seed)], row([3, 2], [5., -6.])).unwrap();
    assert_eq!(copies.len(), 5);
    let [P(first), P(_), ..] = copies[..] else { panic!("{copies:?}"); };
    point_near(xy(&doc, sketch, first), [38., 25.]);
    let members = doc.edit_sketch_pattern_members(sketch, P(first), row([4, 2], [4., -8.])).unwrap();
    assert!(copies.iter().all(|member| members.contains(member)));
    point_near(xy(&doc, sketch, first), [37., 25.]);
    roundtrip(&doc);
}

#[test]
fn a_saved_grid_grows_and_shrinks_with_stable_copy_and_cap_ids() {
    let (mut doc, sketch) = part();
    let seed = circle(&mut doc, sketch, [-59., 18.], 3.);
    let start = row([5, 4], [12., -12.]);
    let original = doc.create_sketch_pattern(sketch, &[seed], start).unwrap();
    assert_eq!(original.len(), 19);
    assert_eq!(doc.profile_of(sketch).unwrap().outlines.len(), 20);
    let before = doc.to_json();
    assert!(before.contains(r#""version": 31"#));
    let mut doc = Document::from_json(&before).unwrap();
    assert_eq!(doc.to_json(), before);
    let pattern = drawing(&doc, sketch).sketch_pattern(seed).unwrap().id();
    let cap = |doc: &Document, id| {
        drawing(doc, sketch)
            .outlines
            .iter()
            .find(|(_, curves)| curves == &[id])
            .unwrap()
            .0
    };
    let first_cap = cap(&doc, original[0]);
    let grown = doc
        .edit_sketch_pattern(sketch, pattern, row([6, 4], [12., -12.]))
        .unwrap();
    assert_eq!(doc.profile_of(sketch).unwrap().outlines.len(), 24);
    assert_eq!(grown.len(), 23);
    assert!(original.iter().all(|id| grown.contains(id)));
    assert_eq!(cap(&doc, grown[0]), first_cap);
    assert_eq!(
        drawing(&doc, sketch)
            .sketch_pattern(grown[21])
            .unwrap()
            .id(),
        pattern
    );

    let checkpoint = doc.items().to_vec();
    let shrunk = doc
        .edit_sketch_pattern(sketch, pattern, row([3, 2], [14., -11.]))
        .unwrap();
    assert_eq!(doc.profile_of(sketch).unwrap().outlines.len(), 6);
    assert_eq!(shrunk, [grown[0], grown[1], grown[5], grown[6], grown[7]]);
    for (&curve, expected) in
        shrunk
            .iter()
            .zip([[-45., 18.], [-31., 18.], [-59., 7.], [-45., 7.], [-31., 7.]])
    {
        point_near(
            xy(&doc, sketch, entity(&doc, sketch, curve).center().unwrap()),
            expected,
        );
    }
    assert_eq!(
        doc.sketch_geometry(sketch).unwrap().constraints.len(),
        3 * shrunk.len()
    );
    history(&mut doc, &checkpoint, "Edit Sketch Row");
    roundtrip(&doc);
    let revision = doc.revision();
    assert!(doc
        .edit_sketch_pattern(sketch, pattern, row([100, 4], [12., -11.]))
        .is_err());
    assert!(doc
        .edit_sketch_pattern(sketch, pattern, row([3, 2], [12., 0.]))
        .is_err());
    assert_eq!(doc.revision(), revision);
}

#[test]
fn a_line_directed_grid_keeps_the_perpendicular_step_when_its_direction_moves() {
    let (mut doc, sketch) = part();
    let seed = circle(&mut doc, sketch, [16., 10.], 2.);
    let direction = doc
        .sketch_add_curve(
            sketch,
            LooseCurve::Line {
                a: At([0., 0.]),
                b: At([3., 4.]),
            },
        )
        .unwrap();
    let (start, end) = entity(&doc, sketch, direction).ends().unwrap();
    doc.sketch_constrain(sketch, Fix(start)).unwrap();
    let layout = |spacing| SketchPatternLayout::Row {
        direction: Line(direction),
        count: [2, 2],
        spacing,
    };
    let first = doc
        .create_sketch_pattern(sketch, &[seed], layout([-10., 5.]))
        .unwrap();
    let center = |doc: &Document, id| xy(doc, sketch, entity(doc, sketch, id).center().unwrap());
    point_near(center(&doc, first[0]), [10., 2.]);
    point_near(center(&doc, first[1]), [12., 13.]);
    let copy = doc
        .edit_sketch_pattern(sketch, first[0], layout([5., -10.]))
        .unwrap();
    assert_eq!(copy, first);
    point_near(center(&doc, first[2]), [27., 8.]);
    doc.sketch_move_point(sketch, end, [0., 5.]).unwrap();
    let [x, y] = center(&doc, seed);
    point_near(center(&doc, first[2]), [x + 10., y + 5.]);
    roundtrip(&doc);
}

#[test]
fn a_fixed_copy_keeps_its_position_when_count_changes_and_refuses_a_move() {
    let (mut doc, sketch) = part();
    let seed = circle(&mut doc, sketch, [12., 4.], 2.);
    let copies = doc.sketch_row(sketch, &[seed], 3, 10., X).unwrap();
    let point = entity(&doc, sketch, copies[0]).center().unwrap();
    doc.sketch_constrain(sketch, Fix(point)).unwrap();
    doc.edit_sketch_pattern(sketch, copies[0], row([4, 1], [10., 10.]))
        .unwrap();
    assert_eq!(xy(&doc, sketch, point), [22., 4.]);
    let rev = doc.revision();
    assert!(doc
        .edit_sketch_pattern(sketch, copies[0], row([4, 1], [15., 10.]))
        .unwrap_err()
        .contains("Remove Fix"));
    assert_eq!(doc.revision(), rev);
}

#[test]
fn a_ring_count_changes_across_even_and_odd_counts_and_keeps_surviving_copies() {
    let (mut doc, sketch) = part();
    let seed = circle(&mut doc, sketch, [20., 0.], 2.);
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let layout = |count| SketchPatternLayout::Ring { count, pivot };
    let first = doc.sketch_ring(sketch, &[seed], 4, pivot).unwrap();
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    for count in [5, 2, 6] {
        let copies = doc
            .edit_sketch_pattern(sketch, first[0], layout(count))
            .unwrap();
        assert_eq!(copies.len(), count - 1);
        assert_eq!(copies[0], first[0]);
        for (i, &curve) in copies.iter().enumerate() {
            let a = 2. * PI * (i + 1) as f64 / count as f64;
            point_near(
                xy(&doc, sketch, entity(&doc, sketch, curve).center().unwrap()),
                [20. * a.cos(), 20. * a.sin()],
            );
        }
        roundtrip(&doc);
    }
}

#[test]
fn editing_a_ring_keeps_the_origin_anchor_used_by_a_second_ring() {
    let (mut doc, sketch) = part();
    let inner = circle(&mut doc, sketch, [20., 0.], 2.);
    let outer = circle(&mut doc, sketch, [40., 0.], 2.);
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let first = doc.sketch_ring(sketch, &[inner], 3, pivot).unwrap()[0];
    let pole = doc
        .sketch_geometry(sketch)
        .unwrap()
        .constraints
        .iter()
        .find_map(|(_, c)| match *c {
            Coincident(p, q) if q == pivot => Some(p),
            _ => None,
        })
        .unwrap();
    let second = doc.sketch_ring(sketch, &[outer], 2, pole).unwrap()[0];
    doc.edit_sketch_pattern(sketch, first, SketchPatternLayout::Ring { count: 2, pivot })
        .unwrap();
    let _ = doc.sketch_move_point(sketch, pole, [5., 5.]);
    assert_eq!(xy(&doc, sketch, pole), [0.; 2]);
    let copies = doc
        .edit_sketch_pattern(
            sketch,
            second,
            SketchPatternLayout::Ring {
                count: 5,
                pivot: pole,
            },
        )
        .unwrap();
    let center = entity(&doc, sketch, copies[0]).center().unwrap();
    point_near(
        xy(&doc, sketch, center),
        [40. * (0.4 * PI).cos(), 40. * (0.4 * PI).sin()],
    );
    roundtrip(&doc);
}

#[test]
fn a_legacy_row_reopens_with_the_same_links_and_geometry() {
    let (mut doc, sketch) = part();
    let seed = circle(&mut doc, sketch, [16., 10.], 2.);
    doc.sketch_row(sketch, &[seed], 4, 8., Y).unwrap();
    let saved = doc.to_json();
    let (prefix, patterns) = saved.split_once(r#""patterns": "#).unwrap();
    let (_, sketch_data) = patterns.split_once(r#""next_ids": "#).unwrap();
    let legacy = format!(r#"{prefix}"next_ids": {sketch_data}"#)
        .replace(r#""version": 31"#, r#""version": 21"#);
    let mut legacy = Document::from_json(&legacy).unwrap();
    assert_eq!(legacy.sketch_geometry(sketch), doc.sketch_geometry(sketch));
    assert!(drawing(&legacy, sketch).sketch_pattern(seed).is_none());
    legacy
        .sketch_move_point(
            sketch,
            entity(&doc, sketch, seed).center().unwrap(),
            [30., 8.],
        )
        .unwrap();
    for (i, (_, curve)) in legacy
        .sketch_geometry(sketch)
        .unwrap()
        .curves
        .into_iter()
        .enumerate()
    {
        point_near(
            xy(&legacy, sketch, curve.center().unwrap()),
            [30., 8. + (i as f64) * 8.],
        );
    }
}
