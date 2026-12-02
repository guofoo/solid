use solid_engine::*;

fn stock(base: f64, wall: f64) -> Solid {
    let corners = [[60., 0.], [60., base], [6., base], [6., wall], [0., wall]];
    Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: corners.into_iter().map(|to| Segment::Line { to }).collect(),
            }],
        },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    }
}

fn rib(stock: Solid, points: &[P2], flipped: bool) -> Solid {
    Solid::Rib {
        solid: Box::new(stock),
        path: Box::new(SweepPath {
            frame: SketchFrame {
                plane: Plane::Xy,
                position: [0., 0., 30.],
                rotation: [0.; 3],
            },
            start: points[0],
            segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(),
            closed: false,
        }),
        thickness: 6.,
        flipped,
        include_stock: true,
    }
}

#[test]
fn gusset_closes_at_both_faces_again_after_the_bracket_changes() {
    let mut engine = MeshEngine::new();
    for (base, wall) in [(6., 60.), (8., 80.)] {
        let expected = 80. * (60. * base + 6. * (wall - base)) + 3. * (36. - base) * (36. - base);
        for line in [
            [[6., 36.], [36., 6.]],
            [[10., 32.], [30., 12.]],
            [[36., 6.], [6., 36.]],
        ] {
            let m = engine.build(&rib(stock(base, wall), &line, false)).unwrap();
            assert!(
                m.exact && (m.volume - expected).abs() < 0.0005,
                "{} vs {expected}",
                m.volume
            );
        }
    }
}

#[test]
fn bent_chain_adds_its_polygon_and_an_open_end_names_the_problem() {
    let mut engine = MeshEngine::new();
    let m = engine
        .build(&rib(stock(6., 60.), &[[6., 36.], [21., 31.], [36., 6.]], false))
        .unwrap();
    assert!(
        m.exact && (m.volume - (80. * 684. + 6. * 600.)).abs() < 0.0005,
        "{}",
        m.volume
    );
    for (line, flip, cause) in [
        ([[6., 36.], [36., 38.]], false, FeatureRefusal::RibLastEndOpen),
        ([[36., 38.], [6., 36.]], false, FeatureRefusal::RibFirstEndOpen),
        ([[6., 36.], [36., 6.]], true, FeatureRefusal::RibOpenSide),
    ] {
        let error = engine.build(&rib(stock(6., 60.), &line, flip)).unwrap_err();
        assert_eq!(error.feature_refusal(), Some(cause));
        assert_eq!(error.message, cause.message());
    }
}

#[test]
fn flipping_a_line_in_a_rectangular_aperture_fills_the_other_pocket() {
    let profile = Profile {
        outlines: vec![
            Outline::Rect {
                center: [0., 0.],
                size: [60., 60.],
            },
            Outline::Rect {
                center: [0., 0.],
                size: [40., 40.],
            },
        ],
    };
    let stock = Solid::Extrude {
        profile,
        plane: Plane::Xy,
        height: 80.,
        both: true,
    };
    for height in [-5., 5.] {
        for (flipped, width) in [(false, 20. - height), (true, 20. + height)] {
            let m = MeshEngine::new()
                .build(&rib(stock.clone(), &[[-20., height], [20., height]], flipped))
                .unwrap();
            assert!(
                m.exact && (m.volume - (80. * 2000. + 6. * width * 40.)).abs() < 0.0005,
                "{}",
                m.volume
            );
        }
    }
}

#[test]
fn a_drilled_bracket_still_has_exact_planar_rib_contacts() {
    let stock = Solid::Hole {
        solid: Box::new(stock(6., 60.)),
        diameter: 4.,
        depth: None,
        shape: Default::default(),
        at: FacePick {
            point: [50., 6., 30.],
            normal: [0., 1., 0.],
        },
    };
    let m = MeshEngine::new()
        .build(&rib(stock, &[[6., 36.], [36., 6.]], false))
        .unwrap();
    let expected = 80. * 684. + 2700. - std::f64::consts::PI * 4. * 6.;
    assert!(
        m.exact && (m.volume - expected).abs() < 0.0005,
        "{:?}",
        m.approximation_reason()
    );
}

#[test]
fn a_centred_rib_on_an_end_face_joins_across_the_inside_half_its_thickness() {
    let mut recipe = rib(stock(6., 60.), &[[6., 36.], [36., 6.]], false);
    let Solid::Rib { path, .. } = &mut recipe else {
        unreachable!()
    };
    path.frame.position[2] = 40.;
    let m = MeshEngine::new().build(&recipe).unwrap();
    assert!(m.exact && (m.volume - (80. * 684. + 2700.)).abs() < 0.0005);
    assert!((m.max[2] - 43.).abs() < 1e-5);
}

#[test]
fn a_curved_contact_keeps_its_fallback_reason_through_step_omission() {
    let stock = Solid::Extrude {
        profile: Profile {
            outlines: vec![
                Outline::Rect { center: [0.; 2], size: [60.; 2] },
                Outline::Circle { center: [0.; 2], radius: 20. },
            ],
        },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    };
    let rib = rib(stock, &[[-10., 3.], [10., 3.]], false);
    let mesh = MeshEngine::new().build(&rib).unwrap();
    let reason = "a curved Rib contact requires a tessellated section";
    assert!(!mesh.exact);
    assert_eq!(mesh.approximation_reason(), Some(reason));
    let result = StepFile::default().add("Rib", &rib, [0.; 3], [0.; 3]);
    assert!(matches!(result, Err(StepError::Omitted(StepOmission::Approximate(why))) if why == reason));
}
