//! Review Y probes (private copy only).
use super::holds_table::{saved_true, tangents_true, gap, off_curve};
use super::*;
use solid_model::{DrawRelation, SketchRowDirection, Shape};

fn st(d: &Document, s: ItemId) -> (usize, Vec<u32>) { let x = d.sketch_state(s).unwrap(); (x.freedom, x.redundant.clone()) }
fn rels(d: &Document, s: ItemId) -> Vec<(u32, Constraint)> { geometry(d, s).constraints }
fn reopen(d: &Document) -> Document { Document::from_json(&d.to_json()).unwrap() }
fn show(tag: &str, d: &Document, s: ItemId) {
    let (f, r) = st(d, s);
    eprintln!("RY {tag}: freedom {f} redundant {r:?} tangents {:?}", tangents_true(&reopen(d), s));
    for (k, c) in rels(d, s) { eprintln!("RY {tag}:   {k} {c:?}"); }
}
fn arcpath(d: &mut Document, s: ItemId, c: P2, r: f64, a0: f64, a1: f64, a2: f64, rel: &[DrawRelation]) -> u32 {
    let at = |deg: f64| [c[0] + r * deg.to_radians().cos(), c[1] + r * deg.to_radians().sin()];
    d.sketch_add_path(s, at(a0), &[Segment::Arc { through: at(a1), to: at(a2) }], rel).unwrap()[0]
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RK { Line, Circle, Arc }

/// Regularity: each pairing, at an end and inside a span, drawn rough (0.7 mm off), then the
/// Tangent at a point added; then a drag of a far point; saved and reopened each time.
#[test]
fn review_y_regularity_from_rough() {
    let pairs = [(RK::Line, RK::Circle), (RK::Line, RK::Arc), (RK::Arc, RK::Arc), (RK::Circle, RK::Arc), (RK::Circle, RK::Circle)];
    let e = 0.7;
    for (a, b) in pairs {
        for at_end in [false, true] {
            let (mut d, s) = part();
            // First curve: round about the origin when it is round, else the line over it.
            let mut ids = [0u32; 2];
            let mut end_point = None;
            for (i, k) in [a, b].into_iter().enumerate() {
                let origin = k != RK::Line && (i == 0 || a == RK::Line);
                let id = match k {
                    RK::Line => if at_end && end_point.is_none() {
                        d.sketch_add_path(s, [0.4, 10. + e], &[Segment::Line { to: [20., 10.5 + e] }], &[]).unwrap()[0]
                    } else { line(&mut d, s, [-20., 10. + e], [20., 10.4 + e]) },
                    RK::Circle => if origin { circle(&mut d, s, [0., 0.], 10.) } else { circle(&mut d, s, [0.4, 16. + e], 6.) },
                    RK::Arc => if origin {
                        if at_end && end_point.is_none() { arcpath(&mut d, s, [0., 0.], 10., 0., 45., 87., &[]) } else { arcpath(&mut d, s, [0., 0.], 10., 45., 90., 135., &[]) }
                    } else if at_end && end_point.is_none() { arcpath(&mut d, s, [0.4, 16. + e], 6., -93., -45., 0., &[]) } else { arcpath(&mut d, s, [0.4, 16. + e], 6., -135., -90., -45., &[]) },
                };
                ids[i] = id;
                if at_end && end_point.is_none() && k != RK::Circle {
                    let (p, q) = ends(&d, s, id);
                    let near = |x: u32| { let v = xy(&d, s, x); (v[0]).hypot(v[1] - 10.) };
                    end_point = Some(if near(p) < near(q) { p } else { q });
                }
            }
            let p = match end_point { Some(p) => p, None => d.sketch_add_point(s, [0.5, 10.4], &[]).unwrap() };
            if at_end && end_point.is_none() { eprintln!("RY regular {a:?}+{b:?} end: no end possible"); continue; }
            let f0 = st(&d, s).0;
            let r = d.sketch_constrain(s, TangentAt(ids[0], ids[1], p));
            let tag = format!("regular {a:?}+{b:?} {}", if at_end { "end" } else { "inside" });
            match &r {
                Err(e) => { eprintln!("RY {tag}: REFUSED {e} (freedom {f0} before)"); continue; }
                Ok(_) => {}
            }
            let (f1, red) = st(&d, s);
            let g = gap(&d, s, ids[0], ids[1]);
            let geo = geometry(&d, s);
            let off = [off_curve(&geo, p, ids[0]), off_curve(&geo, p, ids[1])];
            eprintln!("RY {tag}: freedom {f0} -> {f1}, redundant {red:?}, gap {g:e}, off {off:?}, saved {:?}", saved_true(&d, s));
            // A drag of a far point of the second curve (its centre if round).
            let far = match curve(&d, s, ids[1]).unwrap() { Curve::Line { a, b } => if a == p { b } else { a }, Curve::Arc { center, .. } | Curve::Circle { center, .. } => center };
            let at = xy(&d, s, far);
            let dr = d.sketch_move_point(s, far, [at[0] + 1.5, at[1] + 2.]);
            let moved = xy(&d, s, far);
            eprintln!("RY {tag}: drag {:?} far moved by {:.6} saved {:?} redundant {:?}", dr.as_ref().err(), (moved[0]-at[0]).hypot(moved[1]-at[1]), saved_true(&d, s), st(&d, s).1);
            // Drag of the point itself away.
            let at = xy(&d, s, p);
            let dr = d.sketch_move_point(s, p, [at[0] + 4., at[1] - 3.]);
            let moved = xy(&d, s, p);
            eprintln!("RY {tag}: drag point {:?} moved by {:.6} saved {:?}", dr.as_ref().err(), (moved[0]-at[0]).hypot(moved[1]-at[1]), saved_true(&d, s));
        }
    }
}

fn line_circle() -> (Document, ItemId, u32, u32, u32, u32) {
    let (mut d, s) = part();
    let l = line(&mut d, s, [-20., 10.], [20., 10.]);
    let c = circle(&mut d, s, [0., 0.], 10.);
    let p = d.sketch_add_point(s, [0., 10.], &[]).unwrap();
    let ids = d.sketch_constrain_many(s, &[TangentAt(l, c, p), Diameter(c, 20.)]).unwrap();
    (d, s, l, c, p, ids[1])
}

#[test]
fn review_y_routes() {
    // Mirror of the tangent pair about a vertical line, then a resize, undo, redo.
    {
        let (mut d, s, l, c, _p, size) = line_circle();
        let axis = line(&mut d, s, [30., -20.], [30., 30.]);
        let r = d.sketch_mirror(s, &[l, c], axis);
        eprintln!("RY mirror: {:?} saved {:?}", r.as_ref().map(|v| v.len()), saved_true(&d, s));
        let r = d.sketch_set_dimension(s, size, 12.);
        eprintln!("RY mirror resize: {:?} saved {:?}", r, saved_true(&d, s));
        show("mirror after", &d, s);
        d.undo(); eprintln!("RY mirror undo saved {:?}", saved_true(&d, s)); d.redo(); eprintln!("RY mirror redo saved {:?}", saved_true(&d, s));
    }
    // Row and Ring of the pair.
    {
        let (mut d, s, l, c, _p, size) = line_circle();
        let r = d.sketch_row(s, &[l, c], 3, 50., SketchRowDirection::X);
        eprintln!("RY row: {:?} saved {:?}", r.as_ref().map(|v| v.len()), saved_true(&d, s));
        let r = d.sketch_set_dimension(s, size, 12.);
        eprintln!("RY row resize: {:?} saved {:?}", r, saved_true(&d, s));
        let r = d.sketch_move_point(s, centre(&d, s, c), [3., -2.]);
        eprintln!("RY row drag: {:?} saved {:?}", r, saved_true(&d, s));
        show("row after", &d, s);
    }
    {
        let (mut d, s, l, c, _p, size) = line_circle();
        let pivot = d.sketch_add_point(s, [0., -40.], &[]).unwrap();
        let r = d.sketch_ring(s, &[l, c], 3, pivot);
        eprintln!("RY ring: {:?} saved {:?}", r.as_ref().map(|v| v.len()), saved_true(&d, s));
        let r = d.sketch_set_dimension(s, size, 12.);
        eprintln!("RY ring resize: {:?} saved {:?}", r, saved_true(&d, s));
    }
    // The point merged with another by a Coincident: a free point far away; the circle's centre.
    {
        let (mut d, s, _l, c, p, _size) = line_circle();
        let q = d.sketch_add_point(s, [30., 30.], &[]).unwrap();
        let before = d.to_json();
        let r = d.sketch_constrain(s, Coincident(p, q));
        eprintln!("RY coincident far: {:?} saved {:?} bytes-same {}", r, saved_true(&d, s), d.to_json() == before);
        show("coincident far", &d, s);
        let (mut d, s, _l, c2, p, _size) = line_circle();
        let _ = c;
        let before = d.to_json();
        let r = d.sketch_constrain(s, Coincident(p, centre(&d, s, c2)));
        eprintln!("RY coincident centre: {:?} bytes-same {}", r, d.to_json() == before);
    }
    // A distance typed to zero between the point and a point on the line.
    {
        let (mut d, s, l, _c, p, _size) = line_circle();
        let q = d.sketch_add_point(s, [6., 10.], &[]).unwrap();
        d.sketch_constrain(s, PointOn(q, l)).unwrap();
        let k = d.sketch_constrain(s, Distance(p, q, 6.)).unwrap();
        let r = d.sketch_set_dimension(s, k, 0.);
        eprintln!("RY zero: {:?} saved {:?} state {:?}", r, saved_true(&d, s), st(&d, s));
    }
    // Extruded, then the sketch edited: a resize, a drag; saved; reopened; the volume.
    {
        let (mut d, s, _l, c, _p, size) = line_circle();
        let f = d.extrude(s, 5.).unwrap();
        let v0 = d.volume_of(f);
        let r = d.sketch_set_dimension(s, size, 12.);
        let r2 = d.sketch_move_point(s, centre(&d, s, c), [4., 1.]);
        let d2 = reopen(&d);
        eprintln!("RY extruded: {v0:?} -> resize {r:?} drag {r2:?} volume {:?} (pi*36*5 = {}) saved {:?}", d2.volume_of(f), std::f64::consts::PI * 36. * 5., saved_true(&d, s));
        d.undo(); d.undo();
        eprintln!("RY extruded undo twice: volume {:?} saved {:?}", d.volume_of(f), saved_true(&d, s));
    }
}

/// The reference edge moves when the box before the sketch changes width (the reviewer's
/// replace-2 part): free circle, then with its centre fixed.
#[test]
fn review_y_reference_edge_moves() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/trim_meetings/parts/replace-2-before.solid");
    for fixed in [false, true] {
        let mut d = Document::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let s = 2;
        if fixed {
            let c = geometry(&d, s).curves.iter().find(|r| matches!(r.1, Curve::Circle { .. })).unwrap().0;
            let r = d.sketch_constrain(s, Fix(centre(&d, s, c)));
            eprintln!("RY ref fixed centre: {r:?}");
        }
        let before = d.to_json();
        d.set_shape(1, Shape::Box { width: 6., height: 10., depth: 60. });
        let after = d.to_json();
        let re = Document::from_json(&after);
        eprintln!("RY ref width 6 fixed={fixed}: changed {} reopen {:?} notes {:?}", after != before, re.as_ref().err(), re.as_ref().ok().map(|d| d.open_notes().to_vec()));
        if let Ok(re) = re { show(&format!("ref fixed={fixed} reopened"), &re, s); for (k, p) in geometry(&re, s).points { eprintln!("RY   point {k} {p:?}"); } }
    }
}

