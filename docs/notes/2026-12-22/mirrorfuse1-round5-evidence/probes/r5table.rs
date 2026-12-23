// Round 5 table: seeds x repeats x gaps x stock x readers x instance x states,
// built through documents. At most four worker threads; every loop is bounded.
use solid_engine::{FacePick, HolePlacement, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, PlaneFace, PlaneSupport, ReferencePlane};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

type P2 = [f64; 2];
const UP: P3 = [0., 0., 1.];
const GAPS: [f64; 5] = [-1., 0., 0.5, 2., 6.];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Seed { Circle, Rect, L, Tri }
const SEEDS: [Seed; 4] = [Seed::Circle, Seed::Rect, Seed::L, Seed::Tri];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rep { Circ(u32), LinX, Lin30, Mirror }
const REPS: [Rep; 7] = [Rep::Circ(3), Rep::Circ(6), Rep::Circ(8), Rep::Circ(12), Rep::LinX, Rep::Lin30, Rep::Mirror];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reader { Radial, Centre, Offset, Edges, Sketch, PlaneR, CentreSide }
const READERS: [Reader; 7] = [Reader::Radial, Reader::Centre, Reader::Offset, Reader::Edges, Reader::Sketch, Reader::PlaneR, Reader::CentreSide];

fn outline(s: Seed) -> Outline {
    let path = |pts: &[P2]| Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() };
    match s {
        Seed::Circle => Outline::Circle { center: [0.; 2], radius: 5. },
        Seed::Rect => Outline::Rect { center: [0.; 2], size: [10., 6.] },
        Seed::L => path(&[[-5., -5.], [5., -5.], [5., 1.], [1., 1.], [1., 5.], [-5., 5.]]),
        Seed::Tri => path(&[[-5., -5.], [5., -5.], [0., 5.]]),
    }
}
fn poly(s: Seed) -> Vec<P2> {
    match s {
        Seed::Circle => (0..360).map(|k| { let a = k as f64 * PI / 180.; [5. * a.cos(), 5. * a.sin()] }).collect(),
        Seed::Rect => vec![[-5., -3.], [5., -3.], [5., 3.], [-5., 3.]],
        Seed::L => vec![[-5., -5.], [5., -5.], [5., 1.], [1., 1.], [1., 5.], [-5., 5.]],
        Seed::Tri => vec![[-5., -5.], [5., -5.], [0., 5.]],
    }
}
fn click(s: Seed) -> P2 { match s { Seed::Circle | Seed::Rect => [1., 1.], Seed::L => [-2., -2.], Seed::Tri => [0., -2.] } }
fn edge_points(s: Seed) -> Option<[P2; 2]> {
    match s {
        Seed::Circle => None,
        Seed::Rect => Some([[5., 0.], [0., 3.]]),
        Seed::L => Some([[5., -2.], [-2., 5.]]),
        Seed::Tri => Some([[0., -5.], [2.5, 0.]]),
    }
}

