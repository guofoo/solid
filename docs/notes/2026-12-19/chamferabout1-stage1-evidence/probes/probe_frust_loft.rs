use solid_engine::{BoolMode, Engine, MeshEngine, Outline, Plane, Profile, ProfileSection, SketchFrame, Solid};

fn main() {
    let mut ex = MeshEngine::new();
    let mut tr = MeshEngine::mesh_only();

    // 1. Inspect frustum_x0 s=2 and s=4 exact vs mesh!
    let frust = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 10., height: 40. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [20., 0., 0.], rotation: [0.,0.,0.] }],
    };
    let m_fs = ex.build(&frust).unwrap();
    println!("FRUSTUM_X0 stock ex={} vol={:.6} (hand={:.6}) edges={}",
        m_fs.exact, m_fs.volume, 14000.*std::f64::consts::PI/3., m_fs.edge_info.len());
    for (i, e) in m_fs.edge_info.iter().enumerate() {
        println!("  edge #{i}: len={:.3} mid=({:.3},{:.3},{:.3}) closed={}", e.length, e.middle[0], e.middle[1], e.middle[2], e.closed);
    }
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(frust.clone()), size: s, edges: vec![[0., 0., 15.]] };
        let me = ex.build(&ch).unwrap();
        let mt = tr.build(&ch).unwrap();
        println!("  frustum_x0 s={s}: ex(exact={} vol={:.6} dV={:.6} why={:?}) | tr(raw={:.6} corr={:.6} err={:.6} dV_raw={:.6})",
            me.exact, me.volume, m_fs.volume - me.volume, me.approximation_reason(),
            mt.volume, mt.shown_volume(0.).value, mt.shown_volume(0.).error, 14642.1648 - mt.volume);
    }

    // Check pointed cone cut at x <= 0
    let pcone = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 0., height: 40. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [20., 0., 0.], rotation: [0.,0.,0.] }],
    };
    for s in [1., 2.] {
        let ch = Solid::Chamfer { solid: Box::new(pcone.clone()), size: s, edges: vec![[0., 0., 10.]] };
        println!("  pcone_x0 s={s}: ex={:?}", ex.build(&ch).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
    }

    // Check frustum cut at x <= 5 (hyperbolic edge!)
    let frust5 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 10., height: 40. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [25., 0., 0.], rotation: [0.,0.,0.] }],
    };
    let z5 = (15.0_f64*15.0 - 25.0).sqrt();
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(frust5.clone()), size: s, edges: vec![[5., 0., z5]] };
        println!("  frustum_x5 s={s}: ex={:?}", ex.build(&ch).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
        println!("  frustum_x5 s={s}: tr={:?}", tr.build(&ch).map(|m| (m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error)));
    }

    // Check circle-to-square Loft: circle R=12 at y=0, square 20x20 at y=20
    let loft_cs = Solid::Loft {
        sections: vec![
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0., 0., 0.], rotation: [0., 0., 0.] },
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 12. }] },
            },
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0., 20., 0.], rotation: [0., 0., 0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
            },
        ],
    };
    let mcs = tr.build(&loft_cs).unwrap();
    println!("LOFT_CS stock vol={:.4} edges={}", mcs.volume, mcs.edge_info.len());
    for (i, e) in mcs.edge_info.iter().enumerate() {
        println!("  edge #{i}: len={:.3} mid=({:.3},{:.3},{:.3}) closed={}", e.length, e.middle[0], e.middle[1], e.middle[2], e.closed);
    }
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(loft_cs.clone()), size: s, edges: vec![[10., 20., 0.]] };
        println!("  loft_cs top_edge s={s}: ex={:?}", ex.build(&ch).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
    }
}
