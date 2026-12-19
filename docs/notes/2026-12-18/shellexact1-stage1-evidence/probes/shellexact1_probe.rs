use makepad_csg_brep::geom::attribute::{AttributeStore, ObjectKey};
use makepad_csg_brep::mass::integrator::properties::{
    brep_area, brep_volume, brep_volume_centroid, face_area, face_properties, PropertyAttributes,
};
use makepad_csg_brep::math::Point2;
use makepad_csg_brep::query::api_queries::brep_bounding_box;
use makepad_csg_brep::surface::surface::SurfaceKind;
use makepad_csg_brep::topology::brep::p1 as brep_p1;
use makepad_csg_brep::topology::face::p1::create_oriented_trim_boundary;
use makepad_csg_brep::topology::face::p2::{trim_curve_breaks, PPF_ALL, PPF_VOLUME};
use makepad_csg_brep_model::cost::thread_cpu;
use makepad_csg_brep_model::ops::{self, new_kernel, Body};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::query::volume_area;
use makepad_csg_brep_model::tess::{self, TessOptions};
use makepad_csg_cad::{Shape as CadShape, Sketch};
use makepad_csg_graph::eval::plane_frame;
use solid_engine::*;
use std::collections::HashMap;
use std::time::Duration;

fn double_loft_shell_solid() -> Solid {
    let rect = |w: f64, d: f64, y: f64| ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xz,
            position: [0.0, y, 0.0],
            rotation: [0.0; 3],
        },
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0.0, 0.0],
                size: [w, d],
            }],
        },
    };
    let loft = Solid::Loft {
        sections: vec![rect(32.0, 16.0, 0.0), rect(60.0, 30.0, 80.0)],
    };
    Solid::Shell {
        solid: Box::new(loft),
        thickness: 4.0,
        open: vec![FacePick {
            point: [6.0, 80.0, 4.0],
            normal: [0.0, 1.0, 0.0],
        }],
    }
}

fn sketch_rect(w: f64, d: f64) -> Sketch {
    Sketch::new(vec![CadShape::Rect {
        center: [0.0, 0.0],
        size: [w, d],
        corner: 0.0,
        chamfer: 0.0,
    }])
}

fn direct_double_loft_shell() -> (makepad_csg_brep::kernel::Kernel, Body, Body) {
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
    // Find the top face (y == 80, normal +Y)
    let mut loft_mut = loft.clone();
    let faces = brep_p1::faces(&loft_mut, None).unwrap();
    let mut top_face = None;
    for f in faces {
        let (_, norm) = tess::face_kind(&k, &mut loft_mut, f).unwrap();
        if let Some(n) = norm {
            if n[1] > 0.99 {
                top_face = Some(f);
            }
        }
    }
    let open = top_face.expect("top face");
    let shelled = ops::shell(&mut k, &loft, 4.0, &[open]).expect("direct shell");
    (k, loft, shelled)
}

fn surface_desc(
    k: &makepad_csg_brep::kernel::Kernel,
    s: &makepad_csg_brep::surface::surface::Surface,
) -> String {
    match s.kind() {
        SurfaceKind::Plane(_) => "Plane".to_string(),
        SurfaceKind::Cone(c) => format!("Cone(cyl={})", c.is_cylinder()),
        SurfaceKind::Sphere(sp) => format!("Sphere(r={})", sp.radius()),
        SurfaceKind::Torus(_) => "Torus".to_string(),
        SurfaceKind::SurfOfRevolution(_) => "SurfOfRevolution".to_string(),
        SurfaceKind::SurfOfExtrusion(_) => "SurfOfExtrusion".to_string(),
        SurfaceKind::BSpline(b) => {
            if let Some(raw) = b.gw_nurb() {
                format!("BSpline(p={},q={},n={},m={})", raw.p(), raw.q(), raw.n(), raw.m())
            } else {
                "BSpline(no_nurb)".to_string()
            }
        }
        SurfaceKind::OffsetSurface(off) => {
            let base = surface_desc(k, off.base_surface());
            format!("Offset(d={}, base={})", off.offset_distance(), base)
        }
        other => format!("Other({:?})", std::mem::discriminant(other)),
    }
}

fn mesh_tri_sums(mesh: &Mesh) -> (f64, f64) {
    let mut vol = 0.0;
    let mut area = 0.0;
    for (_, [a, b, c]) in mesh.face_triangles() {
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        let bc = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        vol += (a[0] * bc[0] + a[1] * bc[1] + a[2] * bc[2]) / 6.0;
    }
    (vol, area)
}

