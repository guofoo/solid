//! Review J, second pass: the centreline scan, wider. Every 0.1 from a quarter of the value to three
//! times it. Each edit is classified: refused, held, moved and said, moved and nothing said.
thread_local! { static MAXMISS: std::cell::RefCell<(f64, String)> = std::cell::RefCell::new((0., String::new())); }
use solid_engine::{Constraint, Constraint::*, Curve, Plane, Segment};
use solid_model::*;

fn centreline_points(doc: &Document, s: ItemId, cl: u32) -> Vec<[f64; 2]> {
    let g = doc.sketch_geometry(s).unwrap();
    let Some((_, Curve::Line { a, b })) = g.curves.iter().find(|r| u32::from(r.0) == cl).copied() else { panic!("no centreline") };
    [a, b].iter().map(|p| g.points.iter().find(|r| r.0 == *p).unwrap().1).collect()
}

struct Tally { refused: usize, held: usize, said: usize, silent: Vec<f64>, wrong_words: Vec<String> }

fn scan(label: &str, text: &str, s: ItemId, cl: u32, dim: u32, base: f64) -> Tally {
    let d0 = Document::from_json(text).unwrap();
    let before = centreline_points(&d0, s, cl);
    let mut t = Tally { refused: 0, held: 0, said: 0, silent: vec![], wrong_words: vec![] };
    let lo = (base / 4. * 10.).ceil() as i64;
    let hi = (base * 3. * 10.).floor() as i64;
    for k in lo..=hi {
        let v = k as f64 / 10.;
        let mut d = Document::from_json(text).unwrap();
        if d.sketch_set_dimension(s, dim, v).is_err() { t.refused += 1; continue; }
        let miss = d.sketch_geometry(s).unwrap().miss();
        let shown = d.sketch_constraint_name(s, dim).unwrap_or_default();
        MAXMISS.with(|m| { let mut m = m.borrow_mut(); if miss > m.0 { *m = (miss, format!("{label} {v} {shown}")); } });
        if miss > 1e-6 { println!("RESID !!! {label} {v}: miss {miss:.3e} {shown}"); }
        let after = centreline_points(&d, s, cl);
        let moved = before.iter().zip(&after).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).fold(0., f64::max);
        let notes = d.sketch_motion_notices().to_vec();
        if moved <= 1e-7 {
            t.held += 1;
            if !notes.is_empty() { t.wrong_words.push(format!("{v}: said {:?} but held", notes)); }
        } else if notes.is_empty() {
            t.silent.push(v);
        } else {
            t.said += 1;
            // Is the distance said true to the micron?
            let said: Option<f64> = notes.iter().find_map(|n| n.split(" moved ").nth(1).and_then(|r| r.split(" mm").next()).and_then(|x| x.parse().ok()));
            if said.is_none_or(|x| (x - moved).abs() > 1e-6) {
                t.wrong_words.push(format!("{v}: moved {moved:.7} said {:?}", notes));
            }
        }
    }
    println!("SCAN {label}: held {} said {} SILENT {} refused {} | silent at {:?} | wrong words {:?}", t.held, t.said, t.silent.len(), t.refused,
        t.silent.iter().take(12).collect::<Vec<_>>(), t.wrong_words.iter().take(4).collect::<Vec<_>>());
    t
}

/// A rectangle beside a centreline at `angle` through `origin`, its sides tied parallel and
/// perpendicular to the line; `t0`..`t1` from the line. Returns (text, sketch, centreline, top-left, bottom-left, top line).
fn fresh(angle: f64, origin: [f64; 2], t0: f64, t1: f64, cl_state: &str) -> (Document, ItemId, u32, u32, u32, u32) {
    let (s_, c_) = angle.to_radians().sin_cos();
    let u = [c_, s_];
    let n = [-s_, c_];
    let at = |s: f64, t: f64| [origin[0] + s * u[0] + t * n[0], origin[1] + s * u[1] + t * n[1]];
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    d.try_sketch_add(sk, solid_engine::Outline::Path { start: at(-20., t0), segments: vec![
        Segment::Line { to: at(20., t0) }, Segment::Line { to: at(20., t1) }, Segment::Line { to: at(-20., t1) }] }).unwrap();
    d.sketch_add_path(sk, at(-40., 0.), &[Segment::Line { to: at(40., 0.) }], &[]).unwrap();
    let g = d.sketch_geometry(sk).unwrap();
    let cl = u32::from(g.curves.last().unwrap().0);
    let find = |q: [f64; 2]| u32::from(g.points.iter().find(|r| (r.1[0] - q[0]).abs() < 1e-9 && (r.1[1] - q[1]).abs() < 1e-9).unwrap().0);
    let (bl, br, tr, tl) = (find(at(-20., t0)), find(at(20., t0)), find(at(20., t1)), find(at(-20., t1)));
    let line_of = |a: u32, b: u32| u32::from(g.curves.iter().find(|r| matches!(r.1, Curve::Line { a: x, b: y } if (u32::from(x), u32::from(y)) == (a, b) || (u32::from(x), u32::from(y)) == (b, a))).unwrap().0);
    let (bottom, right, top, left) = (line_of(bl, br), line_of(br, tr), line_of(tr, tl), line_of(tl, bl));
    let cid = |x: u32| x.into();
    for c in [Parallel(cid(bottom), cid(cl)), Parallel(cid(top), cid(cl)), Perpendicular(cid(left), cid(cl)), Perpendicular(cid(right), cid(cl))] {
        d.sketch_constrain(sk, c).unwrap();
    }
    match cl_state {
        "fixed" => { let Curve::Line { a, b } = g.curves.last().unwrap().1 else { panic!() }; d.sketch_constrain(sk, Fix(a)).unwrap(); d.sketch_constrain(sk, Fix(b)).unwrap(); }
        "origin" => {
            // Tie the centreline's start to the sketch origin: move the line to pass through it first.
            let o = d.sketch_datum(sk, SketchDatum::Origin).unwrap();
            let Curve::Line { a, .. } = g.curves.last().unwrap().1 else { panic!() };
            let r = d.sketch_constrain(sk, Coincident(a, o.into()));
            if r.is_err() { println!("SCAN origin tie refused: {r:?}"); }
        }
        _ => {}
    }
    (d, sk, cl, tl, bl, top)
}

