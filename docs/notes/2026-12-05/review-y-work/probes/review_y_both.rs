//! Review Y: the same trims on main's copy and the branch's copy, by the public API only.
use solid_engine::{Constraint::*, Plane, Segment, P2};
use solid_model::{Document, ItemId};

fn line(d: &mut Document, s: ItemId, a: P2, b: P2) -> u32 { d.sketch_add_path(s, a, &[Segment::Line { to: b }], &[]).unwrap()[0] }
fn show(tag: &str, d: &Document, s: ItemId) {
    let st = d.sketch_state(s).unwrap();
    eprintln!("RYB {tag}: freedom {} redundant {:?}", st.freedom, st.redundant);
    let g = d.sketch_geometry(s).unwrap();
    for (k, c) in &g.constraints { eprintln!("RYB {tag}:   rel {k} {c:?}"); }
    for (k, c) in &g.curves { eprintln!("RYB {tag}:   curve {k} {c:?}"); }
}
fn drag_test(tag: &str, d: &Document, s: ItemId, p: u32, to: P2, watch: &[u32]) {
    let mut e = Document::from_json(&d.to_json()).unwrap();
    let g0 = e.sketch_geometry(s).unwrap();
    let r = e.sketch_move_point(s, p, to);
    let g1 = e.sketch_geometry(s).unwrap();
    let at = |g: &solid_engine::SketchGeometry, q: u32| g.points.iter().find(|x| x.0 == q).map(|x| x.1);
    eprintln!("RYB {tag}: drag {p} to {to:?}: {:?}; {}", r.err(), watch.iter().map(|&q| format!("point {q} {:?} -> {:?}", at(&g0, q), at(&g1, q))).collect::<Vec<_>>().join("; "));
}

#[test]
fn review_y_both() {
    // A: a T whose end merely lies on the line (no relation); the line cut between the T and a crossing.
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let l = line(&mut d, s, [-20., 0.], [20., 0.]);
        let c = line(&mut d, s, [5., 0.], [5., 15.]);
        line(&mut d, s, [-5., -10.], [-5., 10.]);
        show("A before", &d, s);
        let (c_end, c_top) = d.sketch_geometry(s).unwrap().curves.iter().find(|r| r.0 == c).unwrap().1.ends().unwrap();
        drag_test("A before", &d, s, c_end, [6., 3.], &[c_end, c_top]);
        let r = d.sketch_trim(s, l, [0., 0.]);
        eprintln!("RYB A trim: {r:?}");
        show("A after", &d, s);
        drag_test("A after", &d, s, c_end, [6., 3.], &[c_end, c_top]);
    }
    // B: three cutters crossing at one place; the line through them cut on one side.
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let l = line(&mut d, s, [-20., 0.], [20., 0.]);
        let a = line(&mut d, s, [5., -10.], [5., 10.]);
        let b = line(&mut d, s, [0., -5.], [10., 5.]);
        let c = line(&mut d, s, [0., 5.], [10., -5.]);
        let _ = (a, b);
        show("B before", &d, s);
        let ce = d.sketch_geometry(s).unwrap().curves.iter().find(|r| r.0 == c).unwrap().1.ends().unwrap();
        drag_test("B before", &d, s, ce.0, [0., 7.], &[ce.0, ce.1]);
        let r = d.sketch_trim(s, l, [15., 0.]);
        eprintln!("RYB B trim: {r:?}");
        show("B after", &d, s);
        drag_test("B after", &d, s, ce.0, [0., 7.], &[ce.0, ce.1]);
    }
}

/// Two circles held tangent by a plain Tangent, a point on both, the first circle's size fixed:
/// a drag of the point (the pose exists: move everything with it).
#[test]
fn review_y_both_circle_drag() {
    use solid_engine::Outline;
    for order in 0..3 {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let circle = |d: &mut Document, c: P2, r: f64| {
            let id = d.try_sketch_add(s, Outline::Circle { center: c, radius: r }).unwrap();
            let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
            sk.outlines.iter().find(|(k, _)| *k == id).unwrap().1[0]
        };
        let a = circle(&mut d, [0., 0.], 10.);
        let b = circle(&mut d, [0., 16.], 6.);
        let p = d.sketch_add_point(s, [0., 10.], &[]).unwrap();
        let rels = match order {
            0 => vec![PointOn(p, a), PointOn(p, b), Tangent(a, b), Diameter(a, 20.)],
            1 => vec![Tangent(a, b), PointOn(p, a), PointOn(p, b), Diameter(a, 20.)],
            _ => vec![PointOn(p, b), Tangent(a, b), PointOn(p, a), Diameter(a, 20.)],
        };
        let r = d.sketch_constrain_many(s, &rels);
        let st = d.sketch_state(s).map(|x| (x.freedom, x.redundant.clone()));
        let mut e = Document::from_json(&d.to_json()).unwrap();
        let dr = e.sketch_move_point(s, p, [3., 14.]);
        eprintln!("RYB circle drag order {order}: constrain {:?} state {st:?} drag {:?}", r.as_ref().err(), dr.err());
    }
}
