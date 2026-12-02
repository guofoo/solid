use solid_engine::{
    placement_matrix, BoolMode, Engine, FacePick, HolePlacement, MeshEngine, NodeTag, Solid,
};

fn cylinder(item: u64, radius: f64, height: f64, y: f64) -> Solid {
    Solid::Placed {
        solid: Box::new(
            Solid::Cylinder {
                radius,
                top_radius: radius,
                height,
            }
            .tagged(NodeTag::new(item, "Extrude")),
        ),
        position: [0., y, 0.],
        rotation: [0.; 3],
    }
}

#[test]
fn a_hole_on_the_disc_accepts_each_edit_on_the_ring_and_refuses_the_hub_and_air() {
    let joined = Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(cylinder(1, 60., 12., 6.)),
        tools: vec![cylinder(2, 30., 30., 27.)],
    };
    let stock = Solid::Hole {
        solid: Box::new(joined),
        shape: solid_engine::HoleShape::Straight,
        diameter: 40.,
        depth: None,
        at: FacePick {
            point: [0., 42., 0.],
            normal: [0., 1., 0.],
        },
    }
    .tagged(NodeTag::new(3, "Bore"));
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&stock).unwrap();
    assert!(mesh.exact);
    let matrix = placement_matrix([0.; 3], [0.; 3]);
    let mut at = FacePick {
        point: [25., 12., 37.],
        normal: [0., 1., 0.],
    };
    let face = mesh.face_at(at.point, at.normal).unwrap() as usize;
    let mut name = mesh.face_name(face).cloned().unwrap();
    for xy in [
        [27., -37.],
        [40., -37.],
        [40., 0.],
        [40., -30.],
        [0., -30.],
        [0., -45.],
        [25.5, -37.],
    ] {
        let panel = HolePlacement::new(&mesh, matrix, at, Some(&name)).unwrap();
        (at, name) = {
            let (pick, name) = panel.at_offset(xy).expect("on the selected annulus");
            (pick, name.unwrap())
        };
        assert!((at.point[0] - xy[0]).abs() < 1e-8 && (at.point[2] + xy[1]).abs() < 1e-8);
        for outside in [[0., 0.], [25., 0.], [60., 5.]] {
            assert!(panel.at_offset(outside).is_err());
        }
    }
}