/// Files written by this branch's earlier rounds (the last reviewer's parts).
#[test]
fn review_y_earlier_round_files() {
    let dir = std::path::PathBuf::from(std::env::var("RY_PARTS").unwrap());
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "solid")).collect();
    names.sort();
    for path in names {
        let text = std::fs::read_to_string(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        match Document::from_json(&text) {
            Err(e) => eprintln!("RY old {name}: REFUSED {}", e.replace('\n', " ")),
            Ok(d) => {
                let sketches: Vec<ItemId> = d.items().iter().filter(|i| matches!(i.kind, solid_model::Kind::Sketch(_))).map(|i| i.id).collect();
                for s in sketches {
                    let x = d.sketch_state(s).map(|x| (x.freedom, x.redundant.clone()));
                    eprintln!("RY old {name} sketch {s}: notes {:?} state {:?} tangents {:?} same-bytes {}", d.open_notes(), x, tangents_true(&d, s), d.to_json() == text);
                }
            }
        }
    }
}

/// Trim and show the relations by id before and after, the receipt, and how far any point of
/// a curve that was not cut moved.
fn trim_show(tag: &str, d: &mut Document, s: ItemId, k: u32, at: P2) {
    let old = geometry(d, s);
    let (f0, r0) = st(d, s);
    let r = checked_trim(d, s, k, at);
    let now = geometry(&reopen(d), s);
    let (f1, r1) = st(d, s);
    eprintln!("RY trim {tag}: {:?}", r);
    eprintln!("RY trim {tag}: freedom {f0}{r0:?} -> {f1}{r1:?}, tangents {:?}", tangents_true(&reopen(d), s));
    for (id, c) in &old.constraints {
        match now.constraints.iter().find(|x| x.0 == *id) {
            Some((_, n)) if n == c => {}
            Some((_, n)) => eprintln!("RY trim {tag}:   CHANGED {id} {c:?} -> {n:?}"),
            None => eprintln!("RY trim {tag}:   WENT {id} {c:?}"),
        }
    }
    for (id, c) in &now.constraints { if !old.constraints.iter().any(|x| x.0 == *id) { eprintln!("RY trim {tag}:   NEW {id} {c:?}"); } }
    let mut worst: f64 = 0.;
    for (cid, c) in &old.curves {
        if *cid == k { continue; }
        for p in loops_points(*c) {
            let a = old.points.iter().find(|q| q.0 == p).unwrap().1;
            if let Some(b) = now.points.iter().find(|q| q.0 == p) { worst = worst.max((a[0]-b.1[0]).hypot(a[1]-b.1[1])); }
        }
    }
    eprintln!("RY trim {tag}: uncut points moved at most {worst:e}");
}
fn loops_points(c: Curve) -> Vec<u32> { match c { Curve::Line { a, b } => vec![a, b], Curve::Circle { center, .. } => vec![center], Curve::Arc { center, start, end, .. } => vec![center, start, end] } }

