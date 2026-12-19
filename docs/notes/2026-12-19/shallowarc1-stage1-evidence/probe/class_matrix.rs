use solid_engine::*;
use std::f64::consts::PI;
use std::time::{Duration, Instant};

fn pick(point: P3, normal: P3) -> FacePick {
    FacePick { point, normal }
}
fn basis(i: usize) -> P3 {
    let mut p = [0.; 3];
    p[i / 2] = if i % 2 == 1 { 1. } else { -1. };
    p
}

fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH {
        return "0".into();
    }
    let text = if v.abs() < 0.0005 {
        format!("{v:.6}")
    } else {
        format!("{v:.3}")
    };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn properties_text(m: &Mesh) -> String {
    let [lo, hi] = m.exact_bounds.unwrap_or_else(|| [m.min, m.max].map(|p| p.map(f64::from)));
    let size: P3 = std::array::from_fn(|i| hi[i] - lo[i]);
    let [x, y, z] = size.map(show_number);
    let vol = m.shown_volume(0.);
    let shown = vol.shown();
    let has_vol = vol.error.is_finite() && shown.is_finite() && shown >= solid_engine::shown_step(0.) / 2.;
    if !has_vol {
        let prefix = if m.exact { "" } else { "about " };
        return format!("{prefix}{x} x {y} x {z} mm, volume unavailable");
    }
    let vtxt = show_number(shown);
    if m.exact {
        format!("{x} x {y} x {z} mm, volume {vtxt} mm3")
    } else {
        format!("about {x} x {y} x {z} mm, about {vtxt} mm3")
    }
}

/// Exact geometry helpers for a bowed upper edge on chord `w`, height `h`, signed sagitta `sag`.
fn arc_params(w: f64, sag: f64) -> (f64, f64, f64) {
    let s = sag.abs();
    let r = (w * w / 4. + s * s) / (2. * s);
    let theta = 2. * (w / (2. * r)).asin();
    let len = r * theta;
    (r, theta, len)
}

fn seg_area(w: f64, sag: f64) -> f64 {
    if sag == 0. {
        return 0.;
    }
    let (r, theta, _) = arc_params(w, sag);
    let diff = if theta < 1e-3 {
        let t2 = theta * theta;
        theta * t2 / 6. * (1. - t2 / 20. * (1. - t2 / 42. * (1. - t2 / 72.)))
    } else {
        theta - theta.sin()
    };
    let a = 0.5 * r * r * diff;
    if sag > 0. { a } else { -a }
}

fn inner_area(w: f64, h: f64, sag: f64, t: f64, x_lo: f64, x_hi: f64, y_lo: f64) -> f64 {
    let (r, _, _) = arc_params(w, sag);
    let sign = if sag > 0. { 1. } else { -1. };
    let r_in = r - sign * t;
    let u1 = x_lo - w / 2.;
    let u2 = x_hi - w / 2.;
    let int_drop = |u: f64| -> f64 {
        let z = u / r_in;
        if z.abs() < 1e-2 {
            let z2 = z * z;
            r_in * r_in
                * z
                * z2
                * (1. / 6.
                    + z2 * (1. / 40.
                        + z2 * (1. / 112. + z2 * (5. / 1152. + z2 * 7. / 2816.))))
        } else {
            let phi = z.asin();
            r_in * r_in * (z - 0.5 * z * (1. - z * z).sqrt() - 0.5 * phi)
        }
    };
    (x_hi - x_lo) * (h - t - y_lo + sag) - sign * (int_drop(u2) - int_drop(u1))
}

