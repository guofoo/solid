//! Review J's dimension scans and the corresponding sketch point moves.
use solid_engine::{Constraint, Engine, MeshEngine, Outline, Plane, Segment, P2};
use solid_model::{Document, ItemId, SketchPatternLayout, SketchPatternMember, SketchRowDirection};

const BEFORE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid");
const OFF_AXIS: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift.solid");
const CHANNEL: &str = include_str!("../../../docs/notes/2026-12-02/by-hand-5/channel.solid");
const TOLERANCE: f64 = 1e-7;

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= TOLERANCE, "{a} differs from {b}");
}

fn near_point(a: P2, b: P2) {
    near(a[0], b[0]);
    near(a[1], b[1]);
}

fn point(doc: &Document, sketch: ItemId, point: u32) -> P2 {
    doc.sketch_geometry(sketch).unwrap().points.into_iter().find(|r| r.0 == point).unwrap().1
}

// Test every original probe value, then both sides of each band at 0.01 mm.
fn steps(tenths: std::ops::RangeInclusive<i32>, bands: &[(i32, i32)]) -> Vec<i32> {
    let mut steps: Vec<_> = tenths.map(|i| i * 10).collect();
    for &(low, high) in bands { steps.extend((low - 10)..=(high + 10)); }
    steps.sort_unstable();
    steps.dedup();
    steps
}

fn scan(label: &str, text: &str, sketch: ItemId, values: Vec<i32>) {
    let initial = Document::from_json(text).unwrap();
    let g = initial.sketch_geometry(sketch).unwrap();
    let &(id, driver) = g.constraints.iter().find(|(_, c)|
        matches!(c, Constraint::DiameterToLine(..) | Constraint::DistanceToLine(..))).unwrap();
    let (p, curve, factor) = match driver {
        Constraint::DiameterToLine(p, c, _) => (p, c, 0.5),
        Constraint::DistanceToLine(p, c, _) => (p, c, 1.),
        _ => unreachable!(),
    };
    let (a, b) = g.curves.iter().find(|r| r.0 == curve).unwrap().1.ends().unwrap();
    let a_at = point(&initial, sketch, a);
    let b_at = point(&initial, sketch, b);
    let start = point(&initial, sketch, p);
    let side = (start[1] - a_at[1]).signum();
    for &value in &values {
        let value = f64::from(value) / 100.;
        let mut doc = Document::from_json(text).unwrap();
        doc.sketch_set_dimension(sketch, id, value)
            .unwrap_or_else(|e| panic!("{label}, {value} mm: {e}"));
        near_point(point(&doc, sketch, a), a_at);
        near_point(point(&doc, sketch, b), b_at);
        near(point(&doc, sketch, p)[1], a_at[1] + side * factor * value);
        assert!(doc.sketch_motion_notices().is_empty(), "{label}, {value} mm");
    }
    println!("{label}: {0}/{0} values held", values.len());
}

#[test]
fn review_j_axis_scan() {
    scan("on-axis", BEFORE, 1, steps(100..=500, &[(2260, 2390)]));
    scan("off-axis", OFF_AXIS, 1, steps(200..=600, &[(2610, 2740), (3260, 3390)]));
}

fn loose_line(doc: &mut Document, sketch: ItemId, a: P2, b: P2) -> u32 {
    doc.sketch_add_path(sketch, a, &[Segment::Line { to: b }], &[]).unwrap();
    doc.sketch_geometry(sketch).unwrap().curves.last().unwrap().0
}

#[test]
fn review_j_axis_scan_fresh() {
    for (diameter, label, extent, bands) in [
        (true, "fresh diameter", 140..=400, [(1610, 1740), (2260, 2390)]),
        (false, "fresh radius", 40..=300, [(810, 870), (1130, 1190)]),
    ] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(sketch, Outline::Rect { center: [0., 6.], size: [40., 8.] }).unwrap();
        let axis = loose_line(&mut doc, sketch, [-40., 0.], [40., 0.]);
        doc.sketch_constrain(sketch, Constraint::Horizontal(axis)).unwrap();
        let g = doc.sketch_geometry(sketch).unwrap();
        let top = g.points.iter().find(|r| r.1 == [-20., 10.]).unwrap().0;
        let driver = if diameter { Constraint::DiameterToLine(top, axis, 20.) } else { Constraint::DistanceToLine(top, axis, 10.) };
        doc.sketch_constrain(sketch, driver).unwrap();
        scan(label, &doc.to_json(), sketch, steps(extent, &bands));
    }
}

