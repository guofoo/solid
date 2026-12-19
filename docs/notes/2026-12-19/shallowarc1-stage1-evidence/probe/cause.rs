use makepad_csg_brep::kernel::{Kernel, KernelOptions};
use makepad_csg_brep::offset::offset_executive::p2::{shell_brep_simple, OffsetOptions, ShellOptions};
use makepad_csg_brep::surface::cone::Cone;
use makepad_csg_brep::surface::surface::SurfaceKind;
use makepad_csg_brep::topology::brep::p1;
use makepad_csg_cad::{Seg, Shape, Sketch, Tolerance};
use makepad_csg_brep_model::profile::{sketch_curves, Frame};
use solid_engine::*;
use std::time::Duration;

fn arc_r_theta(w: f64, s: f64) -> (f64, f64) {
    let r = (w * w / 4. + s * s) / (2. * s);
    let theta = 2. * (w / (2. * r)).asin();
    (r, theta)
}

fn main() {
    println!("=== 1. Triangle path flattening threshold: makepad_csg_cad::Tolerance::segments ===");
    let tol = Tolerance { min_segments: 72, ..Default::default() };
    println!("Tolerance: {:?}", tol);
    for &w in &[5.0_f64, 20., 40., 200.] {
        // Binary search exact sagitta where segments transitions from 1 to >= 2
        let (mut lo, mut hi) = (1e-9_f64, w / 2.);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            let (r, th) = arc_r_theta(w, mid);
            if tol.segments(r, th) <= 1 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (r_th, th_th) = arc_r_theta(w, hi);
        println!(
            "  w={w:5.1}: segments<=1 for sag <= {:.9} mm (sag/w={:.9}, theta={:.9} rad = {:.6} deg, R={:.3} mm); at sag=lo -> segs={}, at sag=hi -> segs={}",
            lo,
            lo / w,
            th_th,
            th_th.to_degrees(),
            r_th,
            { let (r, t) = arc_r_theta(w, lo); tol.segments(r, t) },
            tol.segments(r_th, th_th),
        );
        // Also check actual Sketch::regions vertex count for the 8 table sagittas
        let mut counts = Vec::new();
        for &s in &[1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1.0] {
            let sk = Sketch::new(vec![Shape::Path {
                start: [0., 0.],
                segs: vec![
                    Seg::Line([w, 0.]),
                    Seg::Line([w, w / 2.]),
                    Seg::ArcThrough { through: [w / 2., w / 2. + s], to: [0., w / 2.] },
                ],
            }]);
            let regs = sk.regions(&tol).unwrap();
            let (r, th) = arc_r_theta(w, s);
            counts.push(format!("s={s}:n_seg={},n_v={}", tol.segments(r, th), regs[0].outer.len()));
        }
        println!("    {}", counts.join(" | "));
    }

    println!("\n=== 2. Exact kernel NURBS flattening threshold: quadratic_arc_tol -> isect_line_line (ZERO_COEFFICIENT_TOL=1e-12) ===");
    let k = Kernel::new(&KernelOptions::default());
    let frame = Frame { origin: [0., 0., 0.], u: [1., 0., 0.], v: [0., 1., 0.] };
    for &w in &[5.0_f64, 20., 40., 200.] {
        let h = if w == 5. { 5. } else { w / 2. };
        println!("  chord w={w}:");
        for &s in &[1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1.0] {
            let (r, th) = arc_r_theta(w, s);
            let sk = Sketch::new(vec![Shape::Path {
                start: [0., 0.],
                segs: vec![
                    Seg::Line([w, 0.]),
                    Seg::Line([w, h]),
                    Seg::ArcThrough { through: [w / 2., h + s], to: [0., h] },
                ],
            }]);
            let curves = sketch_curves(&k, &sk, &frame).unwrap();
            let arc_c = &curves[0][2];
            let p_mid = arc_c.evaluate_point(&k, arc_c.natural_interval().mid()).unwrap();
            let p_start = arc_c.evaluate_point(&k, arc_c.natural_interval().min()).unwrap();
            let p_end = arc_c.evaluate_point(&k, arc_c.natural_interval().max()).unwrap();
            let actual_sag = p_mid.y - 0.5 * (p_start.y + p_end.y);
            let end_err = (p_start.x - w).abs().max((p_start.y - h).abs()).max(p_end.x.abs()).max((p_end.y - h).abs());
            let sin2 = th.sin().powi(2);
            let is_lin = arc_c.is_linear(&k, 1e-9, false).unwrap().linear;
            println!(
                "    s={s:7.1e}: theta={th:.3e} sin2={sin2:.3e} R={r:.3e} | actual_sag={actual_sag:.3e} (ratio={:.4}) end_err={end_err:.3e} is_linear(1e-9)={is_lin}",
                actual_sag / s
            );
        }
    }

    println!("\n=== 3. Exact shell_check::verify Carrier::read / matches threshold (sag=1e-5..1e-1 on w=40 & w=200) ===");
    let mut km = Kernel::new(&KernelOptions::default());
    for &(w, h, d, t) in &[(40., 20., 10., 2.), (200., 100., 50., 5.)] {
        println!("  w={w}, t={t}:");
        for &s in &[1e-5, 1e-4, 1e-3, 1e-2, 1e-1] {
            let sk = Sketch::new(vec![Shape::Path {
                start: [0., 0.],
                segs: vec![
                    Seg::Line([w, 0.]),
                    Seg::Line([w, h]),
                    Seg::ArcThrough { through: [w / 2., h + s], to: [0., h] },
                ],
            }]);
            let mut b = makepad_csg_brep_model::ops::extrude(&mut km, &sk, &frame, [0., 0., 1.], d).unwrap();
            let fids = p1::faces(&b, None).unwrap();
            let mut open1 = Vec::new();
            let mut src_r = None;
            let mut src_cy = None;
            for &fid in &fids {
                let p = makepad_csg_brep::query::api_queries::face_internal_point(&km, &mut b, fid).unwrap();
                if (p.z - d).abs() < 1e-5 { open1.push(fid); }
                let f = b.face(fid).unwrap();
                let surf = f.surface.as_ref().unwrap();
                if let Ok(SurfaceKind::SurfOfExtrusion(se)) = surf.kind_with_nurb(&km) {
                    if let Ok(Some(c)) = Cone::is_nurb_surface_cone(&km, se.base(), 1.) {
                        src_r = Some(c.base_radius());
                        src_cy = Some(c.rev().position().origin().y);
                    }
                }
            }
            let opts = ShellOptions {
                offset: OffsetOptions { distance: -t, extend_convex_edges: false, merge_results: true },
                ..ShellOptions::default()
            };
            let sb_res = shell_brep_simple(&mut km, &b, opts, &open1);
            let mut in_r = None;
            let mut in_cy = None;
            let mut raw_vol = None;
            if let Ok(mut sb) = sb_res {
                raw_vol = makepad_csg_brep_model::query::volume_area(&km, &mut sb, 1e-9).ok().map(|x| x.0);
                for fid in p1::faces(&sb, None).unwrap() {
                    let f = sb.face(fid).unwrap();
                    let surf = f.surface.as_ref().unwrap();
                    if let SurfaceKind::Cone(c) = surf.kind() {
                        in_r = Some(c.base_radius());
                        in_cy = Some(c.rev().position().origin().y);
                    }
                }
            }
            let verify_res = makepad_csg_brep_model::ops::shell(&mut km, &b, t, &open1);
            let (r_true, _) = arc_r_theta(w, s);
            let dr = match (src_r, in_r) { (Some(a), Some(b)) => format!("{:.3e}", (a - t - b).abs()), _ => "-".into() };
            let dcy = match (src_cy, in_cy) { (Some(a), Some(b)) => format!("{:.3e}", (a - b).abs()), _ => "-".into() };
            println!(
                "    s={s:7.1e}: r_true={r_true:.3} src_cone_r={src_r:?} in_cone_r={in_r:?} |dr|={dr} |dcy|={dcy} raw_vol={raw_vol:?} ops::shell={}",
                match verify_res { Ok(_) => "OK".into(), Err(e) => format!("ERR({e})") }
            );
        }
    }

    println!("\n=== 4. Inspect w=200, sag=1, out, shell_1open (+0.010348 mm3 exact miss) ===");
    {
        let (w, h, d, t, s) = (200., 100., 50., 5., 1.);
        let sk = Sketch::new(vec![Shape::Path {
            start: [0., 0.],
            segs: vec![
                Seg::Line([w, 0.]),
                Seg::Line([w, h]),
                Seg::ArcThrough { through: [w / 2., h + s], to: [0., h] },
            ],
        }]);
        let mut b = makepad_csg_brep_model::ops::extrude(&mut km, &sk, &frame, [0., 0., 1.], d).unwrap();
        let fids = p1::faces(&b, None).unwrap();
        let mut open1 = Vec::new();
        for &fid in &fids {
            let p = makepad_csg_brep::query::api_queries::face_internal_point(&km, &mut b, fid).unwrap();
            if (p.z - d).abs() < 1e-5 { open1.push(fid); }
        }
        let mut sb = makepad_csg_brep_model::ops::shell(&mut km, &b, t, &open1).unwrap();
        let (v9, a9) = makepad_csg_brep_model::query::volume_area(&km, &mut sb, 1e-9).unwrap();
        let (v11, a11) = makepad_csg_brep_model::query::volume_area(&km, &mut sb, 1e-11).unwrap();
        println!("  shell_1open faces={}, vol(1e-9)={v9:.9}, vol(1e-11)={v11:.9}, area={a9:.6}/{a11:.6}", p1::faces(&sb, None).unwrap().len());
        for fid in p1::faces(&sb, None).unwrap() {
            let (kind, normal) = makepad_csg_brep_model::tess::face_kind(&km, &mut sb, fid).unwrap();
            let p = makepad_csg_brep::query::api_queries::face_internal_point(&km, &mut sb, fid).unwrap();
            let area = makepad_csg_brep::mass::integrator::properties::face_area(&km, &mut sb, fid, 1e-9).unwrap();
            println!("    face {fid:?}: kind={kind:12} normal={normal:?} at=({:.3},{:.3},{:.3}) area={area:.6}", p.x, p.y, p.z);
        }
    }

    println!("\n=== 5. Check exact fillet/chamfer failure at w=40, sag=1e-3, out ===");
    {
        let outline = Outline::Path {
            start: [0., 0.],
            segments: vec![
                Segment::Line { to: [40., 0.] },
                Segment::Line { to: [40., 20.] },
                Segment::Arc { through: [20., 20.001], to: [0., 20.] },
            ],
        };
        let ext = Solid::Extrude { profile: Profile { outlines: vec![outline] }, plane: Plane::Xy, height: 10., both: false };
        let mut eng = MeshEngine::new();
        for (name, s) in [
            ("fillet", Solid::Fillet { solid: ext.clone().into(), radius: 1., edges: vec![[20., 20.001, 10.]] }),
            ("chamfer", Solid::Chamfer { solid: ext.clone().into(), size: 1., edges: vec![[20., 20.001, 10.]] }),
        ] {
            let m = eng.build_within(&s, Duration::from_secs(15)).unwrap();
            println!("  {name}: exact={} vol={:.9} reason={:?}", m.exact, m.volume, m.approximation_reason());
        }
    }
}
