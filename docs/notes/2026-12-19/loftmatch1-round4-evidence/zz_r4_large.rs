// Temporary probe (loftmatch1 round 4, item 2): squares turned 44 degrees, by size and height.
use solid_engine::{Engine, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, P2, P3};
use std::collections::HashMap;
use std::time::Duration;

fn rot(p: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}
fn square(w: f64, turn: f64) -> Vec<P2> {
    [[-w / 2., -w / 2.], [w / 2., -w / 2.], [w / 2., w / 2.], [-w / 2., w / 2.]].iter().map(|&p| rot(p, turn)).collect()
}
fn at(z: f64, pts: &[P2]) -> ProfileSection {
    let outline = Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() };
    ProfileSection { frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] }, profile: Profile { outlines: vec![outline] } }
}
fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn lerp(a: P3, b: P3, t: f64) -> P3 { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }

fn point_triangle(p: P3, t: &[P3; 3]) -> f64 {
    let (a, b, c) = (t[0], t[1], t[2]);
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    let q = if d1 <= 0. && d2 <= 0. { a } else {
        let bp = sub(p, b);
        let (d3, d4) = (dot(ab, bp), dot(ac, bp));
        if d3 >= 0. && d4 <= d3 { b } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0. && d1 >= 0. && d3 <= 0. { lerp(a, b, d1 / (d1 - d3)) } else {
                let cp = sub(p, c);
                let (d5, d6) = (dot(ab, cp), dot(ac, cp));
                if d6 >= 0. && d5 <= d6 { c } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0. && d2 >= 0. && d6 <= 0. { lerp(a, c, d2 / (d2 - d6)) } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. { lerp(b, c, (d4 - d3) / ((d4 - d3) + (d5 - d6))) } else {
                            let den = 1. / (va + vb + vc);
                            let (v, w) = (vb * den, vc * den);
                            [a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w]
                        }
                    }
                }
            }
        }
    };
    let d = sub(p, q);
    dot(d, d).sqrt()
}