#[test]
fn two_diameters_can_each_cross_the_bands_on_a_slanted_offset_line() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    let axis = loose_line(&mut doc, sketch, [11., -6.], [41., 34.]);
    let a = doc.sketch_add_point(sketch, [3., 0.], &[]).unwrap();
    let b = doc.sketch_add_point(sketch, [2., 15.], &[]).unwrap();
    let first = doc.sketch_constrain(sketch, Constraint::DiameterToLine(a, axis, 20.)).unwrap();
    let second = doc.sketch_constrain(sketch, Constraint::DiameterToLine(b, axis, 39.6)).unwrap();
    let text = doc.to_json();
    for (driver, p, start) in [(first, a, 20.), (second, b, 39.6)] {
        for delta in -400..=400 {
            let mut doc = Document::from_json(&text).unwrap();
            let value = start + f64::from(delta) / 100.;
            doc.sketch_set_dimension(sketch, driver, value).unwrap();
            near_point(point(&doc, sketch, 1), [11., -6.]);
            near_point(point(&doc, sketch, 2), [41., 34.]);
            let [x,y] = point(&doc, sketch, p);
            near((0.6 * (y + 6.) - 0.8 * (x - 11.)).abs() * 2., value);
        }
    }
}

#[test]
fn an_unavoidable_axis_move_names_the_centreline_and_the_bores_change() {
    let mut doc = Document::from_json(OFF_AXIS).unwrap();
    doc.sketch_constrain(1, Constraint::Fix(4)).unwrap();
    doc.sketch_set_dimension(1, 6, 31.5).unwrap();
    near(point(&doc, 1, 1)[1], -5.75);
    assert_eq!(doc.sketch_motion_notices(), ["Line 1, a centreline, moved 0.75 mm to make room for Diameter 1. Fix it to hold it."]);
    assert_eq!(doc.revolve_notices(), [(2, "The centreline moved. This revolve's bore changed size")]);
    assert!(doc.undo());
    near(point(&doc, 1, 1)[1], -5.);
    assert_eq!(doc.sketch_motion_notices(), ["Line 1, a centreline, moved back 0.75 mm when Diameter 1 was restored."]);
    assert_eq!(doc.revolve_notices().len(), 1);
    assert!(doc.redo());
    near(point(&doc, 1, 1)[1], -5.75);
    assert_eq!(doc.sketch_motion_notices(), ["Line 1, a centreline, moved 0.75 mm to make room for Diameter 1. Fix it to hold it."]);
    assert_eq!(doc.revolve_notices().len(), 1);
    doc.rename(2, "Turned shaft");
    assert!(doc.sketch_motion_notices().is_empty());
}

#[test]
fn the_reviewed_dimensions_build_exact_volumes() {
    let mut engine = MeshEngine::new();
    for (text, diameter, inner_radius) in [(BEFORE, 23., 0.), (OFF_AXIS, 33., 5.), (OFF_AXIS, 26.5, 5.)] {
        let mut doc = Document::from_json(text).unwrap();
        doc.sketch_set_dimension(1, 6, diameter).unwrap();
        let body = engine.build(&doc.tagged_solid_of(2).unwrap()).unwrap();
        assert!(body.exact);
        let expected = 40. * std::f64::consts::PI * ((0.5 * diameter).powi(2) - inner_radius * inner_radius);
        assert!((body.volume - expected).abs() <= 0.0001, "{} != {expected}", body.volume);
    }
}

fn copy_point(member: SketchPatternMember) -> u32 {
    match member { SketchPatternMember::Point(point) => point, _ => unreachable!() }
}

#[test]
fn a_mirrored_point_moves_with_an_exact_preview_and_an_unmoved_axis() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    let axis = loose_line(&mut doc, sketch, [0., -30.], [0., 30.]);
    let seed = doc.sketch_add_point(sketch, [12., 3.], &[]).unwrap();
    let copy = copy_point(doc.sketch_mirror_members(sketch, &[SketchPatternMember::Point(seed)], axis).unwrap()[0]);
    let g = doc.sketch_geometry(sketch).unwrap();
    let solid_model::Kind::Sketch(sk) = &doc.item(sketch).unwrap().kind else { panic!("sketch") };
    let preview = sk.preview_point_move(&g, seed, [15., 4.]).unwrap();
    near_point(preview.points.iter().find(|r| r.0 == copy).unwrap().1, [-15., 4.]);
    doc.sketch_move_point(sketch, seed, [15., 4.]).unwrap();
    assert_eq!(doc.sketch_geometry(sketch).unwrap().points, preview.points);
    near_point(point(&doc, sketch, 1), [0., -30.]);
    near_point(point(&doc, sketch, 2), [0., 30.]);

    // Move the other end directly. The copied points remain reflections about the new axis.
    doc.sketch_move_point(sketch, 2, [6., 30.]).unwrap();
    near_point(point(&doc, sketch, 2), [6., 30.]);
    let a = point(&doc, sketch, seed);
    let b = point(&doc, sketch, copy);
    let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    near((mid[1] + 30.) * 0.1, mid[0]);
    near((a[0] - b[0]) * 0.1 + a[1] - b[1], 0.);
}

