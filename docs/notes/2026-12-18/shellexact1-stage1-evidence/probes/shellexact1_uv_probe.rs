use makepad_csg_brep::curve::curve::p2::CurveKind;
use makepad_csg_brep::geom::attribute::ObjectKey;
use makepad_csg_brep::math::{Point2, Point3, Vec3};
use makepad_csg_brep::surface::surface::SurfaceKind;
use makepad_csg_brep::topology::brep::p1 as brep_p1;
use makepad_csg_brep::topology::edge;
use makepad_csg_brep::topology::face::p1::create_oriented_trim_boundary;
use makepad_csg_brep_model::ops::{self, new_kernel, Body};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::tess;
use makepad_csg_cad::{Shape as CadShape, Sketch};
use makepad_csg_graph::eval::plane_frame;

fn sketch_rect(w: f64, d: f64) -> Sketch {
    Sketch::new(vec![CadShape::Rect {
        center: [0.0, 0.0],
        size: [w, d],
        corner: 0.0,
        chamfer: 0.0,
    }])
}

fn direct_double_loft_shell() -> (makepad_csg_brep::kernel::Kernel, Body) {
    let mut k = new_kernel();
    let (u, v, w) = plane_frame(makepad_csg_graph::Plane::Xz);
    let mk_frame = |at: f64| Frame {
        origin: [w.x * at, w.y * at, w.z * at],
        u: [u.x, u.y, u.z],
        v: [v.x, v.y, v.z],
    };
    let loft = ops::loft(
        &mut k,
        &[
            (sketch_rect(32.0, 16.0), mk_frame(0.0)),
            (sketch_rect(60.0, 30.0), mk_frame(80.0)),
        ],
        1,
    )
    .expect("direct loft");
    let mut loft_mut = loft.clone();
    let top_face = brep_p1::faces(&loft_mut, None)
        .unwrap()
        .into_iter()
        .find(|&f| tess::face_kind(&k, &mut loft_mut, f).unwrap().1.is_some_and(|n| n[1] > 0.99))
        .unwrap();
    let shelled = ops::shell(&mut k, &loft, 4.0, &[top_face]).expect("direct shell");
    (k, shelled)
}

fn curve_kind_str(c: &makepad_csg_brep::curve::curve::Curve) -> String {
    match c.kind() {
        CurveKind::Line(_) => "Line".into(),
        CurveKind::BSpline(_) => {
            let deg = c.degree().unwrap_or(0);
            format!("BSpline(deg={deg})")
        }
        CurveKind::Ellipse(_) => "Ellipse".into(),
        other => format!("Other({:?})", std::mem::discriminant(other)),
    }
}

/// Signed distance in the plane of `face` from `p` to the chord `(a -> b)`,
/// positive if `p` lies to the right of `(a -> b)` wrt outward normal `n` (i.e. outward from face).
fn signed_dev_from_chord(a: Point3, b: Point3, p: Point3, n: Vec3) -> f64 {
    let ab = b - a;
    let len = ab.length();
    let dir = ab / len;
    // If loop is CCW when viewed from +n, outward normal to edge in plane is dir x n
    let out_dir = dir.cross(n);
    (p - a).dot(out_dir)
}

