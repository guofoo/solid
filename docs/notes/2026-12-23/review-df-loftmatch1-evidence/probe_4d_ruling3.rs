// Review DF probe 4D: Testing Ruling 3 of N-728 when cutter declines on a 3-section V-notched Loft
// (2 outer walls bend by 1 mm at z=15 -> degree-4 vertex -> cutter declines -> arm runs at ALL walls t!).
// Checks volume, area, AND written step against exact plane-offset hand figures.
use solid_engine::{
    rounded_within, shown_step, FacePick, MeshEngine, Outline, Plane, Profile, ProfileSection,
    Segment, SketchFrame, Solid, P2,
};
use std::io::Write;
use std::time::Duration;

fn sec(z: f64, pts: &[P2]) -> ProfileSection {
    let outline = Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    };
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![outline] },
    }
}

fn poly_area(pts: &[P2]) -> f64 {
    let n = pts.len();
    let mut a2 = 0.;
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        a2 += p[0] * q[1] - q[0] * p[1];
    }
    0.5 * a2
}

fn clip_halfplane(poly: &[P2], nx: f64, ny: f64, d: f64) -> Vec<P2> {
    if poly.is_empty() { return vec![]; }
    let mut out = Vec::new();
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let da = nx * a[0] + ny * a[1] - d;
        let db = nx * b[0] + ny * b[1] - d;
        if da <= 0. { out.push(a); }
        if (da < 0. && db > 0.) || (da > 0. && db < 0.) {
            let t = da / (da - db);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}

fn stock_volume(rings: &[(f64, Vec<P2>)]) -> f64 {
    let mut total = 0.;
    for w in rings.windows(2) {
        let ((z0, a), (z1, b)) = (&w[0], &w[1]);
        let n = a.len();
        let mut s = 0.;
        for i in 0..n {
            let j = (i + 1) % n;
            let (a0, a1, b0, b1) = (a[i], a[j], b[i], b[j]);
            s += (a0[0] * a1[1] - a0[1] * a1[0] + b0[0] * b1[1] - b0[1] * b1[0]) / 3.
                + (a0[0] * b1[1] - a0[1] * b1[0] + b0[0] * a1[1] - b0[1] * a1[0]) / 6.;
        }
        total += (z1 - z0) * 0.5 * s;
    }
    total
}

fn vnotch_rect(x_l: f64, x_r: f64, y_b: f64, y_t: f64, nw: f64, nd: f64) -> Vec<P2> {
    vec![
        [x_l, y_b],
        [x_r, y_b],
        [x_r, -nw / 2.],
        [x_r - nd, 0.],
        [x_r, nw / 2.],
        [x_r, y_t],
        [x_l, y_t],
    ]
}

fn vnotch_hand(rings: &[(f64, Vec<P2>)], t: f64, open_bot: bool, open_top: bool) -> f64 {
    let m = rings.len() - 1;
    let z0 = rings[0].0;
    let z1 = rings[m].0;
    let zlo = if open_bot { z0 } else { z0 + t };
    let zhi = if open_top { z1 } else { z1 - t };
    if zhi <= zlo { return stock_volume(rings); }

    let mut side_planes: Vec<Vec<(f64, f64, f64, f64, f64)>> = Vec::new();
    let mut stops = vec![zlo, zhi];
    for i in 0..7 {
        let j = (i + 1) % 7;
        let mut pieces: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
        for k in 0..m {
            let (za, ref a) = rings[k];
            let (zb, ref b) = rings[k + 1];
            let p0 = [a[i][0], a[i][1], za];
            let p1 = [a[j][0], a[j][1], za];
            let p2 = [b[i][0], b[i][1], zb];
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], 0.];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], zb - za];
            let cr = [e1[1]*e2[2] - e1[2]*e2[1], e1[2]*e2[0] - e1[0]*e2[2], e1[0]*e2[1] - e1[1]*e2[0]];
            let len = (cr[0]*cr[0] + cr[1]*cr[1] + cr[2]*cr[2]).sqrt();
            let nv = [cr[0]/len, cr[1]/len, cr[2]/len];
            let d = nv[0]*p0[0] + nv[1]*p0[1] + nv[2]*p0[2] - t;
            let hlen = nv[0].hypot(nv[1]);
            let (ux, uy) = (nv[0]/hlen, nv[1]/hlen);
            let slope = -nv[2]/hlen;
            let intercept = d/hlen;
            if let Some(&(_, _, _, pm, pb)) = pieces.last() {
                if (slope - pm).abs() < 1e-12 { continue; }
                let zc = (pb - intercept) / (slope - pm);
                if zc > zlo && zc < zhi { stops.push(zc); }
                pieces.push((zc, ux, uy, slope, intercept));
            } else {
                pieces.push((-1e30, ux, uy, slope, intercept));
            }
        }
        side_planes.push(pieces);
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);

    let slice = |z: f64| -> f64 {
        let get = |s: usize| {
            let p = side_planes[s].iter().rev().find(|x| x.0 <= z).unwrap_or(&side_planes[s][0]);
            (p.1, p.2, p.3 * z + p.4)
        };
        let big = 1e6;
        let mut bx = vec![[-big, -big], [big, -big], [big, big], [-big, big]];
        for s in [0, 1, 4, 5, 6] {
            let (ux, uy, c) = get(s);
            bx = clip_halfplane(&bx, ux, uy, c);
        }
        let abox = poly_area(&bx).max(0.);
        if abox == 0. { return 0.; }
        let mut wedge = bx;
        for s in [2, 3] {
            let (ux, uy, c) = get(s);
            wedge = clip_halfplane(&wedge, -ux, -uy, -c);
        }
        (abox - poly_area(&wedge).max(0.)).max(0.)
    };

    let mut cav = 0.;
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        let panels = 64;
        let h = (b - a) / panels as f64;
        for p in 0..panels {
            let za = a + p as f64 * h;
            let zb = za + h;
            cav += (h / 6.) * (slice(za) + 4. * slice(0.5 * (za + zb)) + slice(zb));
        }
    }
    stock_volume(rings) - cav
}

