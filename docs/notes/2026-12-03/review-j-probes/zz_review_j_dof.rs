//! Review J: the count of degrees of freedom and what is refused as redundant (v0.33.4).
use solid_engine::{Constraint::*, Curve, Outline, Plane};
use solid_model::*;

fn state(d: &Document, s: ItemId) -> String {
    d.sketch_state(s).map(|x| format!("{:?}/{} free points {:?} free radii {:?}", x.state, x.freedom, x.free_points, x.free_radii)).unwrap_or_default()
}
fn try_c(d: &mut Document, s: ItemId, label: &str, c: solid_engine::Constraint) -> bool {
    let r = d.sketch_constrain(s, c);
    println!("DOF   {label}: {:?} -> {}", r.as_ref().map(|_| "accepted").map_err(|e| e.clone()), state(d, s));
    r.is_ok()
}

#[test]
fn review_j_dof() {
    // D1: equal lengths round a square.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [5., 5.], size: [10., 10.] }).unwrap();
    println!("DOF D1 rectangle: {}", state(&d, s));
    try_c(&mut d, s, "Fix 1", Fix(1));
    try_c(&mut d, s, "Length 1 = 10", Length(1, 10.));
    try_c(&mut d, s, "Equal 1,3 (opposite: implied)", Equal(1, 3));
    try_c(&mut d, s, "Equal 1,2 (needed)", Equal(1, 2));
    try_c(&mut d, s, "Equal 2,3 (now implied)", Equal(2, 3));
    try_c(&mut d, s, "Equal 3,4 (now implied)", Equal(3, 4));
    try_c(&mut d, s, "Length 2 = 10 (implied)", Length(2, 10.));

    // D2: two circles tangent at a horizontal touching point, then at a vertical one.
    for (label, c2) in [("horizontal", [20., 0.]), ("vertical", [0., 20.]), ("diagonal", [14.142135623730951, 14.142135623730951])] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: c2, radius: 10. }).unwrap();
        let g = d.sketch_geometry(s).unwrap();
        let ids: Vec<_> = g.curves.iter().filter(|(_, c)| matches!(c, Curve::Circle { .. })).map(|(id, _)| *id).collect();
        let centres: Vec<_> = g.curves.iter().filter_map(|(_, c)| if let Curve::Circle { center, .. } = c { Some(*center) } else { None }).collect();
        println!("DOF D2 two circles touching at a {label} point: {}", state(&d, s));
        try_c(&mut d, s, "Fix centre A", Fix(centres[0]));
        try_c(&mut d, s, "Fix centre B", Fix(centres[1]));
        try_c(&mut d, s, "Radius A = 10", Radius(ids[0], 10.));
        try_c(&mut d, s, "Tangent A,B (fixes radius B)", Tangent(ids[0], ids[1]));
        try_c(&mut d, s, "Radius B = 10 (implied)", Radius(ids[1], 10.));
        try_c(&mut d, s, "Equal A,B (implied)", Equal(ids[0], ids[1]));
    }

    // D3: three circles tangent in a ring, centres fixed.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    for (c, r) in [([0., 0.], 5.), ([12., 0.], 7.), ([0., 13.], 8.)] {
        d.try_sketch_add(s, Outline::Circle { center: c, radius: r }).unwrap();
    }
    let g = d.sketch_geometry(s).unwrap();
    let ids: Vec<_> = g.curves.iter().map(|(id, _)| *id).collect();
    let centres: Vec<_> = g.curves.iter().filter_map(|(_, c)| if let Curve::Circle { center, .. } = c { Some(*center) } else { None }).collect();
    for &c in &centres { d.sketch_constrain(s, Fix(c)).unwrap(); }
    println!("DOF D3 three circles, centres fixed: {}", state(&d, s));
    try_c(&mut d, s, "Tangent A,B", Tangent(ids[0], ids[1]));
    try_c(&mut d, s, "Tangent B,C", Tangent(ids[1], ids[2]));
    try_c(&mut d, s, "Tangent C,A (closes the ring: needed)", Tangent(ids[2], ids[0]));
    try_c(&mut d, s, "Radius A = 5 (implied)", Radius(ids[0], 5.));

    // D4: a rectangle symmetric about a vertical centreline.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [0., 5.], size: [20., 10.] }).unwrap();
    let cl = d.sketch_add_path(s, [0., -5.], &[solid_engine::Segment::Line { to: [0., 15.] }], &[]).unwrap();
    let _ = cl;
    let g = d.sketch_geometry(s).unwrap();
    println!("DOF D4 curves {:?} points {:?}", g.curves, g.points);
    let line = g.curves.iter().rev().find(|(_, c)| matches!(c, Curve::Line { .. })).unwrap().0;
    let Curve::Line { a: la, b: lb } = g.curves.iter().find(|r| r.0 == line).unwrap().1 else { panic!() };
    try_c(&mut d, s, "Fix centreline start", Fix(la));
    try_c(&mut d, s, "Vertical centreline", Vertical(line));
    try_c(&mut d, s, "Length centreline", Length(line, 20.));
    try_c(&mut d, s, "Symmetric 1,2 about centreline", Symmetric(1, 2, line));
    try_c(&mut d, s, "Symmetric 4,3 about centreline (implied by rectangle + 1,2)", Symmetric(4, 3, line));
    try_c(&mut d, s, "Length 1 = 20", Length(1, 20.));
    try_c(&mut d, s, "Length 2 = 10", Length(2, 10.));
    try_c(&mut d, s, "Distance p1 to centreline start along y? (DistanceToLine 1 to line 1 = 5)", DistanceToLine(la, 1, 5.));
    let _ = lb;
    // Drag the named free point if any.
    if let Some(p) = d.sketch_state(s).and_then(|x| x.free_points.first().copied()) {
        let before = d.sketch_geometry(s).unwrap().points;
        let at = before.iter().find(|r| r.0 == p).unwrap().1;
        let r = d.sketch_move_point(s, p, [at[0] + 1., at[1] + 1.]);
        let after = d.sketch_geometry(s).unwrap().points;
        println!("DOF D4 drag named free point {p}: {r:?} moved {:?}", after.iter().zip(&before).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect::<Vec<_>>());
    }
}

#[test]
fn review_j_mirror_relations() {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    // A vertical centreline x = 0 and a free point at (5, 3).
    d.sketch_add_path(s, [0., -10.], &[solid_engine::Segment::Line { to: [0., 10.] }], &[]).unwrap();
    let p = d.sketch_add_point(s, [5., 3.], &[]).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    let axis = g.curves[0].0;
    println!("DOF M curves {:?} points {:?}", g.curves, g.points);
    let r = d.sketch_mirror_members(s, &[SketchPatternMember::Point(p)], axis);
    println!("DOF M mirror point: {:?} -> {}", r, state(&d, s));
    let g = d.sketch_geometry(s).unwrap();
    println!("DOF M after: points {:?} constraints {:?}", g.points, g.constraints);
    let copy = g.points.iter().map(|r| r.0).max().unwrap();
    try_c(&mut d, s, "Symmetric p, copy about the axis (already linked by the mirror)", Symmetric(p, copy, axis));
    try_c(&mut d, s, "HorizontalPoints p, copy (implied by the mirror)", HorizontalPoints(p, copy));
    try_c(&mut d, s, "Fix p", Fix(p));
    try_c(&mut d, s, "Fix copy (implied once p and the axis are fixed?)", Fix(copy));
}
