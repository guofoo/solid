use solid_engine::{
    Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid,
    SweepPath, P3,
};
use std::collections::HashMap;
use std::f64::consts::PI;

fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: P3) -> f64 { dot(a, a).sqrt() }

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

fn mesh_dist(mesh: &Mesh, p: P3) -> f64 {
    let mut best2 = f64::INFINITY;
    for (_, [a, b, c]) in mesh.face_triangles() {
        let d2 = point_tri_dist2(p, a, b, c);
        if d2 < best2 { best2 = d2; }
    }
    best2.sqrt()
}

fn exact_verts(mesh: &Mesh) -> Vec<P3> {
    let mut seen: HashMap<[u64; 3], P3> = HashMap::new();
    for (_, tri) in mesh.face_triangles() {
        for p in tri { seen.insert([p[0].to_bits(), p[1].to_bits(), p[2].to_bits()], p); }
    }
    seen.into_values().collect()
}

fn snap_f64(verts: &[P3], p: [f32; 3]) -> P3 {
    let q = [p[0] as f64, p[1] as f64, p[2] as f64];
    let mut best = q;
    let mut best_d2 = f64::INFINITY;
    for &v in verts {
        let d = sub(v, q);
        let d2 = dot(d, d);
        if d2 < best_d2 { best_d2 = d2; best = v; }
    }
    if best_d2 < 1e-4 { best } else { q }
}

fn bent_sweep(w: f64, h: f64, r: f64, deg: f64) -> Solid {
    let rad = deg.to_radians();
    let mid = 0.5 * rad;
    let prof = ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [r, 0., 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, h] }] },
    };
    let path = SweepPath {
        frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
        start: [r, 0.],
        segments: vec![Segment::Arc { through: [r * mid.cos(), r * mid.sin()], to: [r * rad.cos(), r * rad.sin()] }],
        closed: false,
    };
    Solid::Sweep { profile: Box::new(prof), path: Box::new(path) }
}

fn main() {
    let mut eng = MeshEngine::mesh_only();

    println!("=== 1. Ultra-tiny sizes on 20mm box (main) ===");
    let bx = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 20., 20.] }), position: [10., 10., 10.], rotation: [0.; 3] };
    for &s in &[1e-12_f64, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7] {
        for round in [false, true] {
            let feat = if round {
                Solid::Fillet { solid: Box::new(bx.clone()), radius: s, edges: vec![[10., 20., 20.]] }
            } else {
                Solid::Chamfer { solid: Box::new(bx.clone()), size: s, edges: vec![[10., 20., 20.]] }
            };
            let exp = if round { s * (2.0_f64.sqrt() - 1.0) } else { s * std::f64::consts::FRAC_1_SQRT_2 };
            match eng.build(&feat) {
                Ok(m) => {
                    let d = mesh_dist(&m, [10., 20., 20.]);
                    println!("  box20 {:7} s={:e} exp={:.3e} d={:.3e} ratio={:.3}", if round {"Fillet"} else {"Chamfer"}, s, exp, d, d/exp);
                }
                Err(e) => println!("  box20 {:7} s={:e} ERR: {}", if round {"Fillet"} else {"Chamfer"}, s, e.message),
            }
        }
    }

    println!("\n=== 2. 3-section loft straight cap edge & tapered 20->16->12 side edge (main) ===");
    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
    };
    let loft_taper = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 12.)] };
    let loft_hg = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 20.)] };
    for (name, st, pick) in [
        ("loft_taper_side", &loft_taper, [9., 9., 5.]),
        ("loft_taper_cap", &loft_taper, [0., 10., 0.]),
        ("loft_hg_cap", &loft_hg, [0., 10., 0.]),
    ] {
        for &s in &[1e-7_f64, 1e-6, 1e-5, 1e-4, 1e-3] {
            for round in [false, true] {
                let feat = if round {
                    Solid::Fillet { solid: Box::new(st.clone()), radius: s, edges: vec![pick] }
                } else {
                    Solid::Chamfer { solid: Box::new(st.clone()), size: s, edges: vec![pick] }
                };
                match eng.build(&feat) {
                    Ok(m) => {
                        let d = mesh_dist(&m, pick);
                        println!("  {:16} {:7} s={:e} d={:.3e}", name, if round {"Fillet"} else {"Chamfer"}, s, d);
                    }
                    Err(e) => println!("  {:16} {:7} s={:e} ERR: {}", name, if round {"Fillet"} else {"Chamfer"}, s, e.message),
                }
            }
        }
    }

    println!("\n=== 3. Large-scale unchanged bent sweep noise (r=300, 3000, 30000) ===");
    for &scale in &[1.0_f64, 10.0, 100.0, 1000.0] {
        let sw = bent_sweep(20. * scale, 20. * scale, 30. * scale, 90.);
        let sm = eng.build(&sw).unwrap();
        let sv = exact_verts(&sm);
        let mut max_unch = 0.0_f64;
        let mut n_unch = 0usize;
        for eid in 0..sm.edge_info.len() {
            let pick = sm.edge_info[eid].middle;
            let feat = Solid::Fillet { solid: Box::new(sw.clone()), radius: 0.01 * scale, edges: vec![pick] };
            if let Ok(rm) = eng.build(&feat) {
                if (sm.volume - rm.volume).abs() <= 1e-8 * sm.volume.abs().max(1.) {
                    // measure all seg midpoints
                    let mut segs = Vec::new();
                    for (seg, &id) in sm.edges.iter().zip(&sm.edge_of) {
                        if id as usize == eid {
                            let a = snap_f64(&sv, seg[0]);
                            let b = snap_f64(&sv, seg[1]);
                            segs.push([0.5*(a[0]+b[0]), 0.5*(a[1]+b[1]), 0.5*(a[2]+b[2])]);
                        }
                    }
                    let mut mn = f64::INFINITY;
                    let mut mx = 0.0_f64;
                    for p in segs.iter().step_by((segs.len()/16).max(1)) {
                        let d = mesh_dist(&rm, *p);
                        mn = mn.min(d);
                        mx = mx.max(d);
                    }
                    if mn < 1e-6 * scale {
                        n_unch += 1;
                        max_unch = max_unch.max(mx);
                    }
                }
            }
        }
        println!("  scale={:6} (coord~{:7.0}) n_unch={} max_sample_dist={:.3e} (max/coord={:.3e})", scale, 40.*scale, n_unch, max_unch, max_unch/(40.*scale));
    }

    let _ = PI;
}
