use makepad_csg_brep::kernel::{Kernel, KernelOptions};
use makepad_csg_brep::offset::offset_executive::p2::{shell_brep_simple, OffsetOptions, ShellOptions};
use makepad_csg_brep::topology::brep::p1;
use makepad_csg_cad::{Seg, Shape, Sketch, Tolerance};
use makepad_csg_brep_model::profile::Frame;
use solid_engine::*;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::time::{Duration, Instant};

fn pick(point: P3, normal: P3) -> FacePick { FacePick { point, normal } }
fn basis(i: usize) -> P3 { let mut p = [0.; 3]; p[i / 2] = if i % 2 == 1 { 1. } else { -1. }; p }
fn arc_params(w: f64, sag: f64) -> (f64, f64) {
    let s = sag.abs();
    let r = (w * w / 4. + s * s) / (2. * s);
    let th = 2. * (w / (2. * r)).asin();
    (r, th)
}
fn subdivided_arc_outline(w: f64, h: f64, sag: f64, n_seg: usize) -> Outline {
    let (r, th) = arc_params(w, sag);
    let sign = if sag > 0. { 1. } else { -1. };
    let mut segs = vec![Segment::Line { to: [w, 0.] }, Segment::Line { to: [w, h] }];
    for i in 1..=n_seg {
        let frac = i as f64 / n_seg as f64;
        let phi = (0.5 - frac) * th;
        let x = w / 2. + r * phi.sin();
        let drop = 2. * r * (phi / 2.).sin().powi(2);
        let y = h + sag - sign * drop;
        let to = if i == n_seg { [0., h] } else { [x, y] };
        segs.push(Segment::Line { to });
    }
    Outline::Path { start: [0., 0.], segments: segs }
}
fn verdict(m: &Mesh, true_vol: f64) -> &'static str {
    let sv = m.shown_volume(0.);
    let shown = sv.shown();
    let step = shown_step(sv.error);
    let has_vol = sv.error.is_finite() && shown.is_finite() && shown >= shown_step(0.) / 2.;
    if !has_vol { return "volume unavailable"; }
    let diff = (shown - true_vol).abs();
    if diff <= 0.5 * step + 1e-12 * step.max(1.) {
        "right to the written digit"
    } else if diff <= step + 1e-12 * step.max(1.) {
        "off within its written doubt"
    } else if m.exact {
        "off and written as exact"
    } else {
        "off outside its written doubt"
    }
}

