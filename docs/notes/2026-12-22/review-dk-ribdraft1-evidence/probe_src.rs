use solid_engine::{
    shown_step, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment,
};
use solid_model::{CombineMode, Document, ItemId, Kind, Shape, ShapeKind};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn rect_sketch(d: &mut Document, z: f64, center: [f64; 2], size: [f64; 2]) -> ItemId {
    let sk = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.sketch_centre_rectangle(sk, center, size, None, false, &[]).unwrap();
    sk
}

fn poly_sketch(d: &mut Document, plane: Plane, pos: [f64; 3], pts: &[[f64; 2]]) -> ItemId {
    let sk = d.add_sketch_placed(plane, pos, [0.; 3]).unwrap();
    d.sketch_add(
        sk,
        Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    sk
}

fn add_box(d: &mut Document, size: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(
        b,
        Shape::Box {
            width: size[0],
            height: size[1],
            depth: size[2],
        },
    );
    d.set_position(b, [0.; 3]);
    b
}

fn add_draft_rect(d: &mut Document, size: [f64; 2], h: f64, k: f64) -> ItemId {
    let sk = rect_sketch(d, 0., [0., 0.], size);
    let b = d.extrude(sk, h).unwrap();
    if k != 0. {
        d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
    }
    b
}

fn add_rib_xz(d: &mut Document, base: ItemId, z: f64, x0: f64, x1: f64, h: f64, thick: f64) -> ItemId {
    let sk = d.add_sketch(Plane::Xz);
    let p = |u, hh: f64| [u, -hh];
    d.sketch_add_path(
        sk,
        p(x0, z),
        &[p(x0, z + h), p(x1, z + h), p(x1, z)].map(|to| Segment::Line { to }),
        &[],
    )
    .unwrap();
    d.commit_built_section(
        d.revision(),
        &Kind::Rib {
            source: base,
            sketch: sk,
            thickness: thick,
            flipped: false,
        },
    )
    .unwrap()
}

fn add_boss_or_pocket(
    d: &mut Document,
    base: ItemId,
    z: f64,
    center: [f64; 2],
    size: [f64; 2],
    height: f64,
    cut: bool,
) -> ItemId {
    let sk = rect_sketch(d, z, center, size);
    let tool = d.extrude(sk, if cut { -height } else { height }).unwrap();
    d.combine(if cut { CombineMode::Cut } else { CombineMode::Union }, &[base, tool]).unwrap()
}

// Inspect if a vertex near the shoulder z_inner = 40 - t flares past expected step half-widths
fn check_rib_flare(mesh: &Mesh, z_lo: f64, z_hi: f64, rx: f64, ry: f64) -> (f64, f64) {
    let mut max_dx = 0.0_f64;
    let mut max_dy = 0.0_f64;
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            if p[2] > z_lo - 0.05 && p[2] < z_hi + 0.05 {
                let ax = p[0].abs();
                let ay = p[1].abs();
                if ax < rx + 1.0 && ay < ry + 1.0 && ax > rx - 0.5 && ay > ry - 0.5 {
                    if ax > rx {
                        max_dx = max_dx.max(ax - rx);
                    }
                    if ay > ry {
                        max_dy = max_dy.max(ay - ry);
                    }
                }
            }
        }
    }
    (max_dx, max_dy)
}

fn run_case(
    group: &str,
    name: &str,
    doc: &Document,
    root: ItemId,
    expected: Option<(f64, f64)>,
    save_dir: Option<&Path>,
    flare_box: Option<(f64, f64, f64, f64)>,
) {
    let recipe = match doc.tagged_solid_of(root) {
        Some(r) => r,
        None => {
            println!("{group}\t{name}\tNO_RECIPE\t-\t-\t-\t-\t-\t-\t-\t-");
            return;
        }
    };
    let routes: Vec<(&str, MeshEngine)> = if std::env::var_os("PROBE_MESH_ONLY").is_some() {
        vec![("mesh", MeshEngine::mesh_only())]
    } else {
        vec![
            ("new", MeshEngine::new()),
            ("cmd", MeshEngine::for_command()),
            ("mesh", MeshEngine::mesh_only()),
        ]
    };
    let mut saved = false;
    for (rname, mut eng) in routes {
        match eng.build_within(&recipe, Duration::from_secs(120)) {
            Ok(mesh) => {
                let v = mesh.shown_volume(0.);
                let a = mesh.shown_area(0.);
                let v_step = shown_step(v.error);
                let a_step = shown_step(a.error);
                let v_written = format!("{:.3}", v.shown());
                let a_written = format!("{:.3}", a.shown());
                let kind = if mesh.exact { "exact" } else { "tri" };
                let (dv_str, da_str, status) = if let Some((ev, ea)) = expected {
                    let dv = v.value - ev;
                    let da = a.value - ea;
                    let vw: f64 = v_written.parse().unwrap_or(f64::NAN);
                    let aw: f64 = a_written.parse().unwrap_or(f64::NAN);
                    let ok = (vw - ev).abs() <= v_step + 1e-9
                        && (aw - ea).abs() <= a_step + 1e-9
                        && (v.value / ev - 1.).abs() <= 1e-6
                        && (a.value / ea - 1.).abs() <= 1e-6;
                    (
                        format!("{dv:+.9}"),
                        format!("{da:+.9}"),
                        if ok { "OK" } else { "WRONG" },
                    )
                } else {
                    ("-".into(), "-".into(), "BUILT")
                };
                let flare = if let Some((zlo, zhi, rx, ry)) = flare_box {
                    let (dx, dy) = check_rib_flare(&mesh, zlo, zhi, rx, ry);
                    format!("flare=({dx:.6},{dy:.6})")
                } else {
                    String::new()
                };
                println!(
                    "{group}\t{name}\t{rname}\t{status}\t{kind}\t{:.12}\t{:.12}\t{v_written}(±{v_step})\t{a_written}(±{a_step})\t{dv_str}\t{da_str}\t{flare}",
                    v.value, a.value
                );
                let _ = std::io::stdout().flush();
                if status == "WRONG" && !saved {
                    if let Some(dir) = save_dir {
                        let fname = format!("{group}_{name}.solid.unchecked")
                            .replace([' ', '/', ':', '='], "_");
                        let _ = fs::write(dir.join(fname), doc.to_json());
                        saved = true;
                    }
                }
            }
            Err(e) => {
                println!(
                    "{group}\t{name}\t{rname}\tREFUSED\t-\t-\t-\t-\t-\t-\t-\t{}",
                    e.message.replace('\n', " ")
                );
                let _ = std::io::stdout().flush();
                if !saved {
                    if let Some(dir) = save_dir {
                        let fname = format!("{group}_{name}_refused.solid.unchecked")
                            .replace([' ', '/', ':', '='], "_");
                        let _ = fs::write(dir.join(fname), doc.to_json());
                        saved = true;
                    }
                }
            }
        }
    }
}

fn frustum_va(w0: f64, d0: f64, kx: f64, ky: f64, h: f64, u: f64, bevel: f64) -> (f64, f64, f64, f64) {
    let sx = kx.hypot(1.);
    let sy = ky.hypot(1.);
    let c = (bevel - (2. - 2_f64.sqrt()) * u).max(0.);
    let w_bot = w0 - 2. * sx * u;
    let d_bot = d0 - 2. * sy * u;
    let w_top = w_bot - 2. * kx * h;
    let d_top = d_bot - 2. * ky * h;
    let vol = w_bot * d_bot * h - (w_bot * ky + d_bot * kx) * h * h
        + (4. / 3.) * kx * ky * h * h * h
        - (c * c / 2.) * h;
    let bot = w_bot * d_bot - c * c / 2.;
    let top = w_top * d_top - c * c / 2.;
    let lat = (d_bot + d_top) * h * sx + (w_bot + w_top) * h * sy - (2. - 2_f64.sqrt()) * c * h;
    (vol, bot, top, lat)
}

fn hand_draft_rib_vanish(k: f64, t: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k + Rib 20x12x12 on top, bottom open.
    let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
    let v_out = v0 + 20. * 12. * 12.;
    let a_out = b0 + t0 + l0 + 2. * (20. + 12.) * 12.;
    let (v1, b1, t1, l1) = frustum_va(80., 60., k, k, 40. - t, t, 0.);
    let (v_rib, a_rib) = if t < 6. {
        let (rw, rd) = (20. - 2. * t, 12. - 2. * t);
        (rw * rd * 12., 2. * (rw + rd) * 12.)
    } else {
        (0., 0.)
    };
    let v_in = v1 + v_rib;
    let a_in = b1 + t1 + l1 + a_rib;
    (v_out - v_in, a_out + a_in - 2. * b1)
}

