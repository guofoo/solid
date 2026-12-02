use solid_engine::{BoolMode, Engine, MeshEngine, NodeTag, Solid};

fn stock(size: [f64; 3]) -> Solid {
    Solid::Box { size }.tagged(NodeTag::new(1, "Plate"))
}

#[test]
fn an_attached_grid_follows_all_six_faces_without_sliding_as_the_stock_grows() {
    let mut engine = MeshEngine::new();
    let original = engine.build(&stock([60., 10., 40.])).unwrap();
    let larger = engine.build(&stock([120., 20., 80.])).unwrap();
    for (i, face) in original.face_info.iter().enumerate() {
        let n = face.normal.unwrap();
        let (name, grid, plane) = original.sketch_support(i).unwrap();
        let frame = larger.resolve_sketch_plane(&name, &grid, plane).unwrap();
        for axis in 0..3 {
            assert!((frame.position[axis] - n[axis] * [60., 10., 40.][axis]).abs() < 1e-8);
        }
    }
}

#[test]
fn coplanar_pieces_carry_a_sketch_across_the_gap_and_a_consumed_cap_refuses_it() {
    let mut engine = MeshEngine::new();
    let base = stock([60., 10., 40.]);
    let mesh = engine.build(&base).unwrap();
    let top = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(top).unwrap();
    let cut = |size, pos| Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(base.clone()),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Box { size }.tagged(NodeTag::new(2, "Tool"))),
            position: pos,
            rotation: [0.; 3],
        }],
    };
    let split = engine.build(&cut([8., 20., 80.], [0.; 3])).unwrap();
    assert!(split.named_face_index(&name).is_err());
    let position = split.resolve_sketch_plane(&name, &grid, plane).unwrap().position;
    assert!(position.iter().zip([0., 5., 0.]).all(|(a, b)| (a - b).abs() < 1e-9));
    let gone = engine.build(&cut([90., 8., 80.], [0., 5., 0.])).unwrap();
    assert!(gone
        .resolve_sketch_plane(&name, &grid, plane)
        .unwrap_err()
        .message
        .contains("gone"));
}