fn main() {
    let t0 = Instant::now();
    let table_path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/stage1_class.tsv";
    let text = fs::read_to_string(table_path).unwrap();
    let rows: Vec<Vec<String>> = text.lines().skip(1).filter(|l| !l.is_empty())
        .map(|l| l.split('\t').map(str::to_owned).collect()).collect();

    // B1: check which shell_check-rejected cells rescue to exact accurate
    let mut k = Kernel::new(&KernelOptions::default());
    let frame = Frame { origin: [0., 0., 0.], u: [1., 0., 0.], v: [0., 1., 0.] };
    let mut b1_ok: HashMap<usize, (f64, bool)> = HashMap::new();
    for (idx, r) in rows.iter().enumerate() {
        let (w_s, s_s, dir, op, route, tv_s, reason) = (&r[0], &r[1], &r[2], &r[4], &r[5], &r[6], &r[18]);
        if !op.starts_with("shell_") || route != "triangles" || !reason.contains("could not verify a normal offset") {
            continue;
        }
        let w: f64 = w_s.parse().unwrap();
        let sag_mag: f64 = s_s.parse().unwrap();
        let sag = if dir == "out" { sag_mag } else { -sag_mag };
        let (h, d, t) = match w as u32 {
            5 => (5., 5., 0.5),
            20 => (10., 10., 1.0),
            40 => (20., 10., 2.0),
            200 => (100., 50., 5.0),
            _ => unreachable!(),
        };
        let sk = Sketch::new(vec![Shape::Path {
            start: [0., 0.],
            segs: vec![
                Seg::Line([w, 0.]),
                Seg::Line([w, h]),
                Seg::ArcThrough { through: [w / 2., h + sag], to: [0., h] },
            ],
        }]);
        let Ok(mut b) = makepad_csg_brep_model::ops::extrude(&mut k, &sk, &frame, [0., 0., 1.], d) else { continue };
        let fids = p1::faces(&b, None).unwrap();
        let mut open = Vec::new();
        for &fid in &fids {
            let p = makepad_csg_brep::query::api_queries::face_internal_point(&k, &mut b, fid).unwrap();
            if (p.z - d).abs() < 1e-5 { open.push(fid); }
            if (op == "shell_2open" || op == "shell_3open") && p.z.abs() < 1e-5 { open.push(fid); }
            if op == "shell_3open" && (p.x - w).abs() < 1e-5 { open.push(fid); }
        }
        let opts = ShellOptions {
            offset: OffsetOptions { distance: -t, extend_convex_edges: false, merge_results: true },
            ..ShellOptions::default()
        };
        if let Ok(mut sb) = shell_brep_simple(&mut k, &b, opts, &open) {
            if let Ok((vol, _)) = makepad_csg_brep_model::query::volume_area(&k, &mut sb, 1e-9) {
                let tv: f64 = tv_s.parse().unwrap();
                let right = (vol - tv).abs() < 0.0005;
                b1_ok.insert(idx, (vol, right));
            }
        }
    }

    // A: 4-chord triangle-route subdivision on all triangle cells with segs<=1,
    // respecting known_planar(solid)==false on multi-opening shells when subdivided input has any curved face!
    let tol = Tolerance { min_segments: 72, ..Default::default() };
    let mut out = fs::File::create("/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/options_raw.tsv").unwrap();
    writeln!(out, "idx\tchord\tsag\tdir\top\told_route\told_verdict\tb1_rescued\ta_verdict\ta_changed_digits\ta_subdiv_curved").unwrap();
    for (idx, r) in rows.iter().enumerate() {
        let (w_s, s_s, dir, op, route, tv_s, old_shown, old_v) = (&r[0], &r[1], &r[2], &r[4], &r[5], &r[6], &r[8], &r[13]);
        let w: f64 = w_s.parse().unwrap();
        let sag_mag: f64 = s_s.parse().unwrap();
        let (rad, th) = arc_params(w, sag_mag);
        let b1 = b1_ok.get(&idx).map(|&(_, right)| if right { "right" } else { "within" }).unwrap_or("-");
        let mut a_v = old_v.as_str();
        let mut a_changed = false;
        let mut a_curved = false;
        if route == "triangles" && tol.segments(rad, th) <= 1 {
            let sag = if dir == "out" { sag_mag } else { -sag_mag };
            let (h, d, t, f, cut_w, cut_h, hole_d) = match w as u32 {
                5 => (5., 5., 0.5, 0.25, 1., 1., 1.0),
                20 => (10., 10., 1.0, 0.5, 4., 4., 2.0),
                40 => (20., 10., 2.0, 1.0, 8., 8., 4.0),
                200 => (100., 50., 5.0, 2.5, 40., 40., 10.0),
                _ => unreachable!(),
            };
            let outline = subdivided_arc_outline(w, h, sag, 4);
            let profile = Profile { outlines: vec![outline] };
            let ext = Solid::Extrude { profile: profile.clone(), plane: Plane::Xy, height: d, both: false };
            let mut eng = MeshEngine::mesh_only();
            let ext_mesh = eng.build_within(&ext, Duration::from_secs(15)).unwrap();
            a_curved = !ext_mesh.face_info.iter().all(|fi| fi.normal.is_some());
            // For real Segment::Arc (known_planar==false), shell with >=2 openings refuses if input has curved face!
            if (op == "shell_2open" || op == "shell_3open") && a_curved {
                a_v = "failed with a sentence";
                a_changed = true;
            } else {
                let ops_picks = [
                    pick([w / 4., h / 4., d], basis(5)),
                    pick([w / 4., h / 4., 0.], basis(4)),
                    pick([w, h / 4., d / 2.], basis(1)),
                ];
                let cut_tool = Solid::Placed {
                    solid: Solid::Extrude {
                        profile: Profile { outlines: vec![Outline::Rect { center: [w / 2., h / 2.], size: [cut_w, cut_h] }] },
                        plane: Plane::Xy, height: d + 4., both: false,
                    }.into(),
                    position: [0., 0., -2.], rotation: [0.; 3],
                };
                let solid = match op.as_str() {
                    "extrude" => ext,
                    "shell_1open" => Solid::Shell { solid: ext.into(), thickness: t, open: ops_picks[..1].to_vec() },
                    "shell_2open" => Solid::Shell { solid: ext.into(), thickness: t, open: ops_picks[..2].to_vec() },
                    "shell_3open" => Solid::Shell { solid: ext.into(), thickness: t, open: ops_picks[..3].to_vec() },
                    "cut" => Solid::Boolean { mode: BoolMode::Difference, a: ext.into(), tools: vec![cut_tool] },
                    "fillet" => Solid::Fillet { solid: ext.into(), radius: f, edges: vec![[w / 2., h + sag, d]] },
                    "chamfer" => Solid::Chamfer { solid: ext.into(), size: f, edges: vec![[w / 2., h + sag, d]] },
                    "hole" => Solid::Hole { solid: ext.into(), shape: HoleShape::default(), diameter: hole_d, depth: None, at: pick([w / 2., h + sag, d / 2.], basis(3)) },
                    "pattern" => Solid::Pattern { solid: ext.into(), step: PatternStep::Linear([w * 1.5, 0., 0.]), count: 2 },
                    "mirror" => Solid::Mirror { solid: ext.into(), plane: Plane3::Yz, offset: 0., keep: true },
                    "revolve" => Solid::Revolve { profile, plane: Plane::Xy, angle: 360. },
                    _ => unreachable!(),
                };
                let tv: f64 = tv_s.parse().unwrap();
                match eng.build_within(&solid, Duration::from_secs(15)) {
                    Ok(m) => {
                        a_v = verdict(&m, tv);
                        let new_shown = m.shown_volume(0.).shown();
                        let old_sh: f64 = old_shown.parse().unwrap_or(f64::NAN);
                        let new_step = shown_step(m.shown_volume(0.).error);
                        let old_step: f64 = r[10].parse().unwrap_or(f64::NAN);
                        a_changed = (new_shown - old_sh).abs() > 1e-9 || (new_step - old_step).abs() > 1e-9;
                    }
                    Err(_) => {
                        a_v = "failed with a sentence";
                        a_changed = true;
                    }
                }
            }
        }
        writeln!(out, "{idx}\t{w_s}\t{s_s}\t{dir}\t{op}\t{route}\t{old_v}\t{b1}\t{a_v}\t{a_changed}\t{a_curved}").unwrap();
    }
    eprintln!("Wrote options_raw.tsv ({} rows) in {:.2}s", rows.len(), t0.elapsed().as_secs_f64());
}
