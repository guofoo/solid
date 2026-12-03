use solid_engine::{Engine, FacePick, Mesh, MeshEngine, P3};
use solid_model::{Axis, Document, Kind, PatternDirection, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;

fn plate(doc: &mut Document) -> u64 {
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 100., height: 10., depth: 60. });
    stock
}

fn grid(axis: Option<Axis>, count: u32, second: Axis) -> PatternKind {
    PatternKind::LinearGrid { axis, spacing: 14., count,
        second: PatternDirection { axis: second, spacing: 12., count: 4 } }
}

fn bore_centres(mesh: &Mesh) -> Vec<[i64; 2]> {
    let mut rect: Vec<_> = (0..mesh.edge_info.len())
        .filter_map(|i| mesh.round_edge(i))
        .filter(|edge| (edge.diameter - 4.).abs() < 1e-6 && (edge.center[1] - 10.).abs() < 1e-6)
        .map(|edge| [edge.center[0].round() as i64, edge.center[2].round() as i64])
        .collect();
    rect.sort_unstable();
    rect.dedup();
    rect
}

#[test]
fn a_linear_hole_grid_reopens_and_grows_a_column_in_the_same_feature() {
    let mut doc = Document::new();
    let stock = plate(&mut doc);
    let hole = doc.hole(stock, 4., None, FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 14., count: 5 }).unwrap();
    let old_file = doc.to_json();
    assert_eq!(Document::from_json(&old_file).unwrap().to_json(), old_file);
    assert!(!old_file.contains("linear_grid") && !old_file.contains("\"version\": 33"));
    assert!(doc.set_pattern(row, grid(Some(Axis::X), 5, Axis::Z)));
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 33"));
    let mut doc = Document::from_json(&saved).unwrap();
    assert_eq!(doc.to_json(), saved);
    let mut engine = MeshEngine::new();
    let mut first_column_names = None;
    for columns in [5, 6] {
        if columns == 6 { assert!(doc.set_pattern(row, grid(Some(Axis::X), columns, Axis::Z))); }
        let mesh = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
        assert!(mesh.exact, "{:?}", mesh.approximation_reason());
        let expected = (0..i64::from(columns)).flat_map(|i| (0..4).map(move |j|
            [-40 + 14*i, -18 + 12*j])).collect::<Vec<_>>();
        assert_eq!(bore_centres(&mesh), expected);
        assert!((mesh.volume - (60_000. - f64::from(columns) * 4. * PI * 4. * 10.)).abs() < 1e-4);
        let names = [-18., -6., 6., 18.].map(|z| {
            let face = mesh.face_at([-38., 5., z], [-1., 0., 0.]).expect("same bore wall");
            mesh.face_name(face as usize).expect("named bore wall").faces.clone()
        });
        if let Some(before) = &first_column_names {
            assert_eq!(&names, before, "changing Count keeps names in the other rows");
        }
        first_column_names = Some(names);
        assert!(matches!(doc.item(row).unwrap().kind, Kind::Pattern { source, whole_body: false, .. } if source == hole));
    }
    let before_refusal = doc.to_json();
    assert!(!doc.set_pattern(row, grid(Some(Axis::X), 6, Axis::X)));
    assert!(!doc.set_pattern(row, grid(Some(Axis::X), 1, Axis::Z)));
    assert!(!doc.set_pattern(row, PatternKind::LinearGrid {
        axis: Some(Axis::X), spacing: 14., count: 200,
        second: PatternDirection { axis: Axis::Z, spacing: 12., count: 21 },
    }));
    assert_eq!(doc.to_json(), before_refusal);
    assert!(doc.undo());
    assert_eq!(doc.to_json(), saved);
}

#[test]
fn an_edge_directed_grid_retains_its_named_first_direction_and_refuses_a_parallel_second() {
    let mut doc = Document::new();
    let stock = plate(&mut doc);
    let mut engine = MeshEngine::new();
    let seed = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let point: P3 = [0., 5., 30.];
    let index = seed.edge_at(point).unwrap();
    let name = seed.edge_name_at(index as usize, point).unwrap();
    let row = doc.pattern_on_edge(stock, 100., 2, name).unwrap();
    let smaller = |second| PatternKind::LinearGrid { axis: None, spacing: 120., count: 2,
        second: PatternDirection { axis: second, spacing: -80., count: 2 } };
    assert!(doc.set_pattern(row, smaller(Axis::Z)));
    let saved = doc.to_json();
    let mut doc = Document::from_json(&saved).unwrap();
    assert_eq!(doc.to_json(), saved);
    let mesh = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!((mesh.volume - 240_000.).abs() < 1e-5);
    assert!((f64::from(mesh.max[0] - mesh.min[0]) - 220.).abs() < 1e-5);
    assert!((f64::from(mesh.max[2] - mesh.min[2]) - 140.).abs() < 1e-5);
    assert!(doc.set_pattern(row, smaller(Axis::X)));
    let refusal = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap_err();
    assert!(refusal.message.contains("not parallel"), "{}", refusal.message);
    doc.undo();
    assert_eq!(doc.to_json(), saved);
}
