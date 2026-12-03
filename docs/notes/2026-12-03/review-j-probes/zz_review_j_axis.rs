//! Review J: the by-hand-7 axis-drift sketch. Does a diameter edit keep the centreline still?
use solid_engine::{Constraint, Plane};
use solid_model::*;
const AXIS: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift.solid");
#[test]
fn review_j_axis_drift() {
    let doc = Document::from_json(AXIS).unwrap();
    let g = doc.sketch_geometry(1).unwrap();
    println!("AX points {:?}", g.points);
    for held in [vec![1u32, 2], vec![1, 2, 3, 6], vec![1, 2, 3, 5, 6]] {
        let mut t = g.clone();
        for (_, c) in t.constraints.iter_mut() { if let Constraint::DiameterToLine(_, _, v) = c { *v = 33.; } }
        let r = t.solve_edit_holding(u64::MAX, &held.iter().map(|&p| p.into()).collect::<Vec<_>>(), None);
        match r { Ok(()) => println!("AX hold {held:?}: OK {:?}", t.points), Err(e) => println!("AX hold {held:?}: ERR {}", e.message) }
    }
    for drop in [1u32, 3, 5] {
        let mut t = g.clone();
        t.constraints.retain(|(id, _)| u32::from(*id) != drop);
        for (_, c) in t.constraints.iter_mut() { if let Constraint::DiameterToLine(_, _, v) = c { *v = 33.; } }
        let r = t.solve_edit_holding(u64::MAX, &[1u32.into(), 2u32.into()], None);
        match r { Ok(()) => println!("AX without constraint {drop}, hold [1,2]: OK {:?}", t.points), Err(e) => println!("AX without constraint {drop}, hold [1,2]: ERR {}", e.message) }
    }
    for (label, text) in [
        ("exact -5", AXIS.replace("-4.999999999999999", "-5.0")),
        ("centreline at -5 exact, profile bottom at 0 -> diameter 30 to 33", AXIS.replace("-4.999999999999999", "-5.0")),
        ("centreline at +3", AXIS.replace("-4.999999999999999", "3.0").replace("\"value\": 30.0", "\"value\": 14.0")),
    ] {
        let mut d = match Document::from_json(&text) { Ok(d) => d, Err(e) => { println!("AX {label}: open ERR {e}"); continue } };
        let v = if label.contains("+3") { 16. } else { 33. };
        let r = d.sketch_set_dimension(1, 6, v);
        println!("AX {label}: {r:?} {:?}", d.sketch_geometry(1).unwrap().points);
    }
    {
        let mut t = g.clone();
        for (_, c) in t.constraints.iter_mut() { if let Constraint::DiameterToLine(_, _, v) = c { *v = 33.; } }
        t.constraints.push((100u32.into(), Constraint::Fix(1u32.into())));
        t.constraints.push((101u32.into(), Constraint::Fix(2u32.into())));
        let r = t.solve_in_place(None);
        match r { Ok(()) => println!("AX with Fix rows on 1,2: OK {:?}", t.points), Err(e) => println!("AX with Fix rows on 1,2: ERR {}", e.message) }
        // Same with exact -5.0 stored coordinates.
        let mut t = g.clone();
        for (_, p) in t.points.iter_mut() { if p[1] < -4.9 { p[1] = -5.0; } }
        for (_, c) in t.constraints.iter_mut() { if let Constraint::DiameterToLine(_, _, v) = c { *v = 33.; } }
        let r = t.solve_edit_holding(u64::MAX, &[1u32.into(), 2u32.into()], None);
        match r { Ok(()) => println!("AX exact -5, hold [1,2]: OK {:?}", t.points), Err(e) => println!("AX exact -5, hold [1,2]: ERR {}", e.message) }
        // Small change: 30 -> 30.2
        let mut t = g.clone();
        for (_, c) in t.constraints.iter_mut() { if let Constraint::DiameterToLine(_, _, v) = c { *v = 30.2; } }
        let r = t.solve_edit_holding(u64::MAX, &[1u32.into(), 2u32.into()], None);
        match r { Ok(()) => println!("AX 30.2 hold [1,2]: OK {:?}", t.points), Err(e) => println!("AX 30.2 hold [1,2]: ERR {}", e.message) }
    }
    // Plain length edit on the same sketch: a rectangle side with the centreline beside it.
    let mut d = Document::from_json(AXIS).unwrap();
    d.sketch_set_dimension(1, 6, 33.).unwrap();
    println!("AX via document: {:?}", d.sketch_geometry(1).unwrap().points);
    // A fresh sketch drawn as the designer drew it, through the tools of this build.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    let _ = s;
}

#[test]
fn review_j_axis_steps() {
    const BEFORE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid");
    for (label, text, base) in [("off-axis (axis-drift.solid, D30)", AXIS, 30.), ("on-axis (axis-drift-before.solid, D20)", BEFORE, 20.)] {
        let g0 = Document::from_json(text).unwrap().sketch_geometry(1).unwrap();
        let cid = g0.constraints.iter().find(|(_, c)| matches!(c, Constraint::DiameterToLine(..))).unwrap().0;
        for f in [1.001, 1.01, 1.03, 1.05, 1.1, 1.5, 2.0, 0.99, 0.9] {
            let mut d = Document::from_json(text).unwrap();
            let r = d.sketch_set_dimension(1, cid, base * f);
            let g = d.sketch_geometry(1).unwrap();
            let y1 = g.points.iter().find(|p| u32::from(p.0) == 1).unwrap().1[1];
            let y1b = g0.points.iter().find(|p| u32::from(p.0) == 1).unwrap().1[1];
            println!("STEP {label} x{f}: {:?} centreline moved {:.6}", r.err(), y1 - y1b);
        }
    }
}

