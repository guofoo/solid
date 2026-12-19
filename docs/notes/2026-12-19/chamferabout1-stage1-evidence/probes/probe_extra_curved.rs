
use solid_engine::{BoolMode, Engine, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid};
fn main() {
    let mut tr = MeshEngine::mesh_only();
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
    for s in [1., 2., 4.] {
        let ch = Solid::Chamfer { solid: Box::new(loft_cs.clone()), size: s, edges: vec![[12., 0., 0.]] };
        println!("loft_cs bot s={s}: {:?}", tr.build(&ch).map(|m| (m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error)));
    }
    let tor = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Torus { radius: 20., tube: 8. }),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [80., 40., 80.] }), position: [0., 20., 0.], rotation: [0.,0.,0.] }],
    };
    let ch_t6 = Solid::Chamfer { solid: Box::new(tor), size: 6., edges: vec![[28., 0., 0.]] };
    println!("torus_outer s=6: {:?}", tr.build(&ch_t6).map(|m| (m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error)));

    let a = 149.0_f64.to_radians();
    let p1 = [20., 0.]; let p2 = [20.*a.cos(), 20.*a.sin()]; let p3 = [p1[0]+p2[0], p1[1]+p2[1]];
    let pr149 = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path { start: [0.,0.], segments: vec![Segment::Line { to: p1 }, Segment::Line { to: p3 }, Segment::Line { to: p2 }] }] },
        plane: Plane::Xz, height: 20., both: false,
    };
    let ch149 = Solid::Chamfer { solid: Box::new(pr149), size: 2., edges: vec![[0., 10., 0.]] };
    println!("prism_149 s=2: {:?}", tr.build(&ch149).map(|m| (m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error)));
}
