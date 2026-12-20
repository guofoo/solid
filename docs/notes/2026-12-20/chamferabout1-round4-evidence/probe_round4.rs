use makepad_csg_cad as cad;
use makepad_csg_math::Vec3d;
use makepad_csg_mesh::{volume::mesh_volume, TriMesh};
use solid_engine::{
    rounded_within, shown_step, BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile,
    ProfileSection, Segment, SketchFrame, Solid, P3,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufWriter, Write};

// =============================================================================
// Exact arbitrary-precision signed integer for bit-exact f64 triangle volume
// =============================================================================
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct BigInt {
    neg: bool,
    limbs: Vec<u32>, // little-endian base 2^32
}

impl BigInt {
    fn zero() -> Self {
        Self { neg: false, limbs: Vec::new() }
    }
    fn from_i64(v: i64) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let neg = v < 0;
        let a = v.unsigned_abs();
        let lo = a as u32;
        let hi = (a >> 32) as u32;
        let mut limbs = vec![lo];
        if hi != 0 {
            limbs.push(hi);
        }
        Self { neg, limbs }
    }
    fn norm(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
        if self.limbs.is_empty() {
            self.neg = false;
        }
    }
    fn cmp_abs(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
        a.len().cmp(&b.len()).then_with(|| {
            for i in (0..a.len()).rev() {
                match a[i].cmp(&b[i]) {
                    std::cmp::Ordering::Equal => continue,
                    o => return o,
                }
            }
            std::cmp::Ordering::Equal
        })
    }
    fn add_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let n = a.len().max(b.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let s = carry + *a.get(i).unwrap_or(&0) as u64 + *b.get(i).unwrap_or(&0) as u64;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        out
    }
    fn sub_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        // assumes a >= b
        let mut out = Vec::with_capacity(a.len());
        let mut borrow = 0i64;
        for i in 0..a.len() {
            let d = a[i] as i64 - *b.get(i).unwrap_or(&0) as i64 - borrow;
            if d < 0 {
                out.push((d + (1i64 << 32)) as u32);
                borrow = 1;
            } else {
                out.push(d as u32);
                borrow = 0;
            }
        }
        out
    }
    fn add(&self, o: &Self) -> Self {
        let mut r = if self.neg == o.neg {
            Self { neg: self.neg, limbs: Self::add_abs(&self.limbs, &o.limbs) }
        } else {
            match Self::cmp_abs(&self.limbs, &o.limbs) {
                std::cmp::Ordering::Equal => Self::zero(),
                std::cmp::Ordering::Greater => {
                    Self { neg: self.neg, limbs: Self::sub_abs(&self.limbs, &o.limbs) }
                }
                std::cmp::Ordering::Less => {
                    Self { neg: o.neg, limbs: Self::sub_abs(&o.limbs, &self.limbs) }
                }
            }
        };
        r.norm();
        r
    }
    fn sub(&self, o: &Self) -> Self {
        let mut neg_o = o.clone();
        if !neg_o.limbs.is_empty() {
            neg_o.neg = !neg_o.neg;
        }
        self.add(&neg_o)
    }
    fn mul(&self, o: &Self) -> Self {
        if self.limbs.is_empty() || o.limbs.is_empty() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + o.limbs.len()];
        for (i, &ai) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &bj) in o.limbs.iter().enumerate() {
                let prod = (ai as u64) * (bj as u64) + out[i + j] as u64 + carry;
                out[i + j] = prod as u32;
                carry = prod >> 32;
            }
            out[i + o.limbs.len()] = carry as u32;
        }
        let mut r = Self { neg: self.neg != o.neg, limbs: out };
        r.norm();
        r
    }
    fn shl(&self, bits: u32) -> Self {
        if self.limbs.is_empty() || bits == 0 {
            return self.clone();
        }
        let word_shift = (bits / 32) as usize;
        let bit_shift = bits % 32;
        let mut out = vec![0u32; word_shift + self.limbs.len() + 1];
        let mut carry = 0u32;
        for (i, &w) in self.limbs.iter().enumerate() {
            if bit_shift == 0 {
                out[i + word_shift] = w;
            } else {
                out[i + word_shift] = (w << bit_shift) | carry;
                carry = w >> (32 - bit_shift);
            }
        }
        if carry != 0 {
            out[self.limbs.len() + word_shift] = carry;
        }
        let mut r = Self { neg: self.neg, limbs: out };
        r.norm();
        r
    }
    fn to_f64_scaled(&self, pow2: i32) -> f64 {
        if self.limbs.is_empty() {
            return 0.0;
        }
        // Take top 3 limbs (~65..96 bits) for exact rounding into f64
        let n = self.limbs.len();
        let top = self.limbs[n - 1];
        let top_bits = 32 - top.leading_zeros() as usize;
        let total_bits = (n - 1) * 32 + top_bits;
        let mut val = 0.0_f64;
        let take = n.min(3);
        for k in 0..take {
            val = val * 4294967296.0 + self.limbs[n - 1 - k] as f64;
        }
        let dropped_bits = ((n - take) * 32) as i32;
        let _ = total_bits;
        let signed = if self.neg { -val } else { val };
        signed * 2.0_f64.powi(pow2 + dropped_bits)
    }
}