#[test]
fn review_j_axis_scan() {
    const BEFORE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid");
    for (label, text, lo) in [("off-axis", AXIS, 20.), ("on-axis", BEFORE, 10.)] {
        let g0 = Document::from_json(text).unwrap().sketch_geometry(1).unwrap();
        let cid = g0.constraints.iter().find(|(_, c)| matches!(c, Constraint::DiameterToLine(..))).unwrap().0;
        let y1b = g0.points.iter().find(|p| u32::from(p.0) == 1).unwrap().1[1];
        let mut moved = vec![];
        let mut n = 0;
        for k in 0..=400 {
            let v = lo + k as f64 * 0.1;
            let v = (v * 10.).round() / 10.;
            let mut d = Document::from_json(text).unwrap();
            if d.sketch_set_dimension(1, cid, v).is_err() { continue; }
            n += 1;
            let y1 = d.sketch_geometry(1).unwrap().points.iter().find(|p| u32::from(p.0) == 1).unwrap().1[1];
            if (y1 - y1b).abs() > 1e-6 { moved.push(v); }
        }
        println!("SCAN {label}: {} of {n} typed values from {lo} to {} move the centreline: {:?}", moved.len(), lo + 40., moved);
    }
}

#[test]
fn review_j_axis_before_23() {
    use solid_engine::{Engine, MeshEngine};
    const BEFORE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid");
    for v in [22., 23., 25.] {
        let mut d = Document::from_json(BEFORE).unwrap();
        let g0 = d.sketch_geometry(1).unwrap();
        let cid = g0.constraints.iter().find(|(_, c)| matches!(c, Constraint::DiameterToLine(..))).unwrap().0;
        d.sketch_set_dimension(1, cid, v).unwrap();
        let g = d.sketch_geometry(1).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(2).unwrap()).unwrap();
        // Solid of length 40: pi r^2 40 with r = v/2.
        println!("BEFORE23 D{v}: points {:?} volume {:.3} (solid would be {:.3}) notices {:?} warning {:?}", g.points, m.volume, std::f64::consts::PI * (v / 2.).powi(2) * 40., d.revolve_notices(), d.sketch_axis_warning(1));
    }
}

#[test]
fn review_j_axis_scan_fresh() {
    use solid_engine::{Outline, Segment};
    // A fresh sketch: a rectangle beside a horizontal centreline, a radius (DistanceToLine) and a diameter.
    for diameter in [false, true] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 6.], size: [40., 8.] }).unwrap();
        d.sketch_add_path(s, [-40., 0.], &[Segment::Line { to: [40., 0.] }], &[]).unwrap();
        let g = d.sketch_geometry(s).unwrap();
        let cl = g.curves.last().unwrap().0;
        let top_left = g.points.iter().find(|p| p.1 == [-20., 10.]).unwrap().0;
        d.sketch_constrain(s, Constraint::Horizontal(cl)).unwrap();
        let c = if diameter { Constraint::DiameterToLine(top_left, cl, 20.) } else { Constraint::DistanceToLine(top_left, cl, 10.) };
        let id = d.sketch_constrain(s, c).unwrap();
        let text = d.to_json();
        let cl_y = |d: &Document| { let g = d.sketch_geometry(s).unwrap(); let Some((_, solid_engine::Curve::Line { a, .. })) = g.curves.iter().find(|r| r.0 == cl).copied() else { panic!() }; g.points.iter().find(|p| p.0 == a).unwrap().1[1] };
        let base = if diameter { 20. } else { 10. };
        let mut moved = vec![];
        let mut n = 0;
        for k in -60..=200 {
            let v = ((base + k as f64 * 0.1) * 10.).round() / 10.;
            if v <= 0. { continue; }
            let mut dd = Document::from_json(&text).unwrap();
            if dd.sketch_set_dimension(s, id, v).is_err() { continue; }
            n += 1;
            if cl_y(&dd).abs() > 1e-6 { moved.push(v); }
        }
        println!("FRESH {}: {} of {n} typed values move the centreline: {:?}", if diameter { "diameter" } else { "radius" }, moved.len(), moved);
    }
}

#[test]
fn review_j_axis_polish() {
    let doc = Document::from_json(AXIS).unwrap();
    let g = doc.sketch_geometry(1).unwrap();
    let mut t = g.clone();
    for (_, c) in t.constraints.iter_mut() { if let Constraint::DiameterToLine(_, _, v) = c { *v = 33.; } }
    let mut held = t.clone();
    held.constraints.push((100u32.into(), Constraint::Fix(1u32.into())));
    held.constraints.push((101u32.into(), Constraint::Fix(2u32.into())));
    held.solve_in_place(None).unwrap();
    let mut polished = t.clone();
    polished.points = held.points.clone();
    let r = polished.solve_in_place(None);
    println!("POLISH free solve from the held pose: {:?} {:?}", r.err().map(|e| e.message), polished.points);
}
