//! Review CU, third read (scratch; copied into crates/model/tests for one run, then removed).
use solid_engine::{rotation, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, P3};
use solid_model::{Axis, Document, ItemId, PatternKind};
use std::{io::Write, sync::Arc, time::Duration};

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}
fn built(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), budget())
}
fn flush() { std::io::stdout().flush().unwrap(); }

type V = [f64; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, s: f64) -> V { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V) -> V { mul(a, 1. / dot(a, a).sqrt()) }

#[derive(Clone, Copy)]
struct Place { name: &'static str, at: V, turn: V, k: f64 }
impl Place {
    fn p(&self, q: V) -> V { add(rotation::apply(&rotation::matrix_of(self.turn), mul(q, self.k)), self.at) }
    fn v(&self, q: V) -> V { rotation::apply(&rotation::matrix_of(self.turn), q) }
}
const ORIGIN: Place = Place { name: "origin", at: [0.; 3], turn: [0.; 3], k: 1. };
const MINE: Place = Place { name: "mine", at: [-4000., 3000., 750.], turn: [-40., 10., 70.], k: 2.3 };

/// Ray parity, three skew directions, majority.
fn inside(tris: &[[V; 3]], p: V) -> bool {
    let dirs = [unit([0.5773, 0.6123, 0.5401]), unit([-0.3127, 0.8411, -0.4413]), unit([0.7071, -0.1093, -0.6987])];
    let mut votes = 0;
    for d in dirs {
        let mut n = 0;
        for t in tris {
            let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
            let h = cross(d, e2);
            let a = dot(e1, h);
            if a.abs() < 1e-14 { continue; }
            let f = 1. / a;
            let s = sub(p, t[0]);
            let u = f * dot(s, h);
            if !(0. ..=1.).contains(&u) { continue; }
            let q = cross(s, e1);
            let v = f * dot(d, q);
            if v < 0. || u + v > 1. { continue; }
            if f * dot(e2, q) > 0. { n += 1; }
        }
        if n % 2 == 1 { votes += 1; }
    }
    votes >= 2
}

/// Squared distance from p to triangle abc (closest point by barycentric clamping, brute).
fn dist2(p: V, a: V, b: V, c: V) -> f64 {
    let n = cross(sub(b, a), sub(c, a));
    let nn = dot(n, n);
    let mut best = f64::MAX;
    if nn > 0. {
        let t = dot(sub(p, a), n) / nn;
        let q = sub(p, mul(n, t));
        let inside_e = |x: V, y: V| dot(cross(sub(y, x), sub(q, x)), n) >= 0.;
        if inside_e(a, b) && inside_e(b, c) && inside_e(c, a) { return dot(sub(p, q), sub(p, q)); }
    }
    for (x, y) in [(a, b), (b, c), (c, a)] {
        let e = sub(y, x);
        let l = dot(e, e);
        let t = if l > 0. { (dot(sub(p, x), e) / l).clamp(0., 1.) } else { 0. };
        let q = add(x, mul(e, t));
        best = best.min(dot(sub(p, q), sub(p, q)));
    }
    best
}

/// Points of the stock's edge (9 per segment, 0.3 Size from its ends) still on the result's
/// surface within 0.1 Size.
fn kept(stock: &Mesh, edge: u32, result: &Mesh, size: f64) -> (usize, usize) {
    let mut pts = vec![];
    for (s, _) in stock.edges.iter().zip(&stock.edge_of).filter(|(_, &id)| id == edge) {
        let [a, b] = s.map(|p| p.map(f64::from));
        pts.extend((0..=8).map(|i| add(a, mul(sub(b, a), i as f64 / 8.))));
    }
    if pts.is_empty() { return (0, 0); }
    let far = |a: V, b: V| dot(sub(a, b), sub(a, b)).sqrt();
    let mut ends = (pts[0], pts[0], -1.);
    for a in &pts { for b in &pts { if far(*a, *b) > ends.2 { ends = (*a, *b, far(*a, *b)); } } }
    let margin = (0.3 * size).min(0.45 * ends.2);
    let samples: Vec<V> = pts.into_iter().filter(|p| far(*p, ends.0) >= margin && far(*p, ends.1) >= margin).collect();
    let tris: Vec<[V; 3]> = result.face_triangles().map(|(_, t)| t).collect();
    let near = (0.1 * size).powi(2);
    (samples.iter().filter(|p| tris.iter().any(|t| dist2(**p, t[0], t[1], t[2]) <= near)).count(), samples.len())
}

fn line(name: &str, r: &Result<Arc<Mesh>, solid_engine::BuildError>, k: f64, extra: &str) {
    match r {
        Ok(m) => {
            let s = m.shown_volume(0.);
            println!("ROW {name} | exact={} V={:.6} Vn={:.6} shown={:.6}+-{:.6} reason={:?} {extra}", m.exact, m.volume, m.volume / k.powi(3), s.value, s.error, m.approximation_reason());
        }
        Err(e) => println!("ROW {name} | FAILED {} {extra}", e.message),
    }
    flush();
}

// ---- the reviewer's Loft (16x8 -> 30x15 over 40), Fillet R=2 on the bottom +Z edge ----
const A: f64 = 7. / 40.;
const B: f64 = 3.5 / 40.;
fn zc() -> f64 { 4. + 2. * B - 2. * B.hypot(1.) }
fn phimax() -> f64 { (B / B.hypot(1.)).acos() }
fn arc_pt(phi: f64) -> V { let y = 2. - 2. * phi.cos(); [8. + A * y, y, zc() + 2. * phi.sin()] }

fn loft(d: &mut Document, pl: &Place, x_sign: f64) -> ItemId {
    let _ = x_sign;
    let mut ids = vec![];
    for (y, w, dd) in [(0., 16., 8.), (40., 30., 15.)] {
        let id = d.add_sketch_placed(Plane::Xz, pl.p([0., y, 0.]), pl.turn).unwrap();
        d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [w * pl.k, dd * pl.k] }).unwrap();
        ids.push(id);
    }
    d.loft(&ids).unwrap()
}