fn tess_face_sums(
    t: &tess::TessMesh,
    origin_z: f64,
) -> (f64, f64, HashMap<u32, (f64, f64, usize)>) {
    let mut total_vol_signed = 0.0;
    let mut total_area = 0.0;
    let mut per_face: HashMap<u32, (f64, f64, usize)> = HashMap::new();
    for (idx, tri) in t.mesh.triangles.iter().enumerate() {
        let a = t.mesh.vertices[tri[0] as usize];
        let b = t.mesh.vertices[tri[1] as usize];
        let c = t.mesh.vertices[tri[2] as usize];
        let ab = [b.x - a.x, b.y - a.y, b.z - a.z];
        let ac = [c.x - a.x, c.y - a.y, c.z - a.z];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        let tri_area = 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        let bc = [
            b.y * c.z - b.z * c.y,
            b.z * c.x - b.x * c.z,
            b.x * c.y - b.y * c.x,
        ];
        total_vol_signed += (a.x * bc[0] + a.y * bc[1] + a.z * bc[2]) / 6.0;
        total_area += tri_area;
        // Exact integral of (z - origin_z) * n_z dA over the triangle:
        // n dA = 0.5 * cr, average (z - origin_z) = (a.z + b.z + c.z)/3 - origin_z
        let z_share = ((a.z + b.z + c.z) / 3.0 - origin_z) * 0.5 * cr[2];
        let fid = t.tri_face[idx];
        let entry = per_face.entry(fid).or_insert((0.0, 0.0, 0));
        entry.0 += tri_area;
        entry.1 += z_share;
        entry.2 += 1;
    }
    (total_vol_signed, total_area, per_face)
}

