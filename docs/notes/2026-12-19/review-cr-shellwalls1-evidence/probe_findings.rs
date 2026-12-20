use solid_engine::{
    BoolMode, Engine, FacePick, MeshEngine, Outline, Plane, Profile, Segment, Solid,
};
use solid_model::{Document, Shape, ShapeKind};
use std::f64::consts::PI;

fn poly_profile(pts: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

fn regular_polygon(n: usize, r: f64) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * (i as f64) / (n as f64);
            [r * a.cos(), r * a.sin()]
        })
        .collect()
}

#[test]
fn inspect_findings() {
    let tag = std::env::var("BUILD_TAG").unwrap_or_else(|_| "unknown".into());
    println!("=== INSPECT FINDINGS ({tag}) ===");

    // 1. Check regular 32/33/40-gon stock volume vs hand!
    for sides in [32usize, 33, 40] {
        let pts = regular_polygon(sides, 30.0);
        let p_solid = Solid::Extrude { profile: poly_profile(&pts), plane: Plane::Xy, height: 40., both: true };
        let m_stock_mesh = MeshEngine::mesh_only().build(&p_solid).unwrap();
        let m_stock_exact = MeshEngine::new().build(&p_solid).unwrap();
        let alpha = PI / (sides as f64);
        let hand_stock = (sides as f64) * 30.0 * 30.0 * alpha.sin() * alpha.cos() * 40.0;
        println!("STOCK gon{sides}: hand={hand_stock:.6} mesh_only={:.6} (ex={}) new={:.6} (ex={})",
            m_stock_mesh.volume, m_stock_mesh.exact, m_stock_exact.volume, m_stock_exact.exact);
        // Now shell with t=1, open +Z
        let sh = Solid::Shell {
            solid: Box::new(p_solid),
            thickness: 1.0,
            open: vec![FacePick { point: [0., 0., 20.], normal: [0., 0., 1.] }],
        };
        let ap = 30.0 * alpha.cos();
        let scale_in = (ap - 1.0) / ap;
        let hand_sh = hand_stock - (hand_stock / 40.0 * scale_in * scale_in) * 39.0;
        for (rn, mut e) in [("mesh_only", MeshEngine::mesh_only()), ("for_command", MeshEngine::for_command()), ("new", MeshEngine::new())] {
            match e.build(&sh) {
                Ok(m) => println!("  SHELL gon{sides} {rn}: ex={} v={:.6} hand={hand_sh:.6} diff={:.6}", m.exact, m.volume, m.volume - hand_sh),
                Err(e) => println!("  SHELL gon{sides} {rn}: ERR {}", e.message),
            }
        }
    }

    // 2. Check ALL 14 ratios x 4 walls x 3 scales x 2 openings of draft_doc vs draft_bare!
    let ratios = [0.2, 0.4, 0.5, 0.55, 0.58, 0.59, 0.6, 0.7, 0.8, 1., 1.2, 1.5, 2., 3.];
    let walls = [0.5, 1., 2., 5.];
    let mut doc_wrong = 0;
    let mut doc_err_bare_ok = 0;
    let mut bare_wrong = 0;
    for scale in [1.0_f64, 0.1, 10.0] {
        let (w, h, d) = (80. * scale, 60. * scale, 40. * scale);
        for t in walls {
            for ratio in ratios {
                let c = t * ratio;
                if c >= h / 2.0 || t >= d / 2.0 { continue; }
                let deg = (c / d).atan().to_degrees();
                let slope = c / d;
                let slant = slope.hypot(1.0);
                let layer = |u: f64, ends: f64| {
                    let x = w - 2. * u * slant;
                    let y = h - 2. * u * slant;
                    let z = (d - ends * u).min(y / (2. * slope));
                    let r = slope * z;
                    z * (x * y - (x + y) * r + 4. * r * r / 3.)
                };
                for n in [1usize, 2] {
                    let ends = 2.0 - n as f64;
                    let hv = layer(0., ends) - layer(t, ends);
                    let stock_v = layer(0., ends);
                    let mut open = vec![
                        FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
                        FacePick { point: [0., 0., d], normal: [0., 0., 1.] },
                    ];
                    open.truncate(n);
                    let bare = Solid::Shell {
                        solid: Box::new(Solid::DraftedExtrude {
                            profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, h] }] },
                            plane: Plane::Xy,
                            height: d,
                            both: false,
                            draft: deg,
                        }),
                        thickness: t,
                        open: open.clone(),
                    };
                    let mut doc = Document::new();
                    let sk = doc.add_sketch(Plane::Xy);
                    doc.sketch_centre_rectangle(sk, [0., 0.], [w, h], None, false, &[]).unwrap();
                    let ex = doc.extrude(sk, d).unwrap();
                    doc.set_extrude_draft(ex, deg).unwrap();
                    let sh = doc.shell_faces(ex, t, open.clone()).unwrap();
                    let tagged = doc.tagged_solid_of(sh).unwrap();

                    let rb = MeshEngine::new().build(&bare);
                    let rd = MeshEngine::new().build(&tagged);
                    match (&rb, &rd) {
                        (Ok(mb), Ok(md)) => {
                            let vb_err = (mb.volume / hv - 1.).abs();
                            let vd_err = (md.volume / hv - 1.).abs();
                            if vb_err > 1e-6 { bare_wrong += 1; }
                            if vd_err > 1e-6 {
                                doc_wrong += 1;
                                println!("DRAFT_DOC_WRONG: s={scale} t={t} r={ratio} n={n} | bare=OK(ex={},v={:.3}) | doc=OK(ex={},v={:.3},shown={:.3}) | hand={hv:.3} stock={stock_v:.3}",
                                    mb.exact, mb.volume, md.exact, md.volume, md.shown_volume(0.).shown());
                            }
                        }
                        (Ok(mb), Err(ed)) => {
                            doc_err_bare_ok += 1;
                            if doc_err_bare_ok <= 10 {
                                println!("DRAFT_DOC_ERR: s={scale} t={t} r={ratio} n={n} | bare=OK(ex={},v={:.3}) | doc=ERR({})",
                                    mb.exact, mb.volume, ed.message);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    println!("DRAFT SUMMARY ({tag}): bare_wrong={bare_wrong}, doc_wrong={doc_wrong}, doc_err_bare_ok={doc_err_bare_ok}");

    // 3. Chevron on bodies with NO exact form (so MeshEngine::new() final answer is affected!)
    //    (a) Chevron scaled up to 200 m (200000 mm -> over exact limit / or with a sphere unioned, or chamfered!)
    //    (b) Chevron 50 deg with a Chamfer on one edge or a large scale where exact fails/gives up!
    //    (c) Chevron prism 120 km? Wait: sketch limit is 1e8, try scale 1000x (60 m wide -> exact might still run? Let's test scales 1, 100, 10000, AND chevron + 1 mm chamfer on a top edge!)
    let chev_pts = [
        [-30., -30.], [30., -30.], [30., 30.], [10., 30.],
        [0., 8.555], [-10., 30.], [-30., 30.],
    ];
    for scale in [1.0_f64, 100.0, 10000.0, 100000.0] {
        let pts: Vec<[f64; 2]> = chev_pts.iter().map(|p| [p[0] * scale, p[1] * scale]).collect();
        let t = 4.0 * scale;
        if t > 100000.0 { continue; }
        let sh = Solid::Shell {
            solid: Box::new(Solid::Extrude { profile: poly_profile(&pts), plane: Plane::Xy, height: 30. * scale, both: true }),
            thickness: t,
            open: vec![FacePick { point: [0., -20. * scale, 15. * scale], normal: [0., 0., 1.] }],
        };
        for (rn, mut e) in [("mesh_only", MeshEngine::mesh_only()), ("for_command", MeshEngine::for_command()), ("new", MeshEngine::new())] {
            match e.build(&sh) {
                Ok(m) => println!("CHEV s={scale} {rn}: OK ex={} v={:.3}", m.exact, m.volume),
                Err(e) => println!("CHEV s={scale} {rn}: ERR {}", e.message),
            }
        }
    }
    // Also chevron with a real Document (tagged) + 2 openings + large scale OR thin wall t=4 at scale=1 with exact disabled / or placed + cut
    // Also chevron at scale 1000 (60m x 60m x 30m) with t=4000? Let's test scale 10000 with t=40000 (under 100000 limit!)
    // And what about a chevron with 4 top edges chamfered (so exact fails -> triangle final answer)? Or a chevron extruded > 100000 mm?
    {
        let pts: Vec<[f64; 2]> = chev_pts.iter().map(|p| [p[0] * 10000., p[1] * 10000.]).collect();
        let sh = Solid::Shell {
            solid: Box::new(Solid::Extrude { profile: poly_profile(&pts), plane: Plane::Xy, height: 300000., both: true }),
            thickness: 40000.,
            open: vec![FacePick { point: [0., -200000., 150000.], normal: [0., 0., 1.] }],
        };
        for (rn, mut e) in [("mesh_only", MeshEngine::mesh_only()), ("for_command", MeshEngine::for_command()), ("new", MeshEngine::new())] {
            match e.build(&sh) {
                Ok(m) => println!("CHEV_600m {rn}: OK ex={} v={:.3}", m.exact, m.volume),
                Err(e) => println!("CHEV_600m {rn}: ERR {}", e.message),
            }
        }
    }
    // Also: chevron with a small sphere unioned? No, then known_planar is false. What makes exact fail while known_planar is true?
    // (1) Size > 100000 mm (exact::supported_length refuses anything > 100000 mm! So 600 m chevron has NO exact form!)
    // (2) What about a normal-sized 60 mm chevron with a Chamfer on its top edges (exact refuses chamfered roof -> triangle final answer)?
    {
        let ch = Solid::Chamfer {
            solid: Box::new(Solid::Extrude { profile: poly_profile(&chev_pts), plane: Plane::Xy, height: 30., both: true }),
            size: 1.0,
            edges: vec![[0., -30., -15.], [30., 0., -15.], [-30., 0., -15.]],
        };
        let sh = Solid::Shell {
            solid: Box::new(ch),
            thickness: 4.0,
            open: vec![FacePick { point: [0., -20., 15.], normal: [0., 0., 1.] }],
        };
        for (rn, mut e) in [("mesh_only", MeshEngine::mesh_only()), ("for_command", MeshEngine::for_command()), ("new", MeshEngine::new())] {
            match e.build(&sh) {
                Ok(m) => println!("CHEV_CHAMF {rn}: OK ex={} v={:.3}", m.exact, m.volume),
                Err(e) => println!("CHEV_CHAMF {rn}: ERR {}", e.message),
            }
        }
    }

    // 4. L_open_thin_arm_end_t2: check exact flag and whether the +X opening at x=20 is actually open!
    {
        let l_thin = [[-20., -20.], [20., -20.], [20., -17.], [0., -17.], [0., 20.], [-20., 20.]];
        let l_thin_solid = Solid::Extrude { profile: poly_profile(&l_thin), plane: Plane::Xy, height: 20., both: true };
        let sh = Solid::Shell {
            solid: Box::new(l_thin_solid),
            thickness: 2.0,
            open: vec![FacePick { point: [20., -18.5, 0.], normal: [1., 0., 0.] }],
        };
        for (rn, mut e) in [("mesh_only", MeshEngine::mesh_only()), ("for_command", MeshEngine::for_command()), ("new", MeshEngine::new())] {
            match e.build(&sh) {
                Ok(m) => {
                    let has_x20 = m.face_triangles().any(|(_, tri)| tri.iter().all(|p| (p[0] - 20.).abs() < 1e-6));
                    println!("L_THIN_ARM {rn}: OK ex={} v={:.3} a={:.3} has_face_at_x20={has_x20}", m.exact, m.volume, m.area);
                }
                Err(e) => println!("L_THIN_ARM {rn}: ERR {}", e.message),
            }
        }
    }
}
