//! Stage-1 measurement probe for `chamfersize1` (Questions 1 and 3).
//! Measures exact and mesh chamfer geometry on flat-face angles (60, 90, 120, 135 deg)
//! and on curved / varying-angle edges directly in the kernel and through solid-engine.

use makepad_csg_brep::surface::surface::{p4::NoObject, Surface, SurfaceKind};
use makepad_csg_brep::topology::{brep, edge, face, EdgeId};
use makepad_csg_brep_model::{ops, profile::Frame, query, tess};
use makepad_csg_cad::{Shape, Sketch};
use solid_engine::*;
use std::f64::consts::PI;

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}
fn unit3(a: [f64; 3]) -> [f64; 3] {
    let l = len3(a).max(1e-30);
    [a[0] / l, a[1] / l, a[2] / l]
}

fn surface_kind_name(s: &Surface) -> &'static str {
    match s.kind() {
        SurfaceKind::Plane(_) => "Plane",
        SurfaceKind::Cone(_) => "Cone",
        SurfaceKind::Sphere(_) => "Sphere",
        SurfaceKind::Torus(_) => "Torus",
        SurfaceKind::BSpline(_) => "BSpline",
        SurfaceKind::OffsetSurface(_) => "OffsetSurface",
        SurfaceKind::SurfOfRevolution(_) => "SurfOfRevolution",
        SurfaceKind::SurfOfExtrusion(_) => "SurfOfExtrusion",
        SurfaceKind::CurveBounded(_) => "CurveBounded",
        SurfaceKind::Step(_) => "Step",
        SurfaceKind::SrfInVolume(_) => "SrfInVolume",
    }
}

/// Dihedral interior solid angle (in degrees, 0..360) at parameter `t` along `eid`.
/// Uses unitized oriented outward normals of the two incident faces and convexity from `tess::edge_is_convex`.
fn edge_dihedral_at(
    k: &makepad_csg_brep::kernel::Kernel,
    b: &mut ops::Body,
    eid: EdgeId,
    t: f64,
) -> Option<(f64, [f64; 3], [f64; 3], [f64; 3], bool)> {
    let curve = (*edge::curve(b, eid).ok()??).clone();
    let pt = curve.evaluate_point(k, t).ok()?;
    let faces = edge::faces(b, eid, None).ok()?;
    if faces.len() != 2 {
        return None;
    }
    let mut normals = Vec::with_capacity(2);
    for &fid in &faces {
        let fdata = b.face(fid).ok()?;
        let surf = fdata.surface.as_ref()?;
        let drop = surf
            .drop_point::<NoObject>(k, pt, &fdata.uv_domain, &Default::default())
            .ok()?;
        let n = tess::oriented_normal(k, b, fid, drop.result_uv).ok()?;
        normals.push(unit3([n.x, n.y, n.z]));
    }
    let (convex, _smooth) = tess::edge_is_convex(k, b, eid).ok()?;
    let c = dot3(normals[0], normals[1]).clamp(-1.0, 1.0);
    let ext_turn = c.acos(); // angle between outward normals
    let interior_rad = if convex {
        PI - ext_turn
    } else {
        PI + ext_turn
    };
    Some((
        interior_rad.to_degrees(),
        [pt.x, pt.y, pt.z],
        normals[0],
        normals[1],
        convex,
    ))
}

/// Build parallelogram prism in XZ (extruded +Y by height) with interior angle `angle_deg` at (0, y, 0).
fn wedge_solid(angle_deg: f64, side: f64, height: f64) -> Solid {
    let rad = angle_deg.to_radians();
    let p0 = [0.0, 0.0];
    let p1 = [side, 0.0];
    let p2 = [side + side * rad.cos(), side * rad.sin()];
    let p3 = [side * rad.cos(), side * rad.sin()];
    let outline = Outline::Path {
        start: p0,
        segments: [p1, p2, p3, p0]
            .into_iter()
            .map(|to| Segment::Line { to })
            .collect(),
    };
    Solid::Extrude {
        profile: Profile {
            outlines: vec![outline],
        },
        plane: Plane::Xz,
        height,
        both: false,
    }
}

/// Build the same parallelogram prism directly in the B-rep kernel.
fn wedge_brep(
    k: &mut makepad_csg_brep::kernel::Kernel,
    angle_deg: f64,
    side: f64,
    height: f64,
) -> ops::Body {
    let rad = angle_deg.to_radians();
    let pts = [
        [0.0, 0.0],
        [side, 0.0],
        [side + side * rad.cos(), side * rad.sin()],
        [side * rad.cos(), side * rad.sin()],
    ];
    let sk = Sketch::new(vec![Shape::Polygon {
        points: pts.to_vec(),
        fillet: 0.0,
    }]);
    let frame = Frame {
        origin: [0.0, 0.0, 0.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 0.0, -1.0],
    };
    ops::extrude(k, &sk, &frame, [0.0, 1.0, 0.0], height).expect("wedge extrude")
}

/// Concave L/notch prism with reflex gap angle `gap_deg` (solid interior angle = 360 - gap_deg) at (0, y, 0).
fn concave_wedge_solid(gap_deg: f64, arm: f64, thick: f64, height: f64) -> Solid {
    let rad = gap_deg.to_radians();
    let u = [1.0, 0.0];
    let v = [rad.cos(), rad.sin()];
    let p0 = [0.0, 0.0];
    let p1 = [arm * v[0], arm * v[1]];
    let p2 = [p1[0] - thick * rad.sin(), p1[1] + thick * rad.cos()];
    let p3 = [-thick, -thick];
    let p4 = [arm, -thick];
    let p5 = [arm * u[0], arm * u[1]];
    let outline = Outline::Path {
        start: p0,
        segments: [p1, p2, p3, p4, p5, p0]
            .into_iter()
            .map(|to| Segment::Line { to })
            .collect(),
    };
    Solid::Extrude {
        profile: Profile {
            outlines: vec![outline],
        },
        plane: Plane::Xz,
        height,
        both: false,
    }
}