fn f64_dyadic(x: f64) -> (i64, i32) {
    if x == 0.0 {
        return (0, 0);
    }
    let bits = x.to_bits();
    let sign = if (bits >> 63) != 0 { -1i64 } else { 1i64 };
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if raw_exp == 0 {
        (sign * (frac as i64), -1074)
    } else {
        (sign * (((1u64 << 52) | frac) as i64), raw_exp - 1075)
    }
}

/// Bit-exact signed volume on triangles' own f64 coordinates, computed in exact BigInt arithmetic
/// about the first vertex (mathematically identical to world origin for closed meshes, and faster).
fn exact_tris_volume(tris: &[[P3; 3]]) -> f64 {
    if tris.is_empty() {
        return 0.0;
    }
    let mut e_min = i32::MAX;
    for t in tris {
        for p in t {
            for &c in p {
                if c != 0.0 && c.is_finite() {
                    let (_, e) = f64_dyadic(c);
                    e_min = e_min.min(e);
                }
            }
        }
    }
    if e_min == i32::MAX {
        return 0.0;
    }
    let to_big = |x: f64| -> BigInt {
        if x == 0.0 {
            return BigInt::zero();
        }
        let (m, e) = f64_dyadic(x);
        BigInt::from_i64(m).shl((e - e_min) as u32)
    };
    let o = tris[0][0];
    let ox = to_big(o[0]);
    let oy = to_big(o[1]);
    let oz = to_big(o[2]);
    let mut total = BigInt::zero();
    for &[pa, pb, pc] in tris {
        let ax = to_big(pa[0]).sub(&ox);
        let ay = to_big(pa[1]).sub(&oy);
        let az = to_big(pa[2]).sub(&oz);
        let abx = to_big(pb[0]).sub(&ox).sub(&ax);
        let aby = to_big(pb[1]).sub(&oy).sub(&ay);
        let abz = to_big(pb[2]).sub(&oz).sub(&az);
        let acx = to_big(pc[0]).sub(&ox).sub(&ax);
        let acy = to_big(pc[1]).sub(&oy).sub(&ay);
        let acz = to_big(pc[2]).sub(&oz).sub(&az);
        let cx = aby.mul(&acz).sub(&abz.mul(&acy));
        let cy = abz.mul(&acx).sub(&abx.mul(&acz));
        let cz = abx.mul(&acy).sub(&aby.mul(&acx));
        let term = ax.mul(&cx).add(&ay.mul(&cy)).add(&az.mul(&cz));
        total = total.add(&term);
    }
    total.to_f64_scaled(3 * e_min) / 6.0
}

fn exact_trimesh_volume(m: &TriMesh) -> f64 {
    let tris: Vec<[P3; 3]> = m
        .triangles
        .iter()
        .map(|t| t.map(|i| {
            let v = m.vertices[i as usize];
            [v.x, v.y, v.z]
        }))
        .collect();
    exact_tris_volume(&tris)
}

fn bbox_mid_tris(tris: &[[P3; 3]]) -> P3 {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for t in tris {
        for p in t {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1]), 0.5 * (lo[2] + hi[2])]
}

fn bbox_mid_trimesh(m: &TriMesh) -> Vec3d {
    let bb = m.bounding_box();
    (bb.min + bb.max) * 0.5
}

fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: P3) -> f64 { dot(a, a).sqrt() }