/// My own cut check on the +X wall run: 20 samples a piece, a point 0.3 Size in along the
/// inward bisector of the two faces; inside the result = that sample is uncut.
fn run_uncut(m: &Mesh, pl: &Place, s: f64, mirror_x: bool) -> [usize; 3] {
    let tris: Vec<[V; 3]> = m.face_triangles().map(|(_, t)| t).collect();
    let n1 = unit([1., -A, 0.]);
    let n2 = unit([0., -B, 1.]);
    let fx = |v: V| if mirror_x { [-v[0], v[1], v[2]] } else { v };
    let mut out = [0; 3];
    for i in 0..20 {
        let t = 0.05 + 0.9 * i as f64 / 19.;
        let side_y = 1.825666 + 0.3 + (40. - 1.825666 - 0.6) * t;
        let pieces: [(V, V); 3] = [
            ([8. + A * side_y, side_y, 4. + B * side_y], unit(add(n1, n2))),
            ({ let f = phimax() * (0.03 + 0.94 * t); arc_pt(f) }, { let f = phimax() * (0.03 + 0.94 * t); unit(add(n1, [0., -f.cos(), f.sin()])) }),
            ([8., 0., -4. + 0.3 + (zc() + 4. - 0.6) * t], unit(add(n1, [0., -1., 0.]))),
        ];
        for (j, (p, n)) in pieces.iter().enumerate() {
            let q = sub(*p, mul(*n, 0.3 * s));
            if inside(&tris, pl.p(fx(q))) { out[j] += 1; }
        }
    }
    out
}