fn mesh_setbacks_at_origin_y(mesh: &Mesh, angle_deg: f64) -> Option<(f64, f64)> {
    let rad = angle_deg.to_radians();
    // Plane::Xz maps 2D (u, v) -> 3D (u, 0, -v) (or +v); detect from mesh vertices near y=0
    let mut sign_z = -1.0_f64;
    let mut max_pos_z = 0.0_f64;
    let mut max_neg_z = 0.0_f64;
    for p in &mesh.positions {
        max_pos_z = max_pos_z.max(f64::from(p[2]));
        max_neg_z = max_neg_z.max(-f64::from(p[2]));
    }
    if max_pos_z > max_neg_z {
        sign_z = 1.0;
    }
    let dir1 = [1.0, 0.0, 0.0];
    let dir2 = [rad.cos(), 0.0, sign_z * rad.sin()];
    let bis = unit3([-(dir1[0] + dir2[0]), 0.0, -(dir1[2] + dir2[2])]);
    let mut d1_vals = Vec::new();
    let mut d2_vals = Vec::new();
    for tri in mesh.indices.chunks_exact(3) {
        let pts = [
            mesh.positions[tri[0] as usize].map(f64::from),
            mesh.positions[tri[1] as usize].map(f64::from),
            mesh.positions[tri[2] as usize].map(f64::from),
        ];
        let e1 = sub3(pts[1], pts[0]);
        let e2 = sub3(pts[2], pts[0]);
        let n = unit3([
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ]);
        if dot3(n, bis) < 0.999 {
            continue;
        }
        for p in pts {
            let p_xz = [p[0], 0.0, p[2]];
            let dist_to_face1 = p_xz[2].abs();
            let proj2 = dot3(p_xz, dir2);
            let perp2 = len3(sub3(p_xz, [dir2[0] * proj2, 0.0, dir2[2] * proj2]));
            if dist_to_face1 < 1e-4 && p_xz[0] > 1e-3 && p_xz[0] < 10.0 {
                d1_vals.push(p_xz[0]);
            }
            if perp2 < 1e-4 && proj2 > 1e-3 && proj2 < 10.0 {
                d2_vals.push(proj2);
            }
        }
    }
    if d1_vals.is_empty() || d2_vals.is_empty() {
        return None;
    }
    let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    Some((avg(&d1_vals), avg(&d2_vals)))
}