/// World-origin volume identically matching makepad_csg_mesh::volume::mesh_volume
fn world_tris_volume(tris: &[[P3; 3]]) -> f64 {
    let mut vol = 0.0;
    for &[a, b, c] in tris {
        vol += dot(a, cross(b, c));
    }
    vol / 6.0
}

/// Body-local volume about `origin`, returning (vol, abs_sum_over_6).
fn local_tris_volume(tris: &[[P3; 3]], origin: P3) -> (f64, f64) {
    let mut sum = 0.0;
    let mut abs_sum = 0.0;
    for &[pa, pb, pc] in tris {
        let a = sub(pa, origin);
        let ab = sub(pb, pa);
        let ac = sub(pc, pa);
        let term = dot(a, cross(ab, ac));
        sum += term;
        abs_sum += term.abs();
    }
    (sum / 6.0, abs_sum / 6.0)
}

fn local_trimesh_volume(m: &TriMesh, origin: Vec3d) -> (f64, f64) {
    let mut sum = 0.0;
    let mut abs_sum = 0.0;
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.vertices[i as usize] - origin);
        let term = a.dot((b - a).cross(c - a));
        sum += term;
        abs_sum += term.abs();
    }
    (sum / 6.0, abs_sum / 6.0)
}

fn tris_area(tris: &[[P3; 3]]) -> f64 {
    let mut area = 0.0;
    for &[a, b, c] in tris {
        area += 0.5 * norm(cross(sub(b, a), sub(c, a)));
    }
    area
}

fn non_manifold_edges(mesh: &Mesh) -> usize {
    let mut edge_cnt: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
    let key = |p: [f64; 3]| {
        [
            (p[0] * 1e5).round() as i64,
            (p[1] * 1e5).round() as i64,
            (p[2] * 1e5).round() as i64,
        ]
    };
    for (_, [a, b, c]) in mesh.face_triangles() {
        let (ka, kb, kc) = (key(a), key(b), key(c));
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            if u == v { continue; }
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edge_cnt.entry(k).or_insert(0) += s;
        }
    }
    edge_cnt.values().filter(|&&v| v != 0).count()
}

fn point_tri_dist2(p: P3, a: P3, b: P3, c: P3) -> f64 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0. && d2 <= 0. { return dot(ap, ap); }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0. && d4 <= d3 { return dot(bp, bp); }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        let v = d1 / (d1 - d3);
        let d = sub(p, [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]);
        return dot(d, d);
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0. && d5 <= d6 { return dot(cp, cp); }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        let w = d2 / (d2 - d6);
        let d = sub(p, [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]);
        return dot(d, d);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && (d4 - d3) >= 0. && (d5 - d6) >= 0. {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let d = sub(p, [b[0] + w * (c[0] - b[0]), b[1] + w * (c[1] - b[1]), b[2] + w * (c[2] - b[2])]);
        return dot(d, d);
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = [a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w];
    let d = sub(p, q);
    dot(d, d)
}

fn mesh_dist(tris: &[[P3; 3]], p: P3) -> f64 {
    let mut best2 = f64::INFINITY;
    for &[a, b, c] in tris {
        let d2 = point_tri_dist2(p, a, b, c);
        if d2 < best2 { best2 = d2; }
    }
    best2.sqrt()
}

// Reconstruct exact TriMesh from Mesh::face_triangles so we can build the identical cutter via finish.rs logic
fn trimesh_from_mesh(m: &Mesh) -> TriMesh {
    let mut tm = TriMesh::new();
    let mut vmap: HashMap<[u64; 3], u32> = HashMap::new();
    for (_, tri) in m.face_triangles() {
        let mut idx = [0u32; 3];
        for (k, p) in tri.iter().enumerate() {
            let key = [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()];
            idx[k] = *vmap.entry(key).or_insert_with(|| {
                let id = tm.vertices.len() as u32;
                tm.vertices.push(Vec3d::new(p[0], p[1], p[2]));
                id
            });
        }
        tm.triangles.push(idx);
    }
    tm
}

