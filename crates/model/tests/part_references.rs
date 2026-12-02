use solid_engine::{Constraint, Engine, MeshEngine, Outline, ProjectedCurve};
use solid_model::{CombineMode, Document, Shape, ShapeKind};

#[test]
fn a_wall_bore_holds_two_edge_distances_after_resizing_and_reopening() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(
        plate,
        Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let i = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(i).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(
        sk,
        plate,
        name,
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    doc.try_sketch_add(
        sk,
        Outline::Circle {
            center: [20., 15.],
            radius: 3.5,
        },
    )
    .unwrap();
    let circle = doc.sketch_geometry(sk).unwrap().curves[0]
        .1
        .center()
        .unwrap();
    for (axis, side, distance) in [(0, 40., 20.), (1, 30., 15.)] {
        let edge=edges.iter().find(|e|e.boundary && matches!(e.curve, Some(ProjectedCurve::Line{a,b}) if a[axis]==side && b[axis]==side)).unwrap();
        let line = doc
            .convert_edges(sk, std::slice::from_ref(edge), true)
            .unwrap()[0];
        doc.sketch_constrain_many(sk, &[Constraint::DistanceToLine(circle, line, distance)])
            .unwrap();
    }
    let (cut, _) = doc
        .extrude_on_body(CombineMode::Cut, plate, sk, -10.)
        .unwrap();
    for (width, depth) in [(80., 60.), (140., 110.)] {
        doc.set_shape(
            plate,
            Shape::Box {
                width,
                height: 10.,
                depth,
            },
        );
        let text = doc.to_json();
        let opened = Document::from_json(&text).unwrap();
        for d in [&doc, &opened] {
            let q = engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();
            let g = q.sketch_geometry.as_ref().unwrap();
            let p = g.points.iter().find(|(id, _)| *id == circle).unwrap().1;
            assert!(
                (p[0] - (width / 2. - 20.)).abs() < 1e-5
                    && (p[1] - (depth / 2. - 15.)).abs() < 1e-5,
                "{p:?}"
            );
            let body = engine.build(&d.tagged_solid_of(cut).unwrap()).unwrap();
            assert!(
                body.exact
                    && (body.volume
                        - 10. * (width * depth - std::f64::consts::PI * 3.5f64.powi(2)))
                    .abs()
                        < 1e-5
            );
            let frame = q.sketch_frame.unwrap();
            let (u, v, _) = solid_engine::plane_axes(frame.plane);
            let turn = solid_engine::placement_matrix(frame.position, frame.rotation);
            let local: [f64; 3] = std::array::from_fn(|i| u[i] * (p[0] + 3.5) + v[i] * p[1]);
            let hit = turn.map(|r| r[3] + (0..3).map(|i| r[i] * local[i]).sum::<f64>());
            assert!(body.edge_at(hit).is_some(), "{frame:?} {hit:?}");
            assert_eq!(text, d.to_json());
        }
    }
}