#[test]
fn review_cu_r3_replay() {
    let out = std::env::var("REVIEW_CU_OUT").ok();
    for pl in [ORIGIN, MINE] {
        let mut d = Document::new();
        let l = loft(&mut d, &pl, 1.);
        let f = d.fillet(l, 2. * pl.k, vec![pl.p([0., 0., 4.])]).unwrap();
        let stock = built(&d, f).unwrap();
        let k3 = pl.k.powi(3);
        println!("STOCK {} exact={} V={:.6} Vn={:.9}", pl.name, stock.exact, stock.volume, stock.volume / k3);
        let corner = pl.p([11.5, 20., 5.75]);
        let arcp = pl.p(arc_pt(42.5f64.to_radians()));
        let bottom = pl.p([8., 0., -1.]);
        let e: Vec<u32> = [corner, arcp, bottom].iter().map(|p| stock.edge_at(*p).expect("edge")).collect();
        let mids: Vec<V> = e.iter().map(|&i| stock.edge(i).unwrap().middle).collect();
        println!("EDGES {} {:?} mids {:?}", pl.name, e, mids);
        let sets: Vec<(&str, Vec<V>, f64)> = vec![
            ("arc-middle", vec![mids[1]], 1.),
            ("all-three-middles", mids.clone(), 1.),
            ("bottom-middle", vec![mids[2]], 1.),
            ("side-middle", vec![mids[0]], 1.),
            ("corner-point", vec![corner], 1.),
            ("arc-point", vec![arcp], 1.),
            ("bottom-point", vec![bottom], 1.),
            ("three-points", vec![corner, arcp, bottom], 1.),
            ("arc-middle", vec![mids[1]], 1.8),
            ("all-three-middles", mids.clone(), 1.8),
        ];
        for (name, picks, size) in sets {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let s = size * pl.k;
            let label = format!("replay {} {name} S={size}", pl.name);
            println!("BEGIN {label}"); flush();
            let Some(c) = dd.chamfer(f, s, picks) else { println!("ROW {label} | chamfer() refused"); continue };
            let r = built(&dd, c);
            let extra = match &r {
                Ok(m) => {
                    let ks: Vec<(usize, usize)> = e.iter().map(|&i| kept(&stock, i, m, s)).collect();
                    format!("kept={ks:?} mine_uncut={:?} removedn={:.6}", run_uncut(m, &pl, size, false), (stock.volume - m.shown_volume(0.).value) / k3)
                }
                Err(_) => String::new(),
            };
            line(&label, &r, pl.k, &extra);
            if let (Some(o), true) = (&out, pl.name == "origin" && size == 1.) {
                std::fs::write(format!("{o}/r3-{name}.solid"), dd.to_json()).unwrap();
            }
        }
    }
}

