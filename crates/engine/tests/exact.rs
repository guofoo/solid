use solid_engine::*;
use std::f64::consts::PI;

fn block() -> Solid {
    Solid::Box {
        size: [20., 12., 16.],
    }
}
fn cylinder() -> Solid {
    Solid::Cylinder {
        radius: 3.,
        top_radius: 3.,
        height: 20.,
    }
}
fn placed(solid: Solid, position: P3) -> Solid {
    Solid::Placed {
        solid: Box::new(solid),
        position,
        rotation: [0.; 3],
    }
}
fn profile(outline: Outline) -> Profile {
    Profile {
        outlines: vec![outline],
    }
}

#[test]
fn the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces() {
    let edge = vec![[0., 6., 8.]];
    let corner = 1. - PI / 4.;
    let core_area = 2. * (18. * 10. + 18. * 14. + 10. * 14.);
    let ring = profile(Outline::Rect {
        center: [3.5, 3.],
        size: [3., 6.],
    });
    let l = profile(Outline::Path {
        start: [0., 0.],
        segments: [[8., 0.], [8., 3.], [3., 3.], [3., 7.], [0., 7.]]
            .map(|to| Segment::Line { to })
            .to_vec(),
    });
    let cases = [
        (block(), 3840., 1504.),
        (cylinder(), 180. * PI, 138. * PI),
        (
            Solid::Boolean {
                mode: BoolMode::Difference,
                a: block().into(),
                tools: vec![cylinder()],
            },
            3840. - 108. * PI,
            1504. + 54. * PI,
        ),
        (
            Solid::Boolean {
                mode: BoolMode::Union,
                a: block().into(),
                tools: vec![placed(block(), [10., 0., 0.])],
            },
            5760.,
            2064.,
        ),
        (
            Solid::Extrude {
                profile: l,
                plane: Plane::Xz,
                height: 5.,
                both: false,
            },
            180.,
            222.,
        ),
        (
            Solid::Revolve {
                profile: ring,
                plane: Plane::Xy,
                angle: 360.,
            },
            126. * PI,
            126. * PI,
        ),
        (
            Solid::Fillet {
                solid: block().into(),
                radius: 1.,
                edges: edge.clone(),
            },
            3840. - 20. * corner,
            1504. + 20. * (PI / 2. - 2.) - 2. * corner,
        ),
        (
            Solid::Fillet {
                solid: block().into(),
                radius: 1.,
                edges: vec![],
            },
            2520. + core_area + 42. * PI + 4. * PI / 3.,
            core_area + 84. * PI + 4. * PI,
        ),
        (
            Solid::Chamfer {
                solid: block().into(),
                size: 1.,
                edges: edge,
            },
            3830.,
            1504. + 20. * (2_f64.sqrt() - 2.) - 1.,
        ),
        (
            Solid::Shell {
                solid: block().into(),
                thickness: 1.,
                open: Some(FacePick {
                    point: [0., 6., 0.],
                    normal: [0., 1., 0.],
                }),
            },
            1068.,
            2208.,
        ),
    ];
    let mut engine = MeshEngine::new();
    for (solid, v, a) in cases {
        let mesh = engine.build(&solid).unwrap();
        assert!(mesh.exact, "{solid:?} used fallback");
        assert!(
            (mesh.volume - v).abs() < v * 1e-6 && (mesh.area - a).abs() < a * 1e-6,
            "{solid:?} gave volume {} and area {}, expected {v} and {a}",
            mesh.volume,
            mesh.area
        );
    }
}

#[test]
fn a_hole_crossing_the_plate_edge_removes_only_the_material_inside_the_plate() {
    let mut engine = MeshEngine::new();
    for (x, remaining) in [
        (5., 100. - 2. * PI),
        (4., 100. - 4. * PI + (4. * PI / 3. - 3_f64.sqrt())),
    ] {
        let p = Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [10.; 2],
                },
                Outline::Circle {
                    center: [x, 0.],
                    radius: 2.,
                },
            ],
        };
        let solid = Solid::Extrude {
            profile: p,
            plane: Plane::Xy,
            height: 3.,
            both: false,
        };
        let mesh = engine.build(&solid).unwrap();
        assert!(
            mesh.exact && (mesh.volume - 3. * remaining).abs() < 1e-4,
            "{x}: {}, exact {}",
            mesh.volume,
            mesh.exact
        );
        assert!(MeshEngine::mesh_only().build(&solid).is_err());
    }
}