// Exact copy of crates/engine/src/finish.rs::straight_tool so our cutter TriMesh matches bit-for-bit
fn straight_tool(mesh: &TriMesh, c: &cad::EdgeChain, op: cad::EdgeOp, tol: &cad::Tolerance) -> Result<TriMesh, String> {
    let a = c.points[0];
    let b = *c.points.last().unwrap();
    let axis = (b - a).normalize();
    let u = c.n1.cross(axis).normalize();
    let v = axis.cross(u);
    let f2 = axis.cross(c.n2).normalize();
    let theta = u.dot(f2).clamp(-1., 1.).acos();
    if !(0.01..PI - 0.01).contains(&theta) {
        return Err("folded".into());
    }
    let (size, mut points) = match op {
        cad::EdgeOp::Chamfer(d) => (d, vec![u * d, f2 * d]),
        cad::EdgeOp::Fillet(r) => {
            let center = (u + f2).normalize() * (r / (theta / 2.).sin());
            let first = u * (r / (theta / 2.).tan()) - center;
            let last = f2 * (r / (theta / 2.).tan()) - center;
            let sweep = first.cross(last).dot(axis).atan2(first.dot(last));
            let steps = tol.segments(r, sweep).max(4);
            let mut arc = Vec::new();
            for k in 0..=steps {
                let (s, co) = (sweep * k as f64 / steps as f64).sin_cos();
                arc.push(center + first * co + axis.cross(first) * s);
            }
            (r, arc)
        }
    };
    let side = if c.concave { -1. } else { 1. };
    let lift = size * side;
    points.extend([*points.last().unwrap() + c.n2 * lift, (c.n1 + c.n2) * lift, points[0] + c.n1 * lift]);
    let outline = points.iter().map(|p| [p.dot(u), p.dot(v)]).collect();
    let region = cad::Region { outer: cad::region::oriented(outline, true), holes: vec![] };
    let mut before = if c.concave { 0. } else { 0.02 };
    let mut after = before;
    if !c.concave {
        for &i in mesh.triangles.iter().flatten() {
            let p = mesh.vertices[i as usize];
            if (p - a).dot(axis) < -1e-9 { before = 0.; }
            if (p - b).dot(axis) > 1e-9 { after = 0.; }
            if before == 0. && after == 0. { break; }
        }
    }
    let mut tool = cad::extrude(&[region], a.distance(b) + (before + after), 0., false)?;
    tool.clear_normals();
    for p in &mut tool.vertices {
        *p = a + u * p.x + v * p.y + axis * (p.z - before);
    }
    Ok(tool)
}

fn build_cutter_for_pick(stock_tm: &TriMesh, pick: P3, size: f64, round: bool) -> Option<(TriMesh, cad::EdgeChain)> {
    let chains = cad::feature_edges(stock_tm, 30.0);
    let pv = Vec3d::new(pick[0], pick[1], pick[2]);
    let mut best_i = None;
    let mut best_d2 = f64::INFINITY;
    for (ci, c) in chains.iter().enumerate() {
        let n = if c.closed { c.points.len() } else { c.points.len().saturating_sub(1) };
        for i in 0..n {
            let a = c.points[i];
            let b = c.points[(i + 1) % c.points.len()];
            let ab = b - a;
            let ab2 = ab.dot(ab);
            let t = if ab2 > 0. { ((pv - a).dot(ab) / ab2).clamp(0., 1.) } else { 0. };
            let q = a + ab * t;
            let d2 = (pv - q).dot(pv - q);
            if d2 < best_d2 {
                best_d2 = d2;
                best_i = Some(ci);
            }
        }
    }
    let c = chains.into_iter().nth(best_i?)?;
    let tol = cad::Tolerance { min_segments: 72, ..Default::default() };
    let op = if round { cad::EdgeOp::Fillet(size) } else { cad::EdgeOp::Chamfer(size) };
    let tm = if matches!(c.shape, cad::EdgeShape::Line { .. }) {
        straight_tool(stock_tm, &c, op, &tol).ok()?
    } else {
        cad::edge_tool(&c, op, &tol).ok()?.0
    };
    Some((tm, c))
}

fn reg_polygon_prism(n: usize, r: f64, h: f64) -> Solid {
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let th = 2.0 * PI * (i as f64) / (n as f64);
        pts.push([r * th.cos(), r * th.sin()]);
    }
    let mut segments = Vec::with_capacity(n);
    for i in 1..n {
        segments.push(Segment::Line { to: pts[i] });
    }
    segments.push(Segment::Line { to: pts[0] });
    Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments }] },
        plane: Plane::Xy,
        height: h,
        both: true,
    }
}