#[test]
fn review_j2_wide_scan() {
    let mut silent_total = 0;
    for (name, file, base) in [("by-hand-7 axis-drift-before D20", include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid"), 20.),
                               ("by-hand-7 axis-drift D30", include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift.solid"), 30.),
                               ("by-hand-7 axis-drift-after D30", include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-after.solid"), 30.)] {
        let d = Document::from_json(file).unwrap();
        let g = d.sketch_geometry(1).unwrap();
        let dim = g.constraints.iter().find(|(_, c)| matches!(c, DiameterToLine(..))).unwrap().0;
        let cl = g.constraints.iter().find_map(|(_, c)| if let DiameterToLine(_, l, _) = c { Some(*l) } else { None }).unwrap();
        silent_total += scan(name, file, 1, u32::from(cl), u32::from(dim), base).silent.len();
    }
    for angle in [0., 90., 30.] {
        for origin in [[0., 0.], [7., -3.]] {
            for cl_state in ["free", "fixed", "origin"] {
                if cl_state == "origin" && origin != [0., 0.] { continue; }
                for variant in ["diameter", "radius", "two diameters", "diameter+length"] {
                    let (t0, t1) = (2., 10.);
                    let (mut d, sk, cl, tl, bl, top) = fresh(angle, origin, t0, t1, cl_state);
                    let clc: solid_engine::CurveId = cl.into();
                    let (dim, base) = match variant {
                        "radius" => (d.sketch_constrain(sk, DistanceToLine(tl.into(), clc, t1)).unwrap(), t1),
                        "two diameters" => {
                            d.sketch_constrain(sk, DiameterToLine(bl.into(), clc, 2. * t0)).unwrap();
                            (d.sketch_constrain(sk, DiameterToLine(tl.into(), clc, 2. * t1)).unwrap(), 2. * t1)
                        }
                        "diameter+length" => {
                            d.sketch_constrain(sk, Length(top.into(), 40.)).unwrap();
                            (d.sketch_constrain(sk, DiameterToLine(tl.into(), clc, 2. * t1)).unwrap(), 2. * t1)
                        }
                        _ => (d.sketch_constrain(sk, DiameterToLine(tl.into(), clc, 2. * t1)).unwrap(), 2. * t1),
                    };
                    let text = d.to_json();
                    let label = format!("fresh {angle} deg origin {origin:?} centreline {cl_state} {variant} (state {:?})", d.sketch_state(sk).map(|x| (x.state, x.freedom)));
                    silent_total += scan(&label, &text, sk, cl, u32::from(dim), base).silent.len();
                }
            }
        }
    }
    println!("SCAN TOTAL silent {silent_total}");
    MAXMISS.with(|m| println!("RESID max miss over accepted edits {:?}", m.borrow()));
    let _ = Constraint::Fix(1);
}

#[test]
fn review_j2_which_said() {
    let file = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift.solid");
    for k in 75..=900 {
        let v = k as f64 / 10.;
        let mut d = Document::from_json(file).unwrap();
        if d.sketch_set_dimension(1, 6, v).is_err() { continue; }
        if !d.sketch_motion_notices().is_empty() {
            println!("SAID {v}: {:?} points {:?} revolve {:?}", d.sketch_motion_notices(), d.sketch_geometry(1).unwrap().points, d.revolve_notices());
        }
    }
}

#[test]
fn review_j2_must_move() {
    let file = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift.solid");
    let mut d = Document::from_json(file).unwrap();
    for p in [3u32, 5] { d.sketch_constrain(1, Fix(p.into())).unwrap(); } println!("MUST state {:?}", d.sketch_state(1).map(|x| (x.state, x.freedom, x.free_points.clone())));
    for v in [33., 31.234567, 30.000002, 30.0000005] {
        let text = d.to_json();
        let mut e = Document::from_json(&text).unwrap();
        let r = e.sketch_set_dimension(1, 6, v);
        let y = |e: &Document| e.sketch_geometry(1).unwrap().points.iter().find(|p| u32::from(p.0) == 1).unwrap().1[1];
        let moved = (y(&e) - (-5.)).abs();
        println!("MUST D{v}: {r:?} moved {moved:.9} notices {:?} revolve {:?}", e.sketch_motion_notices(), e.revolve_notices());
        if r.is_ok() {
            let undo = e.undo();
            println!("MUST   after Undo ({undo}): y {:.9} notices {:?} revolve {:?}", y(&e), e.sketch_motion_notices(), e.revolve_notices());
            let redo = e.redo();
            println!("MUST   after Redo ({redo}): y {:.9} notices {:?} revolve {:?}", y(&e), e.sketch_motion_notices(), e.revolve_notices());
            // A second, unrelated edit: is the notice repeated?
            let _ = e.set_revolve(2, 180.);
            println!("MUST   after an unrelated edit: notices {:?}", e.sketch_motion_notices());
        }
    }
}
