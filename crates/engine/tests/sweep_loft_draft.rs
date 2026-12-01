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

#[test]
fn a_square_to_circle_loft_is_the_untwisted_ruled_surface_and_shades_smoothly() {
    // A 20 mm square on Front and a radius 4 circle 40 mm in front of it. Matched at equal
    // fractions of their perimeters from the point straight right of each middle, a corner of the
    // square meets the circle at 45 degrees. The side is the ruled surface between them, whose
    // volume is h / 3 (A + M + B) with M the mixed area of the matched outlines: 144.051 here,
    // so 40 / 3 (400 + 144.051 + 16 pi) = 7924.215 for a true circle (a little less for the
    // circle's polygon).
    let mut top = section(Plane::Xy, vec![circle(4.)]);
    top.frame.position = [0., 0., 40.];
    let bottom = section(Plane::Xy, vec![Outline::Rect { center: [0.; 2], size: [20., 20.] }]);
    let m = MeshEngine::new().build(&Solid::Loft { sections: vec![bottom, top] }).unwrap();
    assert!((m.volume - 7924.215).abs() < 5., "{}", m.volume);
    // The only sharp edges are the two rims and the square's corners fading up the side: no
    // sawtooth of edges along the rulings.
    let on_corner_ruling = |p: [f32; 3]| {
        let t = f64::from(p[2]) / 40.;
        let half = 10. * (1. - t) + 4. / 2_f64.sqrt() * t;
        (f64::from(p[0]).abs() - half).abs() < 1e-3 && (f64::from(p[1]).abs() - half).abs() < 1e-3
    };
    for [a, b] in &m.edges {
        let on_cap = |p: [f32; 3]| p[2].abs() < 1e-4 || (p[2] - 40.).abs() < 1e-4;
        let cap_rim = on_cap(*a) && on_cap(*b) && (a[2] - b[2]).abs() < 1e-4;
        assert!(cap_rim || (on_corner_ruling(*a) && on_corner_ruling(*b)), "sharp edge {a:?} to {b:?}");
    }
    // Bounds: the square at the bottom, the circle at the top.
    for i in 0..2 {
        assert!((m.min[i] + 10.).abs() < 1e-4 && (m.max[i] - 10.).abs() < 1e-4);
    }
    assert!(m.min[2].abs() < 1e-4 && (m.max[2] - 40.).abs() < 1e-4);
}

#[test]
fn cancellation_interrupts_section_preparation_before_a_later_invalid_input() {
    use std::cell::Cell;
    let profile = section(Plane::Xy, vec![circle(1.)]);
    let sections = (0..100).map(|i| {
        let mut s = profile.clone();
        s.frame.position[2] = i as f64;
        if i == 99 { s.profile.outlines = vec![circle(-1.)]; }
        s
    }).collect();
    let mut segments: Vec<_> = (1..=100).map(|x| Segment::Line { to: [x as f64, 0.] }).collect();
    segments.push(Segment::Line { to: [0., 0.] });
    for body in [Solid::Loft { sections }, Solid::Sweep { profile: Box::new(profile),
        path: Box::new(SweepPath { frame: frame(Plane::Xy), start: [0.; 2], segments, closed: false }) }] {
        let polls = Cell::new(0);
        let error = MeshEngine::new().build_cancellable(&body, &|| {
            polls.set(polls.get() + 1);
            polls.get() >= 8
        }).unwrap_err();
        assert_eq!(error.message, "Build cancelled.");
    }
}