fn make_stock(kind: &str, off: P3) -> (Solid, P3, f64) {
    let place = |s: Solid| Solid::Placed { solid: Box::new(s), position: off, rotation: [0.; 3] };
    match kind {
        "box20" => (
            place(Solid::Box { size: [20., 20., 20.] }),
            [off[0], off[1] + 10., off[2] + 10.],
            90.0,
        ),
        "prism60" => (
            place(reg_polygon_prism(6, 10., 20.)),
            [off[0] + 10., off[1], off[2]],
            60.0,
        ),
        "ball10" => {
            let sp = place(Solid::Sphere { radius: 10. });
            let bx = Solid::Placed {
                solid: Box::new(Solid::Box { size: [30., 30., 30.] }),
                position: [off[0], off[1] + 15., off[2]],
                rotation: [0.; 3],
            };
            let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(sp), tools: vec![bx] };
            (cut, [off[0] + 10., off[1], off[2]], 90.0)
        }
        "loft_3sec" => {
            let sec = |z: f64, w: f64| ProfileSection {
                frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
            };
            let lf = Solid::Loft { sections: vec![sec(-10., 20.), sec(0., 16.), sec(10., 20.)] };
            (place(lf), [off[0], off[1] + 10., off[2] - 10.], (-1.0_f64 / 26.0_f64.sqrt()).acos().to_degrees())
        }
        _ => unreachable!(),
    }
}

fn classify_err(msg: &str) -> &'static str {
    if msg.contains("cutter did not form a valid solid") {
        "cutter_invalid"
    } else if msg.contains("could not be trusted") {
        "check_volume"
    } else if msg.contains("could not be closed") {
        "closed"
    } else if msg.contains("did not change") {
        "did_not_change"
    } else if msg.contains("could not verify") {
        "fit"
    } else if msg.contains("does not fit") {
        "bounds_or_exact"
    } else {
        "other"
    }
}