#[test]
fn a_dragged_pattern_copy_keeps_its_ring_centre_or_row_direction() {
    for ring in [false, true] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xy);
        let axis = loose_line(&mut doc, sketch, [1., 2.], [11., 2.]);
        let pivot_curve = doc.sketch_add_curve(sketch, solid_model::LooseCurve::Circle {
            center: solid_model::SketchPoint::At([4., 6.]), radius: 2.,
        }).unwrap();
        let centre = doc.sketch_geometry(sketch).unwrap().curves.iter()
            .find(|(id, _)| *id == pivot_curve).unwrap().1.center().unwrap();
        let seed = doc.sketch_add_point(sketch, [12., 6.], &[]).unwrap();
        let layout = if ring {
            SketchPatternLayout::Ring { count: 4, pivot: centre }
        } else {
            SketchPatternLayout::Row { direction: SketchRowDirection::Line(axis), count: [2, 1], spacing: [5., 5.] }
        };
        let copies = doc.create_sketch_pattern_members(sketch, &[SketchPatternMember::Point(seed)], layout).unwrap();
        let copy = copy_point(copies[0]);
        let target = if ring { [5., 16.] } else { [18., 8.] };
        doc.sketch_move_point(sketch, copy, target).unwrap();
        near_point(point(&doc, sketch, copy), target);
        near_point(point(&doc, sketch, 1), [1., 2.]);
        near_point(point(&doc, sketch, 2), [11., 2.]);
        near_point(point(&doc, sketch, centre), [4., 6.]);
        let expected_seed = if ring { [14., 5.] } else { [13., 8.] };
        near_point(point(&doc, sketch, seed), expected_seed);
    }
}

#[test]
fn a_point_on_a_centreline_can_slide_along_it() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    let axis = doc.sketch_add_curve(sketch, solid_model::LooseCurve::Line {
        a: solid_model::SketchPoint::At([0., -30.]),
        b: solid_model::SketchPoint::At([0., 30.]),
    }).unwrap();
    let p = doc.sketch_add_point(sketch, [0., 3.], &[]).unwrap();
    doc.sketch_constrain(sketch, Constraint::PointOn(p, axis)).unwrap();
    doc.sketch_move_point(sketch, p, [0., 12.]).unwrap();
    near_point(point(&doc, sketch, p), [0., 12.]);
    near_point(point(&doc, sketch, 1), [0., -30.]);
    near_point(point(&doc, sketch, 2), [0., 30.]);
}

#[test]
fn the_channel_dimension_accepts_an_edit_and_its_reverse() {
    let mut doc = Document::from_json(CHANNEL).unwrap();
    let before = doc.sketch_geometry(3).unwrap();
    for value in [12.6, 12., 11.4, 12.] {
        doc.sketch_set_dimension(3, 12, value).unwrap();
        let measured = point(&doc, 3, 6);
        assert!((measured[0].abs() - value).abs() <= solid_engine::SMALLEST_LENGTH);
        for p in 7..=10 { assert_eq!(point(&doc, 3, p), before.points.iter().find(|r| r.0 == p).unwrap().1); }
    }
    for (id, at) in before.points {
        let after = point(&doc, 3, id);
        assert!((at[0] - after[0]).hypot(at[1] - after[1]) <= 1e-6, "{id}: {at:?} vs {after:?}");
    }
}

#[test]
fn review_j_channel_return_also_works_with_the_other_dimensions_changed() {
    let mut doc = Document::from_json(CHANNEL).unwrap();
    let sketch = 3;
    // The probe also attempted dimension 8, which was refused before changing the sketch.
    for factor in [1.05, 1.] {
        for (driver, value) in [(9, 6.), (12, 12.), (15, 116.95)] {
            let (answer, edit) = doc.file_snapshot()
                .edit_sketch(sketch, |doc| doc.sketch_set_dimension(sketch, driver, value * factor));
            answer.unwrap();
            assert!(doc.commit_sketch_edit(edit.unwrap()));
        }
    }
    assert!((point(&doc, sketch, 6)[0].abs() - 12.).abs() <= solid_engine::SMALLEST_LENGTH);
    assert!((point(&doc, sketch, 6)[1].abs() - 116.95).abs() <= solid_engine::SMALLEST_LENGTH);
}

#[test]
fn every_channel_dimension_accepts_the_reviewers_twelve_values() {
    let initial = Document::from_json(CHANNEL).unwrap();
    let geometry = initial.sketch_geometry(3).unwrap();
    let mut edits = 0;
    let mut refused = Vec::new();
    for (id, constraint) in geometry.constraints {
        let Some(value) = constraint.dimension_value() else { continue };
        for percent in [-10, -7, -5, -3, -2, -1, 1, 2, 3, 5, 7, 10] {
            let mut doc = initial.file_snapshot().into_document();
            let target = value * (1. + f64::from(percent) / 100.);
            if let Err(reason) = doc.sketch_set_dimension(3, id, target) {
                refused.push((id, target, reason));
            }
            edits += 1;
        }
    }
    assert_eq!(edits, 48);
    assert!(refused.is_empty(), "{refused:?}");
}
