// Temporary probe (loftmatch1 round 4, table (c)): finishes one step to the side of a leaning edge.
use solid_engine::{BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, P2, P3};
use std::time::Duration;

fn section(z: f64, pts: &[P2]) -> ProfileSection {
    let outline = Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() };
    ProfileSection { frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] }, profile: Profile { outlines: vec![outline] } }
}
fn rect(cx: f64, cy: f64, w: f64, h: f64) -> Vec<P2> {
    vec![[cx - w / 2., cy - h / 2.], [cx + w / 2., cy - h / 2.], [cx + w / 2., cy + h / 2.], [cx - w / 2., cy + h / 2.]]
}
fn loft(s: &[(f64, Vec<P2>)]) -> Solid { Solid::Loft { sections: s.iter().map(|(z, p)| section(*z, p)).collect() } }
fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: P3, b: P3) -> P3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn mul(a: P3, k: f64) -> P3 { [a[0] * k, a[1] * k, a[2] * k] }
fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P3, b: P3) -> P3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: P3) -> P3 { mul(a, 1. / dot(a, a).sqrt()) }

/// One edge with its two faces' outward normals and a plane at each end (point, outward normal).
struct Edge { a: P3, b: P3, n1: P3, n2: P3, ends: [(P3, P3); 2], concave: bool }

/// The finish's section (offsets from the edge, square to it), as a fan from the edge.
fn region(e: &Edge, size: f64, round: bool) -> (Vec<P3>, [P3; 2], f64) {
    let axis = unit(sub(e.b, e.a));
    let side = if e.concave { 1. } else { -1. };
    let mut u1 = unit(cross(axis, e.n1));
    if dot(u1, e.n2) * side < 0. { u1 = mul(u1, -1.); }
    let mut u2 = unit(cross(axis, e.n2));
    if dot(u2, e.n1) * side < 0. { u2 = mul(u2, -1.); }
    let phi = dot(u1, u2).clamp(-1., 1.).acos();
    if !round { return (vec![[0.; 3], mul(u1, size), mul(u2, size)], [u1, u2], size); }
    let t = size / (phi / 2.).tan();
    let bis = unit(add(u1, u2));
    let c = mul(bis, size / (phi / 2.).sin());
    let (f, l) = (sub(mul(u1, t), c), sub(mul(u2, t), c));
    let sweep = (std::f64::consts::PI - phi) * if dot(cross(f, l), axis) < 0. { -1. } else { 1. };
    let w = cross(axis, mul(f, 1. / size));
    let mut pts = vec![[0.; 3]];
    let n = 4000;
    for k in 0..=n {
        let (s, co) = (sweep * k as f64 / n as f64).sin_cos();
        pts.push(add(c, add(mul(f, co), mul(w, size * s))));
    }
    (pts, [u1, u2], t)
}

/// The finish's volume by hand: the section's area times its length between the end planes at
/// its centroid, triangle by triangle (the length is affine across the section).
fn hand(e: &Edge, size: f64, round: bool) -> f64 {
    let axis = unit(sub(e.b, e.a));
    let (pts, _, _) = region(e, size, round);
    let s_end = |q: P3, (p, n): (P3, P3)| dot(n, sub(sub(p, e.a), q)) / dot(n, axis);
    let mut v = 0.;
    for k in 1..pts.len() - 1 {
        let (p, q, r) = (pts[0], pts[k], pts[k + 1]);
        let area = dot(cross(sub(q, p), sub(r, p)), cross(sub(q, p), sub(r, p))).sqrt() / 2.;
        let g = mul(add(add(p, q), r), 1. / 3.);
        v += area * (s_end(g, e.ends[1]) - s_end(g, e.ends[0]));
    }
    v
}

/// How far short of each end plane the finish's rail on each face stops (mm along the edge).
fn rail_gaps(e: &Edge, size: f64, round: bool, before: &Mesh, after: &Mesh) -> [[f64; 2]; 2] {
    let axis = unit(sub(e.b, e.a));
    let (_, u, t) = region(e, size, round);
    let key = |p: P3| p.map(|x| (x * 1e4).round() as i64);
    let old: std::collections::HashSet<[i64; 3]> = before.positions.iter().map(|p| key(p.map(f64::from))).collect();
    let new: Vec<P3> = after.positions.iter().map(|p| p.map(f64::from)).filter(|p| !old.contains(&key(*p))).collect();
    let mut out = [[f64::NAN; 2]; 2];
    for i in 0..2 {
        let start = add(e.a, mul(u[i], t));
        let on: Vec<f64> = new.iter().filter_map(|p| {
            let d = sub(*p, start);
            let s = dot(d, axis);
            let off = sub(d, mul(axis, s));
            (dot(off, off).sqrt() < 2e-3).then_some(s)
        }).collect();
        if on.is_empty() { continue; }
        for (j, (p, n)) in e.ends.iter().enumerate() {
            let s_end = dot(*n, sub(*p, start)) / dot(*n, axis);
            out[i][j] = if j == 0 { on.iter().copied().fold(f64::INFINITY, f64::min) - s_end } else { s_end - on.iter().copied().fold(f64::NEG_INFINITY, f64::max) };
        }
    }
    out
}

