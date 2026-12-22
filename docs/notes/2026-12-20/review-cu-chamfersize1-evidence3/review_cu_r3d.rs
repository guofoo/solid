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
fn review_cu_r3d_rev() {
    for pl in [ORIGIN, MINE] {
        let mut d = Document::new();
        let k = pl.k;
        let id = d.add_sketch_placed(Plane::Xy, pl.p([0.; 3]), pl.turn).unwrap();
        d.sketch_add(id, Outline::Path { start: [4. * k, 0.], segments: vec![
            Segment::Line { to: [15. * k, 0.] }, Segment::Line { to: [10. * k, 20. * k] }, Segment::Line { to: [4. * k, 20. * k] },
        ] }).unwrap();
        let rv = d.revolve(id, 270.).unwrap();
        let f = d.fillet(rv, 2. * k, vec![pl.p([-7.0711, 20., -7.0711])]).unwrap();
        let st = built(&d, f).unwrap();
        let pts: Vec<V> = [[6.2192, 20., 0.], [9.6693, 19.5764, 0.], [12.6894, 9.2425, 0.]].iter().map(|p| pl.p(*p)).collect();
        let e: Vec<u32> = pts.iter().map(|p| st.edge_at(*p).expect("edge")).collect();
        let mids: Vec<V> = e.iter().map(|&i| st.edge(i).unwrap().middle).collect();
        println!("STOCK Rev270 {} exact={} V={:.6} Vn={:.6} edges={e:?}", pl.name, st.exact, st.volume, st.volume / k.powi(3));
        for size in [1., 1.8, 1.9] {
            for (pname, picks) in [("topR", vec![mids[0]]), ("arc", vec![mids[1]]), ("gen", vec![mids[2]]), ("all-three", mids.clone())] {
                let mut dd = Document::from_json(&d.to_json()).unwrap();
                let s = size * k;
                let label = format!("rev {} {pname} S={size}", pl.name);
                let Some(c) = dd.chamfer(f, s, picks) else { println!("ROW {label} | chamfer() refused"); continue };
                let r = built(&dd, c);
                let extra = match &r {
                    Ok(m) => format!("kept={:?} removedn={:.6}", e.iter().map(|&i| kept(&st, i, m, s)).collect::<Vec<_>>(), (st.volume - m.shown_volume(0.).value) / k.powi(3)),
                    Err(_) => String::new(),
                };
                line(&label, &r, k, &extra);
            }
        }
    }
}
