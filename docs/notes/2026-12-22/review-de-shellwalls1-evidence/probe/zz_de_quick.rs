use solid_engine::{rounded_within, shown_step, FacePick, MeshEngine, Outline, Plane, Profile, Solid};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

#[test]
fn de_quick_probes() {
    // 1. Can shown_centre's `apart` floor be triggered ALONE by an exact Extrude at power-of-2 x?
    println!("=== POW2 EXACT FLOOR ===");
    for (exp_x, exp_w) in [(41u32, 19u32), (42, 20), (43, 21), (44, 22), (45, 23)] {
        let x = 2f64.powi(exp_x as i32);
        let w = 2f64.powi(exp_w as i32);
        let prof = Profile { outlines: vec![Outline::Rect { center: [x, 0.], size: [w, w] }] };
        let s = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 100., both: true };
        match MeshEngine::new().build_within(&s, Duration::from_secs(120)) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let (c, ce) = m.shown_centre(0.);
                let apart = f64::EPSILON * c.iter().fold(0., |a: f64, b| a.max(b.abs()));
                let step = shown_step(ce);
                println!("2^{exp_x} w=2^{exp_w} built exact={} V={:?} Ve={:?} Cx={:?} Ce={:?} step={step} apart={apart:?}",
                    m.exact, v.value, v.error, c[0], ce);
            }
            Err(e) => println!("2^{exp_x} w=2^{exp_w} refused {:?}", e.message),
        }
    }

    // 2. Boolean-frame round-trip attack with small cube (0.2mm) and eraser (20mm) across distances
    println!("=== BOOL FRAME ROUNDTRIP ===");
    for p in [3.35e8, 1e9, 3e9, 1e10, 4.5848969577067345e10] {
        let mut d = Document::new();
        let cube = d.add(ShapeKind::Box);
        d.set_shape(cube, Shape::Box { width: 0.2, height: 0.2, depth: 0.2 });
        d.set_position(cube, [p, p, p]);
        let sh_box = d.add(ShapeKind::Box);
        d.set_shape(sh_box, Shape::Box { width: 200., height: 240., depth: 120. });
        d.set_position(sh_box, [0.; 3]);
        let faces = vec![
            FacePick { point: [20., 120., 20.], normal: [0., 1., 0.] },
            FacePick { point: [20., -120., 20.], normal: [0., -1., 0.] },
        ];
        let sh = d.shell_faces(sh_box, 0.05, faces).unwrap();
        let u = d.combine(CombineMode::Union, &[cube, sh]).unwrap();
        let eraser = d.add(ShapeKind::Box);
        d.set_shape(eraser, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(eraser, [p, p, p]);
        let back = d.combine(CombineMode::Cut, &[u, eraser]).unwrap();
        if p == 1e10 || p == 3.35e8 {
            let path = format!("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/out/bool_roundtrip_{}.solid.unchecked", p as u64);
            std::fs::write(&path, d.to_json()).unwrap();
        }
        let saved = Document::from_json(&d.to_json()).unwrap();
        let solid = saved.tagged_solid_of(back).unwrap();
        for (en, mut engine) in [("new", MeshEngine::new()), ("mesh", MeshEngine::mesh_only())] {
            match engine.build_within(&solid, Duration::from_secs(120)) {
                Ok(m) => {
                    let v = m.shown_volume(0.);
                    let w = rounded_within(v.value, v.error);
                    let st = shown_step(v.error);
                    let sz = m.shown_size(0.);
                    println!("p={p:e} {en} exact={} V={:.6} Ve={:.6e} Vw={:.3} step={st} miss_steps={:.2} size=({:.1},{:.1},{:.1})",
                        m.exact, v.value, v.error, w, (w - 7677.6).abs() / st, sz[0].value, sz[1].value, sz[2].value);
                }
                Err(e) => println!("p={p:e} {en} refused {:?}", e.message),
            }
        }
    }
}