fn run(name: &str, stock: &Solid, picks: Vec<Vec<P3>>, round: bool, edge: Option<&Edge>) {
    let size = 0.5;
    let mut solid = stock.clone();
    for p in picks {
        solid = if round { Solid::Fillet { solid: Box::new(solid), radius: size, edges: p } } else { Solid::Chamfer { solid: Box::new(solid), size, edges: p } };
    }
    let what = if round { "fillet" } else { "chamfer" };
    let s0 = match MeshEngine::mesh_only().build(stock) { Ok(m) => m, Err(e) => { println!("ROW\t{name}\t{what}\tSTOCK ERROR\t{}", e.message); return } };
    let m = match MeshEngine::mesh_only().build(&solid) { Ok(m) => m, Err(e) => { println!("ROW\t{name}\t{what}\tERROR\t{}", e.message); return } };
    let fin = MeshEngine::new().build_within(&solid, Duration::from_secs(900));
    let (route, shown, err, written, step) = match &fin {
        Ok(f) => { let v = f.shown_volume(0.); (if f.exact { "exact" } else { "triangles" }, v.value, v.error, solid_engine::rounded_within(v.value, v.error), solid_engine::shown_step(v.error)) }
        Err(_) => ("refused", f64::NAN, f64::NAN, f64::NAN, f64::NAN),
    };
    let mv = m.shown_volume(0.);
    let tri = format!("tri_shown={:.6}\ttri_doubt={:.6}\ttri_written={}\ttri_step={}", mv.value, mv.error, solid_engine::rounded_within(mv.value, mv.error), solid_engine::shown_step(mv.error));
    let minz = m.positions.iter().map(|p| p[2] as f64).fold(f64::INFINITY, f64::min);
    let minz0 = s0.positions.iter().map(|p| p[2] as f64).fold(f64::INFINITY, f64::min);
    let (h, gaps) = match edge {
        Some(e) => {
            let change = hand(e, size, round);
            let hv = if e.concave { s0.volume + change } else { s0.volume - change };
            (format!("{hv:.6}"), format!("{:?}", rail_gaps(e, size, round, &s0, &m).map(|r| r.map(|x| (x * 1e6).round() / 1e6))))
        }
        None => ("-".into(), "-".into()),
    };
    println!("ROW\t{name}\t{what}\tstock={:.6}\tmesh={:.6}\thand={h}\tfinal_route={route}\tshown={shown:.6}\tdoubt={err:.6}\twritten={written}\tstep={step}\tminz={minz:.6}\tstock_minz={minz0:.6}\trail_gaps={gaps}\t{tri}", s0.volume, m.volume);
}

