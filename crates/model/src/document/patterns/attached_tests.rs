use super::*;
use crate::{Shape, ShapeKind};
use solid_engine::{Engine, FaceGrid, MeshEngine, Outline, Plane};

#[test]
fn repeating_an_attached_extrusion_copies_the_operation_and_keeps_one_stock() {
    let mut engine = MeshEngine::new();
    let pi = std::f64::consts::PI;
    for mode in [CombineMode::Union, CombineMode::Cut] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let shape = Shape::Box {
            width: 120.,
            height: 50.,
            depth: 20.,
        };
        doc.set_shape(stock, shape);
        let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh
            .face_info
            .iter()
            .position(|f| f.normal == Some([0., 0., 1.]))
            .unwrap();
        let grid = FaceGrid {
            origin: [0., 0., 10.],
            u: [1., 0., 0.],
            normal: [0., 0., 1.],
        };
        let sketch = doc.add_sketch(Plane::Xy);
        doc.attach_sketch(
            sketch,
            stock,
            mesh.face_name(face).unwrap().clone(),
            grid,
            Plane::Xy,
            (grid.origin, [0.; 3]),
        )
        .unwrap();
        doc.try_sketch_add(
            sketch,
            Outline::Circle {
                center: [-30., 0.],
                radius: 5.,
            },
        )
        .unwrap();
        assert!(doc.default_whole_repeat(stock));
        let h = if mode == CombineMode::Cut { -10. } else { 10. };
        let (feature, _) = doc.extrude_on_body(mode, stock, sketch, h).unwrap();
        let tool = doc.extrusion_settings(feature).unwrap().tool;
        assert_eq!(doc.attached_extrusion_result(tool), Some(feature));
        assert!(!doc.default_whole_repeat(feature));
        // Separate body is the sketch's preference for a new extrusion.
        assert!(doc.set_separate_body(sketch, true));
        assert_eq!(doc.attached_extrusion_result(tool), Some(feature));
        let pattern = doc
            .pattern(
                feature,
                PatternKind::Linear {
                    axis: Axis::X,
                    spacing: 15.,
                    count: 5,
                },
            )
            .unwrap();
        let expected = 120000. + 5. * pi * 25. * h;
        let volume = |doc: &Document, engine: &mut MeshEngine| {
            let mesh = engine.build(&doc.solid_of(pattern).unwrap()).unwrap();
            assert!(mesh.exact);
            assert!(
                (mesh.volume - expected).abs() < 1e-4,
                "{} != {expected}",
                mesh.volume
            );
        };
        volume(&doc, &mut engine);
        assert_eq!(doc.item(pattern).unwrap().kind.whole_body(), Some(false));
        volume(&Document::from_json(&doc.to_json()).unwrap(), &mut engine);
    }
}
