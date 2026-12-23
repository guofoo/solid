// Review DF probe 4C: Testing Ruling 3 of N-728 on Lofts joined anew where the cutter declines
// and the arm (measured erosion) runs! Checks volume AND area against exact plane-offset hand figures.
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
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0., 0., z],
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![outline],
        },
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
    if poly.is_empty() {
        return vec![];
    }
    let mut out = Vec::new();
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let da = nx * a[0] + ny * a[1] - d;
        let db = nx * b[0] + ny * b[1] - d;
        if da <= 0. {
            out.push(a);
        }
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

// V-notched rectangle: [xL, xR] x [yB, yT] with V-notch on +X side of width nw and depth nd.
// Vertex order (CCW): (xL, yB), (xR, yB), (xR, -nw/2), (xR - nd, 0), (xR, nw/2), (xR, yT), (xL, yT)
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

// Exact plane-offset hand volume for V-notched rectangle Loft (all 7 side edges parallel across bands).
// Verified: each side face is strictly planar.
fn vnotch_hand(rings: &[(f64, Vec<P2>)], t: f64, open_bot: bool, open_top: bool) -> f64 {
    let m = rings.len() - 1;
    let z0 = rings[0].0;
    let z1 = rings[m].0;
    let zlo = if open_bot { z0 } else { z0 + t };
    let zhi = if open_top { z1 } else { z1 - t };
    if zhi <= zlo {
        return stock_volume(rings);
    }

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
            let cr = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
            let nv = [cr[0] / len, cr[1] / len, cr[2] / len];
            let d = nv[0] * p0[0] + nv[1] * p0[1] + nv[2] * p0[2] - t;
            let hlen = nv[0].hypot(nv[1]);
            let (ux, uy) = (nv[0] / hlen, nv[1] / hlen);
            let slope = -nv[2] / hlen;
            let intercept = d / hlen;
            if let Some(&(_, _, _, pm, pb)) = pieces.last() {
                if (slope - pm).abs() < 1e-12 {
                    continue;
                }
                let zc = (pb - intercept) / (slope - pm);
                if zc > zlo && zc < zhi {
                    stops.push(zc);
                }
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
            let p = side_planes[s]
                .iter()
                .rev()
                .find(|x| x.0 <= z)
                .unwrap_or(&side_planes[s][0]);
            (p.1, p.2, p.3 * z + p.4)
        };
        let big = 1e6;
        let mut bx = vec![[-big, -big], [big, -big], [big, big], [-big, big]];
        for s in [0, 1, 4, 5, 6] {
            let (ux, uy, c) = get(s);
            bx = clip_halfplane(&bx, ux, uy, c);
        }
        let abox = poly_area(&bx).max(0.);
        if abox == 0. {
            return 0.;
        }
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

// L-section with explicit walls: [xL, xR, xNV, yB, yT, yNH]
fn l_explicit(x_l: f64, x_r: f64, x_nv: f64, y_b: f64, y_t: f64, y_nh: f64) -> Vec<P2> {
    vec![
        [x_l, y_b],
        [x_r, y_b],
        [x_r, y_nh],
        [x_nv, y_nh],
        [x_nv, y_t],
        [x_l, y_t],
    ]
}

fn build_wall(coords: &[(f64, f64)], sign: f64, t: f64) -> (Vec<(f64, f64, f64)>, Vec<f64>) {
    let mut pieces: Vec<(f64, f64, f64)> = Vec::new();
    let mut crosses = Vec::new();
    for w in coords.windows(2) {
        let ((z0, x0), (z1, x1)) = (w[0], w[1]);
        let m = (x1 - x0) / (z1 - z0);
        let b = x0 - m * z0 - sign * t * m.hypot(1.);
        if let Some(&(_, pm, pb)) = pieces.last() {
            if (m - pm).abs() < 1e-12 {
                continue;
            }
            let zc = (pb - b) / (m - pm);
            crosses.push(zc);
            pieces.push((zc, m, b));
        } else {
            pieces.push((-1e30, m, b));
        }
    }
    (pieces, crosses)
}

fn eval_w(pieces: &[(f64, f64, f64)], z: f64) -> f64 {
    let p = pieces.iter().rev().find(|x| x.0 <= z).unwrap_or(&pieces[0]);
    p.1 * z + p.2
}

fn rect_a(x0: f64, x1: f64, y0: f64, y1: f64) -> f64 {
    (x1 - x0).max(0.) * (y1 - y0).max(0.)
}

fn l_explicit_hand(specs: &[(f64, [f64; 6])], t: f64, open_bot: bool, open_top: bool) -> f64 {
    let rings: Vec<_> = specs
        .iter()
        .map(|&(z, s)| (z, l_explicit(s[0], s[1], s[2], s[3], s[4], s[5])))
        .collect();
    let z0 = specs[0].0;
    let z1 = specs.last().unwrap().0;
    let zlo = if open_bot { z0 } else { z0 + t };
    let zhi = if open_top { z1 } else { z1 - t };
    if zhi <= zlo {
        return stock_volume(&rings);
    }
    let walls: Vec<_> = [
        (0, -1.),
        (1, 1.),
        (2, 1.),
        (3, -1.),
        (4, 1.),
        (5, 1.),
    ]
    .iter()
    .map(|&(idx, sign)| {
        let c: Vec<_> = specs.iter().map(|&(z, s)| (z, s[idx])).collect();
        build_wall(&c, sign, t)
    })
    .collect();
    let mut stops = vec![zlo, zhi];
    for (_, cs) in &walls {
        for &z in cs {
            if z > zlo && z < zhi {
                stops.push(z);
            }
        }
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let slice = |z: f64| {
        let (xl, xr, xnv) = (eval_w(&walls[0].0, z), eval_w(&walls[1].0, z), eval_w(&walls[2].0, z));
        let (yb, yt, ynh) = (eval_w(&walls[3].0, z), eval_w(&walls[4].0, z), eval_w(&walls[5].0, z));
        if xr <= xl || yt <= yb {
            return 0.;
        }
        let x1 = xr.min(xnv);
        let y1 = yt.min(ynh);
        rect_a(xl, x1, yb, yt) + rect_a(xl, xr, yb, y1) - rect_a(xl, x1, yb, y1)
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
    stock_volume(&rings) - cav
}

fn run_one(
    engine: &mut MeshEngine,
    f: &mut std::fs::File,
    name: &str,
    rings: &[(f64, Vec<P2>)],
    t: f64,
    picks: Vec<FacePick>,
    hand: f64,
) {
    let stock = stock_volume(rings);
    let loft = Solid::Loft {
        sections: rings.iter().map(|(z, p)| sec(*z, p)).collect(),
    };
    let shell = Solid::Shell {
        solid: Box::new(loft),
        thickness: t,
        open: picks,
    };
    eprintln!("DF_CASE 4C {name}");
    match engine.build_within(&shell, Duration::from_secs(120)) {
        Err(e) => {
            writeln!(
                f,
                "{name}\t{stock:.6}\t{hand:.6}\tERR\t0\t0\t0\t0\t0\t{}",
                e.message.replace('\t', " ").replace('\n', " ")
            )
            .unwrap();
        }
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let vw = rounded_within(sv.value, sv.error);
            let vs = shown_step(sv.error);
            let route = if m.exact { "exact" } else { "about" };
            let in_doubt = (sv.value - hand).abs() <= sv.error + 1e-9 * hand.abs().max(1.);
            let in_step = (vw - hand).abs() <= vs * (1. + 1e-9);
            writeln!(
                f,
                "{name}\t{stock:.6}\t{hand:.6}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\tdoubt={in_doubt} step={in_step}",
                m.volume, sv.value, sv.error, vw, vs
            )
            .unwrap();
        }
    }
}

#[test]
fn df_item4c_arm_stress() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "name\tstock\thand\troute\tmesh_vol\tsv_val\tsv_err\tvw\tvs\tcheck").unwrap();
    let mut engine = MeshEngine::new();

    // 1) 3-section sharp V-notched rectangle: ONLY the left wall (-X) bends at z=15!
    // The V-notch and top/bottom/right walls are PURELY VERTICAL (zero lean, zero spread on outer walls!).
    // Because the left wall bends at z=15, the Loft is joined anew AND has degree-4 vertices at z=15 -> cutter declines -> ARM!
    for (deg_name, ratio) in [
        ("v20deg", 2. * (10.0_f64).to_radians().tan()), // 20 deg V-notch
        ("v12deg", 2. * (6.0_f64).to_radians().tan()),  // 12 deg V-notch
        ("v8deg",  2. * (4.0_f64).to_radians().tan()),  // 8 deg V-notch
    ] {
        let nd = 22.0;
        let nw = nd * ratio;
        let rings = vec![
            (0.,  vnotch_rect(-30., 30., -30., 30., nw, nd)),
            (15., vnotch_rect(-28., 30., -30., 30., nw, nd)),
            (30., vnotch_rect(-30., 30., -30., 30., nw, nd)),
        ];
        for t in [0.5, 1.0, 1.5, 2.0, 3.0] {
            let hand = vnotch_hand(&rings, t, false, true);
            let name = format!("vn3_vert_{deg_name}_t{t}");
            let picks = vec![FacePick { point: [-15., 0., 30.], normal: [0., 0., 1.] }];
            run_one(&mut engine, &mut f, &name, &rings, t, picks, hand);
        }
    }

    // 2) Same 3-section sharp V-notch, BOTH ends open!
    {
        let nd = 22.0;
        let nw = nd * 2. * (10.0_f64).to_radians().tan();
        let rings = vec![
            (0.,  vnotch_rect(-30., 30., -30., 30., nw, nd)),
            (15., vnotch_rect(-28., 30., -30., 30., nw, nd)),
            (30., vnotch_rect(-30., 30., -30., 30., nw, nd)),
        ];
        for t in [0.5, 1.5, 2.5] {
            let hand = vnotch_hand(&rings, t, true, true);
            let name = format!("vn3_vert_v20deg_both_t{t}");
            let picks = vec![
                FacePick { point: [-15., 0., 30.], normal: [0., 0., 1.] },
                FacePick { point: [-15., 0., 0.], normal: [0., 0., -1.] },
            ];
            run_one(&mut engine, &mut f, &name, &rings, t, picks, hand);
        }
    }

    // 3) 2-section sharp V-notch with a narrow lip so cutter declines (edge collapses) -> ARM!
    {
        let ratio = 2. * (10.0_f64).to_radians().tan();
        // Top-right corner is close to notch opening so right-high/right-low faces are narrow (4 mm) -> collapse at t=2.0
        let rings = vec![
            (0.,  vnotch_rect(-30., 30., -12., 12., 22. * ratio, 22.)),
            (30., vnotch_rect(-25., 30., -10., 10., 22. * ratio, 22.)),
        ];
        for t in [1.0, 2.0, 3.0, 4.0] {
            let hand = vnotch_hand(&rings, t, false, true);
            let name = format!("vn2_narrow_v20deg_t{t}");
            let picks = vec![FacePick { point: [-15., 0., 30.], normal: [0., 0., 1.] }];
            run_one(&mut engine, &mut f, &name, &rings, t, picks, hand);
        }
    }

    // 4) 3-section L with ONLY one outer wall tilted sharply (steep distant slope + vertical L re-entrant corner!)
    // Outer left wall leans strongly from -30 to -10 to -25; the inner L corner is vertical!
    {
        let specs = vec![
            (0.,  [-30., 30., 10., -30., 30., 10.]),
            (15., [-10., 30., 10., -30., 30., 10.]),
            (30., [-25., 30., 10., -30., 30., 10.]),
        ];
        let rings: Vec<_> = specs.iter().map(|&(z, s)| (z, l_explicit(s[0], s[1], s[2], s[3], s[4], s[5]))).collect();
        for t in [0.5, 1.5, 3.0, 5.0] {
            let hand = l_explicit_hand(&specs, t, false, true);
            let name = format!("l3_steep_outer_t{t}");
            let picks = vec![FacePick { point: [-10., -10., 30.], normal: [0., 0., 1.] }];
            run_one(&mut engine, &mut f, &name, &rings, t, picks, hand);
        }
    }

    // 5) 3-section L where the notch is vertical and outer left wall bends ONLY slightly (0.5 mm) at z=15,
    // and top leans at the opening!
    {
        let specs = vec![
            (0.,  [-20., 20., 5., -15., 15., 3.]),
            (12., [-19., 20., 5., -15., 15., 3.]),
            (25., [-20., 20., 5., -15., 15., 3.]),
        ];
        let rings: Vec<_> = specs.iter().map(|&(z, s)| (z, l_explicit(s[0], s[1], s[2], s[3], s[4], s[5]))).collect();
        for t in [0.5, 1.0, 2.0, 4.0] {
            let hand = l_explicit_hand(&specs, t, false, true);
            let name = format!("l3_subtle_bend_t{t}");
            let picks = vec![FacePick { point: [-10., -5., 25.], normal: [0., 0., 1.] }];
            run_one(&mut engine, &mut f, &name, &rings, t, picks, hand);
        }
    }
}