// 2D affine: x' = m x + t
#[derive(Clone, Copy, Debug)]
struct Aff { m: [[f64; 2]; 2], t: P2 }
impl Aff {
    fn id() -> Self { Self { m: [[1., 0.], [0., 1.]], t: [0.; 2] } }
    fn rot(a: f64) -> Self { let (s, c) = a.sin_cos(); Self { m: [[c, -s], [s, c]], t: [0.; 2] } }
    fn shift(t: P2) -> Self { Self { m: [[1., 0.], [0., 1.]], t } }
    fn refl(m: f64) -> Self { Self { m: [[-1., 0.], [0., 1.]], t: [2. * m, 0.] } }
    fn ap(&self, p: P2) -> P2 { [self.m[0][0] * p[0] + self.m[0][1] * p[1] + self.t[0], self.m[1][0] * p[0] + self.m[1][1] * p[1] + self.t[1]] }
    fn lin(&self, p: P2) -> P2 { [self.m[0][0] * p[0] + self.m[0][1] * p[1], self.m[1][0] * p[0] + self.m[1][1] * p[1]] }
    fn then(&self, o: &Aff) -> Aff {
        // o after self
        let m = [[0, 1].map(|j| o.m[0][0] * self.m[0][j] + o.m[0][1] * self.m[1][j]), [0, 1].map(|j| o.m[1][0] * self.m[0][j] + o.m[1][1] * self.m[1][j])];
        Aff { m, t: o.ap(self.t) }
    }
    fn inv(&self) -> Aff {
        let d = self.m[0][0] * self.m[1][1] - self.m[0][1] * self.m[1][0];
        let m = [[self.m[1][1] / d, -self.m[0][1] / d], [-self.m[1][0] / d, self.m[0][0] / d]];
        let t = [-(m[0][0] * self.t[0] + m[0][1] * self.t[1]), -(m[1][0] * self.t[0] + m[1][1] * self.t[1])];
        Aff { m, t }
    }
    fn ap3(&self, p: P3) -> P3 { let q = self.ap([p[0], p[1]]); [q[0], q[1], p[2]] }
}

fn seg_dist(a: P2, b: P2, c: P2, d: P2) -> f64 {
    let pd = |p: P2, a: P2, b: P2| {
        let ab = [b[0] - a[0], b[1] - a[1]];
        let l = ab[0] * ab[0] + ab[1] * ab[1];
        let t = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l).clamp(0., 1.);
        ((p[0] - a[0] - t * ab[0]).powi(2) + (p[1] - a[1] - t * ab[1]).powi(2)).sqrt()
    };
    let cr = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let (d1, d2, d3, d4) = (cr(c, d, a), cr(c, d, b), cr(a, b, c), cr(a, b, d));
    if d1 * d2 < 0. && d3 * d4 < 0. { return 0.; }
    pd(a, c, d).min(pd(b, c, d)).min(pd(c, a, b)).min(pd(d, a, b))
}
fn inside(p: P2, poly: &[P2]) -> bool {
    let mut c = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) { c = !c; }
    }
    c
}
fn bdist(p: P2, poly: &[P2]) -> f64 {
    (0..poly.len()).map(|i| seg_dist(p, p, poly[i], poly[(i + 1) % poly.len()])).fold(f64::INFINITY, f64::min)
}
// Signed distance between two polygons: the clearance, or minus the deepest sampled boundary point.
fn sd(a: &[P2], b: &[P2]) -> f64 {
    let mut pen: f64 = 0.;
    for (x, y) in [(a, b), (b, a)] {
        for i in 0..x.len() {
            let (p, q) = (x[i], x[(i + 1) % x.len()]);
            let n = (((q[0] - p[0]).hypot(q[1] - p[1])) / 0.02).ceil().max(1.) as usize;
            for k in 0..n {
                let t = k as f64 / n as f64;
                let s = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                if inside(s, y) { pen = pen.max(bdist(s, y)); }
            }
        }
    }
    if pen > 0. { return -pen; }
    let mut d = f64::INFINITY;
    for i in 0..a.len() { for j in 0..b.len() {
        d = d.min(seg_dist(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()]));
    } }
    d
}
fn bisect(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64, target: f64) -> f64 {
    for _ in 0..70 { let mid = 0.5 * (lo + hi); if f(mid) < target { lo = mid } else { hi = mid } }
    0.5 * (lo + hi)
}

#[derive(Clone, Debug)]
struct Config { seed: Seed, rep: Rep, gap: f64, down: f64, stock: bool, w0: Aff, theta0: f64, p0: P2, param: [f64; 2], r: f64 }

