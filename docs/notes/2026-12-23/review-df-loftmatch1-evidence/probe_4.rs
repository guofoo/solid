// Review DF probe for Item 4:
// Part A: 40 Shells on Lofts joined anew (top, bottom, both, side; thin and thick walls).
// Part B: Reaching the arm (3-section L/T/U/notched Lofts, 2-section L/T/U with thick walls
//         or narrow arms/prongs, V-notched Lofts, leaning, walls near where a band fills).
use solid_engine::{
    rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Profile,
    ProfileSection, Segment, SketchFrame, Solid, P2, P3,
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

// Analytical ruled stock volume for pre-aligned rings.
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

// Clip a 2D convex polygon against half-plane nx*x + ny*y <= d.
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

#[derive(Clone, Copy, Debug)]
enum OpenKind {
    Top,
    Bottom,
    Both,
    Side(usize), // index of side edge in ring 0 (for 2-section convex)
}

// Independent plane-offset hand volume for ANY convex multi-section flat-sided Loft.
fn convex_shell_hand(rings: &[(f64, Vec<P2>)], t: f64, open: OpenKind) -> f64 {
    let m = rings.len() - 1;
    let n = rings[0].1.len();
    let z_first = rings[0].0;
    let z_last = rings[m].0;
    let z_lo = match open {
        OpenKind::Bottom | OpenKind::Both => z_first,
        _ => z_first + t,
    };
    let z_hi = match open {
        OpenKind::Top | OpenKind::Both => z_last,
        _ => z_last - t,
    };
    if z_hi <= z_lo {
        return stock_volume(rings);
    }

    // For each side column i and band k, compute outward unit normal (nx, ny, nz) and d = n . p,
    // then inset d_in = d - (0 if opened side else t).
    // Note: in a band with parallel bottom edge a0->a1 and top edge b0->b1, the 2D normal (ux, uy) is the same
    // across all bands! So the 2D inset line at height z is ux*x + uy*y <= (d_in - nz*z) / sqrt(nx^2 + ny^2) = c(z),
    // which is linear in z: c(z) = slope * z + intercept.
    let mut col_lines: Vec<Vec<(f64, f64, f64, f64, f64)>> = Vec::new(); // (z_start, ux, uy, slope, intercept)
    let mut stops = vec![z_lo, z_hi];

    for i in 0..n {
        let j = (i + 1) % n;
        let is_open_side = matches!(open, OpenKind::Side(s) if s == i);
        let shift = if is_open_side { 0. } else { t };
        let mut pieces: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
        for k in 0..m {
            let (z0, ref a) = rings[k];
            let (z1, ref b) = rings[k + 1];
            let p0 = [a[i][0], a[i][1], z0];
            let p1 = [a[j][0], a[j][1], z0];
            let p2 = [b[i][0], b[i][1], z1];
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], 0.];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], z1 - z0];
            let cr = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
            let nv = [cr[0] / len, cr[1] / len, cr[2] / len];
            let d = nv[0] * p0[0] + nv[1] * p0[1] + nv[2] * p0[2] - shift;
            let hlen = nv[0].hypot(nv[1]);
            let (ux, uy) = (nv[0] / hlen, nv[1] / hlen);
            // ux*x + uy*y <= (-nv[2]/hlen)*z + d/hlen
            let slope = -nv[2] / hlen;
            let intercept = d / hlen;
            if let Some(&(_, _, _, prev_s, prev_b)) = pieces.last() {
                if (slope - prev_s).abs() < 1e-12 {
                    continue;
                }
                let z_cross = (prev_b - intercept) / (slope - prev_s);
                if z_cross > z_lo && z_cross < z_hi {
                    stops.push(z_cross);
                }
                pieces.push((z_cross, ux, uy, slope, intercept));
            } else {
                pieces.push((-1e30, ux, uy, slope, intercept));
            }
        }
        col_lines.push(pieces);
    }

    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);

    let slice_area = |z: f64| -> f64 {
        let big = 1e6;
        let mut poly = vec![[-big, -big], [big, -big], [big, big], [-big, big]];
        for pieces in &col_lines {
            let p = pieces.iter().rev().find(|x| x.0 <= z).unwrap_or(&pieces[0]);
            poly = clip_halfplane(&poly, p.1, p.2, p.3 * z + p.4);
            if poly.len() < 3 {
                return 0.;
            }
        }
        poly_area(&poly).max(0.)
    };

    // Integrate each sub-interval with 32-panel Simpson (handles any edge vanishing inside interval cleanly).
    let mut cav = 0.;
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        let panels = 32;
        let h = (b - a) / panels as f64;
        for p in 0..panels {
            let z0 = a + p as f64 * h;
            let z1 = z0 + h;
            let zm = 0.5 * (z0 + z1);
            cav += (h / 6.) * (slice_area(z0) + 4. * slice_area(zm) + slice_area(z1));
        }
    }
    stock_volume(rings) - cav
}