#[test]
fn q1_flat_face_angles_probe() {
    let size = 2.0;
    let height = 20.0;
    let side = 30.0;
    let mut exact_eng = MeshEngine::new();
    let mut mesh_eng = MeshEngine::mesh_only();

    println!("\n=== Q1: CONVEX FLAT-FACE EDGES (Size = {size} mm, H = {height} mm) ===");
    println!(
        "angle_deg\talpha_brep\tbrep_d1\tbrep_d2\thand_ball_s\thand_face_s\tbrep_dV\texact_dV\thand_ball_dV\thand_face_dV\tmesh_d1\tmesh_d2\tmesh_dV\tchamfer_surface"
    );

    for angle_deg in [60.0_f64, 90.0, 120.0, 135.0] {
        let rad = angle_deg.to_radians();
        let hand_v0 = side * side * rad.sin() * height;
        let hand_face_s = size;
        let hand_ball_s = size / (rad / 2.0).tan();
        let hand_face_dv = 0.5 * hand_face_s * hand_face_s * rad.sin() * height;
        let hand_ball_dv = 0.5 * hand_ball_s * hand_ball_s * rad.sin() * height;

        // 1) Direct kernel B-rep measurement (f64 precision)
        let mut k = ops::new_kernel();
        let mut b = wedge_brep(&mut k, angle_deg, side, height);
        let (v0_brep, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
        let all_edges = query::edges(&k, &mut b).unwrap();
        let target_edge = all_edges
            .iter()
            .find(|e| {
                e.mid[0].abs() < 1e-6
                    && e.mid[2].abs() < 1e-6
                    && (e.mid[1] - height * 0.5).abs() < 1e-6
            })
            .expect("target edge at origin");
        let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&b, target_edge.id).unwrap();
        let t_mid = 0.5 * (ivl.min() + ivl.max());
        let (alpha_brep, _, _, _, _) = edge_dihedral_at(&k, &mut b, target_edge.id, t_mid).unwrap();

        ops::chamfer(&mut k, &mut b, &[target_edge.id], size).expect("brep chamfer");
        let (v1_brep, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
        let brep_dv = v0_brep - v1_brep;

        // Find the chamfer face: normal perpendicular to Y and aligned with outward bisector -(dir1 + dir2)
        let dir1 = [1.0, 0.0, 0.0];
        let dir2 = [rad.cos(), 0.0, -rad.sin()]; // Frame v = (0, 0, -1)
        let bis = unit3([-(dir1[0] + dir2[0]), 0.0, -(dir1[2] + dir2[2])]);
        let after_faces = brep::p1::faces(&b, None).unwrap();
        let cf = after_faces
            .into_iter()
            .max_by(|&a, &c| {
                let score = |fid| {
                    let fd = b.face(fid).unwrap();
                    let n = tess::oriented_normal(&k, &b, fid, fd.uv_domain.mid()).unwrap();
                    dot3(unit3([n.x, n.y, n.z]), bis)
                };
                score(a).total_cmp(&score(c))
            })
            .expect("chamfer face");
        let surf_kind = b
            .face(cf)
            .unwrap()
            .surface
            .as_ref()
            .map(surface_kind_name)
            .unwrap_or("None");

        let f_edges = face::p4::edges(&b, cf, None, false, None).unwrap();
        let mut d1s = Vec::new();
        let mut d2s = Vec::new();
        for eid in f_edges {
            let e_ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&b, eid).unwrap();
            let crv = (*edge::curve(&b, eid).unwrap().unwrap()).clone();
            for t in [e_ivl.min(), 0.5 * (e_ivl.min() + e_ivl.max()), e_ivl.max()] {
                let p = crv.evaluate_point(&k, t).unwrap();
                let pxz = [p.x, 0.0, p.z];
                let perp1 = pxz[2].abs();
                let proj2 = dot3(pxz, dir2);
                let perp2 = len3(sub3(pxz, [dir2[0] * proj2, 0.0, dir2[2] * proj2]));
                if perp1 < 1e-6 && pxz[0] > 1e-6 {
                    d1s.push(pxz[0]);
                }
                if perp2 < 1e-6 && proj2 > 1e-6 {
                    d2s.push(proj2);
                }
            }
        }
        let brep_d1 = d1s.iter().sum::<f64>() / d1s.len() as f64;
        let brep_d2 = d2s.iter().sum::<f64>() / d2s.len() as f64;
        for &d in &d1s {
            assert!((d - brep_d1).abs() < 1e-7);
        }
        for &d in &d2s {
            assert!((d - brep_d2).abs() < 1e-7);
        }

        // 2) solid-engine exact build
        let base = wedge_solid(angle_deg, side, height);
        let ch = Solid::Chamfer {
            solid: Box::new(base.clone()),
            size,
            edges: vec![[0.0, height * 0.5, 0.0]],
        };
        let exact_base = exact_eng.build(&base).expect("exact base");
        assert!(exact_base.exact);
        assert!((exact_base.volume - hand_v0).abs() < 1e-6);
        let exact_ch = exact_eng.build(&ch).expect("exact chamfer");
        assert!(exact_ch.exact, "expected exact chamfer at {angle_deg} deg");
        let exact_dv = exact_base.volume - exact_ch.volume;

        // 3) solid-engine mesh build
        let mesh_base = mesh_eng.build(&base).expect("mesh base");
        let mesh_ch = mesh_eng.build(&ch).expect("mesh chamfer");
        assert!(!mesh_ch.exact);
        let mesh_dv = mesh_base.volume - mesh_ch.volume;
        let (mesh_d1, mesh_d2) =
            mesh_setbacks_at_origin_y(&mesh_ch, angle_deg).unwrap_or((f64::NAN, f64::NAN));

        println!(
            "{angle_deg:.1}\t{alpha_brep:.6}\t{brep_d1:.9}\t{brep_d2:.9}\t{hand_ball_s:.9}\t{hand_face_s:.9}\t{brep_dv:.9}\t{exact_dv:.9}\t{hand_ball_dv:.9}\t{hand_face_dv:.9}\t{mesh_d1:.6}\t{mesh_d2:.6}\t{mesh_dv:.6}\t{surf_kind}"
        );
    }

    // Bonus check: concave (reflex) edges
    println!("\n=== Q1 BONUS: CONCAVE (REFLEX) FLAT-FACE EDGES (Size = {size} mm, H = {height} mm) ===");
    println!("gap_deg\tsolid_deg\texact\texact_dV_added\thand_ball_dV\thand_face_dV\tmesh_dV_added");
    for gap_deg in [60.0_f64, 90.0, 120.0, 135.0] {
        let rad = gap_deg.to_radians();
        let hand_face_dv = 0.5 * size * size * rad.sin() * height;
        let s_ball = size / (rad / 2.0).tan();
        let hand_ball_dv = 0.5 * s_ball * s_ball * rad.sin() * height;
        let base = concave_wedge_solid(gap_deg, 25.0, 12.0, height);
        let ch = Solid::Chamfer {
            solid: Box::new(base.clone()),
            size,
            edges: vec![[0.0, height * 0.5, 0.0]],
        };
        let eb = exact_eng.build(&base).expect("concave base");
        let ec = exact_eng.build(&ch);
        let mb = mesh_eng.build(&base).expect("concave mesh base");
        let mc = mesh_eng.build(&ch);
        match ec {
            Ok(m) => {
                let mdv = mc.map(|mm| mm.volume - mb.volume).unwrap_or(f64::NAN);
                println!(
                    "{gap_deg:.1}\t{:.1}\t{}\t{:.9}\t{:.9}\t{:.9}\t{:.6}",
                    360.0 - gap_deg,
                    m.exact,
                    m.volume - eb.volume,
                    hand_ball_dv,
                    hand_face_dv,
                    mdv
                );
            }
            Err(e) => {
                println!("{gap_deg:.1}\t{:.1}\tERR: {}", 360.0 - gap_deg, e.message);
            }
        }
    }
}

