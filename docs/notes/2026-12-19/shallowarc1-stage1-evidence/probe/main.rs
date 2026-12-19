use makepad_csg_brep::offset::offset_executive::p2::{shell_brep_simple, OffsetOptions, ShellOptions};
use makepad_csg_brep::surface::cone::Cone;
use makepad_csg_brep::surface::surface::SurfaceKind;
use makepad_csg_brep::topology::brep::p1;
use solid_engine::*;
use solid_model::Document;
use std::time::Duration;

fn pick(point: P3, normal: P3) -> FacePick {
    FacePick { point, normal }
}
fn basis(i: usize) -> P3 {
    let mut p = [0.; 3];
    p[i / 2] = if i % 2 == 1 { 1. } else { -1. };
    p
}

fn main() {
    let sag = 0.001_f64;
    let outline = Outline::Path {
        start: [0., 0.],
        segments: vec![
            Segment::Line { to: [40., 0.] },
            Segment::Line { to: [40., 20.] },
            Segment::Arc { through: [20., 20. + sag], to: [0., 20.] },
        ],
    };
    let ops = [
        pick([5., 5., 10.], basis(5)),
        pick([5., 5., 0.], basis(4)),
        pick([40., 5., 5.], basis(1)),
    ];

    // Save one combined document for the single hidden window check of Table 1
    {
        let mut doc = Document::new();
        for (idx, n) in [(0, 1usize), (1, 2usize), (2, 3usize)] {
            let sk = doc.add_sketch(Plane::Xy);
            doc.try_sketch_add(sk, outline.clone()).unwrap();
            let ext = doc.extrude(sk, 10.).unwrap();
            let sh = doc.shell_faces(ext, 2., ops[..n].to_vec()).unwrap();
            doc.set_position(sh, [idx as f64 * 60., 0., 0.]);
        }
        let path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/replay_all.solid";
        doc.save(std::path::Path::new(path)).unwrap();
        println!("Saved {path}");
        for item in doc.roots() {
            println!("  root id={} name={:?} sketch_miss={}", item.id, item.name, doc.sketch_miss(item.id));
            let s = doc.tagged_solid_of(item.id).unwrap();
            let mut eng = MeshEngine::new();
            let m = eng.build_within(&s, Duration::from_secs(15)).unwrap();
            let sv = m.shown_volume(doc.sketch_miss(item.id));
            println!("    exact={} vol={:.12} shown={} err={:.12e} step={} reason={:?}", m.exact, m.volume, sv.shown(), sv.error, shown_step(sv.error), m.approximation_reason());
        }
    }

    // Diagnose exact shell_brep_simple and Cone::is_nurb_surface_cone for sag=0.001
    let shape = makepad_csg_cad::Shape::Path {
        start: [0., 0.],
        segs: vec![
            makepad_csg_cad::Seg::Line([40., 0.]),
            makepad_csg_cad::Seg::Line([40., 20.]),
            makepad_csg_cad::Seg::ArcThrough { through: [20., 20. + sag], to: [0., 20.] },
        ],
    };
    let sk = makepad_csg_cad::Sketch::new(vec![shape]);
    let mut k = makepad_csg_brep::kernel::Kernel::new(&makepad_csg_brep::kernel::KernelOptions::default());
    let frame = makepad_csg_brep_model::profile::Frame { origin: [0., 0., 0.], u: [1., 0., 0.], v: [0., 1., 0.] };
    let mut b = makepad_csg_brep_model::ops::extrude(&mut k, &sk, &frame, [0., 0., 1.], 10.).unwrap();
    let fids = p1::faces(&b, None).unwrap();
    println!("\n=== Source extrude face recognition (sag=0.001) ===");
    for &fid in &fids {
        let f = b.face(fid).unwrap();
        let surf = f.surface.as_ref().unwrap();
        let is_plane = surf.is_planar(&k, 1e-8).ok().map(|p| p.is_planar);
        let cone = match surf.kind_with_nurb(&k).unwrap() {
            SurfaceKind::BSpline(s) => Cone::is_nurb_surface_cone(&k, s, 1.).ok().flatten(),
            SurfaceKind::SurfOfExtrusion(s) => Cone::is_nurb_surface_cone(&k, s.base(), 1.).ok().flatten(),
            _ => None,
        };
        println!("  source face {fid:?}: planar(1e-8)={is_plane:?}, is_cone={:?}", cone.as_ref().map(|c| (c.base_radius(), c.semi_angle_deg(), c.rev().position().origin())));
    }

    let mut open_z10 = Vec::new();
    let mut open_z0 = Vec::new();
    let mut open_x40 = Vec::new();
    for &fid in &fids {
        let p = makepad_csg_brep::query::api_queries::face_internal_point(&k, &mut b, fid).unwrap();
        if (p.z - 10.).abs() < 1e-5 { open_z10.push(fid); }
        if p.z.abs() < 1e-5 { open_z0.push(fid); }
        if (p.x - 40.).abs() < 1e-5 { open_x40.push(fid); }
    }
    for (label, open) in [
        ("1open", open_z10.clone()),
        ("2open", [open_z10.clone(), open_z0.clone()].concat()),
        ("3open", [open_z10.clone(), open_z0.clone(), open_x40.clone()].concat()),
    ] {
        let options = ShellOptions {
            offset: OffsetOptions { distance: -2., extend_convex_edges: false, merge_results: true },
            ..ShellOptions::default()
        };
        match shell_brep_simple(&mut k, &b, options, &open) {
            Ok(mut sb) => {
                let vol_res = makepad_csg_brep_model::query::volume_area(&k, &mut sb, 1e-9);
                println!("\n=== shell_brep_simple {label}: vol_area={vol_res:?} ===");
                for fid in p1::faces(&sb, None).unwrap() {
                    let f = sb.face(fid).unwrap();
                    let surf = f.surface.as_ref().unwrap();
                    let is_plane = surf.is_planar(&k, 1e-8).ok().map(|p| p.is_planar);
                    let kind_tag = match surf.kind() {
                        SurfaceKind::Plane(_) => "Plane",
                        SurfaceKind::Cone(_) => "Cone",
                        SurfaceKind::BSpline(_) => "BSpline",
                        SurfaceKind::SurfOfExtrusion(_) => "SurfOfExtrusion",
                        _ => "Other",
                    };
                    let cone = match surf.kind_with_nurb(&k).ok() {
                        Some(SurfaceKind::BSpline(s)) => Cone::is_nurb_surface_cone(&k, s, 1.).ok().flatten(),
                        Some(SurfaceKind::SurfOfExtrusion(s)) => Cone::is_nurb_surface_cone(&k, s.base(), 1.).ok().flatten(),
                        _ => None,
                    };
                    if is_plane != Some(true) {
                        println!("  shell face {fid:?}: kind={kind_tag}, planar(1e-8)={is_plane:?}, is_cone={:?}", cone.as_ref().map(|c| (c.base_radius(), c.semi_angle_deg(), c.rev().position().origin())));
                    }
                }
            }
            Err(e) => println!("\n=== shell_brep_simple {label}: ERR {e:?} ==="),
        }
    }
}