fn main() {
    let tag = std::env::args().nth(1).unwrap_or_else(|| "head".into());
    let do_exact = std::env::args().nth(2).as_deref() == Some("exact");
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4";

    // Self-check BigInt exact volume on box20 at (1e5, 1e5, 1e5)
    {
        let mut eng = MeshEngine::mesh_only();
        let (s, _, _) = make_stock("box20", [1e5, 1e5, 1e5]);
        let m = eng.build(&s).unwrap();
        let tris: Vec<[P3; 3]> = m.face_triangles().map(|(_, t)| t).collect();
        let ev = exact_tris_volume(&tris);
        assert!((ev - 8000.0).abs() < 1e-12, "BigInt self-check failed: {ev}");
    }

    let mut places: Vec<(String, P3)> = vec![("origin".into(), [0., 0., 0.])];
    for &p in &[1e3_f64, 1e4, 2e4, 5e4, 1e5] {
        places.push((format!("axis_{p:.0}"), [p, 0., 0.]));
        places.push((format!("fdiag_{p:.0}"), [p, p, 0.]));
        places.push((format!("bdiag_{p:.0}"), [p, p, p]));
    }
    let stocks = ["box20", "prism60", "ball10", "loft_3sec"];
    let sizes = [1e-9_f64, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 0.005, 1e-2, 0.1];

    let checks_path = format!("{out_dir}/item2_checks_{tag}.tsv");
    let mut wc = BufWriter::new(File::create(&checks_path).unwrap());
    writeln!(
        wc,
        "build\tplace\tstock\ttool\tsize\tapp_st\tapp_kind\tapp_exact\tmo_st\tmo_kind\tmo_closed\tmo_mid_dist\thand_exp\tapp_msg\tmo_msg"
    )
    .unwrap();

    let mut wn = if do_exact {
        let p = format!("{out_dir}/item1_noise.tsv");
        let mut f = BufWriter::new(File::create(&p).unwrap());
        writeln!(
            f,
            "place\tstock\ttool\tsize\tcut_world\tcut_loc_step\tcut_loc_self\tcut_exact\tcut_abs_step\tcut_abs_self\tstk_world\tstk_loc\tstk_exact\tstk_abs\tres_world\tres_loc\tres_exact\tres_abs\tcv_slack\tworld_cut_bad\tworld_win_bad\tloc_step_cut_bad\tloc_self_cut_bad\tloc_win_bad"
        ).unwrap();
        Some(f)
    } else {
        None
    };

    let mut wp = if do_exact {
        let p = format!("{out_dir}/item7_props.tsv");
        let mut f = BufWriter::new(File::create(&p).unwrap());
        writeln!(
            f,
            "place\tstock\ttool\tsize\troute\texact_flag\tref_vol\tshown_vol\tvol_err\tvol_step\twritten_vol\tvol_miss\tvol_out_step\tref_area\tshown_area\tarea_err\tarea_step\twritten_area\tarea_miss\tarea_out_step"
        ).unwrap();
        Some(f)
    } else {
        None
    };

    let mut eng_app = MeshEngine::new();
    let mut eng_mo = MeshEngine::mesh_only();

    for (pname, off) in &places {
        for &sname in &stocks {
            let (stock_solid, pick, bend_deg) = make_stock(sname, *off);
            let stock_mesh_mo = eng_mo.build(&stock_solid).expect("build stock");
            let stock_tris: Vec<[P3; 3]> = stock_mesh_mo.face_triangles().map(|(_, t)| t).collect();
            let stock_tm = if do_exact { Some(trimesh_from_mesh(&stock_mesh_mo)) } else { None };
            let step_origin = bbox_mid_tris(&stock_tris);
            let step_origin_v = Vec3d::new(step_origin[0], step_origin[1], step_origin[2]);
            let (stk_world, stk_loc, stk_abs, stk_exact) = if do_exact {
                let w = world_tris_volume(&stock_tris);
                let (l, a) = local_tris_volume(&stock_tris, step_origin);
                let e = exact_tris_volume(&stock_tris);
                (w, l, a, e)
            } else {
                (0., 0., 0., 0.)
            };
            let half = 0.5 * bend_deg.to_radians();

            for round in [false, true] {
                let tool = if round { "Fillet" } else { "Chamfer" };
                for &size in &sizes {
                    let hand_exp = if round {
                        size * (1.0 / half.cos() - 1.0)
                    } else {
                        size * half.sin()
                    };
                    let feat = if round {
                        Solid::Fillet { solid: Box::new(stock_solid.clone()), radius: size, edges: vec![pick] }
                    } else {
                        Solid::Chamfer { solid: Box::new(stock_solid.clone()), size, edges: vec![pick] }
                    };

                    let r_app = eng_app.build(&feat);
                    let r_mo = eng_mo.build(&feat);

                    let (app_st, app_kind, app_ex, app_msg) = match &r_app {
                        Ok(m) => ("ok", "ok", if m.exact { "true" } else { "false" }, String::new()),
                        Err(e) => ("err", classify_err(&e.message), "-", e.message.replace(['\t', '\n', '\r'], " ")),
                    };
                    let (mo_st, mo_kind, mo_cl, mo_d, mo_msg) = match &r_mo {
                        Ok(m) => {
                            let cl = non_manifold_edges(m) == 0;
                            let tris: Vec<[P3; 3]> = m.face_triangles().map(|(_, t)| t).collect();
                            let d = mesh_dist(&tris, pick);
                            ("ok", "ok", if cl { "true" } else { "false" }, format!("{d:.6e}"), String::new())
                        }
                        Err(e) => ("err", classify_err(&e.message), "-", "-".into(), e.message.replace(['\t', '\n', '\r'], " ")),
                    };

                    writeln!(
                        wc,
                        "{tag}\t{pname}\t{sname}\t{tool}\t{size:e}\t{app_st}\t{app_kind}\t{app_ex}\t{mo_st}\t{mo_kind}\t{mo_cl}\t{mo_d}\t{hand_exp:.6e}\t{app_msg}\t{mo_msg}"
                    )
                    .unwrap();

                    if do_exact {
                        // Item 1: exact cutter, stock, result volumes
                        if let Some(ref stm) = stock_tm {
                            if let Some((ctm, _)) = build_cutter_for_pick(stm, pick, size, round) {
                                let cut_world = mesh_volume(&ctm);
                                let (cut_loc_step, cut_abs_step) = local_trimesh_volume(&ctm, step_origin_v);
                                let (cut_loc_self, cut_abs_self) = local_trimesh_volume(&ctm, bbox_mid_trimesh(&ctm));
                                let cut_exact = exact_trimesh_volume(&ctm);
                                let (res_world, res_loc, res_abs, res_exact) = if let Ok(ref m) = r_mo {
                                    let rtris: Vec<[P3; 3]> = m.face_triangles().map(|(_, t)| t).collect();
                                    let rw = world_tris_volume(&rtris);
                                    let (rl, ra) = local_tris_volume(&rtris, step_origin);
                                    let re = exact_tris_volume(&rtris);
                                    (rw, rl, ra, re)
                                } else {
                                    (f64::NAN, f64::NAN, f64::NAN, f64::NAN)
                                };
                                let slack = 1e-4 * (stk_exact + cut_exact);
                                let w_cut_bad = (cut_world - cut_exact).abs() >= cut_exact.abs();
                                let w_win_bad = if res_exact.is_finite() {
                                    let e_stk = (stk_world - stk_exact).abs();
                                    let e_res = (res_world - res_exact).abs();
                                    let e_cut = (cut_world - cut_exact).abs();
                                    e_stk + e_res + e_cut >= slack
                                } else {
                                    false
                                };
                                let ls_cut_bad = (cut_loc_step - cut_exact).abs() >= cut_exact.abs();
                                let lself_cut_bad = (cut_loc_self - cut_exact).abs() >= cut_exact.abs();
                                let l_win_bad = if res_exact.is_finite() {
                                    let e_stk = (stk_loc - stk_exact).abs();
                                    let e_res = (res_loc - res_exact).abs();
                                    let e_cut = (cut_loc_step - cut_exact).abs();
                                    e_stk + e_res + e_cut >= slack
                                } else {
                                    false
                                };
                                writeln!(
                                    wn.as_mut().unwrap(),
                                    "{pname}\t{sname}\t{tool}\t{size:e}\t{cut_world:.9e}\t{cut_loc_step:.9e}\t{cut_loc_self:.9e}\t{cut_exact:.9e}\t{cut_abs_step:.9e}\t{cut_abs_self:.9e}\t{stk_world:.9e}\t{stk_loc:.9e}\t{stk_exact:.9e}\t{stk_abs:.9e}\t{res_world:.9e}\t{res_loc:.9e}\t{res_exact:.9e}\t{res_abs:.9e}\t{slack:.9e}\t{w_cut_bad}\t{w_win_bad}\t{ls_cut_bad}\t{lself_cut_bad}\t{l_win_bad}"
                                )
                                .unwrap();
                            }
                        }

                        // Item 7: Properties volume & area on main's shown bodies
                        for (route, r) in [("app", &r_app), ("mesh_only", &r_mo)] {
                            if let Ok(m) = r {
                                let rtris: Vec<[P3; 3]> = m.face_triangles().map(|(_, t)| t).collect();
                                let ref_vol = exact_tris_volume(&rtris);
                                let ref_area = tris_area(&rtris);
                                let sv = m.shown_volume(0.);
                                let v_step = shown_step(sv.error);
                                let v_written = rounded_within(sv.value, sv.error);
                                let v_miss = (v_written - ref_vol).abs();
                                let v_out = v_miss > v_step;
                                let sa = m.shown_area(0.);
                                let a_step = shown_step(sa.error);
                                let a_written = rounded_within(sa.value, sa.error);
                                let a_miss = (a_written - ref_area).abs();
                                let a_out = a_miss > a_step;
                                writeln!(
                                    wp.as_mut().unwrap(),
                                    "{pname}\t{sname}\t{tool}\t{size:e}\t{route}\t{}\t{ref_vol:.9}\t{:.9}\t{:.9e}\t{v_step:e}\t{v_written:.9}\t{v_miss:.9e}\t{v_out}\t{ref_area:.9}\t{:.9}\t{:.9e}\t{a_step:e}\t{a_written:.9}\t{a_miss:.9e}\t{a_out}",
                                    m.exact, sv.value, sv.error, sa.value, sa.error
                                )
                                .unwrap();
                            }
                        }
                    }
                }
            }
        }
    }

    wc.flush().unwrap();
    if let Some(mut f) = wn { f.flush().unwrap(); }
    if let Some(mut f) = wp { f.flush().unwrap(); }
    eprintln!("Done tag={tag} do_exact={do_exact}");
}