#[test]
fn df_item4d_ruling3() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "name\tstock\thand\troute\tmesh_vol\tsv_val\tsv_err\tvw\tvs\tdoubt_ok\tstep_ok\tmiss_vs_err\tmiss_vs_step").unwrap();
    let mut engine = MeshEngine::new();

    // Two adjacent outer walls (-X and +Y) bend by 1 mm at z=15 -> corner (-29, 29, 15) has degree 4 -> cutter declines!
    // The V-notch is on +X, purely vertical! Cavity is a single connected chamber for all these angles/walls!
    for (deg_name, deg) in [("20deg", 20.0_f64), ("15deg", 15.0), ("12deg", 12.0), ("10deg", 10.0), ("8deg", 8.0)] {
        let nd = 22.0;
        let nw = 2. * nd * (deg / 2.).to_radians().tan();
        let rings = vec![
            (0.,  vnotch_rect(-30., 30., -30., 30., nw, nd)),
            (15., vnotch_rect(-29., 30., -30., 29., nw, nd)),
            (30., vnotch_rect(-30., 30., -30., 30., nw, nd)),
        ];
        for t in [0.5, 1.0, 1.5, 2.0, 2.5] {
            let hand = vnotch_hand(&rings, t, false, true);
            let stock = stock_volume(&rings);
            let loft = Solid::Loft { sections: rings.iter().map(|(z, p)| sec(*z, p)).collect() };
            let shell = Solid::Shell {
                solid: Box::new(loft),
                thickness: t,
                open: vec![FacePick { point: [-15., 0., 30.], normal: [0., 0., 1.] }],
            };
            let name = format!("vn3_d4_{deg_name}_t{t}");
            eprintln!("DF_CASE 4D {name}");
            match engine.build_within(&shell, Duration::from_secs(120)) {
                Err(e) => {
                    writeln!(f, "{name}\t{stock:.6}\t{hand:.6}\tERR\t0\t0\t0\t0\t0\t-\t-\t-\t{}", e.message).unwrap();
                }
                Ok(m) => {
                    let sv = m.shown_volume(0.);
                    let vw = rounded_within(sv.value, sv.error);
                    let vs = shown_step(sv.error);
                    let route = if m.exact { "exact" } else { "about" };
                    let d_err = (sv.value - hand).abs();
                    let d_step = (vw - hand).abs();
                    let doubt_ok = d_err <= sv.error + 1e-9 * hand.abs().max(1.);
                    let step_ok = d_step <= vs * (1. + 1e-9);
                    writeln!(
                        f,
                        "{name}\t{stock:.6}\t{hand:.6}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{doubt_ok}\t{step_ok}\t{:.3}x\t{:.3}x",
                        m.volume, sv.value, sv.error, vw, vs,
                        if sv.error > 0. { d_err / sv.error } else { 0. },
                        d_step / vs
                    ).unwrap();
                }
            }
        }
    }
}