#[test]
fn probe_uv_vs_3d_trims() {
    let (k, mut body) = direct_double_loft_shell();

    println!("=== EDGE INSPECTION (3D curves vs straight line) ===");
    let edges = brep_p1::edges(&body, None).unwrap();
    for e in edges {
        let tol = edge::tolerance(&body, e).unwrap();
        let faces = edge::faces(&body, e, None).unwrap();
        let ivl = edge::interval(&body, e).unwrap();
        let c = edge::curve(&body, e).unwrap().unwrap();
        let p0 = c.evaluate_point(&k, ivl.min()).unwrap();
        let p1 = c.evaluate_point(&k, ivl.max()).unwrap();
        let ab = p1 - p0;
        let len = ab.length();
        let dir = ab / len.max(1e-30);
        let mut max_dev = 0.0_f64;
        for i in 0..=200 {
            let t = ivl.min() + (ivl.max() - ivl.min()) * i as f64 / 200.0;
            let p = c.evaluate_point(&k, t).unwrap();
            let ap = p - p0;
            let proj = ap.dot(dir);
            let perp = ap - dir * proj;
            max_dev = max_dev.max(perp.length());
        }
        if max_dev > 1e-12 || !matches!(c.kind(), CurveKind::Line(_)) {
            println!(
                "edge id={} faces={:?} kind={} tol={tol:.3e} len={len:.6} p0=({:.4},{:.4},{:.4}) p1=({:.4},{:.4},{:.4}) max_3d_dev_from_line={max_dev:.3e}",
                e.index(),
                faces.iter().map(|f| f.index()).collect::<Vec<_>>(),
                curve_kind_str(c),
                p0.x, p0.y, p0.z, p1.x, p1.y, p1.z
            );
        }
    }

    println!("\n=== INNER WALLS: 2D UV TRIM CURVES vs 3D EXACT CHORDS & INDEPENDENT POLYGON INTEGRAL ===");
    let fids = brep_p1::faces(&body, None).unwrap();
    for &f in &fids {
        let fid = f.index();
        if ![7, 8, 9, 11].contains(&fid) {
            continue;
        }
        let (_, norm_opt) = tess::face_kind(&k, &mut body, f).unwrap();
        let n_arr = norm_opt.unwrap();
        let n = Vec3::new(n_arr[0], n_arr[1], n_arr[2]);
        let key_of = |e: makepad_csg_brep::EntityRef| makepad_csg_brep::geom::object::ObjectRef {
            type_code: 0,
            key: ObjectKey(match e {
                makepad_csg_brep::EntityRef::Edgeuse(eu) => u64::from(eu.index()),
                _ => 0,
            }),
        };
        let trims = create_oriented_trim_boundary(&k, &mut body, f, true, true, None, &key_of)
            .unwrap()
            .curves;
        let surf = body.face(f).unwrap().surface.as_ref().unwrap();
        println!("\nFace id={fid} normal=({:.6},{:.6},{:.6})", n.x, n.y, n.z);

        // Compute independent polygon area and volume_z directly from:
        // (A) 4 corner vertices alone (exact trapezoid of corners)
        // (B) dense sampling of S(uv_trim(t)) (exact area enclosed by the 2D UV trim loop!)
        let mut corners = Vec::new();
        let mut dense_pts = Vec::new();
        for (ti, tc) in trims.iter().enumerate() {
            let ivl = tc.natural_interval();
            let uv0 = tc.evaluate_point(&k, ivl.min()).unwrap();
            let uv1 = tc.evaluate_point(&k, ivl.max()).unwrap();
            let p0 = surf.evaluate_point(&k, Point2::new(uv0.x, uv0.y)).unwrap();
            let p1 = surf.evaluate_point(&k, Point2::new(uv1.x, uv1.y)).unwrap();
            corners.push(p0);

            let mut max_abs = 0.0_f64;
            let mut min_s = f64::INFINITY;
            let mut max_s = f64::NEG_INFINITY;
            let mut signed_strip_area = 0.0_f64;
            let steps = 4000usize;
            let mut prev = p0;
            for i in 1..=steps {
                let t = ivl.min() + (ivl.max() - ivl.min()) * i as f64 / steps as f64;
                let uv = tc.evaluate_point(&k, t).unwrap();
                let pt = surf.evaluate_point(&k, Point2::new(uv.x, uv.y)).unwrap();
                dense_pts.push(prev);
                let s = signed_dev_from_chord(p0, p1, pt, n);
                max_abs = max_abs.max(s.abs());
                min_s = min_s.min(s);
                max_s = max_s.max(s);
                // Signed area between chord and curve segment (projected onto plane normal n):
                // Triangle (p0, prev, pt) oriented wrt n
                let tri = (prev - p0).cross(pt - p0).dot(n) * 0.5;
                signed_strip_area += tri;
                prev = pt;
            }
            println!(
                "  trim[{ti}] kind={} len={:.6} p0=({:.6},{:.6},{:.6}) p1=({:.6},{:.6},{:.6})\n    dev_from_chord: max_abs={max_abs:.3e} min={min_s:+.3e} max={max_s:+.3e} strip_area={signed_strip_area:+.12e}",
                curve_kind_str(tc),
                (p1 - p0).length(),
                p0.x, p0.y, p0.z, p1.x, p1.y, p1.z
            );
        }

        // Exact polygon area & vol_z of corners vs dense UV trim loop
        let poly_metrics = |pts: &[Point3]| -> (f64, f64) {
            let o = pts[0];
            let mut area = 0.0;
            let mut vol_z = 0.0;
            for i in 1..pts.len() - 1 {
                let a = pts[i];
                let b = pts[i + 1];
                let cr = (a - o).cross(b - o);
                // Check orientation: area vector magnitude with sign along n
                let s_area = 0.5 * cr.dot(n);
                area += s_area;
                // z * n_z * dA with outward normal = n (cr points along +n or -n depending on loop winding)
                let avg_z = (o.z + a.z + b.z) / 3.0;
                vol_z += avg_z * n.z * s_area;
            }
            (area.abs(), vol_z * area.signum())
        };
        let (c_area, c_vz) = poly_metrics(&corners);
        let (d_area, d_vz) = poly_metrics(&dense_pts);
        println!("  4-corner exact trapezoid: area={c_area:.12} vol_z={c_vz:.12}");
        println!("  dense S(uv_trim) loop:    area={d_area:.12} vol_z={d_vz:.12}");
        println!("  delta (UV loop - chord):  dArea={:+.12e} dVol_z={:+.12e}", d_area - c_area, d_vz - c_vz);

        // Also check each corner's exact distance to the analytical inner cavity corners!
        let a_slope = 7.0 / 40.0;
        let b_slope = 7.0 / 80.0;
        let sa = (1.0_f64 + a_slope * a_slope).sqrt();
        let sb = (1.0_f64 + b_slope * b_slope).sqrt();
        for (ci, c) in corners.iter().enumerate() {
            let x_exp = 16.0 + a_slope * c.y - 4.0 * sa;
            let z_exp = 8.0 + b_slope * c.y - 4.0 * sb;
            println!(
                "  corner[{ci}]: ({:.12}, {:.12}, {:.12})  |x|-x_exp={:+.3e}  |z|-z_exp={:+.3e}",
                c.x, c.y, c.z, c.x.abs() - x_exp, c.z.abs() - z_exp
            );
        }
    }

    // Also inspect the 3D edge curve's own BSpline surface vs UV trim curves on all edgeuses of those 4 edges!
    println!("\n=== CHECKING DIRECT EDGEUSE UV TRIM CURVES ON THE 4 INNER CORNER EDGES ===");
    for e in brep_p1::edges(&body, None).unwrap() {
        let faces = edge::faces(&body, e, None).unwrap();
        let fids: Vec<u32> = faces.iter().map(|f| f.index()).collect();
        if fids.len() == 2 && fids.iter().all(|id| [7, 8, 9, 11].contains(id)) {
            let c3 = edge::curve(&body, e).unwrap().unwrap();
            let ivl = edge::interval(&body, e).unwrap();
            let p0 = c3.evaluate_point(&k, ivl.min()).unwrap();
            let p1 = c3.evaluate_point(&k, ivl.max()).unwrap();
            println!("Inner corner edge id={} faces={:?} 3d_kind={} tol={:.3e}", e.index(), fids, curve_kind_str(c3), edge::tolerance(&body, e).unwrap());
            for &eu in &body.edge(e).unwrap().edgeuses {
                let Some(fu) = makepad_csg_brep::topology::edgeuse::p1::faceuse(&body, eu).unwrap() else { continue };
                let f = body.faceuse(fu).unwrap().face.unwrap();
                let uv_c = body.edgeuse(eu).unwrap().uv_trim_curve.as_ref();
                if let Some(uvc) = uv_c {
                    let surf = body.face(f).unwrap().surface.as_ref().unwrap();
                    let uivl = uvc.natural_interval();
                    let mut max_3d_gap = 0.0_f64;
                    let mut max_line_gap = 0.0_f64;
                    let ab = p1 - p0;
                    let dir = ab / ab.length();
                    for i in 0..=100 {
                        let frac = i as f64 / 100.0;
                        let tu = uivl.min() + (uivl.max() - uivl.min()) * frac;
                        let uv = uvc.evaluate_point(&k, tu).unwrap();
                        let ps = surf.evaluate_point(&k, Point2::new(uv.x, uv.y)).unwrap();
                        // distance from exact 3D straight line between p0 and p1
                        let ap = ps - p0;
                        let perp = ap - dir * ap.dot(dir);
                        max_line_gap = max_line_gap.max(perp.length());
                        // distance from 3D edge curve at same fraction (might be reversed)
                        let t3a = ivl.min() + (ivl.max() - ivl.min()) * frac;
                        let t3b = ivl.max() - (ivl.max() - ivl.min()) * frac;
                        let d_a = (ps - c3.evaluate_point(&k, t3a).unwrap()).length();
                        let d_b = (ps - c3.evaluate_point(&k, t3b).unwrap()).length();
                        max_3d_gap = max_3d_gap.max(d_a.min(d_b));
                    }
                    println!(
                        "  eu={} face={} fu_orient={:?} uv_kind={} max_S(uv)_from_line={max_line_gap:.3e} max_S(uv)_from_3d_edge={max_3d_gap:.3e}",
                        eu.index(), f.index(), body.faceuse(fu).unwrap().orientation, curve_kind_str(uvc),
                    );
                } else {
                    println!("  eu={} face={} uv_trim_curve=None", eu.index(), f.index());
                }
            }
        }
    }
    let _ = SurfaceKind::Plane; // silence unused if any
}

