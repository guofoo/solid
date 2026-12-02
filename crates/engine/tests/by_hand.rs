use solid_engine::*;

fn plate_with_boss() -> Solid {
    let prism = |center, size, height| Solid::Extrude {
        plane: Plane::Xz,
        profile: Profile {
            outlines: vec![Outline::Rect { center, size }],
        },
        height,
        both: false,
    };
    Solid::Boolean {
        mode: BoolMode::Union,
        a: prism([0.; 2], [80., 50.], 12.).into(),
        tools: vec![Solid::Placed {
            solid: prism([22.5, 0.], [25., 40.], 20.).into(),
            position: [0., 12., 0.],
            rotation: [0.; 3],
        }],
    }
}

fn round_boss() -> Solid {
    Solid::Fillet {
        solid: plate_with_boss().into(),
        radius: 5.,
        edges: vec![[35., 22., 20.]],
    }
}

fn bevel_plate() -> Solid {
    Solid::Chamfer {
        solid: round_boss().into(),
        size: 1.,
        edges: vec![[-5., 12., 25.]],
    }
}

#[test]
fn the_boss_vertical_round_and_the_plate_front_bevel_finish_exactly() {
    let mut engine = MeshEngine::new();
    let rounded = 68000. - (1. - std::f64::consts::FRAC_PI_4) * 25. * 20.;
    for (recipe, volume) in [(round_boss(), rounded), (bevel_plate(), rounded - 40.)] {
        let mesh = engine.build(&recipe).unwrap();
        assert!(
            mesh.exact,
            "finish used the preview with volume {}",
            mesh.volume
        );
        assert!(
            (mesh.volume - volume).abs() < 1e-5,
            "{} expected {volume}",
            mesh.volume
        );
    }
}

#[test]
fn a_plate_edge_can_be_bevelled_after_a_cut() {
    let cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Solid::Box {
            size: [80., 12., 50.],
        }
        .into(),
        tools: vec![Solid::Cylinder {
            radius: 4.,
            top_radius: 4.,
            height: 16.,
        }],
    };
    let mesh = MeshEngine::new()
        .build(&Solid::Chamfer {
            solid: cut.into(),
            size: 1.,
            edges: vec![[0., 6., 25.]],
        })
        .unwrap();
    assert!(mesh.exact);
    assert!((mesh.volume - (48000. - 192. * std::f64::consts::PI - 40.)).abs() < 1e-6);
}

#[test]
fn the_triangle_boss_round_leaves_one_plate_face_and_the_entire_front_edge() {
    let mut engine = MeshEngine::mesh_only();
    let m = engine.build(&round_boss()).unwrap();
    let edge = |p| m.edge_at(p).unwrap() as usize;
    let front = edge([-5., 12., 25.]);
    assert!(
        (m.edge_info[front].length - 80.).abs() < 1e-6,
        "{:?}",
        m.edge_info[front]
    );
    assert_eq!(edge([38., 12., 25.]), front);
    let face = |p| m.face_at(p, [0., 1., 0.]).unwrap();
    assert_eq!(face([-10., 12., 0.]), face([37., 12., 23.]));
    let expected = 3000. + 25. * (1. - std::f64::consts::FRAC_PI_4);
    assert!((m.face_info[face([-10., 12., 0.]) as usize].area - expected).abs() < 0.15);
    let bevel = engine.build(&bevel_plate()).unwrap();
    assert!(
        (m.volume - bevel.volume - 40.).abs() < 1e-6,
        "removed {}",
        m.volume - bevel.volume
    );
}