/// Inspect the actual newly-created chamfer face(s) by excluding faces whose interior point lies on any original face's surface.
fn inspect_chamfer_rails_multi(
    k: &makepad_csg_brep::kernel::Kernel,
    orig_body: &mut ops::Body,
    orig_edges: &[EdgeId],
    chamfered: &mut ops::Body,
    size: f64,
) {
    // Collect original face surfaces
    let orig_all_faces: Vec<_> = brep::p1::faces(orig_body, None)
        .unwrap()
        .into_iter()
        .filter_map(|fid| {
            let fd = orig_body.face(fid).ok()?;
            Some((fd.surface.as_ref()?.clone(), fd.uv_domain))
        })
        .collect();

    // Collect original curves of the chamfered edge chain
    let orig_curves: Vec<_> = orig_edges
        .iter()
        .map(|&eid| {
            let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(orig_body, eid).unwrap();
            let crv = (*edge::curve(orig_body, eid).unwrap().unwrap()).clone();
            (eid, crv, ivl)
        })
        .collect();

    // Two surfaces adjacent to the first original edge
    let adj_faces = edge::faces(orig_body, orig_edges[0], None).unwrap();
    let f0_surf = orig_body.face(adj_faces[0]).unwrap().surface.as_ref().unwrap().clone();
    let f0_dom = orig_body.face(adj_faces[0]).unwrap().uv_domain;
    let f1_surf = orig_body.face(adj_faces[1]).unwrap().surface.as_ref().unwrap().clone();
    let f1_dom = orig_body.face(adj_faces[1]).unwrap().uv_domain;

    let dist_to_surf = |p: makepad_csg_brep::math::Point3, s: &Surface, dom: &_| {
        s.drop_point::<NoObject>(k, p, dom, &Default::default())
            .ok()
            .and_then(|r| s.evaluate_point(k, r.result_uv).ok())
            .map(|q| (p - q).length())
            .unwrap_or(f64::INFINITY)
    };

    // Find faces in `chamfered` whose mid-point does NOT lie on any original face
    let mut chamfer_faces = Vec::new();
    for fid in brep::p1::faces(chamfered, None).unwrap() {
        let fd = chamfered.face(fid).unwrap();
        let Some(surf) = fd.surface.as_ref() else { continue };
        let Ok(mid) = surf.evaluate_point(k, fd.uv_domain.mid()) else { continue };
        let on_orig = orig_all_faces.iter().any(|(os, odom)| dist_to_surf(mid, os, odom) < 1e-4);
        if !on_orig {
            chamfer_faces.push(fid);
        }
    }
    println!("  chamfer faces found: {}", chamfer_faces.len());
    for &cf in &chamfer_faces {
        let skind = chamfered
            .face(cf)
            .unwrap()
            .surface
            .as_ref()
            .map(surface_kind_name)
            .unwrap_or("None");
        println!("  face {cf:?}: surface = {skind}");
        let f_edges = face::p4::edges(chamfered, cf, None, false, None).unwrap();
        for eid in f_edges {
            let Ok(e_ivl) = makepad_csg_brep::query::api_queries::edge_parameter_range(chamfered, eid) else { continue };
            let Some(crv) = edge::curve(chamfered, eid).ok().flatten().cloned() else { continue };
            let mut on_f0 = 0;
            let mut on_f1 = 0;
            let mut samples = Vec::new();
            for i in 0..=4 {
                let u = e_ivl.min() + (e_ivl.max() - e_ivl.min()) * (i as f64 / 4.0);
                let p = crv.evaluate_point(k, u).unwrap();
                if dist_to_surf(p, &f0_surf, &f0_dom) < 1e-3 {
                    on_f0 += 1;
                }
                if dist_to_surf(p, &f1_surf, &f1_dom) < 1e-3 {
                    on_f1 += 1;
                }
                // Closest point across all edges in orig_curves
                let mut best = (orig_curves[0].0, orig_curves[0].2.min(), f64::INFINITY);
                for (oeid, ocrv, oivl) in &orig_curves {
                    let n = 200;
                    let mut lt = oivl.min();
                    let mut ld = f64::INFINITY;
                    for j in 0..=n {
                        let t = oivl.min() + (oivl.max() - oivl.min()) * (j as f64 / n as f64);
                        let q = ocrv.evaluate_point(k, t).unwrap();
                        let d = (p - q).length();
                        if d < ld {
                            ld = d;
                            lt = t;
                        }
                    }
                    let step = (oivl.max() - oivl.min()) / n as f64;
                    let mut lo = (lt - step).max(oivl.min());
                    let mut hi = (lt + step).min(oivl.max());
                    for _ in 0..35 {
                        let m1 = lo + (hi - lo) / 3.0;
                        let m2 = hi - (hi - lo) / 3.0;
                        let d1m = (p - ocrv.evaluate_point(k, m1).unwrap()).length();
                        let d2m = (p - ocrv.evaluate_point(k, m2).unwrap()).length();
                        if d1m < d2m {
                            hi = m2;
                        } else {
                            lo = m1;
                        }
                    }
                    let t_ref = 0.5 * (lo + hi);
                    let d_ref = (p - ocrv.evaluate_point(k, t_ref).unwrap()).length();
                    if d_ref < best.2 {
                        best = (*oeid, t_ref, d_ref);
                    }
                }
                let (alpha, convex) = edge_dihedral_at(k, orig_body, best.0, best.1)
                    .map(|x| (x.0, x.4))
                    .unwrap_or((f64::NAN, true));
                let eff_alpha = if convex { alpha } else { 360.0 - alpha };
                let ball_s = size / (eff_alpha.to_radians() / 2.0).tan();
                samples.push((i, [p.x, p.y, p.z], alpha, eff_alpha, best.2, ball_s));
            }
            if on_f0 >= 4 || on_f1 >= 4 {
                let which = if on_f0 >= 4 && on_f1 < 4 {
                    format!("rail on face0 ({})", surface_kind_name(&f0_surf))
                } else if on_f1 >= 4 && on_f0 < 4 {
                    format!("rail on face1 ({})", surface_kind_name(&f1_surf))
                } else {
                    format!("rail on both? (f0={on_f0}, f1={on_f1})")
                };
                println!("    edge {eid:?} [{which}]:");
                for (i, pt, alpha, eff_a, dist, ball_s) in samples {
                    println!(
                        "      s{i}: p=({:.3},{:.3},{:.3}) alpha={alpha:.3}° (eff={eff_a:.3}°) dist={dist:.6} R/tan(a/2)={ball_s:.6} size={size:.3}",
                        pt[0], pt[1], pt[2]
                    );
                }
            }
        }
    }
}

