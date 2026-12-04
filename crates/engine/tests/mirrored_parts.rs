//! Review K (question 2): is a body the Mirror feature makes measured right? The kernel measures
//! a round face it has built by a scale of -1 wrong (`turned_extrusions.rs`); a Mirror is built
//! another way, and holds its closed form: a cylinder, a cone, a filleted block and a block
//! with a hole, each mirrored alone and kept beside its original. So does a drafted extrusion
//! downward, which is placed by a turn.
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

#[test]
fn a_mirrored_part_holds_its_closed_form() {
    let block = Solid::Placed { solid: Box::new(Solid::Box { size: [10., 8., 6.] }), position: [12., 0., 0.], rotation: [0.; 3] };
    let cases: Vec<(&str, Solid, f64)> = vec![
        ("a turned cylinder", Solid::Placed { solid: Box::new(Solid::Cylinder { radius: 5., top_radius: 5., height: 20. }), position: [12., 0., 3.], rotation: [20., 0., 10.] }, PI * 25. * 20.),
        ("a cone", Solid::Placed { solid: Box::new(Solid::Cylinder { radius: 6., top_radius: 2., height: 15. }), position: [15., 1., -2.], rotation: [0., 0., 30.] }, PI * 15. / 3. * (36. + 12. + 4.)),
        // A fillet of 2 along an edge 6 long takes 4 (1 - pi/4) of section.
        ("a filleted block", Solid::Fillet { solid: Box::new(block.clone()), radius: 2., edges: vec![[17., 4., 0.]] }, 480. - 6. * 4. * (1. - PI / 4.)),
        ("a block with a hole", Solid::Boolean { mode: BoolMode::Difference, a: Box::new(block.clone()), tools: vec![Solid::Placed { solid: Box::new(Solid::Cylinder { radius: 2., top_radius: 2., height: 20. }), position: [12., 0., 0.], rotation: [0.; 3] }] }, 480. - PI * 4. * 8.),
    ];
    for (what, solid, one) in cases {
        for keep in [false, true] {
            let mirrored = Solid::Mirror { solid: Box::new(solid.clone()), plane: Plane3::Yz, offset: 0., keep };
            let mesh = MeshEngine::new().build_within(&mirrored, hang()).unwrap();
            assert!(mesh.exact, "{what}");
            let truth = if keep { 2. * one } else { one };
            let error = mesh.volume_error().unwrap();
            eprintln!("{what}, mirrored{}: off {:.1e} of {error:.1e}", if keep { " and kept" } else { "" }, mesh.volume - truth);
            assert!((mesh.volume - truth).abs() <= error, "{what} keep {keep}: {} for {truth}", mesh.volume);
        }
    }
    let circle = Profile { outlines: vec![Outline::Circle { center: [3., 4.], radius: 10. }] };
    let top = 10. - 20. * 5f64.to_radians().tan();
    for height in [20., -20.] {
        let mesh = MeshEngine::new().build_within(&Solid::DraftedExtrude { profile: circle.clone(), plane: Plane::Xy, height, both: false, draft: 5. }, hang()).unwrap();
        let truth = PI * 20. / 3. * (100. + 10. * top + top * top);
        assert!((mesh.volume - truth).abs() <= mesh.volume_error().unwrap(), "drafted {height}: {} for {truth}", mesh.volume);
    }
}
