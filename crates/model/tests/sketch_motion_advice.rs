//! What a typed size says it moved, and when it advises a Fix (N-157, `smalls1` items 7 and 8).
//!
//! The table is the edits that make the notice (a length, an angle, a distance, a radius of a
//! centreline circle, a radius of a drawn circle) by the sketch's state after the edit (fully
//! constrained; free with the moved thing free; free with the moved thing held). The notice that
//! something moved is always said; "Fix it to hold it" only where a Fix on the moved thing could
//! have held it.
use solid_engine::{Constraint, Outline, Plane, Segment, SketchState, P2};
use solid_model::{Document, ItemId, LooseCurve, SketchPoint};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Length, Angle, Distance, CentrelineRadius, DrawnRadius, DrawnDiameter }

#[derive(Clone, Copy, Debug, PartialEq)]
enum After { Full, FreeMovedFree, FreeMovedHeld }

const KINDS: [Kind; 6] = [Kind::Length, Kind::Angle, Kind::Distance, Kind::CentrelineRadius, Kind::DrawnRadius, Kind::DrawnDiameter];
const AFTERS: [After; 3] = [After::Full, After::FreeMovedFree, After::FreeMovedHeld];

fn point_at(doc: &Document, sketch: ItemId, at: P2) -> u32 {
    doc.sketch_geometry(sketch).unwrap().points.iter()
        .find(|r| (r.1[0] - at[0]).hypot(r.1[1] - at[1]) < 1e-6)
        .unwrap_or_else(|| panic!("no point at {at:?}")).0
}

fn line_between(doc: &Document, sketch: ItemId, a: P2, b: P2) -> u32 {
    let (a, b) = (point_at(doc, sketch, a), point_at(doc, sketch, b));
    doc.sketch_geometry(sketch).unwrap().curves.iter()
        .find(|r| r.1.ends().is_some_and(|(p, q)| (p, q) == (a, b) || (p, q) == (b, a)))
        .unwrap().0
}

fn c(doc: &mut Document, sketch: ItemId, constraint: Constraint) -> u32 {
    doc.sketch_constrain(sketch, constraint).unwrap_or_else(|e| panic!("{constraint:?}: {e}"))
}

