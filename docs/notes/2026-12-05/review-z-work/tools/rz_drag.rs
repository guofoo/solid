//! Reviewer Z's drags (private copy only). Same file on the branch and on main.
use solid_engine::{Constraint::*, Curve, CurveId, Plane, PointId, P2};
use solid_model::{Document, ItemId, LooseCurve, SketchPoint::{At, Existing}};

fn point(d: &Document, s: ItemId, p: PointId) -> P2 {
    d.sketch_geometry(s).unwrap().points.iter().find(|(id, _)| *id == p).unwrap().1
}
fn curve(d: &Document, s: ItemId, c: CurveId) -> Curve {
    d.sketch_geometry(s).unwrap().curves.iter().find(|(id, _)| *id == c).unwrap().1
}
fn report(tag: &str, d: &Document, s: ItemId, r: Result<(), String>, watch: &[PointId], target: P2) {
    let pts: Vec<String> = watch.iter().map(|&p| { let q = point(d, s, p); format!("{p}:({:?},{:?})", q[0], q[1]) }).collect();
    let state = d.sketch_state(s).map(|v| format!("{:?} {} {:?}", v.state, v.freedom, v.redundant)).unwrap_or("none".into());
    let one = d.to_json();
    let two = Document::from_json(&one).unwrap().to_json();
    let three = Document::from_json(&two).unwrap().to_json();
    println!("DRAG {tag}: {:?} target ({:?},{:?}) -> {} | {state} | resave same: {} {}", r, target[0], target[1], pts.join(" "), one == two, two == three);
    let g = d.sketch_geometry(s).unwrap();
    println!("   miss {:e}", g.miss());
}

#[test]
fn rz_drag() {
    // D1: three lines meeting at one point by two Coincidents; drag the shared point.
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let a = d.sketch_add_curve(s, LooseCurve::Line { a: At([0.3, 0.7]), b: At([10.1, 5.3]) }).unwrap();
        let b = d.sketch_add_curve(s, LooseCurve::Line { a: At([10.1, 5.3]), b: At([20.9, 1.1]) }).unwrap();
        let c = d.sketch_add_curve(s, LooseCurve::Line { a: At([10.1, 5.3]), b: At([9.7, 15.2]) }).unwrap();
        let (_, p2) = curve(&d, s, a).ends().unwrap();
        let (p3, _) = curve(&d, s, b).ends().unwrap();
        let (p5, _) = curve(&d, s, c).ends().unwrap();
        if p2 != p3 { d.sketch_constrain(s, Coincident(p2, p3)).unwrap(); }
        if p3 != p5 { d.sketch_constrain(s, Coincident(p3, p5)).unwrap(); }
        let target = [7.123456789012345, 4.987654321098765];
        let r = d.sketch_move_point(s, p3, target);
        report("D1 one of three coincident", &d, s, r, &[p2, p3, p5], target);
        let r = d.sketch_move_point(s, p2, [8.5, 3.25]);
        report("D1b another of the three", &d, s, r, &[p2, p3, p5], [8.5, 3.25]);
    }
    // D2: a point coincident with a fixed one.
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let a = d.sketch_add_curve(s, LooseCurve::Line { a: At([1.0, 1.0]), b: At([10.0, 5.0]) }).unwrap();
        let b = d.sketch_add_curve(s, LooseCurve::Line { a: At([3.0, 2.0]), b: At([12.0, 9.0]) }).unwrap();
        let (p1, _) = curve(&d, s, a).ends().unwrap();
        let (q1, _) = curve(&d, s, b).ends().unwrap();
        d.sketch_constrain(s, Fix(p1)).unwrap();
        let r0 = d.sketch_constrain(s, Coincident(q1, p1));
        println!("D2 constrain: {:?}", r0);
        let r = d.sketch_move_point(s, q1, [4.0, 4.0]);
        report("D2 coincident with a fixed point", &d, s, r, &[p1, q1], [4.0, 4.0]);
    }
    // D3: a circle with a typed diameter; drag its centre, and a point on its rim.
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let c = d.sketch_add_curve(s, LooseCurve::Circle { center: At([5.0, 5.0]), radius: 3.3 }).unwrap();
        d.sketch_constrain(s, Diameter(c, 7.3)).unwrap();
        let ctr = curve(&d, s, c).center().unwrap();
        let l = d.sketch_add_curve(s, LooseCurve::Line { a: At([20.0, 20.0]), b: At([5.0, 8.65]) }).unwrap();
        let (_, e) = curve(&d, s, l).ends().unwrap();
        let r1 = d.sketch_constrain(s, PointOn(e, c));
        println!("D3 point on rim: {:?}", r1);
        let r = d.sketch_move_point(s, e, [9.1, 6.2]);
        report("D3 rim point of a typed circle", &d, s, r, &[ctr, e], [9.1, 6.2]);
        if let Curve::Circle { radius, .. } = curve(&d, s, c) { println!("   radius {radius:?}"); }
        let r = d.sketch_move_point(s, ctr, [6.25, 4.75]);
        report("D3b centre of a typed circle", &d, s, r, &[ctr, e], [6.25, 4.75]);
        if let Curve::Circle { radius, .. } = curve(&d, s, c) { println!("   radius {radius:?}"); }
    }
    // D4: an arc tangent to a line at their shared end; drag the arc's far end.
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let l = d.sketch_add_curve(s, LooseCurve::Line { a: At([0.0, 0.0]), b: At([10.0, 0.0]) }).unwrap();
        let (_, b) = curve(&d, s, l).ends().unwrap();
        let arc = d.sketch_add_curve(s, LooseCurve::Arc { center: At([10.0, 5.0]), start: Existing(b), end: At([15.0, 5.0]), clockwise: false }).unwrap();
        let r0 = d.sketch_constrain(s, Tangent(l, arc));
        println!("D4 tangent: {:?}", r0);
        let Curve::Arc { center, end, .. } = curve(&d, s, arc) else { panic!() };
        let r = d.sketch_move_point(s, end, [14.2, 7.7]);
        report("D4 far end of a tangent arc", &d, s, r, &[b, center, end], [14.2, 7.7]);
        let r = d.sketch_move_point(s, b, [11.3, 0.6]);
        report("D4b tangent end", &d, s, r, &[b, center, end], [11.3, 0.6]);
    }
    // D5: a rim point of a circle whose centre is fixed and diameter typed: the drag's hold
    // cannot be kept at the floor (fallback).
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let c = d.sketch_add_curve(s, LooseCurve::Circle { center: At([5.0, 5.0]), radius: 3.65 }).unwrap();
        let ctr = curve(&d, s, c).center().unwrap();
        d.sketch_constrain(s, Fix(ctr)).unwrap();
        d.sketch_constrain(s, Diameter(c, 7.3)).unwrap();
        let l = d.sketch_add_curve(s, LooseCurve::Line { a: At([20.0, 20.0]), b: At([5.0, 8.65]) }).unwrap();
        let (_, e) = curve(&d, s, l).ends().unwrap();
        println!("D5 point on rim: {:?}", d.sketch_constrain(s, PointOn(e, c)));
        for t in [[9.1, 6.2], [1.234567, 2.345678], [5.0 + 3.65 * 0.6, 5.0 + 3.65 * 0.8]] {
            let r = d.sketch_move_point(s, e, t);
            report("D5 rim point, centre fixed, typed", &d, s, r, &[ctr, e], t);
            let q = point(&d, s, e);
            println!("   off the circle by {:e}", ((q[0] - 5.0).hypot(q[1] - 5.0) - 3.65).abs());
        }
    }
}
