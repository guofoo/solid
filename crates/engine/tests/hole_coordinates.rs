use solid_engine::{
    placement_matrix, Engine, FacePick, HolePlacement, MeshEngine, NodeTag, Outline, Plane,
    Profile, Solid,
};

#[test]
fn growing_a_wall_and_turning_its_owner_preserve_the_two_numbers_in_the_holes_frame() {
    let mut engine = MeshEngine::new();
    let mut saved = None;
    for (w, h, turn) in [(80., 60., 0.), (120., 80., 0.), (120., 80., 90.)] {
        let mut tag = NodeTag::new(1, "Wall");
        tag.curves = (1..=4).map(|i| (i, format!("Line {i}"))).collect();
        let wall = Solid::Extrude {
            profile: Profile {
                outlines: vec![Outline::Rect {
                    center: [w / 2., h / 2.],
                    size: [w, h],
                }],
            },
            plane: Plane::Xy,
            height: 10.,
            both: false,
        }
        .tagged(tag);
        let m = engine.build(&wall).unwrap();
        let matrix = placement_matrix([100., 3., -7.], [0., turn, 0.]);
        let point = [20., 45., 10.];
        let at = FacePick {
            point: matrix.map(|[x, y, z, t]| x * point[0] + y * point[1] + z * point[2] + t),
            normal: matrix.map(|row| row[2]),
        };
        let face = m.face_at(point, [0., 0., 1.]).unwrap() as usize;
        let name = saved.get_or_insert_with(|| m.face_name(face).unwrap().clone());
        let fields = HolePlacement::new(&m, matrix, at, Some(name)).unwrap();
        let xy = fields.coordinates(at);
        assert!(
            (xy[0] - 20.).abs() < 1e-8 && (xy[1] - 45.).abs() < 1e-8,
            "{xy:?}"
        );
        let (entry, anchor) = fields.at_offset(xy).unwrap();
        assert!(entry
            .point
            .iter()
            .zip(at.point)
            .all(|(v, w)| (v - w).abs() < 1e-8));
        saved = anchor;
    }
}