fn hand_two_steps(k: f64, s2w: f64, s2d: f64, s2h: f64, t: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k + Rib 20x12x12 + Boss2 s2w x s2d x s2h, bottom open.
    let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
    let v_out = v0 + 20. * 12. * 12. + s2w * s2d * s2h;
    let a_out = b0 + t0 + l0 + 2. * (20. + 12.) * 12. + 2. * (s2w + s2d) * s2h;
    let (v1, b1, t1, l1) = frustum_va(80., 60., k, k, 40. - t, t, 0.);
    let (vr, ar) = if t < 6. {
        ((20. - 2. * t) * (12. - 2. * t) * 12., 2. * (32. - 4. * t) * 12.)
    } else {
        (0., 0.)
    };
    let (vb, ab) = if 2. * t < s2w.min(s2d) {
        (
            (s2w - 2. * t) * (s2d - 2. * t) * s2h,
            2. * (s2w + s2d - 4. * t) * s2h,
        )
    } else {
        (0., 0.)
    };
    (v_out - (v1 + vr + vb), a_out + (b1 + t1 + l1 + ar + ab) - 2. * b1)
}

fn hand_two_pockets_neck(k: f64, t: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k
    // Pocket 1: x in [-28,-16] (12), y in [-14,-2] (12), depth 12
    // Pocket 2: x in [-28,-16] (12), y in [2,14] (12), depth 12 (4 mm neck y in [-2,2])
    // Boss: x in [4,24] (20), y in [-6,6] (12), h=12
    let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
    let v_out = v0 - 2. * (12. * 12. * 12.) + 20. * 12. * 12.;
    let a_out = b0 + t0 + l0 + 2. * (2. * (12. + 12.) * 12.) + 2. * (20. + 12.) * 12.;
    let (v1, b1, t1, l1) = frustum_va(80., 60., k, k, 40. - t, t, 0.);
    let (vp, ap) = if t < 2. {
        let pw = 12. + 2. * t;
        (2. * (pw * pw * 12.), 2. * (4. * pw * 12.))
    } else {
        // Pockets merge into one 12+2t by 28+2t by 12 blockout!
        let pw = 12. + 2. * t;
        let pd = 28. + 2. * t;
        (pw * pd * 12., 2. * (pw + pd) * 12.)
    };
    let (vb, ab) = ((20. - 2. * t) * (12. - 2. * t) * 12., 2. * (32. - 4. * t) * 12.);
    (v_out - (v1 - vp + vb), a_out + (b1 + t1 + l1 + ap + ab) - 2. * b1)
}

fn hand_bevel_step(bevel: f64, step_w: f64, step_d: f64, is_pocket: bool, t: f64) -> (f64, f64) {
    let (v0, b0, t0, l0) = frustum_va(80., 60., 0., 0., 40., 0., bevel);
    let sign = if is_pocket { -1. } else { 1. };
    let v_out = v0 + sign * step_w * step_d * 12.;
    let a_out = b0 + t0 + l0 + 2. * (step_w + step_d) * 12.;
    let (v1, b1, t1, l1) = frustum_va(80., 60., 0., 0., 40. - t, t, bevel);
    let (sw, sd) = (step_w - sign * 2. * t, step_d - sign * 2. * t);
    let v_in = v1 + sign * sw * sd * 12.;
    let a_in = b1 + t1 + l1 + 2. * (sw + sd) * 12.;
    (v_out - v_in, a_out + a_in - 2. * b1)
}

fn hand_boss_bevel(bevel: f64, t: f64) -> (f64, f64) {
    // 80x60x40 box + 24x16x12 boss with 1 vertical edge chamfered by bevel, bottom open
    let skin = |u: f64| {
        let (v0, b0, t0, l0) = frustum_va(80., 60., 0., 0., 40. - u, u, 0.);
        let c = (bevel - (2. - 2_f64.sqrt()) * u).max(0.);
        let (w, d, h) = (24. - 2. * u, 16. - 2. * u, 12.);
        let vb = (w * d - c * c / 2.) * h;
        let ab = (2. * (w + d) - (2. - 2_f64.sqrt()) * c) * h;
        (v0 + vb, b0 + t0 + l0 + ab, b0)
    };
    let (v0, a0, _) = skin(0.);
    let (v1, a1, b1) = skin(t);
    (v0 - v1, a0 + a1 - 2. * b1)
}

fn hand_nested_skin(k: f64, has_rib: bool, t1: f64, t2: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k (+ optional Rib 20x12x12), Shell 1 (t1, open bottom), Shell 2 (t2, open bottom rim).
    // Valid when 2*t2 < t1 and (if has_rib, t1 < 6).
    let skin = |u: f64| {
        let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40. - u, u, 0.);
        let (vr, ar) = if has_rib {
            ((20. - 2. * u) * (12. - 2. * u) * 12., 2. * (32. - 4. * u) * 12.)
        } else {
            (0., 0.)
        };
        (v0 + vr, b0 + t0 + l0 + ar, b0)
    };
    let (v0, a0, b0) = skin(0.);
    let (v1, a1, b1) = skin(t1);
    let (v_sh1, a_sh1) = (v0 - v1, a0 + a1 - 2. * b1);
    // Shell 2 cavity sits between u = t2 and u = t1 - t2, open at z = 0!
    // Wait: at z = 0, the cavity mouth is b(t2) - b(t1 - t2)!
    let (va, aa, ba) = skin(t2);
    let (vb, ab, bb) = skin(t1 - t2);
    let v_cav2 = va - vb;
    let a_cav2 = aa + ab - 2. * bb; // closed bottom rim of cav2 has area ba - bb, wait:
    // Surface area of shell2 cavity: outer skin of cav2 (u=t2, closed except bottom ba) + inner skin of cav2 (u=t1-t2, closed except bottom bb) + bottom annulus (ba - bb)
    // Wait: aa includes ba, ab includes bb. So without bottom, outer skin is (aa - ba) and inner skin is (ab - bb).
    // Plus bottom annulus (ba - bb) is OPENED (removed from Shell 1's bottom rim AND from cav2!).
    // Wait: Shell 1's bottom rim has area (b0 - b1), which is ALREADY counted in a_sh1 = (a0 - b0) + (a1 - b1) + (b0 - b1) = a0 + a1 - 2*b1.
    // Removing the annulus (ba - bb) from Shell 1's bottom rim and adding the interior walls of cav2:
    // Interior walls of cav2 = (aa - ba) + (ab - bb).
    // Final area = a_sh1 - (ba - bb) + (aa - ba) + (ab - bb) = a_sh1 + aa + ab - 2*ba.
    let _ = (b0, a_cav2);
    (v_sh1 - v_cav2, a_sh1 + aa + ab - 2. * ba)
}

#[allow(dead_code)]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let save_dir = args.get(1).map(Path::new);
    let only = args.get(2).map(String::as_str);
    run_probe(save_dir, only);
}