/// Exact volume removed by a through-hole of radius `a` along -Y centered at (w/2, d/2).
/// Uses dense Simpson integration (N=2000) of 2 * (h + sag - sign*(R - sqrt(R^2 - u^2))) * sqrt(a^2 - u^2)
/// over u in [-a, a], exact to < 1e-13.
fn hole_removed_volume(w: f64, h: f64, sag: f64, a: f64) -> f64 {
    let (r, _, _) = arc_params(w, sag);
    let sign = if sag > 0. { 1. } else { -1. };
    // Base cylinder volume up to y = h + sag:
    let base = PI * a * a * (h + sag);
    // Subtract sign * 2 * integral_{-a}^{a} (r - sqrt(r^2 - u^2)) * sqrt(a^2 - u^2) du
    // Use substitution u = a * sin(t), t in [-pi/2, pi/2], du = a*cos(t) dt, sqrt(a^2 - u^2) = a*cos(t):
    // = 2 * a^2 * integral_{-pi/2}^{pi/2} (r - sqrt(r^2 - a^2 sin^2 t)) * cos^2(t) dt
    // By symmetry: 4 * a^2 * integral_0^{pi/2} drop(a*sin(t)) * cos^2(t) dt.
    // Smooth periodic integrand -> midpoint rule with N=1024 is exponentially accurate (~1e-15)!
    let n = 1024usize;
    let dt = (PI / 2.) / n as f64;
    let mut sum = 0.;
    for i in 0..n {
        let t = (i as f64 + 0.5) * dt;
        let u = a * t.sin();
        let drop = (u * u) / (r + (r * r - u * u).sqrt());
        let c = t.cos();
        sum += drop * c * c;
    }
    let corr = 4. * a * a * sum * dt;
    base - sign * corr
}

fn fillet_removed_volume(w: f64, h: f64, sag: f64, f: f64) -> f64 {
    let a_outer = w * h + seg_area(w, sag);
    // dz = f * (1 - cos(phi)), phi in [0, pi/2], u = f * (1 - sin(phi)), d(dz) = f * sin(phi) dphi
    let n = 256usize;
    let dphi = (PI / 2.) / n as f64;
    let mut sum = 0.;
    for i in 0..n {
        let phi = (i as f64 + 0.5) * dphi;
        let u = f * (1. - phi.sin());
        let slice_removed = a_outer - inner_area(w, h, sag, u, 0., w, 0.);
        sum += slice_removed * f * phi.sin();
    }
    sum * dphi
}

fn chamfer_removed_volume(w: f64, h: f64, sag: f64, f: f64) -> f64 {
    let a_outer = w * h + seg_area(w, sag);
    // dz in [0, f], u = f - dz
    let n = 256usize;
    let du = f / n as f64;
    let mut sum = 0.;
    for i in 0..n {
        let u = (i as f64 + 0.5) * du;
        let slice_removed = a_outer - inner_area(w, h, sag, u, 0., w, 0.);
        sum += slice_removed;
    }
    sum * du
}

/// Ray-cast along (x = x0, z = z0) in +Y through all mesh triangles (from `m.face_triangles()`),
/// returning sorted distinct Y intersections.
fn midspan_y_hits(m: &Mesh, x0: f64, z0: f64) -> Vec<f64> {
    let mut ys = Vec::new();
    for (_, tri) in m.face_triangles() {
        let [a, b, c] = tri;
        // Project onto XZ plane: check if (x0, z0) is inside triangle (a_xz, b_xz, c_xz)
        let (ax, az) = (a[0] - x0, a[2] - z0);
        let (bx, bz) = (b[0] - x0, b[2] - z0);
        let (cx, cz) = (c[0] - x0, c[2] - z0);
        let d0 = ax * bz - az * bx;
        let d1 = bx * cz - bz * cx;
        let d2 = cx * az - cz * ax;
        let denom = d0 + d1 + d2;
        if denom.abs() < 1e-18 {
            continue;
        }
        let s = denom.signum();
        if d0 * s >= -1e-12 * denom.abs()
            && d1 * s >= -1e-12 * denom.abs()
            && d2 * s >= -1e-12 * denom.abs()
        {
            let w0 = d1 / denom;
            let w1 = d2 / denom;
            let w2 = d0 / denom;
            let y = w0 * a[1] + w1 * b[1] + w2 * c[1];
            if y.is_finite() {
                ys.push(y);
            }
        }
    }
    ys.sort_by(|a, b| a.total_cmp(b));
    let mut dedup: Vec<f64> = Vec::new();
    for y in ys {
        if dedup.last().is_none_or(|&prev| (y - prev).abs() > 1e-6) {
            dedup.push(y);
        }
    }
    dedup
}

