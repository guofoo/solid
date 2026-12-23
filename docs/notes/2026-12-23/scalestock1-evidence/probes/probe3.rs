//! Probe 3 for scalestock1:
//! - Check ALL Properties quantities (size, volume, mass, area, centre) against hand figures
//!   for `minimum` at k = 0.001..10000 + exact-route threshold scales.
//! - Inspect why k = 10000 differs from k = 1000 in `shown_volume().error` (2.228e15 vs 3.438e15).
//! - Check exact boundary scales (0.04mm..0.1mm and 100m..101m) for Item 3 shapes.
use solid_engine::{
    shown_step, Bounded, FacePick, Mesh, MeshEngine, Outline, Plane, Segment, SMALLEST_LENGTH,
};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::io::Write;
use std::time::Duration;

fn show_number(v: f64) -> String {
    if v.abs() < SMALLEST_LENGTH {
        return "0".into();
    }
    let text = if v.abs() < 0.0005 {
        format!("{v:.6}")
    } else {
        format!("{v:.3}")
    };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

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
    d.sketch_centre_rectangle(
        sk_boss,
        [-5. * k, 35. * k],
        [150. * k, 70. * k],
        None,
        false,
        &[],
    )
    .unwrap();
    let boss = d.extrude(sk_boss, 12. * k).unwrap();
    let stock = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    (d, stock)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if !(l > 0. && v.iter().all(|c| c.is_finite())) {
        return None;
    }
    let v = [v[0] / l, v[1] / l, v[2] / l];
    let n = dot(v, v).sqrt();
    Some([v[0] / n, v[1] / n, v[2] / n])
}

/// Recompute smooth_normals in f64 on the mesh's face_triangles to see why k=10000 differs from k=1000.
fn diagnose_tip(m: &Mesh, k: f64, out: &mut std::fs::File) {
    let mut ids: HashMap<[u64; 3], u32> = HashMap::new();
    let mut pts: Vec<[f64; 3]> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    let mut face_ids: Vec<u32> = Vec::new();
    for (fid, tri) in m.face_triangles() {
        let idx = tri.map(|p| {
            let p = [p[0] + 0., p[1] + 0., p[2] + 0.];
            *ids.entry(p.map(f64::to_bits)).or_insert_with(|| {
                pts.push(p);
                pts.len() as u32 - 1
            })
        });
        tris.push(idx);
        face_ids.push(fid);
    }
    // Check planar per triangle
    let planar: Vec<bool> = face_ids
        .iter()
        .map(|&f| m.face_info.get(f as usize).is_some_and(|fi| fi.normal.is_some()))
        .collect();
    // Compute smooth_normals exactly as display.rs
    let faces: Vec<(Option<[f64; 3]>, [f64; 3])> = tris
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| pts[i as usize]);
            let (Some(ab), Some(bc), Some(ca)) = (unit(sub(b, a)), unit(sub(c, b)), unit(sub(a, c)))
            else {
                return (None, [0.; 3]);
            };
            let ang = |u, v| (-dot(u, v)).clamp(-1., 1.).acos();
            (unit(cross(ab, bc)), [ang(ca, ab), ang(ab, bc), ang(bc, ca)])
        })
        .collect();
    let limit = 30.0_f64.to_radians().cos();
    let mut around: Vec<Vec<(usize, usize)>> = vec![vec![]; pts.len()];
    for (ti, t) in tris.iter().enumerate() {
        for (c, &p) in t.iter().enumerate() {
            around[p as usize].push((ti, c));
        }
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
                    sum = [sum[0] + n[0] * w, sum[1] + n[1] * w, sum[2] + n[2] * w];
                }
            }
            normals.push(unit(sum).or(own).unwrap_or([0., 1., 0.]));
        }
    }
    // Check sheets per point (as display.rs:248-257)
    let mut sheets: HashMap<u32, Vec<[u64; 3]>> = HashMap::new();
    for (ti, t) in tris.iter().enumerate() {
        if planar[ti] {
            continue;
        }
        for c in 0..3 {
            let bits = normals[ti * 3 + c].map(f64::to_bits);
            let seen = sheets.entry(t[c]).or_default();
            if !seen.contains(&bits) {
                seen.push(bits);
            }
        }
    }
    writeln!(out, "  [tip diag k={k}] non-planar points with >1 normal bits:").unwrap();
    for (p, s) in &sheets {
        let pt = pts[*p as usize];
        writeln!(
            out,
            "    pt=({:.3},{:.3},{:.3}) sheets={} tip={}",
            pt[0] / k,
            pt[1] / k,
            pt[2] / k,
            s.len(),
            s.len() > 2
        )
        .unwrap();
        if s.len() > 1 {
            for bits in s {
                let v = bits.map(f64::from_bits);
                writeln!(out, "      normal=({:.17e}, {:.17e}, {:.17e})", v[0], v[1], v[2]).unwrap();
            }
        }
    }
}