pub fn run_probe(save_dir: Option<&Path>, only: Option<&str>) {
    let want = |g: &str| match only {
        None => true,
        Some("no_g7") => g != "g7",
        Some(f) => f == g,
    };

    println!("group\tname\troute\tstatus\tkind\traw_v\traw_a\twritten_v\twritten_a\tdv\tda\tnote");

    // === GROUP 3: WHERE OLD EROSION STILL RUNS ===
    if want("g3") {
        // 3a: Vanishing Rib cavity (t >= half Rib thickness = 6)
        for (tag, k) in [("inward", 0.03), ("outward", -0.03)] {
            for t in [5.5, 6.0, 6.5, 7.0, 8.0] {
                let mut d = Document::new();
                let b = add_draft_rect(&mut d, [80., 60.], 40., k);
                let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
                let sh = d.shell_faces(r, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                let exp = hand_draft_rib_vanish(k, t);
                let flare = if t < 6. { Some((40. - t, 40., 10. - t, 6. - t)) } else { None };
                run_case("3a_vanish", &format!("{tag}_t{t}"), &d, sh, Some(exp), save_dir, flare);
            }
        }

        // 3b-1: Second narrow step (4x8x8) elsewhere on same drafted block + main Rib (20x12x12)
        for t in [0.5, 1.0, 2.0, 2.5, 3.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let b2 = add_boss_or_pocket(&mut d, r, 40., [-28., -18.], [4., 8.], 8., false);
            let sh = d.shell_faces(b2, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let exp = hand_two_steps(0.03, 4., 8., 8., t);
            run_case("3b1_narrow2", &format!("t{t}"), &d, sh, Some(exp), save_dir, Some((40. - t, 40., 10. - t, 6. - t)));
        }

        // 3b-2: Two NORMAL wide steps (neither vanishes!) whose extended face planes cross!
        // Step 1: Rib x in [-10,10], y in [-6,6]. Step 2: Boss x in [8,20], y in [-24,-12] (12x12x12).
        for t in [0.5, 1.0, 1.5, 2.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let b2 = add_boss_or_pocket(&mut d, r, 40., [14., -18.], [12., 12.], 12., false);
            let sh = d.shell_faces(b2, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let exp = hand_two_steps(0.03, 12., 12., 12., t);
            run_case("3b2_plane_cross", &format!("t{t}"), &d, sh, Some(exp), save_dir, Some((40. - t, 40., 10. - t, 6. - t)));
        }

        // 3c: Two pockets leaving a 4 mm neck that closes at t >= 2, plus a 20x12x12 boss on the right
        for t in [1.0, 2.0, 2.5, 3.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let p1 = add_boss_or_pocket(&mut d, b, 40., [-22., -8.], [12., 12.], 12., true);
            let p2 = add_boss_or_pocket(&mut d, p1, 40., [-22., 8.], [12., 12.], 12., true);
            let b2 = add_boss_or_pocket(&mut d, p2, 40., [14., 0.], [20., 12.], 12., false);
            let sh = d.shell_faces(b2, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let exp = hand_two_pockets_neck(0.03, t);
            run_case("3c_neck", &format!("t{t}"), &d, sh, Some(exp), save_dir, None);
        }

        // 3d-1: Bevel just disappearing (1 mm chamfer on 80x60x40 box + RibXZ or Pocket)
        let t_star = 1.0_f64 / (2.0 - 2.0_f64.sqrt());
        for (label, dt) in [
            ("m1e-3", -1e-3),
            ("m1e-6", -1e-6),
            ("m1e-7", -1e-7),
            ("m1e-8", -1e-8),
            ("m1e-9", -1e-9),
            ("exact", 0.0),
            ("p1e-9", 1e-9),
            ("p1e-6", 1e-6),
        ] {
            let t = t_star + dt;
            for (kind, is_pocket) in [("rib", false), ("pocket", true)] {
                let mut d = Document::new();
                let b = add_box(&mut d, [80., 60., 40.]);
                let ch = d.chamfer(b, 1.0, vec![[40., 30., 0.]]).unwrap();
                let body = if is_pocket {
                    add_boss_or_pocket(&mut d, ch, 20., [0., 0.], [24., 16.], 12., true)
                } else {
                    add_rib_xz(&mut d, ch, 20., -10., 10., 12., 12.)
                };
                let sh = d.shell_faces(body, t, vec![FacePick { point: [0., 0., -20.], normal: [0., 0., -1.] }]).unwrap();
                let (sw, sd) = if is_pocket { (24., 16.) } else { (20., 12.) };
                let exp = hand_bevel_step(1.0, sw, sd, is_pocket, t);
                run_case("3d1_bevel_thresh", &format!("{kind}_{label}"), &d, sh, Some(exp), save_dir, None);
            }
        }

        // 3d-2: Non-supporting 1 mm chamfer on a Boss edge on a box
        for t in [0.5, 1.0, 1.7071067811865475, 2.0, 3.0] {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 40.]);
            let boss = add_boss_or_pocket(&mut d, b, 20., [0., 0.], [24., 16.], 12., false);
            let ch = d.chamfer(boss, 1.0, vec![[12., 8., 26.]]).unwrap();
            let sh = d.shell_faces(ch, t, vec![FacePick { point: [0., 0., -20.], normal: [0., 0., -1.] }]).unwrap();
            let exp = hand_boss_bevel(1.0, t);
            run_case("3d2_boss_bevel", &format!("t{t}"), &d, sh, Some(exp), save_dir, None);
        }
    }

    // === GROUP 4: A SECOND SHELL (NESTED SHELL) ===
    if want("g4") || want("g4a") {
        // 4a: Shelled body of this class (Inward Draft + RibXZ + Shell1(t1=5), then Shell2)
        for (t1, t2, open_top) in [
            (5.0, 0.5, false),
            (5.0, 1.0, false),
            (5.0, 2.0, false),
            (5.0, 2.5, false), // fills 5 mm wall
            (5.0, 3.0, false), // exceeds half wall
            (5.0, 1.0, true),  // open Rib top instead of bottom rim
        ] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let s1 = d.shell_faces(r, t1, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let pick2 = if open_top {
                FacePick { point: [0., 0., 52.], normal: [0., 0., 1.] }
            } else {
                FacePick { point: [37.5, 0., 0.], normal: [0., 0., -1.] }
            };
            let s2 = d.shell_faces(s1, t2, vec![pick2]).unwrap();
            let exp = if !open_top && 2. * t2 < t1 {
                Some(hand_nested_skin(0.03, true, t1, t2))
            } else {
                None
            };
            run_case(
                "4a_nested_draft_rib",
                &format!("t1={t1}_t2={t2}_top={open_top}"),
                &d,
                s2,
                exp,
                save_dir,
                None,
            );
        }
    }
    if want("g4") || want("g4b") {
        // 4b: Shelled body with NO leaning face (Box + Shell1, Box + Rib + Shell1, L + Shell1)
        for (t1, t2) in [(6.0, 0.5), (6.0, 1.0), (6.0, 2.0), (6.0, 3.0)] {
            // Box + Shell1 -> Shell2
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.0);
            let s1 = d.shell_faces(b, t1, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let s2 = d.shell_faces(s1, t2, vec![FacePick { point: [37., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let exp = if 2. * t2 < t1 { Some(hand_nested_skin(0.0, false, t1, t2)) } else { None };
            run_case("4b_nested_box", &format!("t1={t1}_t2={t2}"), &d, s2, exp, save_dir, None);

            // Box + Rib + Shell1 -> Shell2
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.0);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let s1 = d.shell_faces(r, t1, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let s2 = d.shell_faces(s1, t2, vec![FacePick { point: [37., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let exp = if 2. * t2 < t1 && t1 < 6. { Some(hand_nested_skin(0.0, true, t1, t2)) } else { None };
            run_case("4b_nested_box_rib", &format!("t1={t1}_t2={t2}"), &d, s2, exp, save_dir, None);
        }
        // Box + Rib + Shell1(t1=5) -> Shell2(t2=1) where Rib is still hollow in Shell1!
        {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.0);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let s1 = d.shell_faces(r, 5.0, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let s2 = d.shell_faces(s1, 1.0, vec![FacePick { point: [37.5, 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let exp = hand_nested_skin(0.0, true, 5.0, 1.0);
            run_case("4b_nested_box_rib", "t1=5_t2=1", &d, s2, Some(exp), save_dir, None);
        }
        // Non-rectilinear, NO leaning face: Hexagon (R=40, h=40) + Boss (20x12x12) + Shell1(t1=5) -> Shell2(t2=1)
        // Forces wall_layers(nested=true) on a shelled body with NO leaning face!
        {
            let hex_pts: Vec<[f64; 2]> = (0..6)
                .map(|i| {
                    let a = (i as f64) * std::f64::consts::PI / 3.0;
                    [40. * a.cos(), 40. * a.sin()]
                })
                .collect();
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &hex_pts);
            let ex = d.extrude(sk, 40.).unwrap();
            let boss = add_boss_or_pocket(&mut d, ex, 40., [0., 0.], [20., 12.], 12., false);
            let s1 = d.shell_faces(boss, 5.0, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let s2 = d.shell_faces(s1, 1.0, vec![FacePick { point: [32., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            // Hand: hex apothem a0 = 20*sqrt(3), Area(a) = 2*sqrt(3)*a^2, Perim(a) = 4*sqrt(3)*a
            let root3 = 3.0_f64.sqrt();
            let a0 = 20. * root3;
            let skin = |u: f64| {
                let a = a0 - u;
                let h = 40. - u;
                let base = 2. * root3 * a * a;
                let lat = 4. * root3 * a * h;
                let vr = (20. - 2. * u) * (12. - 2. * u) * 12.;
                let ar = 2. * (32. - 4. * u) * 12.;
                (base * h + vr, 2. * base + lat + ar, base)
            };
            let (v0, a0s, _) = skin(0.);
            let (v1, a1s, b1) = skin(5.);
            let (va, aas, ba) = skin(1.);
            let (vb, abs, _) = skin(4.);
            let exp = ((v0 - v1) - (va - vb), (a0s + a1s - 2. * b1) + aas + abs - 2. * ba);
            run_case("4b_nested_hex_boss", "t1=5_t2=1", &d, s2, Some(exp), save_dir, None);
        }
    }

    // === GROUP 5: TWENTY ORDINARY SHELLS ON FLAT-FACED PARTS ===
    if want("g5") {
        let hex_pts = |r: f64| -> Vec<[f64; 2]> {
            (0..6)
                .map(|i| {
                    let a = (i as f64) * std::f64::consts::PI / 3.0;
                    [r * a.cos(), r * a.sin()]
                })
                .collect()
        };
        let l_pts = [[-30., -25.], [30., -25.], [30., -5.], [-10., -5.], [-10., 25.], [-30., 25.]];
        let t_pts = [[-35., 9.], [35., 9.], [35., 25.], [-35., 25.]]; // wait: true T polygon:
        let _ = t_pts;
        let t_poly = [
            [-9., -25.], [9., -25.], [9., 9.], [35., 9.],
            [35., 25.], [-35., 25.], [-35., 9.], [-9., 9.],
        ];

        // 1..3: Boxes
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [50., 40., 30.]);
            let s = d.shell_faces(b, 1.5, vec![FacePick { point: [0., 0., -15.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "01_box_1open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [120., 80., 25.]);
            let s = d.shell_faces(b, 2.0, vec![
                FacePick { point: [0., 0., -12.5], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 12.5], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "02_box_2open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [40., 40., 40.]);
            let s = d.shell_faces(b, 3.0, vec![
                FacePick { point: [20., 0., 0.], normal: [1., 0., 0.] },
                FacePick { point: [0., 20., 0.], normal: [0., 1., 0.] },
                FacePick { point: [0., 0., 20.], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "03_box_3open", &d, s, None, None, None);
        }
        // 4..6: Boxes with Chamfer
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [70., 50., 35.]);
            let c = d.chamfer(b, 4.0, vec![[35., 25., 0.]]).unwrap();
            let s = d.shell_faces(c, 1.5, vec![FacePick { point: [0., -25., 0.], normal: [0., -1., 0.] }]).unwrap();
            run_case("g5", "04_box_1cham", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [70., 50., 35.]);
            let c = d.chamfer(b, 3.0, vec![[35., 25., 0.], [-35., 25., 0.]]).unwrap();
            let s = d.shell_faces(c, 2.0, vec![
                FacePick { point: [0., 0., -17.5], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 17.5], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "05_box_2cham", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [70., 50., 35.]);
            let c = d.chamfer(b, 2.0, vec![[35., 25., 0.], [0., 25., -17.5], [-35., 25., 0.], [0., 25., 17.5]]).unwrap();
            let s = d.shell_faces(c, 1.5, vec![FacePick { point: [0., -25., 0.], normal: [0., -1., 0.] }]).unwrap();
            run_case("g5", "06_box_4cham", &d, s, None, None, None);
        }
        // 7..9: L-section
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &l_pts);
            let e = d.extrude(sk, 30.).unwrap();
            let s = d.shell_faces(e, 2.0, vec![FacePick { point: [-20., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "07_L_1open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &l_pts);
            let e = d.extrude(sk, 30.).unwrap();
            let s = d.shell_faces(e, 3.0, vec![
                FacePick { point: [-20., 0., 0.], normal: [0., 0., -1.] },
                FacePick { point: [-20., 0., 30.], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "08_L_2open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &l_pts);
            let e = d.extrude(sk, 30.).unwrap();
            let c = d.chamfer(e, 2.0, vec![[-30., -25., 15.]]).unwrap();
            let s = d.shell_faces(c, 1.5, vec![FacePick { point: [-20., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "09_L_cham", &d, s, None, None, None);
        }
        // 10..12: T-section
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &t_poly);
            let e = d.extrude(sk, 28.).unwrap();
            let s = d.shell_faces(e, 2.0, vec![FacePick { point: [0., 15., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "10_T_1open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &t_poly);
            let e = d.extrude(sk, 28.).unwrap();
            let s = d.shell_faces(e, 2.5, vec![
                FacePick { point: [0., 15., 0.], normal: [0., 0., -1.] },
                FacePick { point: [0., 15., 28.], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "11_T_2open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &t_poly);
            let e = d.extrude(sk, 28.).unwrap();
            let c = d.chamfer(e, 2.0, vec![[35., 25., 14.]]).unwrap();
            let s = d.shell_faces(c, 1.5, vec![FacePick { point: [0., 15., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "12_T_cham", &d, s, None, None, None);
        }
        // 13..15: Hexagon
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &hex_pts(35.));
            let e = d.extrude(sk, 30.).unwrap();
            let s = d.shell_faces(e, 2.0, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "13_hex_1open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &hex_pts(35.));
            let e = d.extrude(sk, 30.).unwrap();
            let s = d.shell_faces(e, 3.0, vec![
                FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 30.], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "14_hex_2open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &hex_pts(35.));
            let e = d.extrude(sk, 30.).unwrap();
            let c = d.chamfer(e, 3.0, vec![[35., 0., 15.]]).unwrap();
            let s = d.shell_faces(c, 1.5, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "15_hex_cham", &d, s, None, None, None);
        }
        // 16..20: Block with pocket / boss, with and without chamfer
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 36.]);
            let p = add_boss_or_pocket(&mut d, b, 18., [0., 0.], [30., 20.], 12., true);
            let s = d.shell_faces(p, 2.0, vec![FacePick { point: [0., 0., -18.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "16_box_pocket", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 36.]);
            let p = add_boss_or_pocket(&mut d, b, 18., [10., 5.], [20., 16.], 10., true);
            let s = d.shell_faces(p, 1.5, vec![
                FacePick { point: [0., 0., -18.], normal: [0., 0., -1.] },
                FacePick { point: [-25., 0., 18.], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "17_box_pocket_2open", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 36.]);
            let c = d.chamfer(b, 4.0, vec![[40., 30., 0.]]).unwrap();
            let p = add_boss_or_pocket(&mut d, c, 18., [0., 0.], [30., 20.], 12., true);
            let s = d.shell_faces(p, 2.0, vec![FacePick { point: [0., 0., -18.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "18_cham_pocket", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 36.]);
            let p = add_boss_or_pocket(&mut d, b, 18., [0., 0.], [24., 18.], 10., false);
            let s = d.shell_faces(p, 2.0, vec![FacePick { point: [0., 0., -18.], normal: [0., 0., -1.] }]).unwrap();
            run_case("g5", "19_box_boss", &d, s, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 36.]);
            let c = d.chamfer(b, 3.0, vec![[40., 30., 0.]]).unwrap();
            let p = add_boss_or_pocket(&mut d, c, 18., [0., 0.], [24., 18.], 10., false);
            let s = d.shell_faces(p, 1.5, vec![
                FacePick { point: [0., 0., -18.], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 28.], normal: [0., 0., 1.] },
            ]).unwrap();
            run_case("g5", "20_cham_boss_2open", &d, s, None, None, None);
        }
    }

    // === GROUP 6: ONE STEP TO THE SIDE ===
    if want("g6") {
        let hex_pts = |r: f64| -> Vec<[f64; 2]> {
            (0..6)
                .map(|i| {
                    let a = (i as f64) * std::f64::consts::PI / 3.0;
                    [r * a.cos(), r * a.sin()]
                })
                .collect()
        };

        // 6a: Draft on a hexagon (alone and with a Boss/Rib)
        for (tag, k) in [("in", 0.03_f64), ("out", -0.03_f64)] {
            // Regular hexagon of circumradius R=40 has apothem a = R * sqrt(3)/2.
            // Draft k shifts each edge inward along its normal by k*z!
            // Area of regular hexagon with apothem a: 2 * sqrt(3) * a^2. Perimeter: 4 * sqrt(3) * a.
            let a0 = 40.0 * 3.0_f64.sqrt() / 2.0;
            let s = k.hypot(1.0);
            let hex_frustum = |u: f64, h: f64| {
                let ab = a0 - s * u;
                let at = ab - k * h;
                let root3 = 3.0_f64.sqrt();
                let bot = 2. * root3 * ab * ab;
                let top = 2. * root3 * at * at;
                let mid = 2. * root3 * ((ab + at) / 2.).powi(2);
                let v = h * (bot + 4. * mid + top) / 6.;
                let lat = 4. * root3 * ((ab + at) / 2.) * h * s;
                (v, bot, top, lat)
            };
            // Alone
            {
                let mut d = Document::new();
                let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &hex_pts(40.));
                let ex = d.extrude(sk, 40.).unwrap();
                d.set_extrude_draft(ex, k.atan().to_degrees()).unwrap();
                let sh = d.shell_faces(ex, 1.0, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                let (v0, b0, t0, l0) = hex_frustum(0., 40.);
                let (v1, b1, t1, l1) = hex_frustum(1., 39.);
                run_case("6a_hex_draft", &format!("{tag}_alone"), &d, sh, Some((v0 - v1, b0 + t0 + l0 + b1 + t1 + l1 - 2. * b1)), save_dir, None);
            }
            // With Boss 20x12x12
            for t in [0.5, 1.0, 2.0] {
                let mut d = Document::new();
                let sk = poly_sketch(&mut d, Plane::Xy, [0.; 3], &hex_pts(40.));
                let ex = d.extrude(sk, 40.).unwrap();
                d.set_extrude_draft(ex, k.atan().to_degrees()).unwrap();
                let boss = add_boss_or_pocket(&mut d, ex, 40., [0., 0.], [20., 12.], 12., false);
                let sh = d.shell_faces(boss, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                let (v0, b0, t0, l0) = hex_frustum(0., 40.);
                let (v1, b1, t1, l1) = hex_frustum(t, 40. - t);
                let ev = (v0 + 20. * 12. * 12.) - (v1 + (20. - 2. * t) * (12. - 2. * t) * 12.);
                let ea = (b0 + t0 + l0 + 2. * 32. * 12.) + (b1 + t1 + l1 + 2. * (32. - 4. * t) * 12.) - 2. * b1;
                run_case("6a_hex_draft", &format!("{tag}_boss_t{t}"), &d, sh, Some((ev, ea)), save_dir, Some((40. - t, 40., 10. - t, 6. - t)));
            }
        }

        // 6b: Loft between two NON-SIMILAR rectangles (80x60 at z=0 to 56x54 at z=40: kx=0.3, ky=0.075)
        {
            let kx = (80. - 56.) / 80.; // 0.3
            let ky = (60. - 54.) / 80.; // 0.075
            // Alone
            {
                let mut d = Document::new();
                let a = rect_sketch(&mut d, 0., [0., 0.], [80., 60.]);
                let b = rect_sketch(&mut d, 40., [0., 0.], [56., 54.]);
                let l = d.loft(&[a, b]).unwrap();
                let sh = d.shell_faces(l, 1.0, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                let (v0, b0, t0, l0) = frustum_va(80., 60., kx, ky, 40., 0., 0.);
                let (v1, b1, t1, l1) = frustum_va(80., 60., kx, ky, 39., 1., 0.);
                run_case("6b_nonsim_loft", "alone_t1", &d, sh, Some((v0 - v1, b0 + t0 + l0 + b1 + t1 + l1 - 2. * b1)), save_dir, None);
            }
            // With Boss 20x14x12
            for t in [0.5, 1.0, 2.0] {
                let mut d = Document::new();
                let a = rect_sketch(&mut d, 0., [0., 0.], [80., 60.]);
                let b = rect_sketch(&mut d, 40., [0., 0.], [56., 54.]);
                let l = d.loft(&[a, b]).unwrap();
                let boss = add_boss_or_pocket(&mut d, l, 40., [0., 0.], [20., 14.], 12., false);
                let sh = d.shell_faces(boss, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                let (v0, b0, t0, l0) = frustum_va(80., 60., kx, ky, 40., 0., 0.);
                let (v1, b1, t1, l1) = frustum_va(80., 60., kx, ky, 40. - t, t, 0.);
                let ev = (v0 + 20. * 14. * 12.) - (v1 + (20. - 2. * t) * (14. - 2. * t) * 12.);
                let ea = (b0 + t0 + l0 + 2. * 34. * 12.) + (b1 + t1 + l1 + 2. * (34. - 4. * t) * 12.) - 2. * b1;
                run_case("6b_nonsim_loft", &format!("boss_t{t}"), &d, sh, Some((ev, ea)), save_dir, Some((40. - t, 40., 10. - t, 7. - t)));
            }
            // With RibXZ 20x12x12
            for t in [0.5, 1.0, 2.0] {
                let mut d = Document::new();
                let a = rect_sketch(&mut d, 0., [0., 0.], [80., 60.]);
                let b = rect_sketch(&mut d, 40., [0., 0.], [56., 54.]);
                let l = d.loft(&[a, b]).unwrap();
                let r = add_rib_xz(&mut d, l, 40., -10., 10., 12., 12.);
                let sh = d.shell_faces(r, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                let (v0, b0, t0, l0) = frustum_va(80., 60., kx, ky, 40., 0., 0.);
                let (v1, b1, t1, l1) = frustum_va(80., 60., kx, ky, 40. - t, t, 0.);
                let ev = (v0 + 20. * 12. * 12.) - (v1 + (20. - 2. * t) * (12. - 2. * t) * 12.);
                let ea = (b0 + t0 + l0 + 2. * 32. * 12.) + (b1 + t1 + l1 + 2. * (32. - 4. * t) * 12.) - 2. * b1;
                run_case("6b_nonsim_loft", &format!("rib_t{t}"), &d, sh, Some((ev, ea)), save_dir, Some((40. - t, 40., 10. - t, 6. - t)));
            }
        }

        // 6c: Step whose wall meets a leaning wall exactly!
        // Inward draft (k=0.03), top at z=40 has x = 38.8. Boss x in [18.8, 38.8], y in [-10, 10], z in [40, 52].
        for t in [0.5, 1.0, 2.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let boss = add_boss_or_pocket(&mut d, b, 40., [28.8, 0.], [20., 20.], 12., false);
            let sh = d.shell_faces(boss, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("6c_step_meets_lean", &format!("flush_edge_t{t}"), &d, sh, None, save_dir, None);
        }
        // Variant 2: Boss flush with 2 edges? Or Rib reaching x=38.8 on top of Inward Draft!
        for t in [0.5, 1.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 38.8, 12., 12.);
            let sh = d.shell_faces(r, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            run_case("6c_step_meets_lean", &format!("rib_flush_t{t}"), &d, sh, None, save_dir, None);
        }

        // 6d: Four planes at one corner (pyramid's tip!)
        // Build a square pyramid via Box 40x40x20 with 45 deg draft? Let's test Loft from 40x40 at z=0 to tiny or exact pyramid via 4 cuts on Box!
        // Exact square pyramid 40x40 base (z in [0, 20], tip at (0,0,20)):
        // Cut a 40x40x20 box by 4 slanted prisms so 4 planes meet at exact (0,0,20), AND sit it on a 60x60x10 plinth so it's nonconvex (reaches wall_layers)!
        {
            // First: convex square pyramid alone (4 planes at tip, convex -> direct::convex)
            // Build by 4 cuts on 40x40x20 box (z in [0,20]):
            let make_pyramid = |d: &mut Document, with_plinth: bool| -> ItemId {
                let sk = rect_sketch(d, 0., [0., 0.], [40., 40.]);
                let mut body = d.extrude(sk, 20.).unwrap();
                // Cut +X side: plane x + z = 20 -> in XZ sketch (u=x, v=-z), triangle (20,0)-(20,-25)-(0,-20)-(0,-25)
                let cut_xz = |d: &mut Document, base: ItemId, sign: f64| -> ItemId {
                    let s = d.add_sketch_placed(Plane::Xz, [0., -25., 0.], [0.; 3]).unwrap();
                    let pts = [[sign * 20., 0.], [sign * 25., 0.], [sign * 25., -25.], [0., -25.], [0., -20.]];
                    let pts_ccw: Vec<[f64; 2]> = if sign > 0. {
                        pts.to_vec()
                    } else {
                        pts.into_iter().rev().collect()
                    };
                    d.sketch_add(s, Outline::Path { start: pts_ccw[0], segments: pts_ccw[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
                    let tool = d.extrude(s, 50.).unwrap();
                    d.combine(CombineMode::Cut, &[base, tool]).unwrap()
                };
                let cut_yz = |d: &mut Document, base: ItemId, sign: f64| -> ItemId {
                    let s = d.add_sketch_placed(Plane::Yz, [-25., 0., 0.], [0.; 3]).unwrap();
                    // Yz axes: u = -z, v = y!
                    let pts = [[0., sign * 20.], [0., sign * 25.], [-25., sign * 25.], [-25., 0.], [-20., 0.]];
                    let pts_ccw: Vec<[f64; 2]> = if sign > 0. {
                        pts.to_vec()
                    } else {
                        pts.into_iter().rev().collect()
                    };
                    d.sketch_add(s, Outline::Path { start: pts_ccw[0], segments: pts_ccw[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
                    let tool = d.extrude(s, 50.).unwrap();
                    d.combine(CombineMode::Cut, &[base, tool]).unwrap()
                };
                body = cut_xz(d, body, 1.0);
                body = cut_xz(d, body, -1.0);
                body = cut_yz(d, body, 1.0);
                body = cut_yz(d, body, -1.0);
                if with_plinth {
                    let psk = rect_sketch(d, -10., [0., 0.], [60., 60.]);
                    let plinth = d.extrude(psk, 10.).unwrap();
                    body = d.combine(CombineMode::Union, &[plinth, body]).unwrap();
                }
                body
            };
            // Convex pyramid alone
            for t in [1.0, 2.0] {
                let mut d = Document::new();
                let pyr = make_pyramid(&mut d, false);
                let sh = d.shell_faces(pyr, t, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                // Exact pyramid: base 40x40, h=20, slope 45 deg, s=sqrt(2).
                // Outer: V = 40*40*20/3, A_base = 1600, A_lat = 4 * (40 * 20*sqrt(2)/2) = 1600*sqrt(2).
                // Inner (bottom open): base shrinks by 2*t*sqrt(2), apex moves down by t*sqrt(2)!
                // Inner base side b = 40 - 2*sqrt(2)*t, height h_in = b/2 = 20 - sqrt(2)*t.
                let rt2 = 2.0_f64.sqrt();
                let b = 40. - 2. * rt2 * t;
                let v = (40. * 40. * 20. - b * b * (b / 2.)) / 3.;
                let a = 1600. * rt2 + b * b * rt2 + (1600. - b * b);
                run_case("6d_pyramid", &format!("convex_t{t}"), &d, sh, Some((v, a)), save_dir, None);
            }
            // Nonconvex pyramid on 60x60x10 plinth!
            for t in [1.0, 2.0] {
                let mut d = Document::new();
                let pyr = make_pyramid(&mut d, true);
                let sh = d.shell_faces(pyr, t, vec![FacePick { point: [0., 0., -10.], normal: [0., 0., -1.] }]).unwrap();
                // Exact nonconvex pyramid on plinth (z in [-10,0], 60x60, pyramid z in [0,20], 40x40 base):
                // Outer: V = 60*60*10 + 40*40*20/3. A = 3600 (bot) + 2400 (plinth sides) + (3600-1600) (shoulder) + 1600*sqrt(2).
                // Inner (bot z=-10 open): plinth inner z in [-10, -t], side 60-2t.
                // Pyramid inner: planes |x|+z <= 20 - t*sqrt(2), |y|+z <= 20 - t*sqrt(2).
                // At z = -t (inner shoulder!), inner pyramid base has half-width 20 - t*sqrt(2) + t = 20 - t*(sqrt(2)-1)!
                // Side b = 40 - 2*t*(sqrt(2)-1), height above z=-t is b/2 = 20 - t*(sqrt(2)-1)!
                // Wait: verify! Apex is at z = 20 - t*sqrt(2). Height above z = -t is (20 - t*sqrt(2)) - (-t) = 20 - t*(sqrt(2)-1) = b/2! YES!
                let rt2 = 2.0_f64.sqrt();
                let v_out = 60. * 60. * 10. + 40. * 40. * 20. / 3.;
                let a_out = 3600. + 2400. + 2000. + 1600. * rt2;
                let ps = 60. - 2. * t;
                let ph = 10. - t;
                let b = 40. - 2. * t * (rt2 - 1.);
                let v_in = ps * ps * ph + b * b * (b / 2.) / 3.;
                let a_in_no_bot = 4. * ps * ph + (ps * ps - b * b) + b * b * rt2;
                let ev = v_out - v_in;
                let ea = a_out - ps * ps + a_in_no_bot;
                run_case("6d_pyramid", &format!("plinth_t{t}"), &d, sh, Some((ev, ea)), save_dir, None);
            }
        }

        // 6e: Stock with a through pocket (Inward Draft 80x60 h=40 k=0.03 with 20x12 through cut)
        for (t, both) in [(0.5, false), (1.0, false), (2.0, false), (1.0, true)] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let sk = rect_sketch(&mut d, -5., [0., 0.], [20., 12.]);
            let tool = d.extrude(sk, 50.).unwrap();
            let body = d.combine(CombineMode::Cut, &[b, tool]).unwrap();
            let mut opens = vec![FacePick { point: [30., 0., 0.], normal: [0., 0., -1.] }];
            if both {
                opens.push(FacePick { point: [30., 0., 40.], normal: [0., 0., 1.] });
            }
            let sh = d.shell_faces(body, t, opens).unwrap();
            // Exact hand figure:
            let (v0, b0, t0, l0) = frustum_va(80., 60., 0.03, 0.03, 40., 0., 0.);
            let v_out = v0 - 20. * 12. * 40.;
            let a_out = (b0 - 240.) + (t0 - 240.) + l0 + 2. * 32. * 40.;
            let h_in = if both { 40. } else { 40. - t };
            let (v1, b1, t1, l1) = frustum_va(80., 60., 0.03, 0.03, h_in, t, 0.);
            let (hw, hd) = (20. + 2. * t, 12. + 2. * t);
            let v_in = v1 - hw * hd * h_in;
            let b_in = b1 - hw * hd;
            let t_in = t1 - hw * hd;
            let a_in = b_in + t_in + l1 + 2. * (hw + hd) * h_in;
            let open_a = b_in + if both { t_in } else { 0. };
            run_case("6e_through_pocket", &format!("t{t}_both={both}"), &d, sh, Some((v_out - v_in, a_out + a_in - 2. * open_a)), save_dir, None);
        }

        // 6f: Opening on a leaning face, and on the step's own side!
        // Inward Draft (80x60, h=40, k=0.03) + RibXZ (20x12x12)
        {
            let k = 0.03_f64;
            let s = k.hypot(1.0);
            // Opening on +X leaning face: normal [1/s, 0, k/s], point [39.4, 0, 20]
            for t in [0.5, 1.0, 2.0] {
                let mut d = Document::new();
                let b = add_draft_rect(&mut d, [80., 60.], 40., k);
                let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
                let sh = d.shell_faces(r, t, vec![FacePick {
                    point: [39.4, 0., 20.],
                    normal: [1. / s, 0., k / s],
                }]).unwrap();
                // Exact hand figure!
                // Outer: frustum + Rib.
                // Inner: bottom moves UP to z = t; top moves DOWN to z = 40 - t;
                // -X, -Y, +Y leaning walls move in by s*t; +X leaning wall STAYS at x + k*z = 40!
                // So W_in(z) = 80 - s*t - 2*k*z (only -X shifted!), D_in(z) = 60 - 2*s*t - 2*k*z, z in [t, 40 - t] (height H_in = 40 - 2*t)!
                // Inner Rib: 19x11x12 (closed roof at 52-t, shoulder at 40-t -> height 12).
                // Opening on +X leaning face: trapezoid of D_in(z) for z in [t, 40 - t], slant length H_in * s!
                let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
                let v_out = v0 + 20. * 12. * 12.;
                let a_out = b0 + t0 + l0 + 2. * 32. * 12.;
                let h_in = 40. - 2. * t;
                let w_bot = 80. - s * t - 2. * k * t;
                let d_bot = 60. - 2. * s * t - 2. * k * t;
                let w_top = w_bot - 2. * k * h_in;
                let d_top = d_bot - 2. * k * h_in;
                let v_fr_in = w_bot * d_bot * h_in - (w_bot + d_bot) * k * h_in * h_in + (4. / 3.) * k * k * h_in.powi(3);
                let b_in = w_bot * d_bot;
                let t_in = w_top * d_top;
                let x_side = ((d_bot + d_top) / 2.) * h_in * s; // ONE X-side (the open +X side!)
                let lat_in = 2. * x_side + (w_bot + w_top) * h_in * s;
                let (rw, rd) = (20. - 2. * t, 12. - 2. * t);
                let v_in = v_fr_in + rw * rd * 12.;
                let a_in = b_in + t_in + lat_in + 2. * (rw + rd) * 12.;
                run_case("6f_open_lean", &format!("t{t}"), &d, sh, Some((v_out - v_in, a_out + a_in - 2. * x_side)), save_dir, Some((40. - t, 40., 10. - t, 6. - t)));
            }
            // Opening on the Rib's own +X side (x = 10, y = 0, z = 46, normal [1,0,0])!
            for t in [0.5, 1.0, 2.0] {
                let mut d = Document::new();
                let b = add_draft_rect(&mut d, [80., 60.], 40., k);
                let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
                let sh = d.shell_faces(r, t, vec![FacePick {
                    point: [10., 0., 46.],
                    normal: [1., 0., 0.],
                }]).unwrap();
                // Exact hand figure!
                // Bottom z=0 moves up to z=t; top shoulder moves down to z=40-t; all 4 leaning walls move in by s*t.
                // Rib: -X moves to -10+t; +X STAYS at +10 (open!); -Y,+Y move to ±(6-t); roof moves to 52-t!
                // Wait: what happens to the Rib's +X face (z in [40, 52])?
                // Its cavity meets the shoulder plane at z = 40 - t, BELOW z = 40!!
                // WAIT A SECOND! The Rib's +X face ONLY exists for z in [40, 52]!
                // Moving the shoulder down to z = 40 - t means the cavity at x = 10 extends from z = 40 - t to 52 - t,
                // where z in [40 - t, 40] is INSIDE the stock below the shoulder, and z in [40, 52 - t] is the opening on the Rib's +X face!
                // So the cavity stays INSIDE the stock below z=40 (with a vertical inner wall at x = 10 for z in [40-t, 40]?? No, wait: at x=10, z in [40-t, 40], the +X plane of the Rib is OPEN (shift=0), so the vertical plane x=10 cuts down to z=40-t, which is STILL inside the stock (since stock goes to x=38.8)! Wait: that's the inner shoulder step at x=10, so the cavity has Rib width (20 - t) x (12 - 2t) x 12, and the opening on the outer +X Rib face is (12 - 2t) x (12 - t) [z from 40 to 52 - t]!!).
                // Let's check what the engine builds and check it carefully!
                let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
                let v_out = v0 + 20. * 12. * 12.;
                let a_out = b0 + t0 + l0 + 2. * 32. * 12.;
                let h_in = 40. - 2. * t;
                let w_bot = 80. - 2. * s * t - 2. * k * t;
                let d_bot = 60. - 2. * s * t - 2. * k * t;
                let w_top = w_bot - 2. * k * h_in;
                let d_top = d_bot - 2. * k * h_in;
                let v_fr_in = w_bot * d_bot * h_in - (w_bot + d_bot) * k * h_in * h_in + (4. / 3.) * k * k * h_in.powi(3);
                let b_in = w_bot * d_bot;
                let t_in = w_top * d_top;
                let lat_in = (d_bot + d_top + w_bot + w_top) * h_in * s;
                let (rw, rd) = (20. - t, 12. - 2. * t);
                let v_in = v_fr_in + rw * rd * 12.;
                let a_in = b_in + t_in + lat_in + 2. * (rw + rd) * 12.;
                let mouth = rd * (12. - t); // opening on x=10 for z in [40, 52-t]
                run_case("6f_open_step_side", &format!("t{t}"), &d, sh, Some((v_out - v_in, a_out + a_in - 2. * mouth)), save_dir, None);
            }
        }

        // 6g: Part placed 10 m (10_000 mm) and 1 km (1_000_000 mm) off, and mirrored!
        let exp05 = hand_draft_rib_vanish(0.03, 0.5);
        for (label, off) in [("10m_x", [10_000., 0., 0.]), ("1km_x", [1_000_000., 0., 0.]), ("1km_xyz", [1_000_000., 1_000_000., 1_000_000.])] {
            // Method 1: sketch placed at offset!
            let mut d = Document::new();
            let sk = d.add_sketch_placed(Plane::Xy, off, [0.; 3]).unwrap();
            d.sketch_centre_rectangle(sk, [0.; 2], [80., 60.], None, false, &[]).unwrap();
            let b = d.extrude(sk, 40.).unwrap();
            d.set_extrude_draft(b, 0.03_f64.atan().to_degrees()).unwrap();
            let rsk = d.add_sketch_placed(Plane::Xz, [off[0], off[1], off[2]], [0.; 3]).unwrap();
            let p = |u, hh: f64| [u, -hh];
            d.sketch_add_path(rsk, p(-10., 40.), &[p(-10., 52.), p(10., 52.), p(10., 40.)].map(|to| Segment::Line { to }), &[]).unwrap();
            let r = d.commit_built_section(d.revision(), &Kind::Rib { source: b, sketch: rsk, thickness: 12., flipped: false }).unwrap();
            let sh = d.shell_faces(r, 0.5, vec![FacePick { point: off, normal: [0., 0., -1.] }]).unwrap();
            run_case("6g_far_placed", label, &d, sh, Some(exp05), save_dir, None);
        }
        // Mirrored before Shell!
        for (label, plane, off) in [("mirror_yz_0", Plane3::Yz, 0.), ("mirror_yz_50", Plane3::Yz, 50.), ("mirror_xy_0", Plane3::Xy, 0.)] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let m = d.mirror(r, plane, off, false).unwrap();
            let pick = match plane {
                Plane3::Yz => FacePick { point: [2. * off, 0., 0.], normal: [0., 0., -1.] },
                Plane3::Xy => FacePick { point: [0., 0., 2. * off], normal: [0., 0., 1.] },
                _ => unreachable!(),
            };
            let sh = d.shell_faces(m, 0.5, vec![pick]).unwrap();
            run_case("6g_mirrored", label, &d, sh, Some(exp05), save_dir, None);
        }

        // 6h: Wall of 0.05 mm on a part 2 m (2000 mm) long!
        {
            // Variant 1: 2000 x 60 x 40 drafted (k=0.03) + Rib 20x12x12, t=0.05
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [2000., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
            let sh = d.shell_faces(r, 0.05, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let (v0, b0, t0, l0) = frustum_va(2000., 60., 0.03, 0.03, 40., 0., 0.);
            let (v1, b1, t1, l1) = frustum_va(2000., 60., 0.03, 0.03, 39.95, 0.05, 0.);
            let ev = (v0 + 20. * 12. * 12.) - (v1 + 19.9 * 11.9 * 12.);
            let ea = (b0 + t0 + l0 + 2. * 32. * 12.) + (b1 + t1 + l1 + 2. * 31.8 * 12.) - 2. * b1;
            run_case("6h_2m_005", "2000x60x40", &d, sh, Some((ev, ea)), save_dir, Some((39.95, 40., 9.95, 5.95)));

            // Variant 2: 2000 x 1500 x 1000 drafted (k=0.03) + Boss 500x300x300, t=0.05
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [2000., 1500.], 1000., 0.03);
            let r = add_boss_or_pocket(&mut d, b, 1000., [0., 0.], [500., 300.], 300., false);
            let sh = d.shell_faces(r, 0.05, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            let (v0, b0, t0, l0) = frustum_va(2000., 1500., 0.03, 0.03, 1000., 0., 0.);
            let (v1, b1, t1, l1) = frustum_va(2000., 1500., 0.03, 0.03, 999.95, 0.05, 0.);
            let ev = (v0 + 500. * 300. * 300.) - (v1 + 499.9 * 299.9 * 300.);
            let ea = (b0 + t0 + l0 + 2. * 800. * 300.) + (b1 + t1 + l1 + 2. * 799.8 * 300.) - 2. * b1;
            run_case("6h_2m_005", "2000x1500x1000", &d, sh, Some((ev, ea)), save_dir, None);
        }
    }

    // === GROUP 1: THREE CHOSEN ROWS FROM DIFFERENT STOCKS OF steps.rs ===
    if want("g1") {
        // Case A: Outward Draft + Boss (24x16x12) + t=2 + 2 open (bottom z=0, boss top z=52)
        {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., -0.03);
            let boss = add_boss_or_pocket(&mut d, b, 40., [0., 0.], [24., 16.], 12., false);
            let sh = d.shell_faces(boss, 2.0, vec![
                FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 52.], normal: [0., 0., 1.] },
            ]).unwrap();
            if let Some(dir) = save_dir {
                let _ = fs::write(dir.join("rowA_outward_boss_t2_2open.solid"), d.to_json());
            }
            run_case("g1", "rowA_outward_boss_t2_2open", &d, sh, Some((32541.896163295606, 33230.633122572529)), save_dir, None);
        }
        // Case B: Rectangular Loft (80x60 -> 72x54) + Pocket (24x16x12) + t=1 + 1 open (bottom z=0)
        {
            let mut d = Document::new();
            let a = rect_sketch(&mut d, 0., [0., 0.], [80., 60.]);
            let b = rect_sketch(&mut d, 40., [0., 0.], [72., 54.]);
            let l = d.loft(&[a, b]).unwrap();
            let p = add_boss_or_pocket(&mut d, l, 40., [0., 0.], [24., 16.], 12., true);
            let sh = d.shell_faces(p, 1.0, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
            if let Some(dir) = save_dir {
                let _ = fs::write(dir.join("rowB_loft_pocket_t1_1open.solid"), d.to_json());
            }
            run_case("g1", "rowB_loft_pocket_t1_1open", &d, sh, Some((15176.116525481828, 30632.939617532642)), save_dir, None);
        }
        // Case C: FineChamfer(1) + RibYZ (12x20x12) + t=2 + 2 open (bottom z=-20, rib top z=32)
        {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 40.]);
            let c = d.chamfer(b, 1.0, vec![[40., 30., 0.]]).unwrap();
            let sk = d.add_sketch(Plane::Yz);
            let p = |u, hh: f64| [-hh, u];
            d.sketch_add_path(sk, p(-10., 20.), &[p(-10., 32.), p(10., 32.), p(10., 20.)].map(|to| Segment::Line { to }), &[]).unwrap();
            let r = d.commit_built_section(d.revision(), &Kind::Rib { source: c, sketch: sk, thickness: 12., flipped: false }).unwrap();
            let sh = d.shell_faces(r, 2.0, vec![
                FacePick { point: [0., 0., -20.], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 32.], normal: [0., 0., 1.] },
            ]).unwrap();
            if let Some(dir) = save_dir {
                let _ = fs::write(dir.join("rowC_finechamfer_ribyz_t2_2open.solid"), d.to_json());
            }
            run_case("g1", "rowC_finechamfer_ribyz_t2_2open", &d, sh, Some((31340.0, 31991.568542494924)), save_dir, None);
        }
    }

    // === GROUP EXTRA: ADDITIONAL EDGE CASES ===
    if want("g_extra") {
        // 3b3: Two Bosses of SAME height z=52 on Inward Draft, ONE top opened and ONE top closed!
        for t in [0.5, 1.0, 2.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let b1 = add_boss_or_pocket(&mut d, b, 40., [-15., 0.], [16., 16.], 12., false);
            let b2 = add_boss_or_pocket(&mut d, b1, 40., [15., 0.], [16., 16.], 12., false);
            let sh = d.shell_faces(b2, t, vec![
                FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
                FacePick { point: [-15., 0., 52.], normal: [0., 0., 1.] },
            ]).unwrap();
            // Hand: Outer = frustum(0) + 2*(16*16*12).
            // Inner: frustum(t, 40-t) + Boss1(open top: (16-2t)^2*(12+t)) + Boss2(closed top: (16-2t)^2*12).
            let (v0, b0, t0, l0) = frustum_va(80., 60., 0.03, 0.03, 40., 0., 0.);
            let v_out = v0 + 2. * (16. * 16. * 12.);
            let a_out = b0 + t0 + l0 + 2. * (4. * 16. * 12.);
            let (v1, b1a, t1, l1) = frustum_va(80., 60., 0.03, 0.03, 40. - t, t, 0.);
            let w = 16. - 2. * t;
            let v_in = v1 + w * w * (12. + t) + w * w * 12.;
            let a_in = b1a + t1 + l1 + 4. * w * (12. + t) + 4. * w * 12.;
            let open_a = b1a + w * w;
            run_case("3b3_same_h_open", &format!("t{t}"), &d, sh, Some((v_out - v_in, a_out + a_in - 2. * open_a)), save_dir, None);
        }

        // 3d3: Non-supporting TOP 1 mm Chamfer on a Boss edge on a box (normal has nz != 0!)
        for t in [0.5, 1.0, 2.0, 3.0] {
            let mut d = Document::new();
            let b = add_box(&mut d, [80., 60., 40.]);
            let boss = add_boss_or_pocket(&mut d, b, 20., [0., 0.], [24., 16.], 12., false);
            // Top edge of Boss at x=12, z=32 (y in [-8,8])!
            let ch = d.chamfer(boss, 1.0, vec![[12., 0., 32.]]).unwrap();
            let sh = d.shell_faces(ch, t, vec![FacePick { point: [0., 0., -20.], normal: [0., 0., -1.] }]).unwrap();
            // Hand: box 80x60x40 + boss 24x16x12 - bevel (c^2/2 * 16)
            let skin = |u: f64| {
                let (v0, b0, t0, l0) = frustum_va(80., 60., 0., 0., 40. - u, u, 0.);
                let c = (1.0 - (2. - 2_f64.sqrt()) * u).max(0.);
                let (w, dd, h) = (24. - 2. * u, 16. - 2. * u, 12.);
                let vb = w * dd * h - (c * c / 2.) * dd;
                let ab = 2. * (w + dd) * h - (2. - 2_f64.sqrt()) * c * dd - c * c;
                (v0 + vb, b0 + t0 + l0 + ab, b0)
            };
            let (v0, a0, _) = skin(0.);
            let (v1, a1, b1) = skin(t);
            run_case("3d3_boss_top_bevel", &format!("t{t}"), &d, sh, Some((v0 - v1, a0 + a1 - 2. * b1)), save_dir, None);
        }

        // 6c_unshelled: check exact stock+step volume of flush_edge and rib_flush!
        {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let boss = add_boss_or_pocket(&mut d, b, 40., [28.8, 0.], [20., 20.], 12., false);
            run_case("6c_check", "flush_edge_stock", &d, boss, None, None, None);
        }
        {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
            let r = add_rib_xz(&mut d, b, 40., -10., 38.8, 12., 12.);
            run_case("6c_check", "rib_flush_stock", &d, r, None, None, None);
        }

        // 6f_outward_flush_side: Outward Draft (k=-0.03, top x=41.2) + Boss flush at x=41.2, OPEN Boss's +X side!
        for t in [0.5, 1.0] {
            let mut d = Document::new();
            let b = add_draft_rect(&mut d, [80., 60.], 40., -0.03);
            let boss = add_boss_or_pocket(&mut d, b, 40., [31.2, 0.], [20., 20.], 12., false);
            let sh = d.shell_faces(boss, t, vec![FacePick { point: [41.2, 0., 46.], normal: [1., 0., 0.] }]).unwrap();
            run_case("6f_outward_side", &format!("t{t}"), &d, sh, None, save_dir, None);
        }
    }

    // === GROUP 7: STOPPING AT EVERY CHECKPOINT ===
    if want("g7") {
        let cases: Vec<(&str, solid_engine::Solid)> = {
            let mut v = vec![];
            // Case 1: Inward Draft + RibXZ + Shell 0.5
            {
                let mut d = Document::new();
                let b = add_draft_rect(&mut d, [80., 60.], 40., 0.03);
                let r = add_rib_xz(&mut d, b, 40., -10., 10., 12., 12.);
                let sh = d.shell_faces(r, 0.5, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
                v.push(("draft_rib_0.5", d.tagged_solid_of(sh).unwrap()));
            }
            // Case 2: FineChamfer(1) + Pocket + Shell 2.0 (exercises redundant() bevel removal)
            {
                let mut d = Document::new();
                let b = add_box(&mut d, [80., 60., 40.]);
                let c = d.chamfer(b, 1.0, vec![[40., 30., 0.]]).unwrap();
                let p = add_boss_or_pocket(&mut d, c, 20., [0., 0.], [24., 16.], 12., true);
                let sh = d.shell_faces(p, 2.0, vec![FacePick { point: [0., 0., -20.], normal: [0., 0., -1.] }]).unwrap();
                v.push(("finechamfer_pocket_2", d.tagged_solid_of(sh).unwrap()));
            }
            v
        };
        for (cname, recipe) in cases {
            for (rname, is_mesh) in [("mesh_only", true), ("new", false)] {
                let total = AtomicUsize::new(0);
                let mut eng = if is_mesh { MeshEngine::mesh_only() } else { MeshEngine::new() };
                let ok_res = eng.build_cancellable(&recipe, &|| {
                    total.fetch_add(1, Ordering::Relaxed);
                    false
                });
                let n = total.load(Ordering::Relaxed);
                assert!(ok_res.is_ok(), "baseline failed for {cname} {rname}");
                let mut cancelled_count = 0usize;
                let mut wrong_ok = 0usize;
                let mut other_err = Vec::new();
                for k in 1..=n {
                    let count = AtomicUsize::new(0);
                    let mut e = if is_mesh { MeshEngine::mesh_only() } else { MeshEngine::new() };
                    match e.build_cancellable(&recipe, &|| {
                        count.fetch_add(1, Ordering::Relaxed) + 1 >= k
                    }) {
                        Ok(_) => wrong_ok += 1,
                        Err(err) if err.message == "Build cancelled." => cancelled_count += 1,
                        Err(err) => other_err.push((k, err.message)),
                    }
                }
                println!(
                    "g7_stop\t{cname}\t{rname}\t{}\tcheckpoints={n}\tcancelled={cancelled_count}\twrong_ok={wrong_ok}\tother_err={other_err:?}",
                    if wrong_ok == 0 && other_err.is_empty() && cancelled_count == n { "OK" } else { "WRONG" }
                );
            }
        }
    }
}