#[test]
fn review_cu_r3_side() {
    // (a) the Loft: two runs at once; sizes at the edge of fitting; a Shell before; Mirror and Pattern after.
    let pl = ORIGIN;
    let mut d = Document::new();
    let l = loft(&mut d, &pl, 1.);
    let f = d.fillet(l, 2., vec![[0., 0., 4.]]).unwrap();
    let stock = built(&d, f).unwrap();
    let e: Vec<u32> = [[11.5, 20., 5.75], arc_pt(42.5f64.to_radians()), [8., 0., -1.]].iter().map(|p| stock.edge_at(*p).unwrap()).collect();
    let mids: Vec<V> = e.iter().map(|&i| stock.edge(i).unwrap().middle).collect();
    let em: Vec<u32> = [[-11.5, 20., 5.75], { let a = arc_pt(42.5f64.to_radians()); [-a[0], a[1], a[2]] }, [-8., 0., -1.]].iter().map(|p| stock.edge_at(*p).unwrap()).collect();
    let midsm: Vec<V> = em.iter().map(|&i| stock.edge(i).unwrap().middle).collect();
    println!("STOCK side V={:.9} mirrored edges {em:?} {midsm:?}", stock.volume);
    let mut rows: Vec<(String, Vec<V>, f64)> = vec![
        ("two-runs side+side".into(), vec![mids[0], midsm[0]], 1.),
        ("two-runs arc+arc".into(), vec![mids[1], midsm[1]], 1.),
        ("two-runs all six".into(), mids.iter().chain(midsm.iter()).cloned().collect(), 1.),
        ("two-runs arc+mirrored-bottom".into(), vec![mids[1], midsm[2]], 1.8),
    ];
    for s in [2.0, 2.5, 2.9, 2.95, 2.99] {
        rows.push((format!("fit all-three"), mids.clone(), s));
        rows.push((format!("fit arc"), vec![mids[1]], s));
    }
    for (name, picks, s) in rows {
        let mut dd = Document::from_json(&d.to_json()).unwrap();
        let label = format!("side {name} S={s}");
        println!("BEGIN {label}"); flush();
        let Some(c) = dd.chamfer(f, s, picks) else { println!("ROW {label} | chamfer() refused"); continue };
        let r = built(&dd, c);
        let extra = match &r {
            Ok(m) => {
                let ks: Vec<(usize, usize)> = e.iter().chain(em.iter()).map(|&i| kept(&stock, i, m, s)).collect();
                format!("kept={ks:?} mine_uncut={:?} mirror_uncut={:?} removed={:.6}", run_uncut(m, &pl, s, false), run_uncut(m, &pl, s, true), stock.volume - m.shown_volume(0.).value)
            }
            Err(_) => String::new(),
        };
        line(&label, &r, 1., &extra);
    }
    // Shell (1 mm, top face open) then the Chamfer on the outer +X run.
    {
        let mut dd = Document::from_json(&d.to_json()).unwrap();
        let sh = dd.shell(f, 1., Some(FacePick { point: [0., 40., 0.], normal: [0., 1., 0.] })).unwrap();
        let shs = built(&dd, sh);
        line("side shell-stock", &shs, 1., "");
        if let Ok(shm) = shs {
            let es: Vec<Option<u32>> = [[11.5, 20., 5.75], arc_pt(42.5f64.to_radians()), [8., 0., -1.]].iter().map(|p| shm.edge_at(*p)).collect();
            println!("SHELL edges {es:?}");
            if es.iter().all(|x| x.is_some()) {
                let es: Vec<u32> = es.into_iter().flatten().collect();
                let ms: Vec<V> = es.iter().map(|&i| shm.edge(i).unwrap().middle).collect();
                for (name, picks, s) in [("arc", vec![ms[1]], 1.), ("all-three", ms.clone(), 1.), ("side", vec![ms[0]], 1.), ("arc", vec![ms[1]], 0.6)] {
                    let mut d3 = Document::from_json(&dd.to_json()).unwrap();
                    let label = format!("side shell+chamfer {name} S={s}");
                    println!("BEGIN {label}"); flush();
                    let Some(c) = d3.chamfer(sh, s, picks) else { println!("ROW {label} | chamfer() refused"); continue };
                    let r = built(&d3, c);
                    let extra = match &r { Ok(m) => format!("kept={:?} mine_uncut={:?} removed={:.6}", es.iter().map(|&i| kept(&shm, i, m, s)).collect::<Vec<_>>(), run_uncut(m, &pl, s, false), shm.volume - m.shown_volume(0.).value), Err(_) => String::new() };
                    line(&label, &r, 1., &extra);
                }
            }
        }
    }
    // Mirror and Pattern after the Chamfer (arc pick, S=1).
    for after in ["mirror", "pattern"] {
        let mut dd = Document::from_json(&d.to_json()).unwrap();
        let c = dd.chamfer(f, 1., vec![mids[1]]).unwrap();
        let one = built(&dd, c);
        let r_id = if after == "mirror" { dd.mirror(c, Plane3::Yz, 20., true) } else { dd.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 30., count: 2 }) };
        let label = format!("side chamfer-then-{after}");
        println!("BEGIN {label}"); flush();
        let Some(r_id) = r_id else { println!("ROW {label} | {after}() refused"); continue };
        let r = built(&dd, r_id);
        let extra = match (&r, &one) {
            (Ok(m), Ok(o)) => {
                let shift: V = if after == "mirror" { [0.; 3] } else { [0., 0., 30.] };
                let mine = run_uncut(m, &pl, 1., false);
                let copy = if after == "mirror" {
                    // the copy at x' = 40 - x: its +X-wall run (original) faces -x'; check the original's run on it
                    let tris: Vec<[V; 3]> = m.face_triangles().map(|(_, t)| t).collect();
                    let probe = run_uncut_pts(1.);
                    probe.iter().map(|pts| pts.iter().filter(|q| inside(&tris, [40. - q[0], q[1], q[2]])).count()).collect::<Vec<_>>()
                } else {
                    let tris: Vec<[V; 3]> = m.face_triangles().map(|(_, t)| t).collect();
                    run_uncut_pts(1.).iter().map(|pts| pts.iter().filter(|q| inside(&tris, add(**q, shift))).count()).collect::<Vec<_>>()
                };
                format!("one={:.6}(exact={}) twice={:.6} mine_uncut={mine:?} copy_uncut={copy:?}", o.volume, o.exact, 2. * o.volume)
            }
            _ => String::new(),
        };
        line(&label, &r, 1., &extra);
    }
    // (b) a Sweep of a trapezoid along x; Fillet on its end cap's bottom edge; the run on the slanted wall.
    {
        let mut d = Document::new();
        let p = d.add_sketch_placed(Plane::Yz, [0.; 3], [0.; 3]).unwrap();
        d.sketch_add(p, Outline::Path { start: [-8., 0.], segments: vec![Segment::Line { to: [8., 0.] }, Segment::Line { to: [6., 10.] }, Segment::Line { to: [-6., 10.] }, Segment::Line { to: [-8., 0.] }] }).unwrap();
        let path = d.add_sketch(Plane::Xy);
        d.sketch_add_path(path, [0.; 2], &[Segment::Line { to: [40., 0.] }], &[]).unwrap();
        let sw = match d.sweep(p, path) { Ok(s) => s, Err(e) => { println!("ROW sweep | sweep refused {e}"); return; } };
        let swm = built(&d, sw);
        line("sweep stock", &swm, 1., "");
        let Ok(swm) = swm else { return };
        let b = bounds(&swm);
        println!("SWEEP bounds {b:?}");
        // profile (u, v) -> (y, z) or (z, y), and the sign of each, from the bounds
        let uy = (b[1][1] - b[0][1] - 16.).abs() < 0.1;
        let q = |x: f64, u: f64, v: f64| -> V {
            if uy { [x, u, if b[1][2] > 5. { v } else { -v }] } else { [x, if b[1][1] > 5. { v } else { -v }, u] }
        };
        let fe = swm.edge_at(q(40., 0., 0.));
        println!("SWEEP fillet edge {fe:?}");
        let Some(_) = fe else { return };
        let Some(fl) = d.fillet(sw, 2., vec![q(40., 0., 0.)]) else { println!("ROW sweep | fillet refused"); return };
        let fm = built(&d, fl);
        line("sweep fillet-stock", &fm, 1., "");
        let Ok(fm) = fm else { return };
        // run on the wall from (8,0) to (6,10): lateral edge at (u=8,v=0); the arc; the cap edge at x=40
        let phi = 45f64.to_radians();
        let (ax, av) = (38. + 2. * phi.sin(), 2. - 2. * phi.cos());
        let cands = [q(20., 8., 0.), q(ax, 8. - 0.2 * av, av), q(40., 7., 5.)];
        let es: Vec<Option<u32>> = cands.iter().map(|p| fm.edge_at(*p)).collect();
        println!("SWEEP run edges {es:?}");
        if es.iter().any(|x| x.is_none()) { return; }
        let es: Vec<u32> = es.into_iter().flatten().collect();
        let ms: Vec<V> = es.iter().map(|&i| fm.edge(i).unwrap().middle).collect();
        println!("SWEEP mids {ms:?}");
        for (name, picks, s) in [("lateral", vec![ms[0]], 1.), ("arc", vec![ms[1]], 1.), ("cap", vec![ms[2]], 1.), ("all-three", ms.clone(), 1.), ("all-three", ms.clone(), 1.8)] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let label = format!("sweep {name} S={s}");
            println!("BEGIN {label}"); flush();
            let Some(c) = dd.chamfer(fl, s, picks) else { println!("ROW {label} | chamfer() refused"); continue };
            let r = built(&dd, c);
            let extra = match &r { Ok(m) => format!("kept={:?} removed={:.6}", es.iter().map(|&i| kept(&fm, i, m, s)).collect::<Vec<_>>(), fm.volume - m.shown_volume(0.).value), Err(_) => String::new() };
            line(&label, &r, 1., &extra);
        }
    }
    // (c) a Revolve 180 of a trapezoid; Fillet on the end face's top edge; the run on the cone.
    {
        let mut d = Document::new();
        let p = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        d.sketch_add(p, Outline::Path { start: [3., 0.], segments: vec![Segment::Line { to: [12., 0.] }, Segment::Line { to: [8., 15.] }, Segment::Line { to: [3., 15.] }] }).unwrap();
        let rv = d.revolve(p, 180.).unwrap();
        let rm = built(&d, rv);
        line("revolve stock", &rm, 1., "");
        let Ok(rm) = rm else { return };
        println!("REV bounds {:?}", bounds(&rm));
        let zs = if bounds(&rm)[1][2] > 5. { 1. } else { -1. };
        let Some(fl) = d.fillet(rv, 1.5, vec![[5.5, 15., 0.]]) else { println!("ROW revolve | fillet refused"); return };
        let fm = built(&d, fl);
        line("revolve fillet-stock", &fm, 1., "");
        let Ok(fm) = fm else { return };
        // cone r = 12 - 4y/15; arc where the fillet meets the cone near theta = 0
        let th = 60f64.to_radians();
        let cands = [[8. * th.cos(), 15., zs * 8. * th.sin()], [10., 7.5, 0.]];
        let es: Vec<Option<u32>> = cands.iter().map(|p| fm.edge_at(*p)).collect();
        println!("REV run edges (top circle, generator) {es:?}");
        // the arc: search points near the corner (8, 15, 0) on the cone
        let mut arc = None;
        'a: for i in 1..30 {
            for j in 0..30 {
                let y = 15. - 0.1 * i as f64;
                let r = 12. - 4. * y / 15.;
                let t = 0.01 * j as f64 * 0.3;
                let pt = [r * t.cos(), y, zs * r * t.sin()];
                if let Some(e) = fm.edge_at(pt) { if Some(e) != es[0] && Some(e) != es[1] { arc = Some(e); break 'a; } }
            }
        }
        println!("REV arc edge {arc:?}");
        if es.iter().any(|x| x.is_none()) || arc.is_none() { return; }
        let es = vec![es[0].unwrap(), arc.unwrap(), es[1].unwrap()];
        let ms: Vec<V> = es.iter().map(|&i| fm.edge(i).unwrap().middle).collect();
        println!("REV mids {ms:?}");
        for (name, picks, s) in [("topcircle", vec![ms[0]], 1.), ("arc", vec![ms[1]], 1.), ("generator", vec![ms[2]], 1.), ("all-three", ms.clone(), 1.), ("all-three", ms.clone(), 0.6)] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let label = format!("revolve {name} S={s}");
            println!("BEGIN {label}"); flush();
            let Some(c) = dd.chamfer(fl, s, picks) else { println!("ROW {label} | chamfer() refused"); continue };
            let r = built(&dd, c);
            let extra = match &r { Ok(m) => format!("kept={:?} removed={:.6}", es.iter().map(|&i| kept(&fm, i, m, s)).collect::<Vec<_>>(), fm.volume - m.shown_volume(0.).value), Err(_) => String::new() };
            line(&label, &r, 1., &extra);
        }
    }
}

