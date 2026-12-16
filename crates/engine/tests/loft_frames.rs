//! The two grids describe drawings, not a choice of seam or of which end to start at.
use solid_engine::{
    Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid,
};
use std::sync::Arc;

fn at(z: f64, turn: f64, outline: Outline) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0., 0., z],
            rotation: [0., 0., turn],
        },
        profile: Profile {
            outlines: vec![outline],
        },
    }
}
fn build(sections: impl Into<Vec<ProfileSection>>) -> Arc<Mesh> {
    MeshEngine::new()
        .build(&Solid::Loft {
            sections: sections.into(),
        })
        .unwrap()
}
fn circle() -> Outline {
    Outline::Circle {
        center: [0., 0.],
        radius: 8.,
    }
}
fn rect() -> Outline {
    Outline::Rect {
        center: [0., 0.],
        size: [16., 8.],
    }
}
fn d() -> Outline {
    Outline::Path {
        start: [-5., -5.],
        segments: vec![
            Segment::Line { to: [0., -5.] },
            Segment::Arc {
                through: [5., 0.],
                to: [0., 5.],
            },
            Segment::Line { to: [-5., 5.] },
        ],
    }
}
#[test]
fn why_a_loft_still_needs_triangles() {
    let cases = [
        (
            vec![
                at(0., 0., circle()),
                at(20., 0., circle()),
                at(40., 0., circle()),
            ],
            "an exact loft needs two sections",
        ),
        (
            vec![at(0., 0., circle()), at(40., 37., rect())],
            "a loft between a round and a straight-sided section uses triangles",
        ),
        (
            vec![at(0., 0., rect()), at(40., 37., rect())],
            "an exact loft needs the sides of the rectangles to be parallel",
        ),
        (
            vec![at(0., 0., d()), at(40., 37., d())],
            "an exact loft needs identical outlines here, directly in line",
        ),
        (
            vec![at(0., 0., circle()), at(0.04, 0., circle())],
            "an exact loft needs a gap from 0.05 to 100000 mm",
        ),
    ];
    for (pair, reason) in cases {
        let mesh = build(pair);
        assert!(!mesh.exact);
        assert_eq!(mesh.approximation_reason(), Some(reason));
    }
}

#[test]
fn equal_arcs_can_start_elsewhere_and_run_backwards() {
    // The second grid is shifted 10 along X. (3,4) picks the same semicircle.
    let mut second = at(
        40.,
        0.,
        Outline::Path {
            start: [-10., 5.],
            segments: vec![
                Segment::Arc {
                    through: [-7., 4.],
                    to: [-10., -5.],
                },
                Segment::Line { to: [-15., -5.] },
                Segment::Line { to: [-15., 5.] },
            ],
        },
    );
    second.frame.position[0] = 10.;
    let mesh = build([at(0., 0., d()), second.clone()]);
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    assert!((mesh.volume - 3570.796327).abs() < 0.0005);
    second.frame.position[0] += 0.00001;
    assert!(!build([at(0., 0., d()), second]).exact);
}

#[test]
fn parallel_rectangles_need_not_follow_either_grid() {
    // Two 3:4:5 axes, (4,3) and (-3,4). Widths 20,40 and heights 10,20.
    let path = |k: f64| Outline::Path {
        start: [-5. * k, -10. * k],
        segments: vec![
            Segment::Line {
                to: [11. * k, 2. * k],
            },
            Segment::Line {
                to: [5. * k, 10. * k],
            },
            Segment::Line {
                to: [-11. * k, -2. * k],
            },
        ],
    };
    let turn = 3f64.atan2(4.).to_degrees();
    for second in [
        at(30., 0., path(2.)),
        at(
            30.,
            turn,
            Outline::Rect {
                center: [0.; 2],
                size: [40., 20.],
            },
        ),
    ] {
        let mesh = build([at(0., 0., path(1.)), second]);
        assert!(mesh.exact, "{:?}", mesh.approximation_reason());
        assert!((mesh.volume - 14000.).abs() < 0.0005);
        let [lo, hi] = mesh.exact_bounds.unwrap();
        for (actual, expected) in lo.into_iter().chain(hi).zip([-22., -20., 0., 22., 20., 30.]) {
            assert!((actual - expected).abs() < 1e-6, "{lo:?} {hi:?}");
        }
    }
}
