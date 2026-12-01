use solid_engine::{
    compose_placements, placement_matrix, Engine, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment,
    SketchFrame, Solid, SweepPath,
};
use std::f64::consts::PI;

fn frame(plane: Plane) -> SketchFrame {
    SketchFrame {
        plane,
        position: [0.; 3],
        rotation: [0.; 3],
    }
}
fn section(plane: Plane, outlines: Vec<Outline>) -> ProfileSection {
    ProfileSection {
        frame: frame(plane),
        profile: Profile { outlines },
    }
}
fn circle(r: f64) -> Outline {
    Outline::Circle {
        center: [0.; 2],
        radius: r,
    }
}
fn moved(frame: &mut SketchFrame) {
    (frame.position, frame.rotation) =
        compose_placements(([13., -7., 31.], [26., 51., -17.]), (frame.position, frame.rotation));
}
#[test]
fn rotating_and_moving_both_inputs_together_rigidly_moves_the_whole_sweep_or_loft() {
    let p = section(
        Plane::Yz,
        vec![Outline::Rect {
            center: [1., 1.],
            size: [4., 2.],
        }],
    );
    let q = SweepPath {
        frame: frame(Plane::Xy),
        start: [0.; 2],
        segments: vec![Segment::Line { to: [20., 0.] }, Segment::Line { to: [20., 15.] }],
        closed: false,
    };
    let mut end = p.clone();
    end.frame.position = [30., 0., 0.];
    end.frame.rotation = [180., 0., 180.];
    for mut solid in [
        Solid::Loft {
            sections: vec![p.clone(), end],
        },
        Solid::Sweep {
            profile: Box::new(p),
            path: Box::new(q),
        },
    ] {
        let mut engine = MeshEngine::new();
        let before = engine.build(&solid).unwrap();
        match &mut solid {
            Solid::Loft { sections } => sections.iter_mut().for_each(|s| moved(&mut s.frame)),
            Solid::Sweep { profile, path } => {
                moved(&mut profile.frame);
                moved(&mut path.frame);
            }
            _ => unreachable!(),
        }
        let m = placement_matrix([13., -7., 31.], [26., 51., -17.]);
        let after = engine.build(&solid).unwrap();
        assert!(
            (after.volume - before.volume).abs() < 1e-6,
            "{} vs {}",
            before.volume,
            after.volume
        );
        for (axis, row) in m.iter().enumerate() {
            let coords = before
                .positions
                .iter()
                .map(|p| (0..3).map(|k| p[k] as f64 * row[k]).sum::<f64>() + row[3]);
            assert!((after.min[axis] as f64 - coords.clone().fold(f64::INFINITY, f64::min)).abs() < 1e-4);
            assert!((after.max[axis] as f64 - coords.fold(f64::NEG_INFINITY, f64::max)).abs() < 1e-4);
        }
    }
}
#[test]
fn an_outward_draft_flares_while_a_sweep_preserves_a_profiles_hole() {
    let mut engine = MeshEngine::new();
    let e = Solid::DraftedExtrude {
        profile: Profile {
            outlines: vec![circle(10.)],
        },
        plane: Plane::Xy,
        height: 20.,
        both: false,
        draft: -5.,
    };
    let inset = 20. * 5_f64.to_radians().tan();
    let expected = 20. * PI * (100. + 10. * inset + inset * inset / 3.);
    assert!((engine.build(&e).unwrap().volume / expected - 1.).abs() < 0.003);
    let p = section(Plane::Yz, vec![circle(4.), circle(2.)]);
    let q = SweepPath {
        frame: frame(Plane::Xy),
        start: [0.; 2],
        segments: vec![Segment::Line { to: [30., 0.] }],
        closed: false,
    };
    let tube = Solid::Sweep {
        profile: Box::new(p),
        path: Box::new(q),
    };
    assert!((engine.build(&tube).unwrap().volume / (PI * 12. * 30.) - 1.).abs() < 0.003);
}
