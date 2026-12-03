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

#[test]
fn sketches_picked_after_a_split_keep_their_own_boundary_and_ask_again_when_it_disappears() {
    let mut engine = MeshEngine::new();
    let split = |width| Solid::Boolean {
        mode: BoolMode::Difference, a: stock([width, 10., 40.]).into(),
        tools: vec![Solid::Box {size:[6.,20.,60.]}.tagged(NodeTag::new(2,"Slot"))],
    };
    let before = engine.build(&split(60.)).unwrap();
    let after = engine.build(&split(80.)).unwrap();
    let whole = engine.build(&stock([80.,10.,40.])).unwrap();
    let mut pieces = Vec::new();
    for x in [-12., 12.] {
        let i = before.face_at([x,5.,0.], [0.,1.,0.]).unwrap() as usize;
        let (name, grid, plane) = before.sketch_support(i).unwrap();
        let j = after.face_at([x,5.,0.], [0.,1.,0.]).unwrap();
        assert_eq!(after.named_face_index(&name).unwrap() as u32, j);
        let frame = after.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let border = after.project_edges(&name, frame).unwrap();
        assert_eq!(border.iter().filter(|e| e.boundary).count(), 4);
        assert!(border.iter().filter(|e|e.boundary).all(|e|e.faces.contains(&j)));
        assert!(whole.resolve_sketch_plane(&name,&grid,plane).is_err());
        pieces.push(name);
    }
    assert_ne!(pieces[0].ends, pieces[1].ends);
}

#[test]
fn the_inner_wall_of_an_open_shell_keeps_its_support_when_the_plate_widens() {
    use solid_engine::FacePick;
    let shell = |width| Solid::Shell {
        solid: stock([width, 10., 40.]).into(),
        thickness: 1.,
        open: vec![FacePick { point: [0., 5., 0.], normal: [0., 1., 0.] }],
    }.tagged(NodeTag::new(33, "Shell 1"));
    let mut engine = MeshEngine::new();
    let original = engine.build(&shell(60.)).unwrap();
    let right = original.face_at([29., 0., 0.], [-1., 0., 0.]).unwrap() as usize;
    let (name, grid, plane) = original.sketch_support(right).unwrap();
    assert_eq!(original.face_owner(right), Some(33));
    let wider = engine.build(&shell(80.)).unwrap();
    let moved = wider.resolve_sketch_plane(&name, &grid, plane).unwrap();
    assert!((moved.position[0] - 39.).abs() < 1e-7);
    assert_eq!(wider.face_at([39., 0., 0.], [-1., 0., 0.]).unwrap() as usize,
        wider.named_face_index(&name).unwrap());
}