fn main() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/scalestock1/tables";
    let mut f = std::fs::File::create(format!("{out_dir}/item1_2_all_measures_and_thresholds.txt")).unwrap();

    let hand_v1 = 994_000.0_f64;
    let hand_a1 = 66_680.0 + 1400.0 * 17.0_f64.sqrt();
    let hand_c1 = [
        (868_000. * (-230. / 93.) + 126_000. * (-5.)) / 994_000.,
        (126_000. * 35.) / 994_000.,
        (868_000. * (1840. / 93.) + 126_000. * 46.) / 994_000.,
    ];
    let hand_s1 = [160., 140., 52.];

    let ks = [
        0.001, 0.0012, 0.00125, 0.004, 0.0042, 0.01, 0.1, 1.0, 10.0, 100.0, 625.0, 714.0, 714.28,
        714.3, 1000.0, 10000.0,
    ];
    writeln!(f, "=== ALL MEASURES & THRESHOLDS FOR MINIMUM ===").unwrap();
    for &k in &ks {
        let (d, stock) = build_minimum(k);
        let miss = d.sketch_miss(stock);
        let recipe = d.tagged_solid_of(stock).unwrap();
        let m = MeshEngine::new()
            .build_within(&recipe, Duration::from_secs(120))
            .unwrap();
        let sv = m.shown_volume(miss);
        let sa = m.shown_area(miss);
        let sz = m.shown_size(miss);
        let (c_val, c_err) = m.shown_centre(miss);

        let hv = hand_v1 * k.powi(3);
        let ha = hand_a1 * k.powi(2);
        let hc = hand_c1.map(|x| x * k);
        let hs = hand_s1.map(|x| x * k);

        let check = |b: Bounded, span: Option<f64>, hand: f64| -> String {
            let step = shown_step(b.error);
            match b.readable(span) {
                None => format!("unavail(step={step:e})"),
                Some(w) => {
                    let s = (w - hand) / step;
                    let flag = if (w - hand).abs() > step + 1e-12 * step {
                        "OUT!"
                    } else {
                        "ok"
                    };
                    format!("{}({s:+.3}st,{flag})", show_number(w))
                }
            }
        };
        let sx = check(sz[0], None, hs[0]);
        let sy = check(sz[1], None, hs[1]);
        let sz_s = check(sz[2], None, hs[2]);
        let v_s = check(sv, None, hv);
        let a_s = check(sa, None, ha);
        let cx = check(
            Bounded { value: c_val[0], error: c_err },
            Some(if m.exact { f64::INFINITY } else { m.shown_span([1., 0., 0.]) }),
            hc[0],
        );
        let cy = check(
            Bounded { value: c_val[1], error: c_err },
            Some(if m.exact { f64::INFINITY } else { m.shown_span([0., 1., 0.]) }),
            hc[1],
        );
        let cz = check(
            Bounded { value: c_val[2], error: c_err },
            Some(if m.exact { f64::INFINITY } else { m.shown_span([0., 0., 1.]) }),
            hc[2],
        );
        // Mass check (density 1.0)
        let grams = sv.value / 1000.;
        let g_err = sv.error / 1000.;
        let (m_val, m_err, m_hand, m_unit) = if grams > 1000. {
            (grams / 1000., g_err / 1000., hv / 1e6, "kg")
        } else {
            (grams, g_err, hv / 1e3, "g")
        };
        let m_s = check(Bounded { value: m_val, error: m_err }, None, m_hand);

        writeln!(
            f,
            "k={k:<8} route={:<9} reason={:?}\n  size=[{sx}, {sy}, {sz_s}] V={v_s} M={m_s}{m_unit} A={a_s}\n  centre=[{cx}, {cy}, {cz}] (c_err={c_err:.4e}, c_step={:e})",
            if m.exact { "exact" } else { "triangles" },
            m.approximation_reason(),
            shown_step(c_err),
        )
        .unwrap();
        if k == 0.001 || k == 1000.0 || k == 10000.0 {
            diagnose_tip(&m, k, &mut f);
        }
    }

    // Check 100m vs 101m boundary on Item 3 shapes
    writeln!(f, "\n=== 100m (100000mm) vs 101m (101000mm) BOUNDARY ===").unwrap();
    for s in [0.04, 0.05, 0.1, 1000., 10_000., 100_000., 101_000.] {
        // Plain box s x s x s
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: s, height: s, depth: s });
        d.set_position(b, [0.; 3]);
        let m = MeshEngine::new()
            .build_within(&d.tagged_solid_of(b).unwrap(), Duration::from_secs(120))
            .unwrap();
        writeln!(
            f,
            "box s={s:<8}: route={:<9} reason={:?} shiftV={:.3e} stepV={:e}",
            if m.exact { "exact" } else { "triangles" },
            m.approximation_reason(),
            m.shown_volume(0.).value - m.volume,
            shown_step(m.shown_volume(0.).error)
        )
        .unwrap();

        // Cylinder r=s/2, h=s
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: s / 2., height: s });
        d.set_position(c, [0.; 3]);
        let m = MeshEngine::new()
            .build_within(&d.tagged_solid_of(c).unwrap(), Duration::from_secs(120))
            .unwrap();
        let hand = PI * (s / 2.).powi(2) * s;
        let sv = m.shown_volume(0.);
        writeln!(
            f,
            "cyl s={s:<8}: route={:<9} reason={:?} rawV-hand={:.3e} shownV-hand={:.3e} stepV={:e}",
            if m.exact { "exact" } else { "triangles" },
            m.approximation_reason(),
            m.volume - hand,
            sv.value - hand,
            shown_step(sv.error)
        )
        .unwrap();
    }
    // Suppress unused warnings
    let _ = FacePick { point: [0.; 3], normal: [0., 1., 0.] };
    f.flush().unwrap();
}
