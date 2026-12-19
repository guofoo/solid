use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

// A parallel cone has the same slope. At a fixed height its radius changes
// by t / cos(angle), and the cavity ends at its apex if the top cap is higher.
fn drafted() -> Solid {
    Solid::DraftedExtrude {
        profile: Profile {
            outlines: vec![Outline::Circle {
                center: [0.; 2],
                radius: 24.,
            }],
        },
        plane: Plane::Xz,
        height: 30.,
        both: false,
        draft: (22_f64 / 30.).atan().to_degrees(),
    }
}

fn check_draft(opening: bool) {
    let slope = 22_f64 / 30.;
    let r = 24. - 5. * slope.hypot(1.) - 5. * slope;
    let expected = PI * (30. * (24. * 24. + 24. * 2. + 2. * 2.) - r * r * r / slope) / 3.;
    {
        let shell = Solid::Shell {
            solid: Box::new(drafted()),
            thickness: 5.,
            open: if opening {
                vec![FacePick {
                    point: [0., 30., 0.],
                    normal: [0., 1., 0.],
                }]
            } else {
                vec![]
            },
        };
        let mesh = MeshEngine::new().build_within(&shell, hang()).unwrap();
        if !opening {
            assert!(mesh.exact, "{:?}", mesh.approximation_reason());
            assert!(
                (mesh.volume - expected).abs() < 0.0005,
                "{} vs {expected}",
                mesh.volume
            );
            let mut file = StepFile::default();
            file.add("Shell", &shell, [0.; 3], [0.; 3]).unwrap();
            let step = String::from_utf8(file.finish().unwrap()).unwrap();
            let angles: Vec<f64> = step
                .lines()
                .filter(|s| s.contains("CONICAL_SURFACE"))
                .map(|s| {
                    s.rsplit(',')
                        .next()
                        .unwrap()
                        .trim_end_matches(");")
                        .parse()
                        .unwrap()
                })
                .collect();
            assert!(
                angles.len() >= 2 && angles.iter().all(|a| (a - slope.atan()).abs() < 1e-7),
                "{angles:?}"
            );
        } else {
            assert!(!mesh.exact, "the inward cone ends below the selected cap");
            assert!(mesh
                .approximation_reason()
                .unwrap()
                .contains("selected shell opening"));
            assert!(matches!(
                StepFile::default().add("Shell", &shell, [0.; 3], [0.; 3]),
                Err(StepError::Omitted(StepOmission::Approximate(_)))
            ));
        }
    }
}

#[test]
fn steep_draft_keeps_its_normal_offset() {
    check_draft(false);
}

#[test]
fn a_picked_small_cap_never_seals_the_cavity() {
    check_draft(true);
}

#[test]
fn the_same_frustum_as_a_primitive_has_the_same_offset_volume() {
    let body = Solid::Cylinder {
        radius: 24.,
        top_radius: 2.,
        height: 30.,
    };
    let shell = Solid::Shell {
        solid: Box::new(body),
        thickness: 5.,
        open: vec![],
    };
    let mesh = MeshEngine::new().build_within(&shell, hang()).unwrap();
    assert!(mesh.exact && (mesh.volume - 15698.06116418).abs() < 0.0005);
}

#[test]
fn a_drafted_rectangle_names_its_triangle_fallback() {
    let body = Solid::DraftedExtrude {
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0.; 2],
                size: [40., 50.],
            }],
        },
        plane: Plane::Xz,
        height: 20.,
        both: false,
        draft: 5.,
    };
    let mesh = MeshEngine::new()
        .build(&Solid::Shell {
            solid: Box::new(body),
            thickness: 2.,
            open: vec![],
        })
        .unwrap();
    assert!(!mesh.exact);
    assert!(mesh.approximation_reason().unwrap().contains("draft"));
}

#[test]
fn a_blind_pocket_floor_closer_than_the_wall_cannot_be_certified() {
    let body = Solid::Hole {
        solid: Box::new(Solid::Box {
            size: [40., 20., 40.],
        }),
        shape: HoleShape::Straight,
        diameter: 12.,
        depth: Some(18.),
        at: FacePick {
            point: [0., 10., 0.],
            normal: [0., 1., 0.],
        },
    };
    let result = MeshEngine::new().build(&Solid::Shell {
        solid: Box::new(body),
        thickness: 3.,
        open: vec![],
    });
    let mesh = result.unwrap();
    assert!(!mesh.exact, "{}", mesh.volume);
    assert_eq!(
        mesh.approximation_reason(),
        Some("the exact kernel could not offset the shell walls inward by 3 mm")
    );
}

#[test]
fn a_wall_equal_to_the_vertical_fillet_radius_leaves_a_sharp_inside_corner() {
    let stock = Solid::Fillet {
        solid: Box::new(Solid::Box {
            size: [100., 40., 70.],
        }),
        radius: 6.,
        edges: vec![
            [-50., 0., -35.],
            [-50., 0., 35.],
            [50., 0., 35.],
            [50., 0., -35.],
        ],
    };
    let shell = Solid::Shell {
        solid: Box::new(stock),
        thickness: 6.,
        open: vec![FacePick {
            point: [0., 20., 0.],
            normal: [0., 1., 0.],
        }],
    };
    let mesh = MeshEngine::new().build(&shell).unwrap();
    let expected = (7000. - (4. - PI) * 36.) * 40. - 88. * 58. * 34.;
    assert!(
        mesh.exact && (mesh.volume - expected).abs() < 0.0005,
        "{} {:?}",
        mesh.volume,
        mesh.approximation_reason()
    );
}
