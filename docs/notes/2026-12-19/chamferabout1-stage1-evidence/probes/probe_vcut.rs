
use solid_engine::{BoolMode, Engine, MeshEngine, Outline, Plane, Profile, Segment, Solid};
fn main() {
    let cube = Solid::Placed { solid: Box::new(Solid::Box { size: [20.,20.,20.] }), position: [10.,10.,10.], rotation: [0.,0.,0.] };
    let vcut = Solid::Placed {
        solid: Box::new(Solid::Extrude {
            profile: Profile { outlines: vec![Outline::Path {
                start: [10., -20.],
                segments: vec![Segment::Line { to: [14., -14.] }, Segment::Line { to: [6., -14.] }],
            }] },
            plane: Plane::Xz, height: 5., both: false,
        }),
        position: [0., 15., 0.], rotation: [0., 0., 0.],
    };
    let stock = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(cube), tools: vec![vcut] };
    let mut ex = MeshEngine::new();
    let mut tr = MeshEngine::mesh_only();
    for s in [1., 2.] {
        let ch1 = Solid::Chamfer { solid: Box::new(stock.clone()), size: s, edges: vec![[5., 20., 20.]] };
        let ch2 = Solid::Chamfer { solid: Box::new(stock.clone()), size: s, edges: vec![[5., 20., 20.], [15., 20., 20.]] };
        println!("s={s} 1-pick ex={:?}", ex.build(&ch1).map(|m| (m.exact, m.volume, m.approximation_reason().map(str::to_owned))));
        println!("s={s} 1-pick tr={:?}", tr.build(&ch1).map(|m| m.volume));
        println!("s={s} 2-pick tr={:?}", tr.build(&ch2).map(|m| m.volume));
    }
}