fn config(seed: Seed, rep: Rep, gap: f64, stock: bool) -> Config {
    let down = [(6., 2.), (2., 0.5), (0.5, 0.), (0., -1.), (-1., -2.)].iter().find(|g| g.0 == gap).unwrap().1;
    let base = poly(seed);
    let theta0 = if rep == Rep::Lin30 { -30f64.to_radians() } else { 0. };
    let circle = seed == Seed::Circle;
    let mut p0 = [0.; 2];
    let mut r = 0.;
    let param = |g: f64, p0: P2| -> f64 {
        let w0 = Aff::rot(theta0).then(&Aff::shift(p0));
        let a: Vec<P2> = base.iter().map(|&p| w0.ap(p)).collect();
        match rep {
            Rep::Circ(_) => {
                let rr = p0[0];
                if circle { 2. * ((10. + g) / (2. * rr)).asin() } else {
                    bisect(|phi| { let b: Vec<P2> = a.iter().map(|&p| Aff::rot(phi).ap(p)).collect(); sd(&a, &b) }, 1e-4, PI, g)
                }
            }
            Rep::LinX | Rep::Lin30 => if circle { 10. + g } else {
                bisect(|s| { let b: Vec<P2> = a.iter().map(|&p| [p[0] + s, p[1]]).collect(); sd(&a, &b) }, 0., 60., g)
            },
            Rep::Mirror => if circle { 5. + g / 2. } else {
                bisect(|m| { let b: Vec<P2> = a.iter().map(|&p| [2. * m - p[0], p[1]]).collect(); sd(&a, &b) }, -10., 30., g)
            },
        }
    };
    if let Rep::Circ(n) = rep {
        let pitch = 2. * PI / n as f64;
        r = if circle { (10. + gap) / (2. * (PI / n as f64).sin()) } else {
            bisect(|rr| { let a: Vec<P2> = base.iter().map(|&p| [p[0] + rr, p[1]]).collect(); let b: Vec<P2> = a.iter().map(|&p| Aff::rot(pitch).ap(p)).collect(); sd(&a, &b) }, 0.01, 300., gap)
        };
        p0 = [r, 0.];
    }
    let param = [param(gap, p0), param(down, p0)];
    let param = if let Rep::Circ(n) = rep { [2. * PI / n as f64, param[1]] } else { param };
    let w0 = Aff::rot(theta0).then(&Aff::shift(p0));
    Config { seed, rep, gap, down, stock, w0, theta0, p0, param, r }
}

impl Config {
    fn count(&self) -> u32 { match self.rep { Rep::Circ(n) => n, Rep::LinX | Rep::Lin30 => 3, Rep::Mirror => 2 } }
    fn last(&self) -> u32 { self.count() - 1 }
    // world transform of instance k from instance 0 at a parameter
    fn inst(&self, k: u32, param: f64) -> Aff {
        match self.rep {
            Rep::Circ(_) => Aff::rot(k as f64 * param),
            Rep::LinX | Rep::Lin30 => Aff::shift([k as f64 * param, 0.]),
            Rep::Mirror => if k == 0 { Aff::id() } else { Aff::refl(param) },
        }
    }
    fn kind(&self, param: f64) -> PatternKind {
        match self.rep {
            // The made state is the full circle; an edit is a partial sweep of the same count.
            Rep::Circ(n) if (param - 2. * PI / n as f64).abs() < 1e-12 => PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: n },
            Rep::Circ(n) => PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: (param * (n - 1) as f64).to_degrees(), count: n },
            _ => PatternKind::Linear { axis: Axis::X, spacing: param, count: 3 },
        }
    }
    fn set(&self, d: &mut Document, r: ItemId, param: f64) -> bool {
        match self.rep {
            Rep::Mirror => d.set_mirror(r, Plane3::Yz, param, true),
            _ => d.set_pattern(r, self.kind(param)),
        }
    }
    fn neighbour_dir(&self, k: u32) -> P2 {
        let c = |j: u32| self.inst(j, self.param[0]).ap(self.w0.ap([0., 0.]));
        let other = match self.rep { Rep::Mirror => 1 - k, _ => if k == 0 { 1 } else { k - 1 } };
        let (a, b) = (c(k), c(other));
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        if l < 1e-9 { [1., 0.] } else { [d[0] / l, d[1] / l] }
    }
    fn radial_dir(&self, k: u32) -> P2 {
        match self.rep {
            Rep::Circ(_) => { let c = self.inst(k, self.param[0]).ap(self.w0.ap([0., 0.])); let l = c[0].hypot(c[1]); [c[0] / l, c[1] / l] }
            _ => [0., 1.],
        }
    }
    fn label(&self) -> String {
        let rep = match self.rep { Rep::Circ(n) => format!("circ{n}"), Rep::LinX => "linx".into(), Rep::Lin30 => "lin30".into(), Rep::Mirror => "mirror".into() };
        format!("{:?}_{rep}_g{}_{}", self.seed, self.gap, if self.stock { "plate" } else { "free" })
    }
}