#[test]
fn q3_curved_and_varying_angle_probe() {
    let mut exact_eng = MeshEngine::new();
    println!("\n=== Q3: CURVED AND VARYING-ANGLE EDGES ===");

    // Case 3.1 & 3.2: Frustum bottom rim (acute ~63.435 deg) and top rim (obtuse ~116.565 deg)
    for (label, pick_y, expected_r) in [
        ("3.1 Frustum bottom rim (flat vs cone, constant acute ~63.435 deg)", -10.0, 20.0),
        ("3.2 Frustum top rim (flat vs cone, constant obtuse ~116.565 deg)", 10.0, 10.0),
    ] {
        println!("\n--- {label} ---");
        let size = 2.0;
        let mut k = ops::new_kernel();
        let mut orig = ops::make_cone(&mut k, 20.0, 10.0, 20.0).unwrap();
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let edges = query::edges(&k, &mut orig).unwrap();
        let eid = edges
            .iter()
            .find(|e| (e.mid[1] - pick_y).abs() < 1e-3 && e.shape == query::EdgeShape::Circle)
            .expect("frustum rim edge")
            .id;
        let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&orig, eid).unwrap();
        let (a0, _, _, _, _) = edge_dihedral_at(&k, &mut orig, eid, ivl.min()).unwrap();
        let (a1, _, _, _, _) = edge_dihedral_at(&k, &mut orig, eid, 0.5 * (ivl.min() + ivl.max())).unwrap();
        println!("  orig edge {eid:?}: dihedral start={a0:.6}°, mid={a1:.6}°, V0={v0:.6}");
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        match ops::chamfer(&mut k, &mut b, &[eid], size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer: OK  V1={v1:.6}  dV={:.6}", v0 - v1);
                inspect_chamfer_rails_multi(&k, &mut orig, &[eid], &mut b, size);
            }
            Err(e) => println!("  kernel ops::chamfer: ERR = {e}"),
        }
        let solid = Solid::Chamfer {
            solid: Box::new(Solid::Cylinder {
                radius: 20.0,
                top_radius: 10.0,
                height: 20.0,
            }),
            size,
            edges: vec![[expected_r, pick_y, 0.0]],
        };
        match exact_eng.build(&solid) {
            Ok(m) => println!("  solid-engine: exact={} volume={:.6} dV={:.6}", m.exact, m.volume, v0 - m.volume),
            Err(e) => println!("  solid-engine: ERR = {}", e.message),
        }
    }

    // Case 3.3: Tilted flat plane cutting a cylinder (elliptical edge, angle varies 60..120 deg)
    {
        println!("\n--- 3.3 Cylinder cut by 30-deg tilted plane (curved ellipse, angle varies 60..120 deg) ---");
        let size = 2.0;
        let mut k = ops::new_kernel();
        let cyl = ops::make_cylinder(&mut k, 20.0, 40.0).unwrap();
        let mut cutter = ops::make_box(&mut k, [100.0, 40.0, 100.0]).unwrap();
        let (s30, c30) = (30.0_f64).to_radians().sin_cos();
        ops::place(&mut k, &mut cutter, [20.0 * s30, 20.0 * c30, 0.0], [0.0, 0.0, -30.0]).unwrap();
        let mut orig = ops::boolean(&mut k, ops::BoolMode::Difference, cyl, cutter).unwrap();
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let edges = query::edges(&k, &mut orig).unwrap();
        let ell_edges: Vec<_> = edges
            .iter()
            .filter(|e| (e.mid[1] + 20.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
            .collect();
        let ell_ids: Vec<EdgeId> = ell_edges.iter().map(|e| e.id).collect();
        let mut amin = f64::INFINITY;
        let mut amax = f64::NEG_INFINITY;
        for &eid in &ell_ids {
            let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&orig, eid).unwrap();
            for i in 0..=20 {
                let t = ivl.min() + (ivl.max() - ivl.min()) * (i as f64 / 20.0);
                if let Some((a, _, _, _, _)) = edge_dihedral_at(&k, &mut orig, eid, t) {
                    amin = amin.min(a);
                    amax = amax.max(a);
                }
            }
        }
        println!("  orig ellipse chain ({} edges): {ell_ids:?}, angle range [{amin:.4}°, {amax:.4}°], V0={v0:.6}", ell_ids.len());
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        let b_ell_ids: Vec<EdgeId> = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .filter(|e| (e.mid[1] + 20.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
            .map(|e| e.id)
            .collect();
        match ops::chamfer(&mut k, &mut b, &b_ell_ids, size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer (full chain): OK  V1={v1:.6}  dV={:.6}", v0 - v1);
                inspect_chamfer_rails_multi(&k, &mut orig, &ell_ids, &mut b, size);
            }
            Err(e) => println!("  kernel ops::chamfer (full chain): ERR = {e}"),
        }
        let base_solid = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Cylinder {
                radius: 20.0,
                top_radius: 20.0,
                height: 40.0,
            }),
            tools: vec![Solid::Placed {
                solid: Box::new(Solid::Box {
                    size: [100.0, 40.0, 100.0],
                }),
                position: [20.0 * s30, 20.0 * c30, 0.0],
                rotation: [0.0, 0.0, -30.0],
            }],
        };
        let solid = Solid::Chamfer {
            solid: Box::new(base_solid),
            size,
            edges: vec![ell_edges[0].mid],
        };
        match exact_eng.build(&solid) {
            Ok(m) => println!("  solid-engine: exact={} volume={:.6} dV={:.6}", m.exact, m.volume, v0 - m.volume),
            Err(e) => println!("  solid-engine: ERR = {}", e.message),
        }
    }

    // Case 3.4: Tilted flat plane cutting a cone (flat face vs cone, angle varies along curved ellipse)
    {
        println!("\n--- 3.4 Cone cut by 15-deg tilted plane (flat vs cone, angle varies along curved ellipse) ---");
        let size = 2.0;
        let mut k = ops::new_kernel();
        let cone = ops::make_cone(&mut k, 25.0, 8.0, 34.0).unwrap();
        let mut cutter = ops::make_box(&mut k, [100.0, 40.0, 100.0]).unwrap();
        let (s15, c15) = (15.0_f64).to_radians().sin_cos();
        ops::place(&mut k, &mut cutter, [20.0 * s15, 20.0 * c15 + 2.0, 0.0], [0.0, 0.0, -15.0]).unwrap();
        let mut orig = ops::boolean(&mut k, ops::BoolMode::Difference, cone, cutter).unwrap();
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let edges = query::edges(&k, &mut orig).unwrap();
        let ell_edges: Vec<_> = edges
            .iter()
            .filter(|e| (e.mid[1] + 17.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
            .collect();
        let ell_ids: Vec<EdgeId> = ell_edges.iter().map(|e| e.id).collect();
        let mut amin = f64::INFINITY;
        let mut amax = f64::NEG_INFINITY;
        for &eid in &ell_ids {
            let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&orig, eid).unwrap();
            for i in 0..=20 {
                let t = ivl.min() + (ivl.max() - ivl.min()) * (i as f64 / 20.0);
                if let Some((a, _, _, _, _)) = edge_dihedral_at(&k, &mut orig, eid, t) {
                    amin = amin.min(a);
                    amax = amax.max(a);
                }
            }
        }
        println!("  orig cone-plane chain ({} edges): {ell_ids:?}, angle range [{amin:.4}°, {amax:.4}°], V0={v0:.6}", ell_ids.len());
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        let b_ell_ids: Vec<EdgeId> = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .filter(|e| (e.mid[1] + 17.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
            .map(|e| e.id)
            .collect();
        match ops::chamfer(&mut k, &mut b, &b_ell_ids, size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer (full chain): OK  V1={v1:.6}  dV={:.6}", v0 - v1);
                inspect_chamfer_rails_multi(&k, &mut orig, &ell_ids, &mut b, size);
            }
            Err(e) => println!("  kernel ops::chamfer (full chain): ERR = {e}"),
        }
        let base_solid = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Cylinder {
                radius: 25.0,
                top_radius: 8.0,
                height: 34.0,
            }),
            tools: vec![Solid::Placed {
                solid: Box::new(Solid::Box {
                    size: [100.0, 40.0, 100.0],
                }),
                position: [20.0 * s15, 20.0 * c15 + 2.0, 0.0],
                rotation: [0.0, 0.0, -15.0],
            }],
        };
        let solid = Solid::Chamfer {
            solid: Box::new(base_solid),
            size,
            edges: vec![ell_edges[0].mid],
        };
        match exact_eng.build(&solid) {
            Ok(m) => println!("  solid-engine: exact={} volume={:.6} dV={:.6}", m.exact, m.volume, v0 - m.volume),
            Err(e) => println!("  solid-engine: ERR = {}", e.message),
        }
    }

    // Case 3.5: Twisted square-to-square Loft (flat cap vs ruled twisted lofted face, straight edge with varying angle)
    {
        println!("\n--- 3.5 Twisted square-to-square Loft (flat cap vs twisted lofted face, straight edge with varying angle) ---");
        let size = 2.0;
        let mut k = ops::new_kernel();
        let sk0 = Sketch::new(vec![Shape::Polygon {
            points: vec![[-15.0, -15.0], [15.0, -15.0], [15.0, 15.0], [-15.0, 15.0]],
            fillet: 0.0,
        }]);
        let f0 = Frame {
            origin: [0.0, 0.0, 0.0],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
        };
        let (s20, c20) = (20.0_f64).to_radians().sin_cos();
        let rot = |p: [f64; 2]| [p[0] * c20 - p[1] * s20, p[0] * s20 + p[1] * c20];
        let sk1 = Sketch::new(vec![Shape::Polygon {
            points: vec![
                rot([-15.0, -15.0]),
                rot([15.0, -15.0]),
                rot([15.0, 15.0]),
                rot([-15.0, 15.0]),
            ],
            fillet: 0.0,
        }]);
        let f1 = Frame {
            origin: [0.0, 25.0, 0.0],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
        };
        let mut orig = ops::loft(&mut k, &[(sk0, f0), (sk1, f1)], 1).expect("twisted loft");
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let edges = query::edges(&k, &mut orig).unwrap();
        let bot = edges
            .iter()
            .find(|e| e.start[1].abs() < 1e-5 && e.end[1].abs() < 1e-5)
            .expect("bottom loft edge");
        let eid = bot.id;
        let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&orig, eid).unwrap();
        let mut amin = f64::INFINITY;
        let mut amax = f64::NEG_INFINITY;
        for i in 0..=10 {
            let t = ivl.min() + (ivl.max() - ivl.min()) * (i as f64 / 10.0);
            if let Some((a, _, _, _, _)) = edge_dihedral_at(&k, &mut orig, eid, t) {
                amin = amin.min(a);
                amax = amax.max(a);
            }
        }
        let fids = edge::faces(&orig, eid, None).unwrap();
        let fnames: Vec<_> = fids
            .iter()
            .map(|&f| orig.face(f).unwrap().surface.as_ref().map(surface_kind_name).unwrap_or("None"))
            .collect();
        println!(
            "  orig edge {eid:?} shape={:?} faces={fnames:?}: angle range [{amin:.4}°, {amax:.4}°], V0={v0:.6}",
            bot.shape
        );
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        let b_eid = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .find(|e| e.start[1].abs() < 1e-5 && e.end[1].abs() < 1e-5 && len3(sub3(e.mid, bot.mid)) < 1e-4)
            .unwrap()
            .id;
        match ops::chamfer(&mut k, &mut b, &[b_eid], size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer (1 edge): OK  V1={v1:.6}  dV={:.6}", v0 - v1);
                inspect_chamfer_rails_multi(&k, &mut orig, &[eid], &mut b, size);
            }
            Err(e) => println!("  kernel ops::chamfer (1 edge): ERR = {e}"),
        }
        // Also try chamfering ALL 4 bottom edges at once on the twisted loft!
        let mut b4 = ops::copy_body(&mut k, &orig, 2).unwrap();
        let b4_all_bot: Vec<EdgeId> = query::edges(&k, &mut b4)
            .unwrap()
            .into_iter()
            .filter(|e| e.start[1].abs() < 1e-5 && e.end[1].abs() < 1e-5)
            .map(|e| e.id)
            .collect();
        match ops::chamfer(&mut k, &mut b4, &b4_all_bot, size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b4, 1e-9).unwrap();
                println!("  kernel ops::chamfer (all 4 bottom edges): OK  V1={v1:.6}  dV={:.6}", v0 - v1);
            }
            Err(e) => println!("  kernel ops::chamfer (all 4 bottom edges): ERR = {e}"),
        }
    }

    // Case 3.6: Two perpendicular cylinders unioned (saddle curve, varying concave angle)
    {
        println!("\n--- 3.6 Perpendicular cylinders union (saddle curve, varying concave angle) ---");
        let size = 1.5;
        let mut k = ops::new_kernel();
        let c1 = ops::make_cylinder(&mut k, 15.0, 40.0).unwrap();
        let mut c2 = ops::make_cylinder(&mut k, 10.0, 40.0).unwrap();
        ops::place(&mut k, &mut c2, [0.0, 0.0, 0.0], [0.0, 0.0, 90.0]).unwrap();
        let mut orig = ops::boolean(&mut k, ops::BoolMode::Union, c1, c2).unwrap();
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let edges = query::edges(&k, &mut orig).unwrap();
        // Group concave saddle edges by X sign (there are two symmetric closed saddle loops at +X and -X)
        let saddle_pos: Vec<_> = edges
            .iter()
            .filter(|e| !e.convex && !e.smooth && e.mid[0] > 0.0)
            .collect();
        let saddle_ids: Vec<EdgeId> = saddle_pos.iter().map(|e| e.id).collect();
        let mut amin = f64::INFINITY;
        let mut amax = f64::NEG_INFINITY;
        for &eid in &saddle_ids {
            let ivl = makepad_csg_brep::query::api_queries::edge_parameter_range(&orig, eid).unwrap();
            for i in 0..=20 {
                let t = ivl.min() + (ivl.max() - ivl.min()) * (i as f64 / 20.0);
                if let Some((a, _, _, _, _)) = edge_dihedral_at(&k, &mut orig, eid, t) {
                    amin = amin.min(a);
                    amax = amax.max(a);
                }
            }
        }
        println!(
            "  +X saddle loop ({} edges): {saddle_ids:?}, solid angle [{amin:.4}°, {amax:.4}°] (gap [{:.4}°, {:.4}°]), V0={v0:.6}",
            saddle_ids.len(),
            360.0 - amax,
            360.0 - amin
        );
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        let b_saddle_ids: Vec<EdgeId> = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .filter(|e| !e.convex && !e.smooth && e.mid[0] > 0.0)
            .map(|e| e.id)
            .collect();
        match ops::chamfer(&mut k, &mut b, &b_saddle_ids, size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer (+X loop): OK  V1={v1:.6}  dV_added={:.6}", v1 - v0);
                inspect_chamfer_rails_multi(&k, &mut orig, &saddle_ids, &mut b, size);
            }
            Err(e) => println!("  kernel ops::chamfer (+X loop): ERR = {e}"),
        }
        // Also via solid-engine
        let base_solid = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(Solid::Cylinder {
                radius: 15.0,
                top_radius: 15.0,
                height: 40.0,
            }),
            tools: vec![Solid::Placed {
                solid: Box::new(Solid::Cylinder {
                    radius: 10.0,
                    top_radius: 10.0,
                    height: 40.0,
                }),
                position: [0.0, 0.0, 0.0],
                rotation: [0.0, 0.0, 90.0],
            }],
        };
        let ch_solid = Solid::Chamfer {
            solid: Box::new(base_solid),
            size,
            edges: vec![saddle_pos[0].mid],
        };
        match exact_eng.build(&ch_solid) {
            Ok(m) => println!("  solid-engine: exact={} volume={:.6} dV_added={:.6}", m.exact, m.volume, m.volume - v0),
            Err(e) => println!("  solid-engine: ERR = {}", e.message),
        }
    }

    // Case 3.7: Flat cap vs smooth-to-sharp varying Loft (circle-to-ellipse or sheared loft in solid-engine)
    // Test a 3-section tapered rectangle Loft that solid-engine builds exact!
    {
        println!("\n--- 3.7 Tapered non-uniform square-to-rectangle Loft (solid-engine exact check, flat cap vs slanted lofted side) ---");
        let size = 2.0;
        let sec0 = ProfileSection {
            profile: Profile {
                outlines: vec![Outline::Rect {
                    center: [0.0, 0.0],
                    size: [30.0, 20.0],
                }],
            },
            frame: SketchFrame {
                plane: Plane::Xz,
                position: [0.0, 0.0, 0.0],
                rotation: [0.0, 0.0, 0.0],
            },
        };
        let sec1 = ProfileSection {
            profile: Profile {
                outlines: vec![Outline::Rect {
                    center: [5.0, 0.0],
                    size: [16.0, 24.0],
                }],
            },
            frame: SketchFrame {
                plane: Plane::Xz,
                position: [0.0, 20.0, 0.0],
                rotation: [0.0, 0.0, 0.0],
            },
        };
        let loft_solid = Solid::Loft {
            sections: vec![sec0, sec1],
        };
        let base_m = exact_eng.build(&loft_solid).expect("tapered loft base");
        println!("  solid-engine loft base: exact={} volume={:.6}", base_m.exact, base_m.volume);
        let ch_solid = Solid::Chamfer {
            solid: Box::new(loft_solid),
            size,
            edges: vec![[15.0, 0.0, 0.0]],
        };
        match exact_eng.build(&ch_solid) {
            Ok(m) => println!("  solid-engine loft chamfer: exact={} volume={:.6} dV={:.6}", m.exact, m.volume, base_m.volume - m.volume),
            Err(e) => println!("  solid-engine loft chamfer: ERR = {}", e.message),
        }
    }

    // Case 3.8: Equal-radius perpendicular cylinders union (varying concave angle down to 180° tangent crossing)
    {
        println!("\n--- 3.8 Equal-radius perpendicular cylinders union (varying concave angle reaching 180° tangency) ---");
        let size = 1.5;
        let mut k = ops::new_kernel();
        let c1 = ops::make_cylinder(&mut k, 15.0, 40.0).unwrap();
        let mut c2 = ops::make_cylinder(&mut k, 15.0, 40.0).unwrap();
        ops::place(&mut k, &mut c2, [0.0, 0.0, 0.0], [0.0, 0.0, 90.0]).unwrap();
        let mut orig = ops::boolean(&mut k, ops::BoolMode::Union, c1, c2).unwrap();
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let edges = query::edges(&k, &mut orig).unwrap();
        let concave: Vec<_> = edges.iter().filter(|e| !e.convex && !e.smooth).collect();
        let concave_ids: Vec<EdgeId> = concave.iter().map(|e| e.id).collect();
        println!("  found {} concave intersection edges, V0={v0:.6}", concave_ids.len());
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        let b_ids: Vec<EdgeId> = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .filter(|e| !e.convex && !e.smooth)
            .map(|e| e.id)
            .collect();
        match ops::chamfer(&mut k, &mut b, &b_ids, size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer (all concave): OK  V1={v1:.6}  dV_added={:.6}", v1 - v0);
            }
            Err(e) => println!("  kernel ops::chamfer (all concave): ERR = {e}"),
        }
        let base_solid = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(Solid::Cylinder { radius: 15.0, top_radius: 15.0, height: 40.0 }),
            tools: vec![Solid::Placed {
                solid: Box::new(Solid::Cylinder { radius: 15.0, top_radius: 15.0, height: 40.0 }),
                position: [0.0, 0.0, 0.0],
                rotation: [0.0, 0.0, 90.0],
            }],
        };
        if let Some(first) = concave.first() {
            let ch_solid = Solid::Chamfer { solid: Box::new(base_solid), size, edges: vec![first.mid] };
            match exact_eng.build(&ch_solid) {
                Ok(m) => println!("  solid-engine: exact={} volume={:.6} dV_added={:.6}", m.exact, m.volume, m.volume - v0),
                Err(e) => println!("  solid-engine: ERR = {}", e.message),
            }
        }
    }

    // Case 3.9: 60° wedge with 3.0 mm face width, Size 2.0 mm (fits equal-distance 2.0 < 3.0, fails rolling-ball 3.464 > 3.0)
    {
        println!("\n--- 3.9 Narrow 60-deg wedge (face width 3.0 mm, Size = 2.0 mm: rolling-ball 3.464 > 3.0) ---");
        let size = 2.0;
        let mut k = ops::new_kernel();
        let mut b = wedge_brep(&mut k, 60.0, 3.0, 20.0);
        let target = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .find(|e| e.mid[0].abs() < 1e-6 && e.mid[2].abs() < 1e-6 && (e.mid[1] - 10.0).abs() < 1e-6)
            .unwrap()
            .id;
        match ops::chamfer(&mut k, &mut b, &[target], size) {
            Ok(()) => println!("  kernel ops::chamfer: OK (unexpected)"),
            Err(e) => println!("  kernel ops::chamfer: ERR = {e}"),
        }
        let base = wedge_solid(60.0, 3.0, 20.0);
        let ch = Solid::Chamfer { solid: Box::new(base), size, edges: vec![[0.0, 10.0, 0.0]] };
        match exact_eng.build(&ch) {
            Ok(m) => println!("  solid-engine (exact): exact={} volume={:.6}", m.exact, m.volume),
            Err(e) => println!("  solid-engine (exact): ERR = {}", e.message),
        }
        let mut mesh_eng = MeshEngine::mesh_only();
        match mesh_eng.build(&ch) {
            Ok(m) => println!("  solid-engine (mesh): exact={} volume={:.6}", m.exact, m.volume),
            Err(e) => println!("  solid-engine (mesh): ERR = {}", e.message),
        }
    }

    // Case 3.10: Steep cone-plane cut (50-deg tilted plane on cylinder -> min angle 40 deg, rolling-ball setback = 2/tan(20°) = 5.495 mm)
    {
        println!("\n--- 3.10 Steep 50-deg tilted plane on cylinder (angle 40..140 deg, Size = 2.0 mm) ---");
        let size = 2.0;
        let mut k = ops::new_kernel();
        let cyl = ops::make_cylinder(&mut k, 20.0, 80.0).unwrap();
        let mut cutter = ops::make_box(&mut k, [120.0, 60.0, 120.0]).unwrap();
        let (s50, c50) = (50.0_f64).to_radians().sin_cos();
        ops::place(&mut k, &mut cutter, [30.0 * s50, 30.0 * c50, 0.0], [0.0, 0.0, -50.0]).unwrap();
        let mut orig = ops::boolean(&mut k, ops::BoolMode::Difference, cyl, cutter).unwrap();
        let (v0, _) = query::volume_area(&k, &mut orig, 1e-9).unwrap();
        let ell_ids: Vec<EdgeId> = query::edges(&k, &mut orig)
            .unwrap()
            .into_iter()
            .filter(|e| (e.mid[1] + 40.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
            .map(|e| e.id)
            .collect();
        let mut b = ops::copy_body(&mut k, &orig, 1).unwrap();
        let b_ids: Vec<EdgeId> = query::edges(&k, &mut b)
            .unwrap()
            .into_iter()
            .filter(|e| (e.mid[1] + 40.0).abs() > 1.0 && !e.smooth && e.shape != query::EdgeShape::Line)
            .map(|e| e.id)
            .collect();
        match ops::chamfer(&mut k, &mut b, &b_ids, size) {
            Ok(()) => {
                let (v1, _) = query::volume_area(&k, &mut b, 1e-9).unwrap();
                println!("  kernel ops::chamfer (full chain): OK  V1={v1:.6}  dV={:.6}", v0 - v1);
                inspect_chamfer_rails_multi(&k, &mut orig, &ell_ids, &mut b, size);
            }
            Err(e) => println!("  kernel ops::chamfer (full chain): ERR = {e}"),
        }
    }
}