// Piecewise-linear offset wall along X or Y (for axis-aligned L, T, U shapes across 2 or 3 sections).
// `coords`: (z_k, pos_k) for each section; `sign`: +1 means outward normal is +axis (inset moves -t*hypot),
// -1 means outward normal is -axis (inset moves +t*hypot).
fn build_axis_wall(coords: &[(f64, f64)], sign: f64, t: f64) -> (Vec<(f64, f64, f64)>, Vec<f64>) {
    let mut pieces: Vec<(f64, f64, f64)> = Vec::new(); // (z_start, slope, intercept)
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

fn eval_wall(pieces: &[(f64, f64, f64)], z: f64) -> f64 {
    let p = pieces.iter().rev().find(|x| x.0 <= z).unwrap_or(&pieces[0]);
    p.1 * z + p.2
}

fn rect_area(x0: f64, x1: f64, y0: f64, y1: f64) -> f64 {
    (x1 - x0).max(0.) * (y1 - y0).max(0.)
}

// L-section defined by (z, [w, h, nw, nh], [cx, cy]) — top-right notch nw x nh
fn l_poly(d: [f64; 4], c: P2) -> Vec<P2> {
    let [w, h, nw, nh] = d;
    vec![
        [c[0] - w / 2., c[1] - h / 2.],
        [c[0] + w / 2., c[1] - h / 2.],
        [c[0] + w / 2., c[1] + h / 2. - nh],
        [c[0] + w / 2. - nw, c[1] + h / 2. - nh],
        [c[0] + w / 2. - nw, c[1] + h / 2.],
        [c[0] - w / 2., c[1] + h / 2.],
    ]
}

fn l_shell_hand(specs: &[(f64, [f64; 4], P2)], t: f64, open: OpenKind) -> f64 {
    let rings: Vec<(f64, Vec<P2>)> = specs.iter().map(|&(z, d, c)| (z, l_poly(d, c))).collect();
    let z0 = specs[0].0;
    let z1 = specs.last().unwrap().0;
    let zlo = match open { OpenKind::Bottom | OpenKind::Both => z0, _ => z0 + t };
    let zhi = match open { OpenKind::Top | OpenKind::Both => z1, _ => z1 - t };
    if zhi <= zlo { return stock_volume(&rings); }

    let xl_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] - d[0] / 2.)).collect();
    let xr_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] + d[0] / 2.)).collect();
    let xnv_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] + d[0] / 2. - d[2])).collect();
    let yb_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] - d[1] / 2.)).collect();
    let yt_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] + d[1] / 2.)).collect();
    let ynh_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] + d[1] / 2. - d[3])).collect();

    let (w_xl, c1) = build_axis_wall(&xl_c, -1., t);
    let (w_xr, c2) = build_axis_wall(&xr_c, 1., t);
    let (w_xnv, c3) = build_axis_wall(&xnv_c, 1., t);
    let (w_yb, c4) = build_axis_wall(&yb_c, -1., t);
    let (w_yt, c5) = build_axis_wall(&yt_c, 1., t);
    let (w_ynh, c6) = build_axis_wall(&ynh_c, 1., t);

    let mut stops = vec![zlo, zhi];
    for cs in [c1, c2, c3, c4, c5, c6] {
        for z in cs {
            if z > zlo && z < zhi { stops.push(z); }
        }
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);

    let slice = |z: f64| -> f64 {
        let (xl, xr, xnv) = (eval_wall(&w_xl, z), eval_wall(&w_xr, z), eval_wall(&w_xnv, z));
        let (yb, yt, ynh) = (eval_wall(&w_yb, z), eval_wall(&w_yt, z), eval_wall(&w_ynh, z));
        if xr <= xl || yt <= yb { return 0.; }
        let x1 = xr.min(xnv);
        let y1 = yt.min(ynh);
        let a1 = rect_area(xl, x1, yb, yt);
        let a2 = rect_area(xl, xr, yb, y1);
        let a12 = rect_area(xl, x1, yb, y1);
        a1 + a2 - a12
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

// T-section defined by (z, [bar_w, total_h, stem_w, bar_h], [cx, cy])
fn t_poly(d: [f64; 4], c: P2) -> Vec<P2> {
    let [bw, th, sw, bh] = d;
    vec![
        [c[0] - sw / 2., c[1] - th / 2.],
        [c[0] + sw / 2., c[1] - th / 2.],
        [c[0] + sw / 2., c[1] + th / 2. - bh],
        [c[0] + bw / 2., c[1] + th / 2. - bh],
        [c[0] + bw / 2., c[1] + th / 2.],
        [c[0] - bw / 2., c[1] + th / 2.],
        [c[0] - bw / 2., c[1] + th / 2. - bh],
        [c[0] - sw / 2., c[1] + th / 2. - bh],
    ]
}

fn t_shell_hand(specs: &[(f64, [f64; 4], P2)], t: f64, open: OpenKind) -> f64 {
    let rings: Vec<(f64, Vec<P2>)> = specs.iter().map(|&(z, d, c)| (z, t_poly(d, c))).collect();
    let z0 = specs[0].0;
    let z1 = specs.last().unwrap().0;
    let zlo = match open { OpenKind::Bottom | OpenKind::Both => z0, _ => z0 + t };
    let zhi = match open { OpenKind::Top | OpenKind::Both => z1, _ => z1 - t };
    if zhi <= zlo { return stock_volume(&rings); }

    let xsl_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] - d[2] / 2.)).collect();
    let xsr_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] + d[2] / 2.)).collect();
    let xbl_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] - d[0] / 2.)).collect();
    let xbr_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] + d[0] / 2.)).collect();
    let yb_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] - d[1] / 2.)).collect();
    let yt_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] + d[1] / 2.)).collect();
    let ybb_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] + d[1] / 2. - d[3])).collect();

    let (w_xsl, c1) = build_axis_wall(&xsl_c, -1., t);
    let (w_xsr, c2) = build_axis_wall(&xsr_c, 1., t);
    let (w_xbl, c3) = build_axis_wall(&xbl_c, -1., t);
    let (w_xbr, c4) = build_axis_wall(&xbr_c, 1., t);
    let (w_yb, c5) = build_axis_wall(&yb_c, -1., t);
    let (w_yt, c6) = build_axis_wall(&yt_c, 1., t);
    let (w_ybb, c7) = build_axis_wall(&ybb_c, -1., t);

    let mut stops = vec![zlo, zhi];
    for cs in [c1, c2, c3, c4, c5, c6, c7] {
        for z in cs {
            if z > zlo && z < zhi { stops.push(z); }
        }
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);

    let slice = |z: f64| -> f64 {
        let (xsl, xsr) = (eval_wall(&w_xsl, z), eval_wall(&w_xsr, z));
        let (xbl, xbr) = (eval_wall(&w_xbl, z), eval_wall(&w_xbr, z));
        let (yb, yt, ybb) = (eval_wall(&w_yb, z), eval_wall(&w_yt, z), eval_wall(&w_ybb, z));
        // Union of stem [xsl, xsr] x [yb, yt] (clipped to [xbl, xbr]) and bar [xbl, xbr] x [ybb, yt] (clipped to [yb, yt])
        let s_x0 = xsl.max(xbl);
        let s_x1 = xsr.min(xbr);
        let b_y0 = ybb.max(yb);
        let a_stem = rect_area(s_x0, s_x1, yb, yt);
        let a_bar = rect_area(xbl, xbr, b_y0, yt);
        let a_int = rect_area(s_x0.max(xbl), s_x1.min(xbr), yb.max(b_y0), yt);
        a_stem + a_bar - a_int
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

// U-section defined by (z, [w, h, gap_w, gap_h], [cx, cy]) — top notch centered in X
fn u_poly(d: [f64; 4], c: P2) -> Vec<P2> {
    let [w, h, gw, gh] = d;
    vec![
        [c[0] - w / 2., c[1] - h / 2.],
        [c[0] + w / 2., c[1] - h / 2.],
        [c[0] + w / 2., c[1] + h / 2.],
        [c[0] + gw / 2., c[1] + h / 2.],
        [c[0] + gw / 2., c[1] + h / 2. - gh],
        [c[0] - gw / 2., c[1] + h / 2. - gh],
        [c[0] - gw / 2., c[1] + h / 2.],
        [c[0] - w / 2., c[1] + h / 2.],
    ]
}

fn u_shell_hand(specs: &[(f64, [f64; 4], P2)], t: f64, open: OpenKind) -> f64 {
    let rings: Vec<(f64, Vec<P2>)> = specs.iter().map(|&(z, d, c)| (z, u_poly(d, c))).collect();
    let z0 = specs[0].0;
    let z1 = specs.last().unwrap().0;
    let zlo = match open { OpenKind::Bottom | OpenKind::Both => z0, _ => z0 + t };
    let zhi = match open { OpenKind::Top | OpenKind::Both => z1, _ => z1 - t };
    if zhi <= zlo { return stock_volume(&rings); }

    let xl_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] - d[0] / 2.)).collect();
    let xr_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] + d[0] / 2.)).collect();
    let xgl_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] - d[2] / 2.)).collect();
    let xgr_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[0] + d[2] / 2.)).collect();
    let yb_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] - d[1] / 2.)).collect();
    let yt_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] + d[1] / 2.)).collect();
    let ygb_c: Vec<_> = specs.iter().map(|&(z, d, c)| (z, c[1] + d[1] / 2. - d[3])).collect();

    let (w_xl, c1) = build_axis_wall(&xl_c, -1., t);
    let (w_xr, c2) = build_axis_wall(&xr_c, 1., t);
    let (w_xgl, c3) = build_axis_wall(&xgl_c, 1., t);  // right edge of left prong faces +X
    let (w_xgr, c4) = build_axis_wall(&xgr_c, -1., t); // left edge of right prong faces -X
    let (w_yb, c5) = build_axis_wall(&yb_c, -1., t);
    let (w_yt, c6) = build_axis_wall(&yt_c, 1., t);
    let (w_ygb, c7) = build_axis_wall(&ygb_c, 1., t);  // bottom of gap faces +Y

    let mut stops = vec![zlo, zhi];
    for cs in [c1, c2, c3, c4, c5, c6, c7] {
        for z in cs {
            if z > zlo && z < zhi { stops.push(z); }
        }
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);

    let slice = |z: f64| -> f64 {
        let (xl, xr) = (eval_wall(&w_xl, z), eval_wall(&w_xr, z));
        let (xgl, xgr) = (eval_wall(&w_xgl, z), eval_wall(&w_xgr, z));
        let (yb, yt, ygb) = (eval_wall(&w_yb, z), eval_wall(&w_yt, z), eval_wall(&w_ygb, z));
        if xr <= xl || yt <= yb { return 0.; }
        // Base [xl, xr] x [yb, min(yt, ygb)], left prong [xl, min(xr, xgl)] x [yb, yt], right prong [max(xl, xgr), xr] x [yb, yt]
        let ybase = yt.min(ygb);
        let a_base = rect_area(xl, xr, yb, ybase);
        // Above ybase: left prong and right prong (disjoint if xgl <= xgr)
        let lx1 = xr.min(xgl);
        let rx0 = xl.max(xgr);
        let top_lo = ybase.max(yb);
        let a_top = if lx1 <= rx0 {
            rect_area(xl, lx1, top_lo, yt) + rect_area(rx0, xr, top_lo, yt)
        } else {
            rect_area(xl, xr, top_lo, yt)
        };
        a_base + a_top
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

// V-notched square: w x h with a V-notch on the +X side (from (w/2, nw/2) to (w/2 - nd, 0) to (w/2, -nw/2))
fn vnotch_poly(d: [f64; 4], c: P2) -> Vec<P2> {
    let [w, h, nw, nd] = d;
    vec![
        [c[0] - w / 2., c[1] - h / 2.],
        [c[0] + w / 2., c[1] - h / 2.],
        [c[0] + w / 2., c[1] - nw / 2.],
        [c[0] + w / 2. - nd, c[1]],
        [c[0] + w / 2., c[1] + nw / 2.],
        [c[0] + w / 2., c[1] + h / 2.],
        [c[0] - w / 2., c[1] + h / 2.],
    ]
}

// Exact plane-offset hand volume for a 2-section V-notched square (or 3-section with fixed notch half-angle).
// Each of the 7 walls is a plane; the cavity at height z is the outer box clipped by the union of the two notch half-planes
// (i.e., box minus the grown V-wedge!).
fn vnotch_shell_hand(specs: &[(f64, [f64; 4], P2)], t: f64, open: OpenKind) -> f64 {
    let rings: Vec<(f64, Vec<P2>)> = specs.iter().map(|&(z, d, c)| (z, vnotch_poly(d, c))).collect();
    let m = rings.len() - 1;
    let z0 = rings[0].0;
    let z1 = rings[m].0;
    let zlo = match open { OpenKind::Bottom | OpenKind::Both => z0, _ => z0 + t };
    let zhi = match open { OpenKind::Top | OpenKind::Both => z1, _ => z1 - t };
    if zhi <= zlo { return stock_volume(&rings); }

    // Build plane equations for each of the 7 sides in each band.
    // Sides: 0=bottom, 1=right-low, 2=notch-low, 3=notch-high, 4=right-high, 5=top, 6=left.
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

    // At height z: cavity = outer_box(sides 0,1/4,5,6) MINUS wedge(sides 2 and 3 negated: ux*x + uy*y >= c(z) for BOTH 2 and 3).
    // Equivalently, since the wedge is convex (intersection of two half-planes), area(box \ wedge) = area(box) - area(box ∩ wedge)!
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
            // Outside of inset half-plane is (-ux)*x + (-uy)*y <= -c
            wedge = clip_halfplane(&wedge, -ux, -uy, -c);
        }
        let awedge = poly_area(&wedge).max(0.);
        (abox - awedge).max(0.)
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

fn rect(w: f64, h: f64, c: P2) -> Vec<P2> {
    vec![[c[0]-w/2., c[1]-h/2.], [c[0]+w/2., c[1]-h/2.], [c[0]+w/2., c[1]+h/2.], [c[0]-w/2., c[1]+h/2.]]
}

fn reg_poly(n: usize, r: f64, c: P2) -> Vec<P2> {
    (0..n).map(|k| {
        let a = k as f64 * std::f64::consts::TAU / n as f64;
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }).collect()
}

fn picks_for_open(rings: &[(f64, Vec<P2>)], open: OpenKind, cap_pt_bot: P2, cap_pt_top: P2) -> Vec<FacePick> {
    let z0 = rings[0].0;
    let z1 = rings.last().unwrap().0;
    let top = FacePick { point: [cap_pt_top[0], cap_pt_top[1], z1], normal: [0., 0., 1.] };
    let bot = FacePick { point: [cap_pt_bot[0], cap_pt_bot[1], z0], normal: [0., 0., -1.] };
    match open {
        OpenKind::Top => vec![top],
        OpenKind::Bottom => vec![bot],
        OpenKind::Both => vec![top, bot],
        OpenKind::Side(i) => {
            let n = rings[0].1.len();
            let j = (i + 1) % n;
            let (za, ref a) = rings[0];
            let (zb, ref b) = rings[1];
            let p0 = [a[i][0], a[i][1], za];
            let p1 = [a[j][0], a[j][1], za];
            let p2 = [b[i][0], b[i][1], zb];
            let p3 = [b[j][0], b[j][1], zb];
            let mid = [0, 1, 2].map(|k| 0.25 * (p0[k] + p1[k] + p2[k] + p3[k]));
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], 0.];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], zb - za];
            let cr = [e1[1]*e2[2] - e1[2]*e2[1], e1[2]*e2[0] - e1[0]*e2[2], e1[0]*e2[1] - e1[1]*e2[0]];
            let len = (cr[0]*cr[0] + cr[1]*cr[1] + cr[2]*cr[2]).sqrt();
            vec![FacePick { point: mid, normal: [cr[0]/len, cr[1]/len, cr[2]/len] }]
        }
    }
}

