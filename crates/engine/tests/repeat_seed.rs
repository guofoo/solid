//! seedoff: a feature repeat whose input is placed repeats what lies under the placement only
//! when it is the chain's own seed's, as the document names it (`Repeat::seed`). Its first tag
//! under the placement decides: the seed's descends; another row's, no tag, or no seed named
//! pass the input through as it came (before `cpaxis`).
//!
//! The block is 60 x 20 x 40 about the origin (48000 mm3); a Hole is dia 4 x 5 deep, straight,
//! 20 pi mm3. The repeat keeps the original and adds one copy.
use solid_engine::{Engine, FacePick, HoleShape, MeshEngine, NodeTag, PatternStep, Plane3, Repeat, RepeatOperation, Solid};
use std::f64::consts::PI;

const BLOCK: f64 = 60. * 20. * 40.;
const HOLE: f64 = 20. * PI;

fn hole(x: f64) -> Solid {
    Solid::Hole {
        solid: Box::new(Solid::Box { size: [60., 20., 40.] }),
        shape: HoleShape::Straight,
        diameter: 4.,
        depth: Some(5.),
        at: FacePick { point: [x, 10., 0.], normal: [0., 1., 0.] },
    }
}

fn placed(solid: Solid) -> Solid {
    Solid::Placed { solid: Box::new(solid), position: [0.; 3], rotation: [0.; 3] }
}

fn volume(operation: RepeatOperation, seed: Option<u64>, input: Solid) -> f64 {
    let repeat = Repeat { operation, position: [0.; 3], rotation: [0.; 3], whole_body: false, seed, name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted } };
    let mesh = MeshEngine::new().build(&repeat.solid_for(input, Some(10)).unwrap()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh.volume
}

#[test]
fn a_placed_input_is_repeated_only_under_its_own_seeds_tag() {
    let pattern = || RepeatOperation::Pattern { step: PatternStep::Linear([20., 0., 0.]), count: 2 };
    let mirror = || RepeatOperation::Mirror { plane: Plane3::Yz, offset: 0., keep: true };
    let cases: [(&str, RepeatOperation, Option<u64>, Solid, f64); 6] = [
        // A picked-axis pattern's copies, placed in their seed's frame: the seed is Hole 7.
        ("the seed's own tag", pattern(), Some(7), placed(hole(-10.).tagged(NodeTag::new(7, "Hole 7"))), 2.),
        ("the seed's own tag, a Mirror", mirror(), Some(7), placed(hole(10.).tagged(NodeTag::new(7, "Hole 7"))), 2.),
        // The fault's shape: Mirror 9 over a switched-off Hole 8 hands on the stock, whose last
        // feature is Hole 18. The chain's seed is Hole 8.
        ("another row's tag", mirror(), Some(8), placed(hole(10.).tagged(NodeTag::new(18, "Hole 18"))).tagged(NodeTag::new(9, "Mirror 9")), 1.),
        ("another row's tag, a Pattern", pattern(), Some(8), placed(hole(-10.).tagged(NodeTag::new(18, "Hole 18"))), 1.),
        ("no tag", mirror(), Some(8), placed(hole(10.)), 1.),
        ("no seed named", mirror(), None, placed(hole(10.).tagged(NodeTag::new(7, "Hole 7"))), 1.),
    ];
    let mut wrong = Vec::new();
    for (name, operation, seed, input, holes) in cases {
        let (got, hand) = (volume(operation, seed, input), BLOCK - holes * HOLE);
        if (got - hand).abs() > 1e-3 { wrong.push(format!("{name}: {got:.3} for {hand:.3}")); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