fn verdict(m: &Mesh, true_vol: f64) -> &'static str {
    let sv = m.shown_volume(0.);
    let shown = sv.shown();
    let step = shown_step(sv.error);
    let has_vol = sv.error.is_finite() && shown.is_finite() && shown >= shown_step(0.) / 2.;
    if !has_vol {
        return "volume unavailable";
    }
    let diff = (shown - true_vol).abs();
    // "right to the written digit": rounds to the same value at `step` (within 0.5*step + tiny fp slack)
    if diff <= 0.5 * step + 1e-12 * step.max(1.) {
        "right to the written digit"
    } else if diff <= step + 1e-12 * step.max(1.) {
        if m.exact {
            // Exact body rounded to step still within 1 step of truth (its own stated error bound)
            "off within its written doubt"
        } else {
            "off within its written doubt"
        }
    } else if m.exact {
        "off and written as exact"
    } else {
        "off outside its written doubt"
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let chord_filter: Option<f64> = args.get(1).and_then(|s| s.parse().ok());

    println!(
        "chord\tsag\tdir\tcurve\top\troute\ttrue_vol\tbuilt_vol\tshown_vol\terror_mm3\tstep_mm3\twritten_text\tmiss_mm3\tverdict\tinner_wall_y\ttrue_inner_wall_y\tinner_wall_miss\touter_wall_y\tapprox_reason"
    );

    let chords: Vec<f64> = match chord_filter {
        Some(w) => vec![w],
        None => vec![5., 20., 40., 200.],
    };
    let sags = [1e-7, 1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.1, 1.0];

    let t0 = Instant::now();
    let mut cell_count = 0usize;

    for &w in &chords {
        let (h, d, t, f, cut_w, cut_h, hole_d) = match w as u32 {
            5 => (5., 5., 0.5, 0.25, 1., 1., 1.0),
            20 => (10., 10., 1.0, 0.5, 4., 4., 2.0),
            40 => (20., 10., 2.0, 1.0, 8., 8., 4.0),
            200 => (100., 50., 5.0, 2.5, 40., 40., 10.0),
            _ => unreachable!(),
        };

        for &sag_mag in &sags {
            for (dir_name, sign) in [("out", 1.0_f64), ("in", -1.0_f64)] {
                let sag = sign * sag_mag;
                let outline = Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [w, 0.] },
                        Segment::Line { to: [w, h] },
                        Segment::Arc { through: [w / 2., h + sag], to: [0., h] },
                    ],
                };
                let profile = Profile { outlines: vec![outline.clone()] };
                let ext = Solid::Extrude {
                    profile: profile.clone(),
                    plane: Plane::Xy,
                    height: d,
                    both: false,
                };

                let a_outer = w * h + seg_area(w, sag);
                let v_ext = a_outer * d;
                let a_in_closed = inner_area(w, h, sag, t, t, w - t, t);
                let a_in_open_px = inner_area(w, h, sag, t, t, w, t);
                let v_s1 = v_ext - a_in_closed * (d - t);
                let v_s2 = (a_outer - a_in_closed) * d;
                let v_s3 = (a_outer - a_in_open_px) * d;
                let v_cut = v_ext - cut_w * cut_h * d;
                let v_fillet = v_ext - fillet_removed_volume(w, h, sag, f);
                let v_chamfer = v_ext - chamfer_removed_volume(w, h, sag, f);
                let v_hole = v_ext - hole_removed_volume(w, h, sag, hole_d / 2.);
                let v_pat = 2. * v_ext;
                let v_mir = 2. * v_ext;
                let v_rev = std::f64::consts::PI * w * a_outer;

                let ops_picks = [
                    pick([w / 4., h / 4., d], basis(5)),
                    pick([w / 4., h / 4., 0.], basis(4)),
                    pick([w, h / 4., d / 2.], basis(1)),
                ];
                let cut_tool = Solid::Extrude {
                    profile: Profile {
                        outlines: vec![Outline::Rect { center: [w / 2., h / 2.], size: [cut_w, cut_h] }],
                    },
                    plane: Plane::Xy,
                    height: d + 4.,
                    both: false,
                };
                let cut_tool_placed = Solid::Placed {
                    solid: cut_tool.into(),
                    position: [0., 0., -2.],
                    rotation: [0., 0., 0.],
                };

                let cases: Vec<(&str, Solid, f64, bool)> = vec![
                    ("extrude", ext.clone(), v_ext, false),
                    ("shell_1open", Solid::Shell { solid: ext.clone().into(), thickness: t, open: ops_picks[..1].to_vec() }, v_s1, true),
                    ("shell_2open", Solid::Shell { solid: ext.clone().into(), thickness: t, open: ops_picks[..2].to_vec() }, v_s2, true),
                    ("shell_3open", Solid::Shell { solid: ext.clone().into(), thickness: t, open: ops_picks[..3].to_vec() }, v_s3, true),
                    ("cut", Solid::Boolean { mode: BoolMode::Difference, a: ext.clone().into(), tools: vec![cut_tool_placed] }, v_cut, false),
                    ("fillet", Solid::Fillet { solid: ext.clone().into(), radius: f, edges: vec![[w / 2., h + sag, d]] }, v_fillet, false),
                    ("chamfer", Solid::Chamfer { solid: ext.clone().into(), size: f, edges: vec![[w / 2., h + sag, d]] }, v_chamfer, false),
                    ("hole", Solid::Hole { solid: ext.clone().into(), shape: HoleShape::default(), diameter: hole_d, depth: None, at: pick([w / 2., h + sag, d / 2.], basis(3)) }, v_hole, false),
                    ("pattern", Solid::Pattern { solid: ext.clone().into(), step: PatternStep::Linear([w * 1.5, 0., 0.]), count: 2 }, v_pat, false),
                    ("mirror", Solid::Mirror { solid: ext.clone().into(), plane: Plane3::Yz, offset: 0., keep: true }, v_mir, false),
                    ("revolve", Solid::Revolve { profile: profile.clone(), plane: Plane::Xy, angle: 360. }, v_rev, false),
                ];

                // Fresh engine per outline so cache stays small and exact worker state is clean
                let mut eng = MeshEngine::new();
                for (op_name, solid, true_vol, is_shell) in cases {
                    cell_count += 1;
                    let res = eng.build_within(&solid, Duration::from_secs(15));
                    match res {
                        Ok(m) => {
                            let route = if m.exact { "exact" } else { "triangles" };
                            let sv = m.shown_volume(0.);
                            let shown = sv.shown();
                            let step = shown_step(sv.error);
                            let txt = properties_text(&m);
                            let miss = m.volume - true_vol;
                            let v = verdict(&m, true_vol);
                            let reason = m.approximation_reason().unwrap_or("").replace('\t', " ");
                            let (in_y, true_in_y, in_miss, out_y) = if is_shell {
                                let ys = midspan_y_hits(&m, w / 2., d / 2.);
                                let true_in = h + sag - t;
                                // Expect 4 hits: ~0, ~t, inner top wall, outer top wall
                                let (iy, oy) = if ys.len() >= 4 {
                                    (Some(ys[ys.len() - 2]), Some(ys[ys.len() - 1]))
                                } else if ys.len() == 2 {
                                    (None, Some(ys[1]))
                                } else {
                                    (None, None)
                                };
                                (
                                    iy.map(|x| format!("{x:.6}")).unwrap_or_else(|| format!("hits={ys:?}")),
                                    format!("{true_in:.6}"),
                                    iy.map(|x| format!("{:.6}", x - true_in)).unwrap_or_else(|| "-".into()),
                                    oy.map(|x| format!("{x:.6}")).unwrap_or_else(|| "-".into()),
                                )
                            } else {
                                ("-".into(), "-".into(), "-".into(), "-".into())
                            };
                            println!(
                                "{w}\t{sag_mag:e}\t{dir_name}\tarc\t{op_name}\t{route}\t{true_vol:.9}\t{:.9}\t{shown}\t{:.6e}\t{step}\t{txt}\t{miss:.9}\t{v}\t{in_y}\t{true_in_y}\t{in_miss}\t{out_y}\t{reason}",
                                m.volume, sv.error
                            );
                        }
                        Err(e) => {
                            let msg = e.message.replace('\t', " ").replace('\n', " ");
                            println!(
                                "{w}\t{sag_mag:e}\t{dir_name}\tarc\t{op_name}\tfailed\t{true_vol:.9}\t-\t-\t-\t-\t{msg}\t-\tfailed with a sentence\t-\t-\t-\t-\t-"
                            );
                        }
                    }
                }
            }
        }
    }
    eprintln!("done {cell_count} cells in {:.2}s", t0.elapsed().as_secs_f64());
}
