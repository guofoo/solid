use solid_engine::{BoolMode, Engine, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, SweepPath};

fn main() {
    let mut ex = MeshEngine::new();
    let mut tr = MeshEngine::mesh_only();

    // 1. Bent Sweep: 20x20 square on XY plane centered at (30, 0), swept along 90 deg arc in XZ from (30,0) through (30*cos45, 30*sin45) to (0, 30)
    // On Plane::Xz, u = +X, v = -Z, normal = +Y.
    // Path in XZ: start = [30, 0] -> world (30, 0, 0). through = [30*c, 30*c] -> world (21.21, 0, -21.21). to = [0, 30] -> world (0, 0, -30).
    // Profile on XY at z=0: Rect center [30, 0], size [20, 20] -> x in [20, 40], y in [-10, 10], z = 0!
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let sweep = Solid::Sweep {
        profile: Box::new(ProfileSection {
            frame: SketchFrame { plane: Plane::Xy, position: [0., 0., 0.], rotation: [0., 0., 0.] },
            profile: Profile { outlines: vec![Outline::Rect { center: [30., 0.], size: [20., 20.] }] },
        }),
        path: Box::new(SweepPath {
            frame: SketchFrame { plane: Plane::Xz, position: [0., 0., 0.], rotation: [0., 0., 0.] },
            start: [30., 0.],
            segments: vec![Segment::Arc { through: [30.*c, 30.*c], to: [0., 30.] }],
            closed: false,
        }),
    };
    let ms = tr.build(&sweep).unwrap();
    println!("SWEEP stock vol={:.4} (hand={:.4}) bb={:?}..{:?} edges={}",
        ms.volume, 6000.*std::f64::consts::PI, ms.min, ms.max, ms.edge_info.len());
    // Outer vertical cap edge at (40, 0, 0), inner vertical cap edge at (20, 0, 0)
    for (label, pick) in [("outer", [40., 0., 0.]), ("inner", [20., 0., 0.])] {
        let ch = Solid::Chamfer { solid: Box::new(sweep.clone()), size: 4., edges: vec![pick] };
        let me = ex.build(&ch).unwrap();
        println!("  sweep {label} s=4: exact={} raw={:.4} corr={:.4} err={:.4} why={:?}",
            me.exact, me.volume, me.shown_volume(0.).value, me.shown_volume(0.).error, me.approximation_reason());
    }

    // 2. Twisted square Loft: 20x20 at y=0, 20x20 rotated 30 deg at y=20
    let loft30 = Solid::Loft {
        sections: vec![
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0., 0., 0.], rotation: [0., 0., 0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
            },
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0., 20., 0.], rotation: [0., 30., 0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
            },
        ],
    };
    let ml = tr.build(&loft30).unwrap();
    println!("LOFT30 stock vol={:.4} edges={}", ml.volume, ml.edge_info.len());
    for (i, e) in ml.edge_info.iter().enumerate() {
        println!("  edge #{i}: len={:.3} mid=({:.3},{:.3},{:.3}) closed={}", e.length, e.middle[0], e.middle[1], e.middle[2], e.closed);
    }
    // Try chamfer on bottom rim edge AND on a slanted side edge!
    let ch_l_side = Solid::Chamfer { solid: Box::new(loft30.clone()), size: 2., edges: vec![ml.edge_info[0].middle] };
    println!("  loft30 edge#0 s=2: {:?}", ex.build(&ch_l_side).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
    // Also pick a side edge (mid.y near 10)
    if let Some(se) = ml.edge_info.iter().find(|e| (e.middle[1] - 10.).abs() < 2.) {
        let ch_se = Solid::Chamfer { solid: Box::new(loft30.clone()), size: 2., edges: vec![se.middle] };
        println!("  loft30 side edge s=2: {:?}", ex.build(&ch_se).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
    }

    // 3. Frustum cut flat at x <= 0
    let frust = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 10., height: 40. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [20., 0., 0.], rotation: [0.,0.,0.] }],
    };
    let mf = tr.build(&frust).unwrap();
    println!("FRUSTUM_X0 stock vol={:.4} edges={}", mf.volume, mf.edge_info.len());
    // Slant generator edge at x=0, y=0, z=15
    let ch_f = Solid::Chamfer { solid: Box::new(frust.clone()), size: 4., edges: vec![[0., 0., 15.]] };
    println!("  frustum_x0 s=4 ex: {:?}", ex.build(&ch_f).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
    println!("  frustum_x0 s=4 tr: {:?}", tr.build(&ch_f).map(|m| (m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error)));

    // 4. Sphere R=20 cut at y <= 0, chamfer rim (20, 0, 0)
    let sph = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Sphere { radius: 20. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [60., 40., 60.] }), position: [0., 20., 0.], rotation: [0.,0.,0.] }],
    };
    let ch_s = Solid::Chamfer { solid: Box::new(sph), size: 4., edges: vec![[20., 0., 0.]] };
    println!("  sphere_y0 s=4 ex: {:?}", ex.build(&ch_s).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));

    // 5. Torus R=20 a=8 cut at y <= 0, chamfer outer (28,0,0) and inner (12,0,0)
    let tor = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Torus { radius: 20., tube: 8. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [80., 40., 80.] }), position: [0., 20., 0.], rotation: [0.,0.,0.] }],
    };
    for (lbl, pk) in [("outer", [28., 0., 0.]), ("inner", [12., 0., 0.])] {
        let ch_t = Solid::Chamfer { solid: Box::new(tor.clone()), size: 4., edges: vec![pk] };
        println!("  torus_y0 {lbl} s=4 ex: {:?}", ex.build(&ch_t).map(|m| (m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason().map(str::to_owned))));
    }
}