fn run_case(
    engine: &mut MeshEngine,
    f: &mut std::fs::File,
    group: &str,
    name: &str,
    rings: &[(f64, Vec<P2>)],
    t: f64,
    open: OpenKind,
    cap_bot: P2,
    cap_top: P2,
    hand: f64,
) {
    let stock = stock_volume(rings);
    let loft = Solid::Loft { sections: rings.iter().map(|(z, p)| sec(*z, p)).collect() };
    let picks = picks_for_open(rings, open, cap_bot, cap_top);
    let shell = Solid::Shell { solid: Box::new(loft), thickness: t, open: picks };
    eprintln!("DF_CASE {group} {name}");
    let res = engine.build_within(&shell, Duration::from_secs(120));
    match res {
        Err(e) => {
            writeln!(f, "{group}\t{name}\t{stock:.6}\t{hand:.6}\tERR\t0\t0\t0\t0\t0\t{}", e.message.replace('\t', " ").replace('\n', " ")).unwrap();
        }
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let vw = rounded_within(sv.value, sv.error);
            let vs = shown_step(sv.error);
            let route = if m.exact { "exact" } else { "about" };
            let reason = m.approximation_reason().map(|s| s.replace('\t', " ").replace('\n', " ")).unwrap_or_default();
            writeln!(
                f,
                "{group}\t{name}\t{stock:.6}\t{hand:.6}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{reason}",
                m.volume, sv.value, sv.error, vw, vs
            ).unwrap();
        }
    }
}