struct Built { doc: Document, seed: ItemId, r: ItemId }

fn sketch_at(d: &mut Document, c: &Config, ol: Outline) -> ItemId {
    let sk = d.add_sketch_placed(Plane::Xy, [c.p0[0], c.p0[1], 0.], [0., 0., c.theta0.to_degrees()]).unwrap();
    d.try_sketch_add(sk, ol).unwrap();
    sk
}
fn part(d: &mut Document, r: ItemId) {
    if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
}

fn build(c: &Config, repeat: bool) -> Result<Built, String> {
    let mut d = Document::new();
    let seed = if c.stock {
        // a plate covering every copy in both states
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for param in c.param { for k in 0..c.count() {
            for p in poly(c.seed) { let q = c.inst(k, param).ap(c.w0.ap(p)); for i in 0..2 { lo[i] = lo[i].min(q[i]); hi[i] = hi[i].max(q[i]); } }
        } }
        let sp = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        d.try_sketch_add(sp, Outline::Rect { center: [0, 1].map(|i| 0.5 * (lo[i] + hi[i])), size: [0, 1].map(|i| hi[i] - lo[i] + 20.) }).map_err(|e| format!("{e:?}"))?;
        let plate = d.extrude(sp, 4.).ok_or("plate")?;
        let sk = sketch_at(&mut d, c, outline(c.seed));
        d.extrude_on_body(CombineMode::Union, plate, sk, 10.).map_err(|e| format!("seed {e:?}"))?.0
    } else {
        let sk = sketch_at(&mut d, c, outline(c.seed));
        d.extrude(sk, 10.).ok_or("seed")?
    };
    if !repeat { return Ok(Built { doc: d, seed, r: seed }); }
    let r = match c.rep {
        Rep::Mirror => d.mirror_with_mode(seed, Plane3::Yz, c.param[0], true, !c.stock).ok_or("mirror")?,
        _ => { let r = d.pattern(seed, c.kind(c.param[0])).ok_or("pattern")?; if c.stock { part(&mut d, r); } r }
    };
    Ok(Built { doc: d, seed, r })
}

fn mesh(d: &Document, root: ItemId, e: &mut MeshEngine) -> Result<std::sync::Arc<solid_engine::Mesh>, String> {
    let h = d.build_history(root, e, &|| false).ok_or("history")?;
    let mut faults: Vec<String> = h.rows.iter().filter_map(|(&id, r)| r.reason().map(|s| format!("{id}: {s}"))).collect();
    faults.sort();
    if !faults.is_empty() { return Err(format!("faults {faults:?}")); }
    let m = h.rows.get(&root).and_then(|r| r.mesh.clone()).ok_or("no mesh")?;
    if !m.exact { return Err("not exact".into()); }
    Ok(m)
}

