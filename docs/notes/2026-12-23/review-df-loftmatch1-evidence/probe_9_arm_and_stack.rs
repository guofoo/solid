// Review DF probe for Item 9:
// (A) Testing which checks of `walls_hold` and `arm_sampled` trigger WITH THE CUTTER IN on 3-section L/T/U Lofts.
// (B) Testing whether ANY convex multi-section Loft reaches the stack's bound `FACET_ROUNDING * area * size` since Law 1.
use solid_engine::{rounded_within, shown_step, FacePick, MeshEngine, Outline, Plane, Segment, P2};
use solid_model::Document;
use std::time::Duration;

fn l_pts(d: [f64; 4], k: f64) -> Vec<P2> {
    let [w, h, nw, nh] = d.map(|x| x * k);
    vec![
        [-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh], [w / 2. - nw, h / 2.], [-w / 2., h / 2.],
    ]
}

fn rect_pts(w: f64, h: f64) -> Vec<P2> {
    vec![[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2.], [-w / 2., h / 2.]]
}

fn path(pts: &[P2]) -> Outline {
    Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    }
}

#[test]
fn df_item9_probe_arm_checks_and_stack_bound() {
    let mut engine = MeshEngine::new();

    // Part A: 3-section L Lofts at scales k = 1, 10, 100, 1e3, 1e4, 1e5, 1e6, walls 0.05, 0.5, 1.5*k
    // plus at origin and 1e8 mm out (far), and top-open & both-open.
    // Middle section has degree-4 vertices -> cutter ALWAYS declines -> hits arm!
    let specs = [
        [40., 30., 15., 12.],
        [34., 26., 12., 10.],
        [28., 22., 10., 8.],
    ];
    for &(place_name, off) in &[("org", [0., 0., 0.]), ("far", [8e7, -6e7, 4e7])] {
        for lean in [0., 10.] {
            for k in [1., 10., 100., 1e3, 1e4, 1e5] {
                if place_name == "far" && k > 1e3 { continue; }
                let walls: Vec<f64> = if k <= 10. { vec![0.05, 0.5, 1.5 * k] } else { vec![0.05, 0.5] };
                for t in walls {
                    let mut doc = Document::new();
                    let mut ids = Vec::new();
                    for (i, d) in specs.iter().enumerate() {
                        let frac = i as f64 / 2.;
                        let Some(id) = doc.add_sketch_placed(Plane::Xy, [off[0] + k * lean * frac, off[1], off[2] + k * 25. * frac], [0.; 3]) else { continue };
                        if doc.try_sketch_add(id, path(&l_pts(*d, k))).is_err() { continue; }
                        ids.push(id);
                    }
                    if ids.len() != 3 { continue; }
                    let Ok(loft) = doc.loft(&ids) else { continue };
                    let pt = [off[0] + k * (lean - 28. / 4.), off[1] - k * 22. / 4., off[2] + k * 25.];
                    let Some(sh) = doc.shell(loft, t, Some(FacePick { point: pt, normal: [0., 0., 1.] })) else { continue };
                    let label = format!("L3_{place_name}_lean{lean}_k{k}_t{t}");
                    eprintln!("DF9_CASE {label}");
                    match engine.build_within(&doc.tagged_solid_of(sh).unwrap(), Duration::from_secs(120)) {
                        Ok(m) => {
                            let sv = m.shown_volume(0.);
                            eprintln!("DF9_RES {label} OK vol={:.3} vw={:.3} step={}", m.volume, rounded_within(sv.value, sv.error), shown_step(sv.error));
                        }
                        Err(e) => eprintln!("DF9_RES {label} ERR {}", e.message),
                    }
                }
            }
        }
    }
    // Also test the 3 V-notch rows from 4D that hit arm_sampled with cutter IN!
    for &(deg, t) in &[(15.0_f64, 0.5_f64), (12.0, 2.0), (8.0, 2.5)] {
        let nw = 2. * 22. * (deg / 2.).to_radians().tan();
        let vn = |x0: f64, y1: f64| vec![
            [x0, -30.], [30., -30.], [30., -nw/2.], [8., 0.], [30., nw/2.], [30., y1], [x0, y1],
        ];
        let mut doc = Document::new();
        let mut ids = Vec::new();
        for (z, pts) in [(0., vn(-30., 30.)), (15., vn(-29., 29.)), (30., vn(-30., 30.))] {
            let id = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
            doc.try_sketch_add(id, path(&pts)).unwrap();
            ids.push(id);
        }
        let loft = doc.loft(&ids).unwrap();
        let sh = doc.shell(loft, t, Some(FacePick { point: [-10., 0., 30.], normal: [0., 0., 1.] })).unwrap();
        let label = format!("vn3_d4_{deg}deg_t{t}");
        eprintln!("DF9_CASE {label}");
        match engine.build_within(&doc.tagged_solid_of(sh).unwrap(), Duration::from_secs(120)) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                eprintln!("DF9_RES {label} OK vol={:.3} vw={:.3} step={}", m.volume, rounded_within(sv.value, sv.error), shown_step(sv.error));
            }
            Err(e) => eprintln!("DF9_RES {label} ERR {}", e.message),
        }
    }

    // Also test the loftcopies case: Linear Pattern (separate) of a 20x14 -> 10x8 Loft joined anew, shelled 1 mm!
    {
        let mut doc = Document::new();
        let a = doc.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
        doc.try_sketch_add(a, Outline::Rect { center: [0., 0.], size: [20., 14.] }).unwrap();
        let b = doc.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        doc.try_sketch_add(b, Outline::Rect { center: [2., 1.], size: [10., 8.] }).unwrap();
        let l = doc.loft(&[a, b]).unwrap();
        let p = doc.pattern(l, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 30., count: 2 }).unwrap();
        let len = 20.0_f64.hypot(3.0);
        let sh = doc.shell(p, 1.0, Some(FacePick { point: [38.5, 1., 10.], normal: [20. / len, 0., 3. / len] })).unwrap();
        eprintln!("DF9_CASE loftcopies_linear_sep_1.0");
        match engine.build_within(&doc.tagged_solid_of(sh).unwrap(), Duration::from_secs(120)) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                eprintln!("DF9_RES loftcopies_linear_sep_1.0 OK vol={:.3} vw={:.3} step={}", m.volume, rounded_within(sv.value, sv.error), shown_step(sv.error));
            }
            Err(e) => eprintln!("DF9_RES loftcopies_linear_sep_1.0 ERR {}", e.message),
        }
    }

    // Part B: Probing the stack's bound on extreme convex 3-section and 4-section Lofts
    // Including F1 n3 lean 10 Top k=10000 origin/away wall 0.05, plus extreme aspect ratios & scales
    let conv_cases: Vec<(&str, Vec<(f64, f64, f64, f64)>, f64, [f64; 3])> = vec![
        // (z, w, d, cx)
        ("F1_n3_l10_k1e4_org_0.05", vec![(0., 40e4, 20e4, 0.), (12.5e4, 20e4, 20e4, 5e4), (25e4, 16e4, 16e4, 10e4)], 0.05, [0., 0., 0.]),
        ("F1_n3_l10_k1e4_away_0.05", vec![(0., 40e4, 20e4, 0.), (12.5e4, 20e4, 20e4, 5e4), (25e4, 16e4, 16e4, 10e4)], 0.05, [8192.125 + 61.5e4, -1000.5 - 37.25e4, 300.25 + 20.125e4]),
        ("F0_n4_l10_k1e6_org_0.05", vec![(0., 40e6, 20e6, 0.), (25e6/3., 30e6, 20e6, 10e6/3.), (50e6/3., 20e6, 20e6, 20e6/3.), (25e6, 20e6, 30e6, 10e6)], 0.05, [0., 0., 0.]),
        ("F2_n4_l10_k1e6_org_0.05", vec![(0., 24e6, 12e6, 0.), (25e6/3., 30e6, 16e6, 10e6/3.), (50e6/3., 18e6, 20e6, 20e6/3.), (25e6, 26e6, 14e6, 10e6)], 0.05, [0., 0., 0.]),
        ("thin_flat_k1e5_0.05", vec![(0., 1e7, 1e6, 0.), (1e5, 5e6, 2e6, 2e6), (2e5, 8e6, 1e6, 4e6)], 0.05, [0., 0., 0.]),
        ("steep_k1e6_0.05", vec![(0., 5e7, 2e7, 0.), (1e7, 3e7, 3e7, 4e7), (2e7, 4e7, 1e7, 8e7)], 0.05, [0., 0., 0.]),
        ("tiny_wall_max_span_0.05", vec![(0., 1.8e8, 1.8e8, 0.), (9e7, 1.4e8, 1.6e8, 0.), (1.8e8, 1.6e8, 1.2e8, 0.)], 0.05, [0., 0., 0.]),
        // Small-scale & grazing-bend & steep-pinch convex 3-section Lofts (testing Boolean weld vs 1e-12*area*size)
        ("small_k0.02_t0.05", vec![(0., 0.8, 0.4, 0.), (0.25, 0.5, 0.4, 0.1), (0.5, 0.6, 0.3, 0.2)], 0.05, [0., 0., 0.]),
        ("small_k0.05_far_t0.05", vec![(0., 2., 1., 0.), (0.625, 1.2, 1., 0.25), (1.25, 1.6, 0.8, 0.5)], 0.05, [8e7, -6e7, 4e7]),
        ("grazing_bend_1e-4_t1", vec![(0., 40., 20., 0.), (12.5, 30. - 1e-4, 20., 0.), (25., 20., 20., 0.)], 1.0, [0., 0., 0.]),
        ("grazing_bend_1e-3_t1", vec![(0., 40., 20., 0.), (12.5, 30. - 1e-3, 20., 0.), (25., 20., 20., 0.)], 1.0, [0., 0., 0.]),
        ("grazing_bend_1e-5_t0.05_far", vec![(0., 40., 20., 0.), (12.5, 30. - 1e-5, 20., 0.), (25., 20., 20., 0.)], 0.05, [8e7, -6e7, 4e7]),
        ("pinch_acute_t0.05", vec![(0., 40., 20., 0.), (12.5, 12., 12., 0.), (25., 40., 20., 0.)], 0.05, [0., 0., 0.]),
        ("pinch_acute_k1000_far_t0.05", vec![(0., 40e3, 20e3, 0.), (12.5e3, 12e3, 12e3, 0.), (25e3, 40e3, 20e3, 0.)], 0.05, [8e7, -6e7, 4e7]),
        ("pinch_acute_k1e5_t0.05", vec![(0., 40e5, 20e5, 0.), (12.5e5, 12e5, 12e5, 0.), (25e5, 40e5, 20e5, 0.)], 0.05, [0., 0., 0.]),
        ("far_1e8_k1_t0.05", vec![(0., 40., 20., 0.), (12.5, 24., 20., 5.), (25., 32., 16., 10.)], 0.05, [9e7, -9e7, 9e7]),
    ];
    // Also test slightly-twisted 3-section convex Lofts (1e-6, 1e-5, 3e-5 deg) that still enter stack::build!
    for &(deg, k, t) in &[(1e-6_f64, 1.0_f64, 1.0_f64), (1e-5, 1., 1.0), (3e-5, 1., 1.0), (1e-6, 100., 0.05), (1e-5, 100., 0.05), (1e-6, 1000., 0.05)] {
        let mut doc = Document::new();
        let mut ids = Vec::new();
        for (i, &(z, w, d, ang)) in [(0., 40.*k, 20.*k, 0.), (12.5*k, 30.*k, 20.*k, deg*0.5), (25.*k, 20.*k, 20.*k, deg)].iter().enumerate() {
            let Some(id) = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]) else { break };
            let (s, c) = ang.to_radians().sin_cos();
            let pts: Vec<P2> = rect_pts(w, d).into_iter().map(|p| [p[0]*c - p[1]*s, p[0]*s + p[1]*c]).collect();
            if doc.try_sketch_add(id, path(&pts)).is_err() { break; }
            ids.push(id);
            let _ = i;
        }
        if ids.len() != 3 { continue; }
        let Ok(loft) = doc.loft(&ids) else { continue };
        let Some(sh) = doc.shell(loft, t, Some(FacePick { point: [0., 0., 25.*k], normal: [0., 0., 1.] })) else { continue };
        let label = format!("twist3_deg{deg:e}_k{k}_t{t}");
        eprintln!("DF9_CASE {label}");
        match engine.build_within(&doc.tagged_solid_of(sh).unwrap(), Duration::from_secs(120)) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                eprintln!("DF9_RES {label} OK vol={:.3} vw={:.3} step={}", m.volume, rounded_within(sv.value, sv.error), shown_step(sv.error));
            }
            Err(e) => eprintln!("DF9_RES {label} ERR {}", e.message),
        }
    }
    for (name, secs, t, at) in conv_cases {
        let mut doc = Document::new();
        let mut ids = Vec::new();
        for (i, &(z, w, d, cx)) in secs.iter().enumerate() {
            let Some(id) = doc.add_sketch_placed(Plane::Xy, [at[0] + cx, at[1], at[2] + z], [0.; 3]) else { break };
            let mut pts = rect_pts(w, d);
            if name.starts_with("F1_") && i == 0 { pts.insert(1, [0., -d / 2.]); }
            if doc.try_sketch_add(id, path(&pts)).is_err() { break; }
            ids.push(id);
        }
        if ids.len() != secs.len() {
            eprintln!("DF9_RES {name} DOC_REFUSED");
            continue;
        }
        let Ok(loft) = doc.loft(&ids) else { continue };
        let last = secs.last().unwrap();
        let Some(sh) = doc.shell(loft, t, Some(FacePick { point: [at[0] + last.3, at[1], at[2] + last.0], normal: [0., 0., 1.] })) else { continue };
        eprintln!("DF9_CASE {name}");
        match engine.build_within(&doc.tagged_solid_of(sh).unwrap(), Duration::from_secs(120)) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                eprintln!("DF9_RES {name} OK vol={:.3} vw={:.3} step={}", m.volume, rounded_within(sv.value, sv.error), shown_step(sv.error));
            }
            Err(e) => eprintln!("DF9_RES {name} ERR {}", e.message),
        }
    }
}