#[test]
fn zz_large() {
    let turn = 44.;
    let only: Option<f64> = std::env::var("R4SIZE").ok().map(|s| s.parse().unwrap());
    let sizes: Vec<f64> = std::env::var("R4SIZES").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![30., 300., 3000., 30000.]);
    let heights: Vec<f64> = std::env::var("R4HEIGHTS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![0.1, 1., 10.]);
    for s in sizes {
        if only.is_some_and(|o| o != s) { continue; }
        for &k in &heights {
            let h = s * k;
            let (a, b) = (square(s, 0.), square(s, turn));
            let solid = Solid::Loft { sections: vec![at(0., &a), at(h, &b)] };
            eprintln!("CASE\ts={s}\th={h}");
            let cpu0 = makepad_csg_brep_model::cost::process_cpu();
            let m = MeshEngine::mesh_only().build(&solid).unwrap();
            let cpu = (makepad_csg_brep_model::cost::process_cpu() - cpu0) as f64 * 1e-9;
            let hand = h * s * s * (2. + turn.to_radians().cos()) / 3.;
            let v = m.shown_volume(0.);
            let (written, step) = (solid_engine::rounded_within(v.value, v.error), solid_engine::shown_step(v.error));
            // Each vertex of the side lies on the ruled surface: put the f32 vertex back on it in f64
            // (height from z, place along the side by projection on the ring at that height).
            let a3: Vec<P3> = a.iter().map(|p| [p[0], p[1], 0.]).collect();
            let b3: Vec<P3> = b.iter().map(|p| [p[0], p[1], h]).collect();
            let surf = |i: usize, u: f64, t: f64| -> P3 { lerp(lerp(a3[i], a3[(i + 1) % 4], u), lerp(b3[i], b3[(i + 1) % 4], u), t) };
            let param = |v: P3, i: usize| -> (f64, f64, f64) {
                let t = v[2] / h;
                let (p, q) = (lerp(a3[i], b3[i], t), lerp(a3[(i + 1) % 4], b3[(i + 1) % 4], t));
                let e = sub(q, p);
                let u = dot(sub(v, p), e) / dot(e, e);
                let w = lerp(p, q, u.clamp(0., 1.));
                (u, t, dot(sub(v, w), sub(v, w)).sqrt())
            };
            let pos: Vec<P3> = m.positions.iter().map(|p| p.map(f64::from)).collect();
            let kk = 256usize;
            let mut buckets: HashMap<(usize, i64, i64), Vec<[P3; 3]>> = HashMap::new();
            let (mut side_tris, mut worst_snap, mut zs) = (0, 0f64, vec![]);
            for t in m.indices.chunks(3) {
                let vs = [0, 1, 2].map(|k| pos[t[k] as usize]);
                if vs.iter().all(|p| p[2].abs() < h * 1e-6) || vs.iter().all(|p| (p[2] - h).abs() < h * 1e-6) { continue; }
                side_tris += 1;
                let c = [(vs[0][0] + vs[1][0] + vs[2][0]) / 3., (vs[0][1] + vs[1][1] + vs[2][1]) / 3., (vs[0][2] + vs[1][2] + vs[2][2]) / 3.];
                let i = (0..4).min_by(|&x, &y| param(c, x).2.total_cmp(&param(c, y).2)).unwrap();
                let uvt = vs.map(|v| param(v, i));
                for (k, v) in vs.iter().enumerate() { worst_snap = worst_snap.max(dot(sub(*v, surf(i, uvt[k].0.clamp(0., 1.), uvt[k].1)), sub(*v, surf(i, uvt[k].0.clamp(0., 1.), uvt[k].1))).sqrt()); zs.push(uvt[k].1); }
                let ps = uvt.map(|(u, tt, _)| surf(i, u, tt));
                let (ulo, uhi) = (uvt.iter().map(|x| x.0).fold(f64::INFINITY, f64::min), uvt.iter().map(|x| x.0).fold(f64::NEG_INFINITY, f64::max));
                let (tlo, thi) = (uvt.iter().map(|x| x.1).fold(f64::INFINITY, f64::min), uvt.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max));
                for bu in ((ulo * kk as f64).floor() as i64 - 1)..=((uhi * kk as f64).floor() as i64 + 1) {
                    for bt in ((tlo * kk as f64).floor() as i64 - 1)..=((thi * kk as f64).floor() as i64 + 1) {
                        buckets.entry((i, bu, bt)).or_default().push(ps);
                    }
                }
            }
            zs.sort_by(f64::total_cmp);
            let mut levels: Vec<f64> = vec![];
            for z in zs { if levels.last().is_none_or(|l| z - l > 1e-6) { levels.push(z); } }
            let bands = levels.len().saturating_sub(1);
            // Dense sampling: 1024 x 1024 points on every side.
            let n = 1024;
            let mut far = 0f64;
            for i in 0..4 {
                for su in 0..=n {
                    for sw in 0..=n {
                        let (u, t) = (su as f64 / n as f64, sw as f64 / n as f64);
                        let p = surf(i, u, t);
                        let key = (i, ((u * kk as f64).floor() as i64).min(kk as i64 - 1), ((t * kk as f64).floor() as i64).min(kk as i64 - 1));
                        let d = buckets.get(&key).map_or(f64::INFINITY, |v| v.iter().map(|q| point_triangle(p, q)).fold(f64::INFINITY, f64::min));
                        far = far.max(d);
                    }
                }
            }
            let fin = MeshEngine::new().build_within(&solid, Duration::from_secs(600));
            let fin_s = match &fin {
                Ok(f) => { let fv = f.shown_volume(0.); format!("final_route={}\tfinal_shown={:.6}\tfinal_doubt={:.6}\tfinal_written={}\tfinal_step={}", if f.exact { "exact" } else { "triangles" }, fv.value, fv.error, solid_engine::rounded_within(fv.value, fv.error), solid_engine::shown_step(fv.error)) }
                Err(e) => format!("final=ERROR {}", e.message),
            };
            let holds = (written - hand).abs() <= step + 1e-8 * hand.max(1.);
            println!("LARGE\ts={s}\th={h}\theight_levels={bands}\tstandoff={far:.6}\tworst_snap={worst_snap:.6}\ttriangles={}\tside_triangles={side_tris}\tcpu_s={cpu:.3}\tmesh={:.6}\tshown={:.6}\tdoubt={:.6}\twritten={written}\tstep={step}\thand={hand:.6}\tholds={holds}\t{fin_s}",
                m.indices.len() / 3, m.volume, v.value, v.error);
        }
    }
}