// What a reader is in world terms on instance k at the made parameter.
struct Pick { point: P3, normal: P3, edges: Option<[P3; 2]> }
fn pick(c: &Config, rd: Reader, k: u32, inst_param: f64) -> Option<Pick> {
    let a = c.inst(k, inst_param).then(&Aff::id());
    let w = |p: P2, z: f64| { let q = a.ap(c.w0.ap(p)); [q[0], q[1], z] };
    match rd {
        Reader::Radial => {
            if c.seed != Seed::Circle { return None; }
            let dir = c.radial_dir(k);
            let centre = w([0., 0.], 0.);
            let z = if c.stock { 7. } else { 5. };
            Some(Pick { point: [centre[0] + 5. * dir[0], centre[1] + 5. * dir[1], z], normal: [dir[0], dir[1], 0.], edges: None })
        }
        Reader::Centre | Reader::Offset | Reader::Sketch | Reader::PlaneR => Some(Pick { point: w(click(c.seed), 10.), normal: UP, edges: None }),
        Reader::Edges => edge_points(c.seed).map(|e| Pick { point: w(click(c.seed), 10.), normal: UP, edges: Some(e.map(|p| w(p, 10.))) }),
        Reader::CentreSide => {
            if c.seed == Seed::Circle { return None; }
            let want = c.neighbour_dir(k);
            let pl: Vec<P2> = poly(c.seed).iter().map(|&p| a.ap(c.w0.ap(p))).collect();
            let area: f64 = (0..pl.len()).map(|i| { let (p, q) = (pl[i], pl[(i + 1) % pl.len()]); p[0] * q[1] - q[0] * p[1] }).sum();
            let mut best: Option<(f64, P2, P2)> = None;
            for i in 0..pl.len() {
                let (p, q) = (pl[i], pl[(i + 1) % pl.len()]);
                let e = [q[0] - p[0], q[1] - p[1]];
                let l = e[0].hypot(e[1]);
                let n = if area > 0. { [e[1] / l, -e[0] / l] } else { [-e[1] / l, e[0] / l] };
                let score = n[0] * want[0] + n[1] * want[1];
                let mid = [0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1])];
                let ext = mid[0] * want[0] + mid[1] * want[1];
                let s = score * 1000. + ext;
                if best.is_none_or(|b| s > b.0) { best = Some((s, mid, n)); }
            }
            let (_, mid, n) = best?;
            Some(Pick { point: [mid[0], mid[1], 7.], normal: [n[0], n[1], 0.], edges: None })
        }
    }
}