#[test]
fn probe_accuracy_and_bow() {
    use makepad_csg_brep::geom::attribute::{AttributeStore, ObjectKey};
    use makepad_csg_brep::mass::integrator::properties::{
        brep_area, brep_volume, brep_volume_centroid, face_area, face_properties, PropertyAttributes,
    };
    use makepad_csg_brep::mass::integrator::{OdeIntegrator, OdeOptions};
    use makepad_csg_brep::math::BIG_DOUBLE;
    use makepad_csg_brep::query::api_queries::brep_bounding_box;
    use makepad_csg_brep::topology::face::p2::{
        trim_curve_breaks, OdeArea, PrecisePropertyLayout, PPF_ALL,
    };
    use makepad_csg_brep_model::cost::thread_cpu;

    let (k, mut body) = direct_double_loft_shell();
    let fids = brep_p1::faces(&body, None).unwrap();
    let f8 = fids.into_iter().find(|f| f.index() == 8).unwrap();

    // 1. Inspect bow profile at knots and mid-spans of Face 8 trim[1]
    println!("=== BOW PROFILE OF FACE 8 TRIM[1] ===");
    let key_of = |e: makepad_csg_brep::EntityRef| makepad_csg_brep::geom::object::ObjectRef {
        type_code: 0,
        key: ObjectKey(match e {
            makepad_csg_brep::EntityRef::Edgeuse(eu) => u64::from(eu.index()),
            _ => 0,
        }),
    };
    let trims = create_oriented_trim_boundary(&k, &mut body, f8, true, true, None, &key_of)
        .unwrap()
        .curves;
    let (_, norm_opt) = tess::face_kind(&k, &mut body, f8).unwrap();
    let n_arr = norm_opt.unwrap();
    let n = Vec3::new(n_arr[0], n_arr[1], n_arr[2]);
    let surf = body.face(f8).unwrap().surface.as_ref().unwrap();
    let tc = &trims[1];
    let ivl = tc.natural_interval();
    let (knots, _) = tc.knots(&k, Some(&ivl)).unwrap();
    let uv0 = tc.evaluate_point(&k, ivl.min()).unwrap();
    let uv1 = tc.evaluate_point(&k, ivl.max()).unwrap();
    let p0 = surf.evaluate_point(&k, Point2::new(uv0.x, uv0.y)).unwrap();
    let p1 = surf.evaluate_point(&k, Point2::new(uv1.x, uv1.y)).unwrap();
    println!("knots ({}): {:?}", knots.len(), knots);
    for (i, pair) in knots.windows(2).enumerate() {
        let a = pair[0];
        let b = pair[1];
        let m = 0.5 * (a + b);
        let uva = tc.evaluate_point(&k, a).unwrap();
        let uvm = tc.evaluate_point(&k, m).unwrap();
        let pa = surf.evaluate_point(&k, Point2::new(uva.x, uva.y)).unwrap();
        let pm = surf.evaluate_point(&k, Point2::new(uvm.x, uvm.y)).unwrap();
        let da = signed_dev_from_chord(p0, p1, pa, n);
        let dm = signed_dev_from_chord(p0, p1, pm, n);
        println!("  span[{i:2}] t=[{a:.4},{b:.4}] dev(knot)={da:+.3e} dev(mid)={dm:+.3e}");
    }

    // 2. Count exact outer ODE steps and OdeArea evaluations for Face 8 across accuracies
    println!("\n=== FACE 8 (INNER -Z WALL) ACCURACY vs COUNTED WORK & CPU ===");
    let bbox = brep_bounding_box(&k, &mut body, true).unwrap();
    let mid = bbox.mid();
    let sz = bbox.size();
    let est = {
        let d = sz.z.max(sz.x.max(sz.y));
        d * d / 100.0
    };
    let fbox = makepad_csg_brep::query::face::p1::calculate_bounding_box(&k, &body, f8, false).unwrap();
    let origin_distance = fbox.min_distance(&makepad_csg_brep::geom::extent3d::Extent3d::from_point(mid));
    let length = (10.0 * est.sqrt()).max(origin_distance);
    let area_scale = est / 10.0;
    let layout = PrecisePropertyLayout::new(PPF_ALL);
    const POWERS: [u32; 8] = [1, 2, 2, 2, 2, 3, 3, 3];
    let mut scale = vec![BIG_DOUBLE; layout.num_components];
    scale[0] = area_scale;
    scale[layout.volume - 1] = area_scale * length;
    for (&index, &power) in layout.moments.iter().zip(POWERS.iter()) {
        if index == 0 { continue; }
        let ms = area_scale * length.powf(f64::from(power));
        for cc in 0..3 { scale[index - 1 + cc] = ms; }
    }
    // base_v = lowest v of trims (WR-563)
    let base_v = trims.iter().map(|t| {
        let iv = t.natural_interval();
        t.evaluate_point(&k, iv.min()).unwrap().y.min(t.evaluate_point(&k, iv.max()).unwrap().y)
    }).fold(f64::INFINITY, f64::min);

    let (fu, _) = tess::material_use(&body, f8).unwrap();
    let orient = body.faceuse(fu).unwrap().orientation;

    println!("acc\tf8_area\tf8_vol_z\touter_good\touter_red\touter_evals\tf8_cpu_ms\tbody_vol\tbody_area\tbody_cpu_ms");
    let store = AttributeStore::default();
    let attrs = PropertyAttributes { store: &store, key_of: &|_| ObjectKey(0) };
    for &acc in &[1e-3, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 1e-13] {
        // Count outer steps & evals on face 8 using exact same loop as boundary_properties
        let mut good = 0u32;
        let mut reduced = 0u32;
        let mut evals = 0u64;
        let mut ok_count = true;
        {
            let surf = body.face(f8).unwrap().surface.as_ref().unwrap();
            for tc in &trims {
                let eval = OdeArea {
                    kernel: &k,
                    surface: surf,
                    uv_curve: tc,
                    min_v: base_v,
                    iso_curve_accuracy: acc / 10.0,
                    y_scale: &scale,
                    origin: mid,
                    face_thickness: 0.0,
                    layout: &layout,
                };
                let brks = trim_curve_breaks(&k, tc, surf).unwrap();
                let mut span_y = vec![0.0; layout.num_components];
                let mut scratch = vec![0.0; layout.num_components + 1];
                for pair in brks.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    if !(b > a) { continue; }
                    let mut st = Err(());
                    for divisor in [2.0, 8.0, 64.0, 512.0, 4096.0] {
                        let r = OdeIntegrator::default().integrate(
                            &mut span_y,
                            a,
                            b,
                            OdeOptions {
                                accuracy: acc / 10.0,
                                initial_step: (b - a) / divisor,
                                minimum_step: 0.0,
                                scale: Some(&scale),
                            },
                            |t, _, dy| {
                                evals += 1;
                                scratch[0] = 0.0;
                                for (s, d) in scratch.iter_mut().skip(1).zip(dy.iter()) { *s = *d; }
                                eval.evaluate(&k, t, &mut scratch)?;
                                for (d, v) in dy.iter_mut().zip(scratch.iter().skip(1)) { *d = *v; }
                                Ok(())
                            },
                        );
                        if let Ok(c) = r {
                            if c.good + c.reduced > 0 {
                                good += c.good;
                                reduced += c.reduced;
                                st = Ok(());
                                break;
                            }
                        }
                    }
                    if st.is_err() { ok_count = false; break; }
                }
            }
        }
        // Time face_properties and full body volume_area
        let t0 = thread_cpu();
        let fp = face_properties(&k, &mut body, f8, orient, acc, mid, est, 0.0, PPF_ALL);
        let t1 = thread_cpu();
        let bv = brep_volume(&k, &mut body, acc, &attrs);
        let ba = brep_area(&k, &mut body, acc);
        let t2 = thread_cpu();
        let _ = (face_area, brep_volume_centroid);
        println!(
            "{acc:.0e}\t{}\t{}\t{}{}\t{}\t{}\t{:.3}\t{}\t{}\t{:.3}",
            fp.as_ref().map_or_else(|_| "ERR".into(), |p| format!("{:.12}", p.area)),
            fp.as_ref().map_or_else(|_| "ERR".into(), |p| format!("{:.12}", p.volume)),
            good,
            if ok_count { "" } else { "*" },
            reduced,
            evals,
            (t1 - t0) as f64 / 1e6,
            bv.as_ref().map_or_else(|_| "ERR".into(), |v| format!("{v:.12}")),
            ba.as_ref().map_or_else(|_| "ERR".into(), |a| format!("{a:.12}")),
            (t2 - t1) as f64 / 1e6,
        );
    }
}
