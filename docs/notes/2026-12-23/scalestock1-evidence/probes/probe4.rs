//! Probe 4: check exact per-triangle facet_shortfall breakdown at k = 0.001, 0.0012, 1000, 10000.
use solid_engine::{Mesh, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId};
use std::collections::HashMap;
use std::time::Duration;

fn build_minimum(k: f64) -> (Document, ItemId) {
    let mut d = Document::new();
    let sk_base = d
        .add_sketch_placed(Plane::Xz, [0., -70. * k, 0.], [0.; 3])
        .unwrap();
    let pts = [[-80., 0.], [80., 0.], [70., 40.], [-80., 40.]];
    let uv: Vec<[f64; 2]> = pts.iter().map(|q| [k * q[0], -k * q[1]]).collect();
    d.sketch_add(
        sk_base,
        Outline::Path {
            start: uv[0],
            segments: uv[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    let base = d.extrude(sk_base, 140. * k).unwrap();
    let sk_boss = d
        .add_sketch_placed(Plane::Xy, [0., 0., 40. * k], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(sk_boss, [-5. * k, 35. * k], [150. * k, 70. * k], None, false, &[])
        .unwrap();
    let boss = d.extrude(sk_boss, 12. * k).unwrap();
    let stock = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    (d, stock)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if !(l > 0. && v.iter().all(|c| c.is_finite())) { return None; }
    let v = [v[0]/l, v[1]/l, v[2]/l];
    let n = dot(v, v).sqrt();
    Some([v[0]/n, v[1]/n, v[2]/n])
}

fn inspect_shortfall(m: &Mesh, k: f64) {
    let mut ids: HashMap<[u64; 3], u32> = HashMap::new();
    let mut pts: Vec<[f64; 3]> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    let mut fids: Vec<u32> = Vec::new();
    for (fid, tri) in m.face_triangles() {
        let idx = tri.map(|p| {
            let p = [p[0] + 0., p[1] + 0., p[2] + 0.];
            *ids.entry(p.map(f64::to_bits)).or_insert_with(|| {
                pts.push(p);
                pts.len() as u32 - 1
            })
        });
        tris.push(idx);
        fids.push(fid);
    }
    let planar: Vec<bool> = fids.iter().map(|&f| m.face_info[f as usize].normal.is_some()).collect();
    let faces: Vec<(Option<[f64; 3]>, [f64; 3])> = tris.iter().map(|t| {
        let [a, b, c] = t.map(|i| pts[i as usize]);
        let (Some(ab), Some(bc), Some(ca)) = (unit(sub(b, a)), unit(sub(c, b)), unit(sub(a, c))) else {
            return (None, [0.; 3]);
        };
        let ang = |u, v| (-dot(u, v)).clamp(-1., 1.).acos();
        (unit(cross(ab, bc)), [ang(ca, ab), ang(ab, bc), ang(bc, ca)])
    }).collect();
    let limit = 30.0_f64.to_radians().cos();
    let mut around: Vec<Vec<(usize, usize)>> = vec![vec![]; pts.len()];
    for (ti, t) in tris.iter().enumerate() {
        for (c, &p) in t.iter().enumerate() { around[p as usize].push((ti, c)); }
    }
    let mut normals = Vec::with_capacity(tris.len() * 3);
    for (ti, t) in tris.iter().enumerate() {
        let own = faces[ti].0;
        for &p in t {
            let mut sum = [0.; 3];
            for &(other, corner) in &around[p as usize] {
                let (Some(n), angs) = faces[other] else { continue };
                if own.map_or(true, |o| dot(o, n) > limit) {
                    let w = angs[corner];
                    sum = [sum[0]+n[0]*w, sum[1]+n[1]*w, sum[2]+n[2]*w];
                }
            }
            normals.push(unit(sum).or(own).unwrap_or([0., 1., 0.]));
        }
    }
    let mut beside: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (t, tri) in tris.iter().enumerate() {
        for e in 0..3 {
            let (a, b) = (tri[e], tri[(e+1)%3]);
            beside.entry((a.min(b), a.max(b))).or_default().push(t);
        }
    }
    let k3 = k.powi(3);
    let sv = m.shown_volume(0.);
    println!("=== k={k} errV/k^3={:.6} (shownV-rawV)/k^3={:.6} ===", sv.error/k3, (sv.value - m.volume)/k3);
    for t in 0..tris.len() {
        if planar[t] { continue; }
        let p = tris[t].map(|i| pts[i as usize]);
        let n: [[f64; 3]; 3] = std::array::from_fn(|i| normals[t*3 + i]);
        let twice = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let facet = unit(twice).unwrap();
        let area = dot(twice, twice).sqrt() / 2.;
        let turns = [(0,1),(1,2),(2,0)].map(|(i,j)| dot(sub(n[j], n[i]), sub(p[j], p[i])));
        let vol = area * turns.iter().sum::<f64>() / 24.;
        let tilt = n.map(|n| { let along = dot(n, facet); [n[0]-along*facet[0], n[1]-along*facet[1], n[2]-along*facet[2]] });
        let (mut radius, mut widest) = (0f64, 1e-9);
        for (i, j) in [(0,1),(1,2),(2,0)] {
            let dn = sub(n[j], n[i]);
            let angle = dot(dn, dn).sqrt();
            if angle > widest {
                widest = angle;
                radius = (dot(sub(p[j], p[i]), dn) / angle).abs() / angle;
            }
        }
        let steepest = tilt.iter().map(|t| dot(*t, *t)).fold(0., f64::max).sqrt().min(1.);
        let sag = radius * (1. - (1. - steepest*steepest).sqrt());
        let standoff = area * sag;
        let mut bend = 0f64;
        for e in 0..3 {
            let (a, b) = (tris[t][e], tris[t][(e+1)%3]);
            let len = dot(sub(pts[b as usize], pts[a as usize]), sub(pts[b as usize], pts[a as usize])).sqrt();
            for &o in beside.get(&(a.min(b), a.max(b))).into_iter().flatten().filter(|&&o| o != t) {
                let q = tris[o].map(|i| pts[i as usize]);
                let to = cross(sub(q[1], q[0]), sub(q[2], q[0]));
                let other = unit(to).unwrap();
                let angle = dot(facet, other).clamp(-1., 1.).acos();
                let width = (2.*area/len).min(dot(to, to).sqrt()/len);
                bend += width * angle / 8.;
            }
        }
        let most = area * bend;
        let doubted = vol.abs() > most;
        println!(
            "  tri#{t:<2}: vol/k3={:+.4} standoff/k3={:.4} most/k3={:.4} doubted={:<5} widest={:.6e} radius/k={:.4}",
            vol/k3, standoff/k3, most/k3, doubted, widest, radius/k
        );
    }
}

fn main() {
    for &k in &[0.001, 0.0012, 1000.0, 10000.0] {
        let (d, stock) = build_minimum(k);
        let m = MeshEngine::new()
            .build_within(&d.tagged_solid_of(stock).unwrap(), Duration::from_secs(120))
            .unwrap();
        inspect_shortfall(&m, k);
    }
}