// Make the reader on `body`; returns (base, root, witness?)
fn make(d: &mut Document, body: ItemId, rd: Reader, p: &Pick, e: &mut MeshEngine, from_end: f64) -> Result<(ItemId, ItemId, bool), String> {
    let m = mesh(d, body, e)?;
    match rd {
        Reader::Radial => {
            let fi = m.face_at(p.point, p.normal).ok_or("cyl face_at None")?;
            let mut pk = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fi), point: p.point, normal: p.normal }).map_err(|e| e.message)?.ok_or("cylinder_hole_pick None")?;
            pk.location.upper = false;
            pk.location.from_end = from_end;
            let h = d.hole_on_cylinder(body, pk, 2.).ok_or("hole_on_cylinder None")?;
            if !d.set_hole(h, 2., Some(3.)) { return Err("set_hole".into()); }
            Ok((body, h, false))
        }
        Reader::Centre | Reader::Offset | Reader::CentreSide | Reader::Edges => {
            let fi = m.face_at(p.point, p.normal).ok_or("face_at None")? as usize;
            let fname = m.face_name(fi).ok_or("face_name None")?;
            let (hit, mut name) = m.anchored_hole_entry(fname, FacePick { point: p.point, normal: p.normal }).ok_or("anchored None")?;
            let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
            if rd == Reader::Edges {
                let hp = HolePlacement::new(&m, id, hit, Some(&name)).ok_or("HolePlacement None")?;
                let e = p.edges.unwrap();
                let mut names = Vec::new();
                for q in e { let ei = m.edge_at(q).ok_or("edge_at None")?; names.push(hp.edge_at(ei as usize, q).map_err(|e| e.message)?); }
                let (at, names) = hp.from_edges(&[names[0].clone(), names[1].clone()]).map_err(|e| e.message)?;
                let h = d.hole(body, 2., Some(2.), at).ok_or("hole None")?;
                d.set_pick_names(h, names);
                return Ok((body, h, false));
            }
            let h = d.hole(body, 2., Some(2.), hit).ok_or("hole None")?;
            if rd == Reader::Offset { name.set_offset([1., 0.]); } else {
                let hp = HolePlacement::new(&m, id, hit, Some(&name)).ok_or("HolePlacement None")?;
                let (cp, cn) = hp.centred().map_err(|e| e.message)?;
                d.set_hole_pick(h, cp);
                name = cn;
            }
            d.set_pick_names(h, vec![Some(name)]);
            Ok((body, h, false))
        }
        Reader::Sketch | Reader::PlaneR => {
            let fi = m.face_at(p.point, p.normal).ok_or("face_at None")? as usize;
            let (name, grid, plane) = m.sketch_support(fi).ok_or("sketch_support None")?;
            let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| format!("resolve {e:?}"))?;
            let (u, v, _) = frame.axes();
            let center = [u, v].map(|a| (0..3).map(|j| a[j] * (p.point[j] - frame.position[j])).sum());
            let s = if rd == Reader::PlaneR {
                let id = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: body, grid, plane }), offset: 3. }, vec![name])?;
                d.add_sketch_on_plane(id).ok_or("sketch on plane")?
            } else {
                let s = d.add_sketch(plane);
                d.attach_sketch(s, body, name, grid, plane, (frame.position, frame.rotation)).map_err(|e| format!("{e:?}"))?;
                s
            };
            d.try_sketch_add(s, Outline::Rect { center, size: [1.; 2] }).map_err(|e| format!("{e:?}"))?;
            let w = d.extrude(s, 2.).ok_or("witness")?;
            Ok((body, w, true))
        }
    }
}

// status, place, all reasons, exact
fn measure(d: &Document, base: ItemId, root: ItemId, witness: bool, e: &mut MeshEngine) -> (String, Option<P3>, String, bool) {
    let Some(h) = d.build_history(root, e, &|| false) else { return ("HISTORY_NONE".into(), None, String::new(), false) };
    let mut faults: Vec<(ItemId, String)> = h.rows.iter().filter_map(|(&id, r)| r.reason().map(|s| (id, s.to_string()))).collect();
    faults.sort_by_key(|(id, _)| *id);
    let fs = faults.iter().map(|(_, s)| s.clone()).collect::<Vec<_>>().join(" || ");
    let root_failed = h.rows.get(&root).is_some_and(|r| r.reason().is_some()) || !faults.is_empty();
    let Some(after) = h.rows.get(&root).and_then(|r| r.mesh.clone()) else { return ("NO_MESH".into(), None, fs, false) };
    if root_failed { return ("FAIL".into(), None, fs, after.exact); }
    if witness { return ("BUILT".into(), Some(after.centre), fs, after.exact); }
    let Some(b) = h.rows.get(&base).and_then(|r| r.mesh.clone()) else { return ("BASE_NO_MESH".into(), None, fs, false) };
    let dv = after.volume - b.volume;
    if dv.abs() < 1e-9 { return ("NONE".into(), None, fs, after.exact); }
    let at: P3 = [0, 1, 2].map(|i| (after.volume * after.centre[i] - b.volume * b.centre[i]) / dv);
    ("BUILT".into(), Some(at), fs, after.exact)
}

struct Job { c: Config, rd: Reader, k: u32 }
fn label(j: &Job) -> String { format!("{}\t{:?}\t{}", j.c.label(), j.rd, if j.k == 0 { "orig".to_string() } else { format!("last{}", j.k + 1) }) }