#[test]
fn zz_side() {
    let l = |w0: f64, w1: f64| loft(&[(0., rect(0., 0., w0, 20.)), (25., rect(0., 0., w1, 20.))]);
    let up = [0., 0., 1.];
    let down = [0., 0., -1.];
    let only = std::env::var("R4CASE").ok();
    let want = |n: &str| only.as_deref().is_none_or(|o| n.contains(o));
    for round in [false, true] {
        // The reviewer's: 40 x 20 to 20 x 20, the +X,+Y edge (narrow end at the top).
        let e = Edge { a: [20., 10., 0.], b: [10., 10., 25.], n1: [0., 1., 0.], n2: unit([25., 0., 10.]), ends: [([20., 10., 0.], down), ([10., 10., 25.], up)], concave: false };
        if want("narrow-top") { run("narrow-top", &l(40., 20.), vec![vec![[15., 10., 12.5]]], round, Some(&e)); }
        // The other way up: 20 x 20 to 40 x 20, the narrow end at the bottom, the wide at the top.
        let e = Edge { a: [10., 10., 0.], b: [20., 10., 25.], n1: [0., 1., 0.], n2: unit([25., 0., -10.]), ends: [([10., 10., 0.], down), ([20., 10., 25.], up)], concave: false };
        if want("narrow-bottom") { run("narrow-bottom", &l(20., 40.), vec![vec![[15., 10., 12.5]]], round, Some(&e)); }
        // A concave leaning edge: an L whose inner corner moves 5 over 25 (the tool is a fill).
        let lsec = |x: f64| vec![[0., 0.], [40., 0.], [40., 10.], [x, 10.], [x, 30.], [0., 30.]];
        let stock = loft(&[(0., lsec(10.)), (25., lsec(15.))]);
        let e = Edge { a: [10., 10., 0.], b: [15., 10., 25.], n1: [0., 1., 0.], n2: unit([25., 0., -5.]), ends: [([10., 10., 0.], down), ([15., 10., 25.], up)], concave: true };
        if want("concave") { run("concave", &stock, vec![vec![[12.5, 10., 12.5]]], round, Some(&e)); }
        // The same L straight (control), and an L extruded (a Loft of equal sections) leaning by a
        // placement instead: an L prism with its inner edge vertical, and one from a plain Extrude.
        let straight = loft(&[(0., lsec(10.)), (25., lsec(10.))]);
        let e0 = Edge { a: [10., 10., 0.], b: [10., 10., 25.], n1: [0., 1., 0.], n2: [1., 0., 0.], ends: [([10., 10., 0.], down), ([10., 10., 25.], up)], concave: true };
        if want("concave") { run("concave-straight-loft", &straight, vec![vec![[10., 10., 12.5]]], round, Some(&e0)); }
        let small = loft(&[(0., lsec(10.)), (25., lsec(11.))]);
        let e1 = Edge { a: [10., 10., 0.], b: [11., 10., 25.], n1: [0., 1., 0.], n2: unit([25., 0., -1.]), ends: [([10., 10., 0.], down), ([11., 10., 25.], up)], concave: true };
        if want("concave") { run("concave-lean-1", &small, vec![vec![[10.5, 10., 12.5]]], round, Some(&e1)); }
        // Two leaning edges meeting at one corner: a box 40 x 20 x 25 with the corner (20, 10, 25)
        // cut off by the plane x + y + z = 50; the edges (15,10,25)-(20,10,20) and (20,5,25)-(20,10,20).
        let bx = Solid::Placed { solid: Box::new(Solid::Box { size: [40., 20., 25.] }), position: [0., 0., 12.5], rotation: [0.; 3] };
        let tool = loft(&[(20., vec![[10., 20.], [30., 0.], [40., 40.]]), (30., vec![[0., 20.], [20., 0.], [40., 40.]])]);
        let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(bx.clone()), tools: vec![tool] };
        let n3 = unit([1., 1., 1.]);
        let e1 = Edge { a: [15., 10., 25.], b: [20., 10., 20.], n1: [0., 1., 0.], n2: n3, ends: [([15., 10., 25.], up), ([20., 10., 20.], [1., 0., 0.])], concave: false };
        let e2 = Edge { a: [20., 5., 25.], b: [20., 10., 20.], n1: [1., 0., 0.], n2: n3, ends: [([20., 5., 25.], up), ([20., 10., 20.], [0., 1., 0.])], concave: false };
        if want("corner-one") {
            run("corner-cut-edge1", &cut, vec![vec![[17.5, 10., 22.5]]], round, Some(&e1));
            run("corner-cut-edge2", &cut, vec![vec![[20., 7.5, 22.5]]], round, Some(&e2));
            run("corner-both-one-feature", &cut, vec![vec![[17.5, 10., 22.5], [20., 7.5, 22.5]]], round, None);
            run("corner-both-two-features", &cut, vec![vec![[17.5, 10., 22.5]], vec![[20., 7.5, 22.5]]], round, None);
        }
        // The end meets two faces: the top edge y = 10 of the narrow end chamfered first.
        if want("two-faces") {
            run("top-edge-first", &l(40., 20.), vec![vec![[0., 10., 25.]]], round, None);
            run("top-edge-then-side", &l(40., 20.), vec![vec![[0., 10., 25.]], vec![[15., 10., 12.5]]], round, None);
        }
        // A flat Loft: the side edge leans far over its end face (one step further to the side).
        for h in [1., 2., 5.] {
            let flat = loft(&[(0., rect(0., 0., 40., 20.)), (h, rect(0., 0., 20., 20.))]);
            let e = Edge { a: [20., 10., 0.], b: [10., 10., h], n1: [0., 1., 0.], n2: unit([h, 0., 10.]), ends: [([20., 10., 0.], down), ([10., 10., h], up)], concave: false };
            if want("flat") { run(&format!("flat-h{h}"), &flat, vec![vec![[15., 10., h / 2.]]], round, Some(&e)); }
        }
        // A boss on a plate: the side edge's foot ends inside the stock.
        let plate = Solid::Placed { solid: Box::new(Solid::Box { size: [60., 40., 5.] }), position: [0., 0., -2.5], rotation: [0.; 3] };
        let boss = Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate), tools: vec![l(40., 20.)] };
        let e = Edge { a: [20., 10., 0.], b: [10., 10., 25.], n1: [0., 1., 0.], n2: unit([25., 0., 10.]), ends: [([20., 10., 0.], down), ([10., 10., 25.], up)], concave: false };
        if want("boss") { run("boss-on-plate", &boss, vec![vec![[15., 10., 12.5]]], round, Some(&e)); }
        // An end face that is not flat: the Loft under a cylinder of radius 200 along Y.
        let cyl = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: 200., top_radius: 200., height: 40. }), position: [0., 0., -175.], rotation: [0.; 3] };
        let curved = Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(l(40., 20.)), tools: vec![cyl] };
        if want("curved") { run("curved-top", &curved, vec![vec![[15., 10., 12.5]]], round, None); }
    }
}