/// A real sketch for each cell, the dimension to type, its new value, and the moved point.
fn build(kind: Kind, after: After) -> (Document, ItemId, u32, f64, Vec<u32>) {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    let free = after == After::FreeMovedFree;
    let (dimension, value, moved) = match kind {
        Kind::Length => {
            // A 40 x 20 rectangle on a fixed corner; a centreline from the left side's middle.
            doc.try_sketch_add(s, Outline::Rect { center: [20., 10.], size: [40., 20.] }).unwrap();
            let corner = point_at(&doc, s, [0., 0.]);
            c(&mut doc, s, Constraint::Fix(corner));
            let bottom = line_between(&doc, s, [0., 0.], [40., 0.]);
            let left = line_between(&doc, s, [0., 0.], [0., 20.]);
            let right = line_between(&doc, s, [40., 0.], [40., 20.]);
            c(&mut doc, s, Constraint::Length(bottom, 40.));
            let height = c(&mut doc, s, Constraint::Length(left, 20.));
            let axis = doc.sketch_add_curve(s, LooseCurve::Line { a: SketchPoint::At([0., 10.]), b: SketchPoint::At([40., 10.]) }).unwrap();
            let (a, b) = (point_at(&doc, s, [0., 10.]), point_at(&doc, s, [40., 10.]));
            c(&mut doc, s, Constraint::Midpoint(a, left));
            if free { c(&mut doc, s, Constraint::Horizontal(axis)); } else { c(&mut doc, s, Constraint::Midpoint(b, right)); }
            (height, 30., vec![a, b])
        }
        Kind::Angle => {
            // A horizontal base from a fixed corner and a 20 mm side at 60 degrees to it; a
            // centreline from the side's middle to a point on the base.
            let top = [10., 20. * 60f64.to_radians().sin()];
            doc.sketch_add_path(s, [40., 0.], &[Segment::Line { to: [0., 0.] }, Segment::Line { to: top }], &[]).unwrap();
            let corner = point_at(&doc, s, [0., 0.]);
            c(&mut doc, s, Constraint::Fix(corner));
            let base = line_between(&doc, s, [40., 0.], [0., 0.]);
            let side = line_between(&doc, s, [0., 0.], top);
            c(&mut doc, s, Constraint::Horizontal(base));
            c(&mut doc, s, Constraint::Length(base, 40.));
            c(&mut doc, s, Constraint::Length(side, 20.));
            let angle = c(&mut doc, s, Constraint::Angle(base, side, 60.));
            let middle = [5., top[1] / 2.];
            doc.sketch_add_curve(s, LooseCurve::Line { a: SketchPoint::At(middle), b: SketchPoint::At([30., 0.]) }).unwrap();
            let (a, b) = (point_at(&doc, s, middle), point_at(&doc, s, [30., 0.]));
            c(&mut doc, s, Constraint::Midpoint(a, side));
            if free { c(&mut doc, s, Constraint::PointOn(b, base)); } else { c(&mut doc, s, Constraint::Fix(b)); }
            (angle, 90., vec![a, b])
        }
        Kind::Distance => {
            // Two points 20 apart, the first fixed; the distance is typed to 30.
            let p = doc.sketch_add_point(s, [0., 0.], &[]).unwrap();
            let q = doc.sketch_add_point(s, [20., 0.], &[]).unwrap();
            c(&mut doc, s, Constraint::Fix(p));
            if !free { c(&mut doc, s, Constraint::HorizontalPoints(p, q)); }
            (c(&mut doc, s, Constraint::Distance(p, q, 20.)), 30., vec![q])
        }
        Kind::CentrelineRadius | Kind::DrawnRadius | Kind::DrawnDiameter => {
            // A fixed vertical line and a circle of radius 10 tangent to it, centre at (10, 0).
            doc.sketch_add_path(s, [0., 0.], &[Segment::Line { to: [0., 20.] }], &[]).unwrap();
            let (a, b) = (point_at(&doc, s, [0., 0.]), point_at(&doc, s, [0., 20.]));
            c(&mut doc, s, Constraint::Fix(a));
            c(&mut doc, s, Constraint::Fix(b));
            let wall = line_between(&doc, s, [0., 0.], [0., 20.]);
            if kind == Kind::CentrelineRadius {
                doc.sketch_add_curve(s, LooseCurve::Circle { center: SketchPoint::At([10., 0.]), radius: 10. }).unwrap();
            } else {
                doc.try_sketch_add(s, Outline::Circle { center: [10., 0.], radius: 10. }).unwrap();
            }
            let g = doc.sketch_geometry(s).unwrap();
            let &(circle, curve) = g.curves.iter().find(|r| r.1.center().is_some()).unwrap();
            let centre = curve.center().unwrap();
            c(&mut doc, s, Constraint::Tangent(wall, circle));
            if !free { c(&mut doc, s, Constraint::HorizontalPoints(centre, a)); }
            if kind == Kind::DrawnDiameter { (c(&mut doc, s, Constraint::Diameter(circle, 20.)), 40., vec![centre]) }
            else { (c(&mut doc, s, Constraint::Radius(circle, 10.)), 20., vec![centre]) }
        }
    };
    if after == After::FreeMovedHeld {
        doc.sketch_add_point(s, [100., 100.], &[]).unwrap();
    }
    (doc, s, dimension, value, moved)
}

fn fix_advised(kind: Kind, after: After) -> Result<bool, String> {
    let (mut doc, s, dimension, value, moved) = build(kind, after);
    let state = doc.sketch_state(s).unwrap();
    let before = state.state;
    doc.sketch_set_dimension(s, dimension, value).map_err(|e| format!("refused: {e}"))?;
    let state = doc.sketch_state(s).unwrap();
    // The cell is the state it names, after the edit.
    let (full, moved_free) = (state.state == SketchState::Full, moved.iter().any(|p| state.free_points.contains(p)));
    let named = match after { After::Full => full, After::FreeMovedFree => !full && moved_free, After::FreeMovedHeld => !full && !moved_free };
    if !named { return Err(format!("not the cell: {:?} before, {:?} after, moved point free {moved_free}", before, state.state)); }
    let notices = doc.sketch_motion_notices().to_vec();
    if notices.is_empty() { return Err("no notice of the move".into()); }
    if !notices.iter().all(|n| n.contains(" mm to make room for ")) { return Err(format!("{notices:?}")); }
    let advised: Vec<_> = notices.iter().map(|n| n.ends_with(" Fix it to hold it.")).collect();
    println!("{kind:?} / {after:?}: {notices:?}");
    Ok(advised.contains(&true))
}

#[test]
fn a_fix_is_advised_only_where_it_could_have_held_the_moved_thing() {
    let mut wrong = Vec::new();
    for kind in KINDS {
        for after in AFTERS {
            let expected = after == After::FreeMovedFree;
            match fix_advised(kind, after) {
                Ok(advised) if advised == expected => {}
                Ok(advised) => wrong.push(format!("{kind:?} / {after:?}: Fix advised {advised}, expected {expected}")),
                Err(e) => wrong.push(format!("{kind:?} / {after:?}: {e}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {} cells wrong:\n{}", wrong.len(), KINDS.len() * AFTERS.len(), wrong.join("\n"));
}