fn fmt(p: Option<P3>) -> String { p.map_or("-".into(), |p| format!("({:.6},{:.6},{:.6})", p[0], p[1], p[2])) }

fn run_job(j: &Job, docs: &str, external: Option<String>) -> Vec<String> {
    let c = &j.c;
    let lab = label(j);
    let mut out = Vec::new();
    let Some(pk) = pick(c, j.rd, j.k, c.param[0]) else { return vec![format!("{lab}\tmade\tN/A\t-\t-\t\t-")] };
    // the reference: the same reader on the seed before the repeat, at instance 0, carried
    let refpk = {
        let back = c.inst(j.k, c.param[0]).inv();
        Pick { point: back.ap3(pk.point), normal: { let n = back.lin([pk.normal[0], pk.normal[1]]); [n[0], n[1], pk.normal[2]] }, edges: pk.edges.map(|e| e.map(|q| back.ap3(q))) }
    };
    let e = &mut MeshEngine::new();
    let built = match build(c, true) { Ok(b) => b, Err(e) => return vec![format!("{lab}\tmade\tSETUP_ERR\t-\t-\t{e}\t-")] };
    let pref = {
        let single = match build(c, false) { Ok(b) => b, Err(e) => return vec![format!("{lab}\tmade\tSETUP_ERR\t-\t-\t{e}\t-")] };
        let mut d = single.doc;
        match make(&mut d, single.seed, j.rd, &refpk, e, if c.stock { 3. } else { 5. }) {
            Ok((b, r, w)) => { let (s, p, f, _) = measure(&d, b, r, w, e); if s == "BUILT" { p } else { out.push(format!("{lab}\tref\t{s}\t-\t-\t{f}\t-")); None } }
            Err(e) => { out.push(format!("{lab}\tref\tREF_ERR\t-\t-\t{e}\t-")); None }
        }
    };
    let hand = |param: f64| pref.map(|p| c.inst(j.k, param).ap3(p));
    let mut d = built.doc.build_snapshot();
    let (base, root, witness) = if let Some(text) = &external {
        let mut it = text.splitn(2, '\n');
        let ids: Vec<u64> = it.next().unwrap().split_whitespace().map(|s| s.parse().unwrap()).collect();
        d = Document::from_json(it.next().unwrap()).unwrap();
        out.push(format!("{lab}\tmade\tMAKE_ERR_HERE\t-\t{}\t(opened the other tree's document)\t-", fmt(hand(c.param[0]))));
        (ids[0], ids[1], ids[2] == 1)
    } else {
        match make(&mut d, built.r, j.rd, &pk, e, if c.stock { 3. } else { 5. }) {
            Ok(x) => x,
            Err(e) => { out.push(format!("{lab}\tmade\tMAKE_ERR\t-\t{}\t{e}\t-", fmt(hand(c.param[0])))); return out; }
        }
    };
    if external.is_none() {
        let name = lab.replace('\t', "__");
        std::fs::write(format!("{docs}/{name}.txt"), format!("{base} {root} {}\n{}", u8::from(witness), d.to_json())).unwrap();
    }
    let mut d = Document::from_json(&d.to_json()).unwrap();
    let mut row = |state: &str, d: &Document, param: f64, extra: &str, e: &mut MeshEngine| {
        let (s, p, f, exact) = measure(d, base, root, witness, e);
        let h = hand(param);
        let s = if s == "BUILT" {
            match (p, h) { (Some(p), Some(h)) if (0..3).all(|i| (p[i] - h[i]).abs() < 1e-3) => "AT".to_string(), (Some(_), Some(_)) => "ELSE".into(), _ => "BUILT_NOHAND".into() }
        } else { s };
        out.push(format!("{lab}\t{state}\t{s}\t{}\t{}\t{f}\t{exact}{extra}", fmt(p), fmt(h)));
    };
    if external.is_none() { row("made", &d, c.param[0], "", e); }
    if !c.set(&mut d, built.r, c.param[1]) { out.push(format!("{lab}\tedit\tEDIT_REFUSED\t-\t-\t\t-")); return out; }
    row("edit", &d, c.param[1], "", e);
    if !c.set(&mut d, built.r, c.param[0]) { out.push(format!("{lab}\tback\tEDIT_REFUSED\t-\t-\t\t-")); return out; }
    row("back", &d, c.param[0], "", e);
    assert!(d.undo());
    row("undo", &d, c.param[1], "", e);
    assert!(d.redo());
    row("redo", &d, c.param[0], "", e);
    let text = d.to_json();
    let re = Document::from_json(&text).unwrap();
    let same = re.to_json() == text;
    row("reopen", &re, c.param[0], &format!("\tbytes_same={same}"), e);
    out
}