#[test]
fn probe_stage1_double_loft_shell() {
    println!("=== 1. ENGINE REPRODUCTION ===");
    let solid = double_loft_shell_solid();
    let mesh = MeshEngine::new()
        .build_within(&solid, Duration::from_secs(120))
        .expect("engine build");
    assert!(mesh.exact, "expected exact, got {:?}", mesh.approximation_reason());
    let ve = mesh.volume_error().unwrap();
    let ae = mesh.area_error().unwrap();
    let ce = mesh.centre_error().unwrap();
    let sv = mesh.shown_volume(0.0);
    let sa = mesh.shown_area(0.0);
    let (mt_v, mt_a) = mesh_tri_sums(&mesh);
    println!("exact={}", mesh.exact);
    println!("volume={:.15}", mesh.volume);
    println!("volume_error={:.15e}", ve);
    println!("shown_volume=({:.15}, err={:.15e}, step={}, shown={:.15})", sv.value, sv.error, shown_step(sv.error), sv.shown());
    println!("area={:.15}", mesh.area);
    println!("area_error={:.15e}", ae);
    println!("shown_area=({:.15}, err={:.15e}, step={}, shown={:.15})", sa.value, sa.error, shown_step(sa.error), sa.shown());
    println!("centre={:?} centre_error={:.15e}", mesh.centre, ce);
    println!("bounds={:?}", mesh.exact_bounds);
    println!("engine_mesh_triangles={} tri_vol={:.15} tri_area={:.15}", mesh.indices.len() / 3, mt_v, mt_a);
    println!("face_count={} edge_count={}", mesh.face_info.len(), mesh.edge_info.len());
    for (i, fi) in mesh.face_info.iter().enumerate() {
        println!(
            "  engine face[{i}]: area={:.12} normal={:?} middle={:?}",
            fi.area,
            fi.normal,
            fi.middle,
        );
    }

    println!("\n=== 2. INTEGRATE_EXACT ACCURACY SWEEP (ENGINE WORKER) ===");
    let accs = vec![1e-3, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 1e-13];
    for &a in &accs {
        match integrate_exact(&solid, vec![a]) {
            Ok(res) => {
                let (v, ar, cpu_ns) = res[0];
                println!("acc={a:.0e}\tvol={v:.15}\tarea={ar:.15}\tcpu_ms={:.3}", cpu_ns as f64 / 1e6);
            }
            Err(e) => println!("acc={a:.0e}\tERR: {e}"),
        }
    }

    println!("\n=== 3. DIRECT KERNEL BREP INSPECTION ===");
    let (k, mut loft_body, mut body) = direct_double_loft_shell();
    let store = AttributeStore::default();
    let attrs = PropertyAttributes {
        store: &store,
        key_of: &|_| ObjectKey(0),
    };
    let (loft_v, loft_a) = volume_area(&k, &mut loft_body, 1e-9).unwrap();
    let (shell_v, shell_a) = volume_area(&k, &mut body, 1e-9).unwrap();
    let (shell_vc, shell_c) = brep_volume_centroid(&k, &mut body, 1e-9, &attrs).unwrap();
    let bbox = brep_bounding_box(&k, &mut body, true).unwrap();
    let mid = bbox.mid();
    let sz = bbox.size();
    let est = {
        let d = sz.z.max(sz.x.max(sz.y));
        d * d / 100.0
    };
    println!("direct loft  @1e-9: vol={loft_v:.15} area={loft_a:.15}");
    println!("direct shell @1e-9: vol={shell_v:.15} area={shell_a:.15} vc={shell_vc:.15} c=({:.9},{:.9},{:.9})", shell_c.x, shell_c.y, shell_c.z);
    println!("bbox min=({},{},{}) max=({},{},{}) mid=({},{},{}) est={est}",
        bbox.min().x, bbox.min().y, bbox.min().z,
        bbox.max().x, bbox.max().y, bbox.max().z,
        mid.x, mid.y, mid.z);

    println!("\n=== 4. TESSELLATION CONVERGENCE ON DIRECT KERNEL BREP ===");
    let mut fine_per_face: HashMap<u32, (f64, f64, usize)> = HashMap::new();
    for chord in [0.02, 0.005, 0.001, 0.0002] {
        let t0 = thread_cpu();
        let tm = tess::tessellate(&k, &mut body, &TessOptions { chord, max_triangles: 4_000_000 }).unwrap();
        let dt = thread_cpu().saturating_sub(t0);
        let (tv, ta, pf) = tess_face_sums(&tm, mid.z);
        let sum_z: f64 = pf.values().map(|x| x.1).sum();
        println!(
            "chord={chord:.5}\tactual_chord={:.5}\ttris={}\tvol_signed={tv:.15}\tvol_z={sum_z:.15}\tarea={ta:.15}\tcpu_ms={:.3}",
            tm.chord,
            tm.mesh.triangles.len(),
            dt as f64 / 1e6
        );
        fine_per_face = pf;
    }

    println!("\n=== 5. FACE-BY-FACE ANALYSIS ===");
    let fids = brep_p1::faces(&body, None).unwrap();
    let mut sum_v9 = 0.0;
    let mut sum_v12 = 0.0;
    let mut sum_a9 = 0.0;
    let mut sum_a12 = 0.0;
    for (idx, f) in fids.iter().copied().enumerate() {
        let (tkind, tnorm) = tess::face_kind(&k, &mut body, f).unwrap();
        let (fu, _rev) = tess::material_use(&body, f).unwrap();
        let orient = body.faceuse(fu).unwrap().orientation;
        let uv_dom = body.face(f).unwrap().uv_domain;
        let sdesc = {
            let s = body.face(f).unwrap().surface.as_ref().unwrap();
            surface_desc(&k, s)
        };
        let is_planar_res = {
            let s = body.face(f).unwrap().surface.as_ref().unwrap();
            s.is_planar(&k, 1e-9).ok().map(|p| (p.is_planar, p.point, p.normal, p.deviation))
        };
        let p9 = face_properties(&k, &mut body, f, orient, 1e-9, mid, est, 0.0, PPF_ALL);
        let p11 = face_properties(&k, &mut body, f, orient, 1e-11, mid, est, 0.0, PPF_ALL);
        let p12 = face_properties(&k, &mut body, f, orient, 1e-12, mid, est, 0.0, PPF_ALL);
        let fa9 = face_area(&k, &mut body, f, 1e-9);
        let fa11 = face_area(&k, &mut body, f, 1e-11);
        let pv9 = face_properties(&k, &mut body, f, orient, 1e-9, mid, est, 0.0, PPF_VOLUME);
        if let Ok(ref p) = p9 { sum_v9 += p.volume; }
        if let Ok(ref p) = p11 { sum_v12 += p.volume; }
        if let Ok(a) = fa9 { sum_a9 += a; }
        if let Ok(a) = fa11 { sum_a12 += a; }
        let (tri_a, tri_vz, tri_n) = fine_per_face.get(&f.index()).copied().unwrap_or((0.0, 0.0, 0));

        // Trim curves inspection
        let key_of = |e: makepad_csg_brep::EntityRef| makepad_csg_brep::geom::object::ObjectRef {
            type_code: 0,
            key: ObjectKey(match e {
                makepad_csg_brep::EntityRef::Edgeuse(eu) => u64::from(eu.index()),
                _ => 0,
            }),
        };
        let trims = create_oriented_trim_boundary(&k, &mut body, f, true, true, None, &key_of).unwrap().curves;
        let mut trim_info = Vec::new();
        {
            let surf = body.face(f).unwrap().surface.as_ref().unwrap();
            for tc in &trims {
                let deg = tc.degree().unwrap_or(0);
                let ivl = tc.natural_interval();
                let knots = tc.knots(&k, Some(&ivl)).map(|(ks, _)| ks.len()).unwrap_or(0);
                let breaks = trim_curve_breaks(&k, tc, surf).map(|b| b.len()).unwrap_or(0);
                let p0 = tc.evaluate_point(&k, ivl.min()).ok();
                let p1 = tc.evaluate_point(&k, ivl.max()).ok();
                trim_info.push(format!("deg={deg}/k={knots}/brk={breaks}/u={:.3}->{:.3},v={:.3}->{:.3}",
                    p0.map_or(f64::NAN, |p| p.x), p1.map_or(f64::NAN, |p| p.x),
                    p0.map_or(f64::NAN, |p| p.y), p1.map_or(f64::NAN, |p| p.y)));
            }
        }

        // Sample points on surface to check flatness / distance from plane
        let mut max_plane_dev = 0.0_f64;
        if let Some((true, orig, nrm, _dev)) = is_planar_res {
            let surf = body.face(f).unwrap().surface.as_ref().unwrap();
            let u0 = uv_dom.min().x;
            let u1 = uv_dom.max().x;
            let v0 = uv_dom.min().y;
            let v1 = uv_dom.max().y;
            for iu in 0..=4 {
                for iv in 0..=4 {
                    let uv = Point2::new(u0 + (u1 - u0) * iu as f64 / 4.0, v0 + (v1 - v0) * iv as f64 / 4.0);
                    if let Ok(pt) = surf.evaluate_point(&k, uv) {
                        let d = (pt - orig).dot(nrm).abs();
                        max_plane_dev = max_plane_dev.max(d);
                    }
                }
            }
        }

        let fmt_r = |r: &Result<f64, _>| match r { Ok(v) => format!("{v:.12}"), Err(e) => format!("ERR({e})") };
        let fmt_pa = |r: &Result<makepad_csg_brep::mass::integrator::properties::PreciseProperties, _>| match r { Ok(p) => format!("{:.12}", p.area), Err(e) => format!("ERR({e})") };
        let fmt_pv = |r: &Result<makepad_csg_brep::mass::integrator::properties::PreciseProperties, _>| match r { Ok(p) => format!("{:.12}", p.volume), Err(e) => format!("ERR({e})") };

        println!(
            "face[{idx}] id={} orient={:?} tess_kind={tkind} norm={:?}\n  surf={sdesc} uv=[{:.4}..{:.4}, {:.4}..{:.4}] max_plane_dev={max_plane_dev:.3e}\n  trims({}): [{}]\n  area: fa@1e-9={} fa@1e-11={} pALL@1e-9={} pALL@1e-11={} pALL@1e-12={} tri={tri_a:.12} (tris={tri_n})\n  volz: pALL@1e-9={} pALL@1e-11={} pALL@1e-12={} pVOL@1e-9={} tri_vz={tri_vz:.12}  diff(pALL9-tri)={:+.6e}",
            f.index(), orient, tnorm,
            uv_dom.min().x, uv_dom.max().x, uv_dom.min().y, uv_dom.max().y,
            trims.len(), trim_info.join("; "),
            fmt_r(&fa9), fmt_r(&fa11), fmt_pa(&p9), fmt_pa(&p11), fmt_pa(&p12),
            fmt_pv(&p9), fmt_pv(&p11), fmt_pv(&p12), fmt_pv(&pv9),
            p9.as_ref().map_or(f64::NAN, |p| p.volume - tri_vz),
        );
    }
    println!("SUMS: v9={sum_v9:.15} v12={sum_v12:.15} a9={sum_a9:.15} a12={sum_a12:.15}");

    println!("\n=== 6. DIRECT ACCURACY SWEEP (VOLUME, AREA, VOLUME_CENTROID) ===");
    for &acc in &[1e-3, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 1e-13] {
        let t0 = thread_cpu();
        let v = brep_volume(&k, &mut body, acc, &attrs);
        let t1 = thread_cpu();
        let a = brep_area(&k, &mut body, acc);
        let t2 = thread_cpu();
        let vc = brep_volume_centroid(&k, &mut body, acc, &attrs);
        let t3 = thread_cpu();
        println!(
            "acc={acc:.0e}\tv={}\tvc={}\ta={}\tv_cpu_ms={:.3}\ta_cpu_ms={:.3}\tvc_cpu_ms={:.3}",
            v.as_ref().map_or_else(|e| format!("ERR({e})"), |x| format!("{x:.15}")),
            vc.as_ref().map_or_else(|e| format!("ERR({e})"), |x| format!("{:.15}", x.0)),
            a.as_ref().map_or_else(|e| format!("ERR({e})"), |x| format!("{x:.15}")),
            (t1 - t0) as f64 / 1e6,
            (t2 - t1) as f64 / 1e6,
            (t3 - t2) as f64 / 1e6,
        );
    }
}