#[test]
fn review_y_trims() {
    // 1. A T drawn with its end snapped onto the line (Point on), the line trimmed at the T.
    {
        let (mut d, s) = part();
        let l = line(&mut d, s, [-20., 0.], [20., 0.]);
        let c = d.sketch_add_path(s, [5., 0.], &[Segment::Line { to: [5., 15.] }], &[DrawRelation::PointOn(0, l)]).unwrap()[0];
        let _x = line(&mut d, s, [-5., -10.], [-5., 10.]);
        let _ = c;
        trim_show("T with Point on, cut between", &mut d, s, l, [0., 0.]);
        trim_show("T with Point on, then the right end", &mut d, s, l, [15., 0.]);
    }
    // 2. A T drawn without a Point on (an end merely lying on the line), the line cut between it and a crossing.
    {
        let (mut d, s) = part();
        let l = line(&mut d, s, [-20., 0.], [20., 0.]);
        let c = line(&mut d, s, [5., 0.], [5., 15.]);
        let _x = line(&mut d, s, [-5., -10.], [-5., 10.]);
        d.sketch_constrain(s, Horizontal(l)).unwrap();
        d.sketch_constrain(s, Length(c, 15.)).unwrap();
        trim_show("T without Point on", &mut d, s, l, [0., 0.]);
        // Freedom of the T's line: drag its end that is now the cut's new end.
        let (a, _b) = ends(&d, s, c);
        let at = xy(&d, s, a);
        let r = d.sketch_move_point(s, a, [at[0] + 1., at[1] + 3.]);
        eprintln!("RY trim T: drag the shared end {r:?} saved {:?}", saved_true(&d, s));
    }
    // 3. A circle with a Diameter cut by two lines; then the arc resized.
    {
        let (mut d, s) = part();
        let c = circle(&mut d, s, [0., 0.], 10.);
        let k = d.sketch_constrain(s, Diameter(c, 20.)).unwrap();
        line(&mut d, s, [-20., 3.], [20., 3.]);
        line(&mut d, s, [-20., -3.], [20., -3.]);
        trim_show("circle cut", &mut d, s, c, [10., 0.]);
        let r = d.sketch_set_dimension(s, k, 30.);
        eprintln!("RY trim circle resize {r:?} saved {:?}", saved_true(&d, s));
    }
    // 4. An arc cut in its middle into two pieces; one piece then resized by a drag of its end.
    {
        let (mut d, s) = part();
        let a = arcpath(&mut d, s, [0., 0.], 10., 10., 90., 170., &[]);
        line(&mut d, s, [-3., -5.], [-3., 20.]);
        line(&mut d, s, [3., -5.], [3., 20.]);
        trim_show("arc middle", &mut d, s, a, [0., 10.]);
        let g = geometry(&d, s);
        for (k, c) in &g.curves { eprintln!("RY   curve {k} {c:?}"); }
    }
    // 5. A line cut in the middle into two; one half then rotated by a drag.
    {
        let (mut d, s) = part();
        let l = line(&mut d, s, [-20., 0.], [20., 0.]);
        line(&mut d, s, [-3., -5.], [-3., 5.]);
        line(&mut d, s, [3., -5.], [3., 5.]);
        trim_show("line middle", &mut d, s, l, [0., 0.]);
        let g = geometry(&d, s);
        let other = g.curves.iter().find(|r| r.0 != l && matches!(r.1, Curve::Line{..}) && { let (a,_) = r.1.ends().unwrap(); xy(&d, s, a)[1].abs() < 1e-9 }).map(|r| r.0);
        eprintln!("RY line middle: pieces {:?}", g.curves.iter().filter(|r| { let (a,b) = r.1.ends().unwrap(); xy(&d,s,a)[1].abs()<1e-9 && xy(&d,s,b)[1].abs()<1e-9 }).map(|r| (r.0, r.1)).collect::<Vec<_>>());
        if let Some(o) = other { let (a, b) = ends(&d, s, o); let far = if xy(&d,s,a)[0].abs() > xy(&d,s,b)[0].abs() { a } else { b }; let at = xy(&d, s, far);
            let r = d.sketch_move_point(s, far, [at[0], at[1] + 5.]); eprintln!("RY line middle rotate one half: {r:?}"); show("line middle rotated", &d, s);
            for (k, c) in &geometry(&d, s).curves { if let Some((a,b)) = c.ends() { eprintln!("RY   curve {k} {:?} {:?}", xy(&d,s,a), xy(&d,s,b)); } } }
    }
    // 6. Three cutters at one place, and the line through them cut.
    {
        let (mut d, s) = part();
        let l = line(&mut d, s, [-20., 0.], [20., 0.]);
        line(&mut d, s, [5., -10.], [5., 10.]);
        line(&mut d, s, [0., -5.], [10., 5.]);
        line(&mut d, s, [0., 5.], [10., -5.]);
        trim_show("three cutters", &mut d, s, l, [15., 0.]);
        trim_show("three cutters, other side", &mut d, s, l, [-10., 0.]);
    }
    // 7. A member of a Row trimmed.
    {
        let (mut d, s) = part();
        let l = line(&mut d, s, [-5., 0.], [5., 0.]);
        let copies = d.sketch_row(s, &[l], 3, 20., SketchRowDirection::Y).unwrap();
        line(&mut d, s, [0., -10.], [0., 50.]);
        trim_show("row member", &mut d, s, copies[0], [3., 20.]);
    }
    // 8. A curve with an Angle to a curve that goes whole; a Distance to a point of a curve that goes.
    {
        let (mut d, s) = part();
        let base = line(&mut d, s, [-20., 0.], [20., 0.]);
        let slant = line(&mut d, s, [0., 0.], [10., 10.]);
        d.sketch_constrain(s, Fix(ends(&d, s, base).0)).unwrap();
        d.sketch_constrain(s, Angle(base, slant, 45.)).unwrap_or_else(|e| { eprintln!("RY angle refused {e}"); 0 });
        let stub = line(&mut d, s, [-20., 5.], [-15., 5.]);
        let dk = d.sketch_constrain(s, Distance(ends(&d, s, stub).1, ends(&d, s, slant).1, (5f64.powi(2)+25f64.powi(2)).sqrt()));
        eprintln!("RY distance {dk:?}");
        trim_show("slant whole", &mut d, s, slant, [5., 5.]);
    }
    // 9. A curve cut twice.
    {
        let (mut d, s) = part();
        let l = line(&mut d, s, [-30., 0.], [30., 0.]);
        d.sketch_constrain(s, Horizontal(l)).unwrap();
        for x in [-20., -10., 10., 20.] { line(&mut d, s, [x, -5.], [x, 5.]); }
        trim_show("twice 1", &mut d, s, l, [0., 0.]);
        let g = geometry(&d, s);
        let right = g.curves.iter().filter(|r| matches!(r.1, Curve::Line{..})).find(|r| { let (a,b) = r.1.ends().unwrap(); xy(&d,s,a)[1].abs()<1e-9 && xy(&d,s,b)[1].abs()<1e-9 && xy(&d,s,a)[0] > 5. }).unwrap().0;
        trim_show("twice 2", &mut d, s, right, [15., 0.]);
    }
    // 10. A line tangent to a circle (plain Tangent) cut at the touch and at a crossing.
    {
        let (mut d, s) = part();
        let c = circle(&mut d, s, [0., 0.], 10.);
        let l = line(&mut d, s, [-20., 10.], [20., 10.]);
        d.sketch_constrain(s, Tangent(l, c)).unwrap();
        line(&mut d, s, [12., 0.], [12., 20.]);
        trim_show("touch", &mut d, s, l, [6., 10.]);
        let r = d.sketch_move_point(s, centre(&d, s, c), [2., -3.]);
        eprintln!("RY touch drag {r:?} saved {:?}", saved_true(&d, s));
    }
}