#[test]
fn df_item4_shells_and_arm() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "group\tname\tstock\thand\troute\tmesh_vol\tsv_val\tsv_err\tvw\tvs\treason").unwrap();
    let mut engine = MeshEngine::new();

    // ================= PART 4A: 40 rows of our own =================
    // 1-16: 2-section convex Lofts (Top, Bottom, Both, Side; thin & thick)
    let r2_straight = vec![(0., rect(44., 22., [0., 0.])), (28., rect(26., 24., [0., 0.]))];
    let r2_lean = vec![(0., rect(42., 20., [0., 0.])), (25., rect(28., 22., [12., -3.]))];
    let trap2 = vec![
        (0., vec![[-22., -12.], [22., -12.], [14., 12.], [-16., 12.]]),
        (25., vec![[-16., -9.], [16., -9.], [10., 9.], [-11.5, 9.]]), // Wait: check parallel!
    ];
    // Make sure trap2 has strictly parallel sides:
    // bottom: y=-12, right: (-8,24)->dir(-1,3), top: y=12, left: (6,24)->dir(1,4)
    let trap2 = vec![
        (0., vec![[-22., -12.], [22., -12.], [14., 12.], [-16., 12.]]),
        (25., vec![[-14., -8.], [18., -8.], [12. + 2./3., 8.], [-10., 8.]]),
    ];
    let hex2_lean = vec![(0., reg_poly(6, 22., [0., 0.])), (26., reg_poly(6, 14., [7., -4.]))];
    let pent2 = vec![(0., reg_poly(5, 20., [0., 0.])), (24., reg_poly(5, 13., [5., 2.]))];

    let conv_4a: Vec<(&str, &Vec<(f64, Vec<P2>)>, f64, OpenKind)> = vec![
        ("c2_str_top_0.05", &r2_straight, 0.05, OpenKind::Top),
        ("c2_str_top_2.5", &r2_straight, 2.5, OpenKind::Top),
        ("c2_str_bot_0.5", &r2_straight, 0.5, OpenKind::Bottom),
        ("c2_str_both_3.0", &r2_straight, 3.0, OpenKind::Both),
        ("c2_str_side_1.2", &r2_straight, 1.2, OpenKind::Side(1)),
        ("c2_lean_top_0.1", &r2_lean, 0.1, OpenKind::Top),
        ("c2_lean_top_2.0", &r2_lean, 2.0, OpenKind::Top),
        ("c2_lean_bot_1.5", &r2_lean, 1.5, OpenKind::Bottom),
        ("c2_lean_both_0.8", &r2_lean, 0.8, OpenKind::Both),
        ("c2_lean_side_0.5", &r2_lean, 0.5, OpenKind::Side(1)),
        ("c2_lean_side_2.2", &r2_lean, 2.2, OpenKind::Side(0)),
        ("trap2_top_1.0", &trap2, 1.0, OpenKind::Top),
        ("trap2_both_2.0", &trap2, 2.0, OpenKind::Both),
        ("hex2_lean_top_0.5", &hex2_lean, 0.5, OpenKind::Top),
        ("hex2_lean_both_2.0", &hex2_lean, 2.0, OpenKind::Both),
        ("pent2_top_1.5", &pent2, 1.5, OpenKind::Top),
    ];
    for (name, rings, t, open) in conv_4a {
        let cb = [rings[0].1.iter().map(|p| p[0]).sum::<f64>() / rings[0].1.len() as f64,
                  rings[0].1.iter().map(|p| p[1]).sum::<f64>() / rings[0].1.len() as f64];
        let last = rings.last().unwrap();
        let ct = [last.1.iter().map(|p| p[0]).sum::<f64>() / last.1.len() as f64,
                  last.1.iter().map(|p| p[1]).sum::<f64>() / last.1.len() as f64];
        let hand = convex_shell_hand(rings, t, open);
        run_case(&mut engine, &mut f, "4A", name, rings, t, open, cb, ct, hand);
    }

    // 17-32: 3-section and 4-section convex Lofts (16 rows)
    let r3_inout = vec![(0., rect(26., 14., [0., 0.])), (12., rect(34., 18., [4., 0.])), (25., rect(20., 22., [9., 0.]))];
    let r3_pinch = vec![(0., rect(36., 24., [0., 0.])), (12., rect(22., 16., [5., -2.])), (25., rect(32., 22., [10., 0.]))];
    let r4_step = vec![(0., rect(44., 22., [0., 0.])), (8., rect(32., 22., [3., 0.])), (16., rect(24., 20., [6., 0.])), (25., rect(22., 28., [10., 0.]))];
    let hex3 = vec![(0., reg_poly(6, 20., [0., 0.])), (12., reg_poly(6, 26., [4., 0.])), (24., reg_poly(6, 16., [8., 0.]))];

    let conv34_4a: Vec<(&str, &Vec<(f64, Vec<P2>)>, f64, OpenKind)> = vec![
        ("r3_inout_top_0.05", &r3_inout, 0.05, OpenKind::Top),
        ("r3_inout_top_1.5", &r3_inout, 1.5, OpenKind::Top),
        ("r3_inout_bot_2.2", &r3_inout, 2.2, OpenKind::Bottom),
        ("r3_inout_both_0.8", &r3_inout, 0.8, OpenKind::Both),
        ("r3_pinch_top_0.2", &r3_pinch, 0.2, OpenKind::Top),
        ("r3_pinch_top_2.5", &r3_pinch, 2.5, OpenKind::Top),
        ("r3_pinch_bot_1.0", &r3_pinch, 1.0, OpenKind::Bottom),
        ("r3_pinch_both_1.8", &r3_pinch, 1.8, OpenKind::Both),
        ("r4_step_top_0.1", &r4_step, 0.1, OpenKind::Top),
        ("r4_step_top_1.8", &r4_step, 1.8, OpenKind::Top),
        ("r4_step_bot_2.4", &r4_step, 2.4, OpenKind::Bottom),
        ("r4_step_both_1.2", &r4_step, 1.2, OpenKind::Both),
        ("hex3_top_0.5", &hex3, 0.5, OpenKind::Top),
        ("hex3_top_2.0", &hex3, 2.0, OpenKind::Top),
        ("hex3_bot_1.0", &hex3, 1.0, OpenKind::Bottom),
        ("hex3_both_1.5", &hex3, 1.5, OpenKind::Both),
    ];
    for (name, rings, t, open) in conv34_4a {
        let cb = [rings[0].1.iter().map(|p| p[0]).sum::<f64>() / rings[0].1.len() as f64,
                  rings[0].1.iter().map(|p| p[1]).sum::<f64>() / rings[0].1.len() as f64];
        let last = rings.last().unwrap();
        let ct = [last.1.iter().map(|p| p[0]).sum::<f64>() / last.1.len() as f64,
                  last.1.iter().map(|p| p[1]).sum::<f64>() / last.1.len() as f64];
        let hand = convex_shell_hand(rings, t, open);
        run_case(&mut engine, &mut f, "4A", name, rings, t, open, cb, ct, hand);
    }

    // 33-40: 2-section non-convex Lofts (L, T, U, V-notch) (8 rows)
    let l2_s = vec![(0., [42., 32., 16., 14.], [0., 0.]), (25., [32., 26., 12., 10.], [8., 0.])];
    let l2_r: Vec<_> = l2_s.iter().map(|&(z, d, c)| (z, l_poly(d, c))).collect();
    let t2_s = vec![(0., [44., 32., 14., 12.], [0., 0.]), (25., [34., 26., 10., 10.], [6., 0.])];
    let t2_r: Vec<_> = t2_s.iter().map(|&(z, d, c)| (z, t_poly(d, c))).collect();
    let u2_s = vec![(0., [44., 30., 16., 14.], [0., 0.]), (25., [36., 24., 12., 10.], [5., 0.])];
    let u2_r: Vec<_> = u2_s.iter().map(|&(z, d, c)| (z, u_poly(d, c))).collect();
    let vn2_s = vec![(0., [50., 50., 18., 18.], [0., 0.]), (25., [40., 40., 12., 12.], [6., 0.])];
    let vn2_r: Vec<_> = vn2_s.iter().map(|&(z, d, c)| (z, vnotch_poly(d, c))).collect();

    run_case(&mut engine, &mut f, "4A", "l2_top_0.2", &l2_r, 0.2, OpenKind::Top, [-10., -10.], [0., -8.], l_shell_hand(&l2_s, 0.2, OpenKind::Top));
    run_case(&mut engine, &mut f, "4A", "l2_both_1.5", &l2_r, 1.5, OpenKind::Both, [-10., -10.], [0., -8.], l_shell_hand(&l2_s, 1.5, OpenKind::Both));
    run_case(&mut engine, &mut f, "4A", "t2_top_0.5", &t2_r, 0.5, OpenKind::Top, [0., 10.], [6., 8.], t_shell_hand(&t2_s, 0.5, OpenKind::Top));
    run_case(&mut engine, &mut f, "4A", "t2_bot_1.8", &t2_r, 1.8, OpenKind::Bottom, [0., 10.], [6., 8.], t_shell_hand(&t2_s, 1.8, OpenKind::Bottom));
    run_case(&mut engine, &mut f, "4A", "u2_top_0.4", &u2_r, 0.4, OpenKind::Top, [0., -10.], [5., -8.], u_shell_hand(&u2_s, 0.4, OpenKind::Top));
    run_case(&mut engine, &mut f, "4A", "u2_both_2.0", &u2_r, 2.0, OpenKind::Both, [0., -10.], [5., -8.], u_shell_hand(&u2_s, 2.0, OpenKind::Both));
    run_case(&mut engine, &mut f, "4A", "vn2_top_0.5", &vn2_r, 0.5, OpenKind::Top, [-10., 0.], [-4., 0.], vnotch_shell_hand(&vn2_s, 0.5, OpenKind::Top));
    run_case(&mut engine, &mut f, "4A", "vn2_top_2.0", &vn2_r, 2.0, OpenKind::Top, [-10., 0.], [-4., 0.], vnotch_shell_hand(&vn2_s, 2.0, OpenKind::Top));

    // ================= PART 4B: Reaching the ARM (cutter declines on Lofts joined anew) =================
    // 1) 3-section L-to-L-to-L (middle vertices have degree 4 -> cutter declines!)
    let l3_str = vec![
        (0., [40., 30., 15., 12.], [0., 0.]),
        (12.5, [30., 24., 10., 10.], [0., 0.]),
        (25., [36., 28., 14., 11.], [0., 0.]),
    ];
    let l3_str_r: Vec<_> = l3_str.iter().map(|&(z, d, c)| (z, l_poly(d, c))).collect();
    let l3_lean = vec![
        (0., [40., 30., 15., 12.], [0., 0.]),
        (12.5, [34., 26., 12., 10.], [6., 0.]),
        (25., [28., 22., 10., 8.], [14., 2.]),
    ];
    let l3_lean_r: Vec<_> = l3_lean.iter().map(|&(z, d, c)| (z, l_poly(d, c))).collect();
    let l3_bend = vec![
        (0., [40., 30., 15., 12.], [0., 0.]),
        (12.5, [46., 34., 18., 14.], [4., 0.]),
        (25., [30., 22., 10., 9.], [10., 0.]),
    ];
    let l3_bend_r: Vec<_> = l3_bend.iter().map(|&(z, d, c)| (z, l_poly(d, c))).collect();

    for (name, s, r, t, open) in [
        ("arm_l3_str_top_0.5", &l3_str, &l3_str_r, 0.5, OpenKind::Top),
        ("arm_l3_str_top_1.5", &l3_str, &l3_str_r, 1.5, OpenKind::Top),
        ("arm_l3_str_top_3.0", &l3_str, &l3_str_r, 3.0, OpenKind::Top),
        ("arm_l3_str_both_1.0", &l3_str, &l3_str_r, 1.0, OpenKind::Both),
        ("arm_l3_lean_top_0.5", &l3_lean, &l3_lean_r, 0.5, OpenKind::Top),
        ("arm_l3_lean_top_1.5", &l3_lean, &l3_lean_r, 1.5, OpenKind::Top),
        ("arm_l3_lean_top_3.0", &l3_lean, &l3_lean_r, 3.0, OpenKind::Top),
        ("arm_l3_lean_both_1.2", &l3_lean, &l3_lean_r, 1.2, OpenKind::Both),
        ("arm_l3_bend_top_0.5", &l3_bend, &l3_bend_r, 0.5, OpenKind::Top),
        ("arm_l3_bend_top_1.5", &l3_bend, &l3_bend_r, 1.5, OpenKind::Top),
        ("arm_l3_bend_top_3.0", &l3_bend, &l3_bend_r, 3.0, OpenKind::Top),
    ] {
        let cb = [s[0].2[0] - s[0].1[0] / 4., s[0].2[1] - s[0].1[1] / 4.];
        let sl = s.last().unwrap();
        let ct = [sl.2[0] - sl.1[0] / 4., sl.2[1] - sl.1[1] / 4.];
        run_case(&mut engine, &mut f, "4B", name, r, t, open, cb, ct, l_shell_hand(s, t, open));
    }

    // 2) 3-section T-to-T-to-T and U-to-U-to-U
    let t3_lean = vec![
        (0., [44., 32., 14., 12.], [0., 0.]),
        (12., [38., 28., 12., 10.], [5., 0.]),
        (25., [30., 24., 10., 9.], [12., 0.]),
    ];
    let t3_lean_r: Vec<_> = t3_lean.iter().map(|&(z, d, c)| (z, t_poly(d, c))).collect();
    let u3_lean = vec![
        (0., [44., 30., 16., 14.], [0., 0.]),
        (12., [40., 28., 14., 12.], [4., 0.]),
        (25., [32., 24., 12., 10.], [10., 0.]),
    ];
    let u3_lean_r: Vec<_> = u3_lean.iter().map(|&(z, d, c)| (z, u_poly(d, c))).collect();

    for (name, t, open) in [
        ("arm_t3_lean_top_0.5", 0.5, OpenKind::Top),
        ("arm_t3_lean_top_1.5", 1.5, OpenKind::Top),
        ("arm_t3_lean_top_2.5", 2.5, OpenKind::Top),
        ("arm_t3_lean_both_1.0", 1.0, OpenKind::Both),
    ] {
        run_case(&mut engine, &mut f, "4B", name, &t3_lean_r, t, open, [0., 10.], [12., 8.], t_shell_hand(&t3_lean, t, open));
    }
    for (name, t, open) in [
        ("arm_u3_lean_top_0.5", 0.5, OpenKind::Top),
        ("arm_u3_lean_top_1.5", 1.5, OpenKind::Top),
        ("arm_u3_lean_top_2.5", 2.5, OpenKind::Top),
        ("arm_u3_lean_both_1.0", 1.0, OpenKind::Both),
    ] {
        run_case(&mut engine, &mut f, "4B", name, &u3_lean_r, t, open, [0., -10.], [10., -8.], u_shell_hand(&u3_lean, t, open));
    }

    // 3) 2-section L / T / U with thick walls where an arm/stem/prong closes (cutter declines!)
    let l2_narrow = vec![
        (0., [40., 30., 30., 20.], [0., 0.]), // vertical leg width 10, bottom arm height 10
        (25., [34., 26., 28., 20.], [8., 0.]), // vertical leg width 6, bottom arm height 6
    ];
    let l2_narrow_r: Vec<_> = l2_narrow.iter().map(|&(z, d, c)| (z, l_poly(d, c))).collect();
    for (name, t) in [
        ("arm_l2_narrow_2.0", 2.0),
        ("arm_l2_narrow_2.8", 2.8),
        ("arm_l2_narrow_3.5", 3.5),
        ("arm_l2_narrow_4.2", 4.2),
    ] {
        run_case(&mut engine, &mut f, "4B", name, &l2_narrow_r, t, OpenKind::Top, [-17., -12.], [-7., -11.], l_shell_hand(&l2_narrow, t, OpenKind::Top));
    }

    let t2_narrow = vec![
        (0., [40., 30., 10., 12.], [0., 0.]), // stem 10, bar_h 12
        (25., [32., 26., 6., 10.], [8., 0.]), // stem 6, bar_h 10
    ];
    let t2_narrow_r: Vec<_> = t2_narrow.iter().map(|&(z, d, c)| (z, t_poly(d, c))).collect();
    for (name, t) in [
        ("arm_t2_narrow_2.5", 2.5),
        ("arm_t2_narrow_3.2", 3.2),
        ("arm_t2_narrow_4.0", 4.0),
    ] {
        run_case(&mut engine, &mut f, "4B", name, &t2_narrow_r, t, OpenKind::Top, [0., 10.], [8., 9.], t_shell_hand(&t2_narrow, t, OpenKind::Top));
    }

    let u2_narrow = vec![
        (0., [40., 30., 22., 18.], [0., 0.]), // prongs 9 wide, base 12 high
        (25., [32., 26., 20., 16.], [6., 0.]), // prongs 6 wide, base 10 high
    ];
    let u2_narrow_r: Vec<_> = u2_narrow.iter().map(|&(z, d, c)| (z, u_poly(d, c))).collect();
    for (name, t) in [
        ("arm_u2_narrow_2.5", 2.5),
        ("arm_u2_narrow_3.2", 3.2),
        ("arm_u2_narrow_4.0", 4.0),
    ] {
        run_case(&mut engine, &mut f, "4B", name, &u2_narrow_r, t, OpenKind::Top, [0., -10.], [6., -9.], u_shell_hand(&u2_narrow, t, OpenKind::Top));
    }

    // 4) 2-section and 3-section sharp V-notch Lofts (20 deg notch, leaning, thick walls)
    let vn2_sharp = vec![
        (0., [60., 60., 7.7, 22.], [0., 0.]), // ~20 deg V-notch, exact parallel edges (ratio 0.35)
        (25., [50., 50., 6.3, 18.], [8., 0.]),
    ];
    let vn2_sharp_r: Vec<_> = vn2_sharp.iter().map(|&(z, d, c)| (z, vnotch_poly(d, c))).collect();
    let vn3_sharp = vec![
        (0., [60., 60., 10., 20.], [0., 0.]),
        (12.5, [54., 54., 8., 16.], [4., 0.]),
        (25., [46., 46., 6., 12.], [10., 0.]),
    ];
    let vn3_sharp_r: Vec<_> = vn3_sharp.iter().map(|&(z, d, c)| (z, vnotch_poly(d, c))).collect();

    for (name, t) in [("arm_vn2_sharp_0.5", 0.5), ("arm_vn2_sharp_1.5", 1.5), ("arm_vn2_sharp_3.0", 3.0)] {
        run_case(&mut engine, &mut f, "4B", name, &vn2_sharp_r, t, OpenKind::Top, [-15., 0.], [-8., 0.], vnotch_shell_hand(&vn2_sharp, t, OpenKind::Top));
    }
    for (name, t) in [("arm_vn3_sharp_0.5", 0.5), ("arm_vn3_sharp_1.5", 1.5), ("arm_vn3_sharp_3.0", 3.0)] {
        run_case(&mut engine, &mut f, "4B", name, &vn3_sharp_r, t, OpenKind::Top, [-15., 0.], [-5., 0.], vnotch_shell_hand(&vn3_sharp, t, OpenKind::Top));
    }

    // 5) 3-section convex Loft with wall near where a band fills (pinched middle band!)
    let pinch_narrow = vec![
        (0., rect(40., 24., [0., 0.])),
        (12.5, rect(12., 10., [6., 0.])),
        (25., rect(36., 22., [12., 0.])),
    ];
    for (name, t) in [("arm_pinch_3.5", 3.5), ("arm_pinch_4.8", 4.8), ("arm_pinch_5.5", 5.5)] {
        let hand = convex_shell_hand(&pinch_narrow, t, OpenKind::Top);
        run_case(&mut engine, &mut f, "4B", name, &pinch_narrow, t, OpenKind::Top, [0., 0.], [12., 0.], hand);
    }

    // 6) 3-section convex Loft with a side face open (direct declines, stack declines, cutter declines!)
    let side_3sec = vec![
        (0., rect(40., 20., [0., 0.])),
        (12.5, rect(30., 20., [0., 0.])),
        (25., rect(20., 30., [0., 0.])),
    ];
    // Open the bottom-band's right side? Wait: side 1 of band 0 is NOT outermost across the whole body if band 1 goes further right.
    // Use a 3-section Loft whose -Y face is flat or outermost on band 0: widths [40, 30, 20], depths [20, 20, 20] -> wait, that's straight.
    // Use widths [40, 34, 20], depths [20, 26, 20]: -X side leans inward in band 0 and steeper in band 1, so band 0's -X side IS outermost!
    let side3 = vec![
        (0., rect(40., 20., [0., 0.])),
        (12.5, rect(34., 26., [0., 0.])),
        (25., rect(20., 20., [0., 0.])),
    ];
    for (name, t) in [("arm_conv3_side_1.0", 1.0), ("arm_conv3_side_2.0", 2.0)] {
        let hand = convex_shell_hand(&side3, t, OpenKind::Side(0)); // approximate check; verify if built
        run_case(&mut engine, &mut f, "4B", name, &side3, t, OpenKind::Side(0), [0., 0.], [0., 0.], hand);
    }
}