fn jobs() -> Vec<Job> {
    let mut v = Vec::new();
    for seed in SEEDS { for rep in REPS { for gap in GAPS { for stock in [false, true] {
        let c = config(seed, rep, gap, stock);
        for rd in READERS {
            let ok = match rd { Reader::Radial => seed == Seed::Circle, Reader::Edges | Reader::CentreSide => seed != Seed::Circle, _ => true };
            if !ok { continue; }
            for k in [0, c.last()] { v.push(Job { c: c.clone(), rd, k }); }
        }
    } } } }
    v
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args[1].as_str();
    let out_path = &args[2];
    let docs = &args[3];
    let all = jobs();
    let filter = std::env::var("R5_FILTER").ok();
    let list: Vec<(usize, Option<String>)> = match mode {
        "table" => {
            // R5_CHUNK=i/n takes every n-th job from i, so a chunk fits a foreground call.
            let chunk: Option<(usize, usize)> = std::env::var("R5_CHUNK").ok().map(|s| { let (a, b) = s.split_once('/').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) });
            (0..all.len()).filter(|&i| filter.as_ref().is_none_or(|f| label(&all[i]).contains(f.as_str())))
                .filter(|&i| chunk.is_none_or(|(a, n)| i % n == a)).map(|i| (i, None)).collect()
        }
        // cross <other docs> : jobs whose make failed here, from the other's documents (listed one per line on stdin as labels)
        "cross" => {
            let other = &args[4];
            let wanted: Vec<String> = std::io::stdin().lines().map(|l| l.unwrap()).collect();
            (0..all.len()).filter(|&i| wanted.contains(&label(&all[i]))).filter_map(|i| {
                let name = label(&all[i]).replace('\t', "__");
                std::fs::read_to_string(format!("{other}/{name}.txt")).ok().map(|t| (i, Some(t)))
            }).collect()
        }
        "configs" => {
            let mut seen = std::collections::BTreeSet::new();
            let mut lines = vec![];
            for j in &all { if seen.insert(j.c.label()) {
                lines.push(format!("{}\tR={:.6}\tparam={:.9},{:.9}\tdown={}", j.c.label(), j.c.r, j.c.param[0], j.c.param[1], j.c.down));
            } }
            std::fs::write(out_path, lines.join("\n") + "\n").unwrap();
            println!("{} jobs, {} configs", all.len(), seen.len());
            return;
        }
        _ => panic!("mode"),
    };
    eprintln!("{} jobs", list.len());
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![Vec::new(); list.len()]);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= list.len() { break; }
                let (j, ext) = &list[i];
                let lines = run_job(&all[*j], docs, ext.clone());
                results.lock().unwrap()[i] = lines;
                if i % 100 == 0 { eprintln!("{i}/{}", list.len()); }
            });
        }
    });
    let text = results.into_inner().unwrap().into_iter().flatten().collect::<Vec<_>>().join("\n") + "\n";
    std::fs::write(out_path, text).unwrap();
}
