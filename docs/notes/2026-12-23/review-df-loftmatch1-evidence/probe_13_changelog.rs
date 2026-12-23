// Review DF probe for Item 13: verifying specific CHANGELOG.md claims on the trial (1bef9ff2).
use solid_engine::{
    rounded_within, shown_step, Engine, FacePick, MeshEngine, Outline, Plane, Profile,
    ProfileSection, Segment, SketchFrame, Solid, P2,
};
use solid_model::Document;
use std::time::Duration;

fn rot(p: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}
fn rect(w: f64, h: f64, deg: f64, off: P2) -> Vec<P2> {
    [[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2.], [-w / 2., h / 2.]]
        .iter()
        .map(|&p| { let q = rot(p, deg); [q[0] + off[0], q[1] + off[1]] })
        .collect()
}
fn l_poly(w: f64, h: f64, nw: f64, nh: f64, off: P2) -> Vec<P2> {
    [
        [-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh], [w / 2. - nw, h / 2.], [-w / 2., h / 2.],
    ].iter().map(|p| [p[0] + off[0], p[1] + off[1]]).collect()
}
fn sec(z: f64, pts: &[P2]) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() }] },
    }
}

fn show(label: &str, engine: &mut MeshEngine, solid: &Solid) {
    match engine.build_within(solid, Duration::from_secs(120)) {
        Err(e) => println!("{label}: ERR {}", e.message),
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let vw = rounded_within(sv.value, sv.error);
            let vs = shown_step(sv.error);
            let route = if m.exact { "exact" } else { "about" };
            println!("{label}: {route} mesh={:.6} shown={:.6} +- {:.6} written={:.6} step={vs}", m.volume, sv.value, sv.error, vw);
        }
    }
}

#[test]
fn df_item13_changelog_checks() {
    let mut engine = MeshEngine::new();

    // 1. L of 40x30 less 15x12 lofted 25 mm to 30x24 less 10x10 moved 10 mm, 1.3 mm wall, top open
    // Changelog says: reads "about 5000 mm3"; the part is 5115.334, and the body built is 5114.266.
    {
        let loft = Solid::Loft { sections: vec![sec(0., &l_poly(40., 30., 15., 12., [0., 0.])), sec(25., &l_poly(30., 24., 10., 10., [10., 0.]))] };
        let sh = Solid::Shell { solid: Box::new(loft), thickness: 1.3, open: vec![FacePick { point: [2., -6., 25.], normal: [0., 0., 1.] }] };
        show("changelog_L_1.3_lean10", &mut engine, &sh);
    }

    // 2. 1 mm Shell of 40x20 to 20x20 Loft turned 1e-5 deg and 1e-4 deg
    // Changelog says: 1e-5 deg -> "about 3143.36 mm3": 3143.357 +- 0.001; 1e-4 deg -> "about 3000 mm3", 3134.124 +- 89.124
    for deg in [1e-5, 1e-4] {
        let loft = Solid::Loft { sections: vec![sec(0., &rect(40., 20., 0., [0., 0.])), sec(25., &rect(20., 20., deg, [0., 0.]))] };
        let sh = Solid::Shell { solid: Box::new(loft), thickness: 1.0, open: vec![FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] }] };
        show(&format!("changelog_40x20_turn_{deg:e}_shell1"), &mut engine, &sh);
    }

    // 3. Loft 40x20, 30x20, 20x20, 20x30 over 25 mm, 1.7 mm wall, top open -> 5037.533
    {
        let loft = Solid::Loft {
            sections: vec![
                sec(0., &rect(40., 20., 0., [0., 0.])),
                sec(25. / 3., &rect(30., 20., 0., [0., 0.])),
                sec(50. / 3., &rect(20., 20., 0., [0., 0.])),
                sec(25., &rect(20., 30., 0., [0., 0.])),
            ],
        };
        let sh = Solid::Shell { solid: Box::new(loft), thickness: 1.7, open: vec![FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] }] };
        show("changelog_4sec_wall1.7", &mut engine, &sh);
    }

    // 4. Three squares of 20, 14, 10 mm -> "about 8000 mm3" (check height 25? Actually loftnames uses 0, 15, 30 or 0, 20, 40)
    // 5. Three rectangles 16x8, 23x11.5, 30x15 on XZ at 0, 20, 40 (about Loft) with 0.8 and 1.8 mm walls
    for w in [0.8, 1.8] {
        let mut doc = Document::new();
        let mut ids = Vec::new();
        for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
            let sk = doc.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
            doc.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [2. * r, r] }).unwrap();
            ids.push(sk);
        }
        let loft = doc.loft(&ids).unwrap();
        let sh = doc.shell(loft, w, Some(FacePick { point: [0., 40., 0.], normal: [0., 1., 0.] })).unwrap();
        show(&format!("changelog_aboutLoft_wall_{w}"), &mut engine, &doc.tagged_solid_of(sh).unwrap());
    }

    // 6. Three circles of radius 15, 10, 15 (check height 20? 40?)
    // 7. Loft 40m across, 60m out, 0.05 mm wall (F1 n3 lean 10 Top k=1000 away wall 0.05) -> already in item56_trial.tsv!
    // 8. 0.5 Fillet and 0.5 Chamfer on long corner edge of 40x20 to 20x20 Loft
    {
        let loft = Solid::Loft { sections: vec![sec(0., &rect(40., 20., 0., [0., 0.])), sec(25., &rect(20., 20., 0., [0., 0.]))] };
        let fil = Solid::Fillet { solid: Box::new(loft.clone()), radius: 0.5, edges: vec![[15., 10., 12.5]] };
        let chm = Solid::Chamfer { solid: Box::new(loft), size: 0.5, edges: vec![[15., 10., 12.5]] };
        show("changelog_40x20_fillet_0.5_final", &mut engine, &fil);
        show("changelog_40x20_chamfer_0.5_final", &mut engine, &chm);
        let m_ch_tri = MeshEngine::mesh_only().build(&chm).unwrap();
        let sv = m_ch_tri.shown_volume(0.);
        println!("changelog_40x20_chamfer_0.5_mesh_only: mesh={:.6} shown={:.6} +- {:.6} written={:.6} step={}", m_ch_tri.volume, sv.value, sv.error, rounded_within(sv.value, sv.error), shown_step(sv.error));
    }
}
