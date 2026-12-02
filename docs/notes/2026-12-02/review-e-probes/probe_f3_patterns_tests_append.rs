
// Review E probe F3: a part that is already two solids apart, then a repeated boss.
#[test]
fn probe_e_f3_a_repeat_on_a_part_already_in_two_pieces() {
    use solid_engine::{FaceGrid, Outline, Plane};
    let mut bad = vec![];
    for repeat in ["linear", "mirror"] {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        s.doc.set_position(a, [0., 0., 0.]);
        s.doc.set_position(b, [100., 0., 0.]);
        let stock = s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        eprintln!("PROBE F3 stock: exact={} volume={} report={:?}", mesh.exact, mesh.volume, mesh.combination);
        let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
        let grid = FaceGrid { origin: [0., 10., 0.], u: [1., 0., 0.], normal: [0., 1., 0.] };
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.doc.attach_sketch(sketch, stock, mesh.face_name(face).unwrap().clone(),
            grid, Plane::Xz, (grid.origin, [0.; 3])).unwrap();
        s.doc.try_sketch_add(sketch, Outline::Rect { center: [-8., 0.], size: [4., 4.] }).unwrap();
        let (seed, _) = s.doc.extrude_on_body(CombineMode::Union, stock, sketch, 5.).unwrap();
        let row = if repeat == "linear" {
            s.doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }).unwrap()
        } else {
            s.doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap()
        };
        assert_eq!(s.doc.item(row).unwrap().kind.whole_body(), Some(false));
        let built = MeshEngine::new().build(&s.doc.tagged_solid_of(row).unwrap()).unwrap();
        let report = built.combination;
        s.accept_body(row, Ok(built));
        let notice = s.combination_notice(row);
        eprintln!("PROBE F3 {repeat}: report={report:?} notice={notice:?}");
        if notice.as_deref().unwrap_or("").contains("do not touch") { bad.push(repeat); }
    }
    assert!(bad.is_empty(), "false warning for {bad:?}");
}