fn run_uncut_pts(s: f64) -> Vec<Vec<V>> {
    let n1 = unit([1., -A, 0.]);
    let n2 = unit([0., -B, 1.]);
    let mut out = vec![vec![], vec![], vec![]];
    for i in 0..20 {
        let t = 0.05 + 0.9 * i as f64 / 19.;
        let side_y = 1.825666 + 0.3 + (40. - 1.825666 - 0.6) * t;
        let f = phimax() * (0.03 + 0.94 * t);
        let pieces: [(V, V); 3] = [
            ([8. + A * side_y, side_y, 4. + B * side_y], unit(add(n1, n2))),
            (arc_pt(f), unit(add(n1, [0., -f.cos(), f.sin()]))),
            ([8., 0., -4. + 0.3 + (zc() + 4. - 0.6) * t], unit(add(n1, [0., -1., 0.]))),
        ];
        for (j, (p, n)) in pieces.iter().enumerate() { out[j].push(sub(*p, mul(*n, 0.3 * s))); }
    }
    out
}

fn bounds(m: &Mesh) -> [V; 2] {
    let mut b = [[f64::MAX; 3], [f64::MIN; 3]];
    for (_, t) in m.face_triangles() { for p in t { for i in 0..3 { b[0][i] = b[0][i].min(p[i]); b[1][i] = b[1][i].max(p[i]); } } }
    b
}
