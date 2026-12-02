use crate::*;
use solid_engine::{Engine, MeshEngine, Outline};
use std::f64::consts::PI;

#[test]
fn the_cut_preview_is_the_committed_recipe_on_all_six_faces_of_moved_and_turned_stock() {
    for (normal, turn) in [
        ([0., 0., 1.], [0., 0., 0.]),
        ([0., 0., -1.], [0., 180., 0.]),
        ([0., 1., 0.], [-90., 0., 0.]),
        ([0., -1., 0.], [90., 0., 0.]),
        ([1., 0., 0.], [0., 90., 0.]),
        ([-1., 0., 0.], [0., -90., 0.]),
    ] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        doc.set_shape(stock, Shape::Box { width: 32., height: 22., depth: 24. });
        let pose = ([63., -27., 12.], [20., 35., -19.]);
        doc.set_position(stock, pose.0);
        doc.set_rotation(stock, pose.1);
        let half = [16., 11., 12.];
        let face = std::array::from_fn(|i| half[i] * normal[i]);
        let (at, rotate) = solid_engine::compose_placements(pose, (face, turn));
        let sketch = doc.add_sketch_placed(solid_engine::Plane::Xy, at, rotate).unwrap();
        doc.try_sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();

        let initial = doc.to_json();
        let mut engine = MeshEngine::new();
        let validated = doc.draft_cut(stock, sketch).unwrap().build(&mut engine, &|| false).unwrap();
        assert!(validated.mesh().exact, "{normal:?}");
        assert!((validated.mesh().volume - (32. * 22. * 24. - 40. * PI)).abs() < 1e-4, "{normal:?}: {}", validated.mesh().volume);
        assert_eq!(doc.to_json(), initial);
        let preview = validated.mesh().clone();
        let (cut, _) = doc.commit_cut(validated).unwrap();
        let rebuilt = engine.build(&doc.solid_of(cut).unwrap()).unwrap();
        assert!(rebuilt.exact);
        assert_eq!(preview.volume, rebuilt.volume);
        assert_eq!(preview.exact_bounds, rebuilt.exact_bounds);
        assert!(doc.undo());
        // Allocated ids are never reused, including after Undo.
        assert_eq!(doc.items(), Document::from_json(&initial).unwrap().items());
    }
}

#[test]
fn a_cut_that_misses_or_has_been_superseded_never_changes_the_document() {
    let mut doc = Document::new();
    let body = doc.add(ShapeKind::Box);
    let sk = doc.add_sketch_placed(solid_engine::Plane::Xy, [1000., 0., 0.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    let before = doc.to_json();
    let mut engine = MeshEngine::new();
    let err = doc.draft_cut(body, sk).unwrap().build(&mut engine, &|| false).err().unwrap();
    assert!(err.message.contains("The cut removes no material"));
    assert_eq!(doc.to_json(), before);

    doc.set_position(sk, [0.; 3]);
    let validated = doc.draft_cut(body, sk).unwrap().build(&mut engine, &|| false).unwrap();
    doc.set_position(sk, [2., 0., 0.]);
    let after = doc.to_json();
    assert!(doc.commit_cut(validated).is_err());
    assert_eq!(doc.to_json(), after);
}

#[test]
fn a_face_sketch_cuts_inward_and_joins_outward_on_its_support() {
    use solid_engine::{FaceGrid, Plane};
    for mode in [CombineMode::Cut, CombineMode::Union] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        doc.set_shape(stock, Shape::Box { width: 40., height: 30., depth: 28. });
        doc.set_rotation(stock, [10., -30., 25.]);
        doc.set_position(stock, [20., 9., -13.]);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 0., 1.])).unwrap();
        let name = mesh.face_name(face).unwrap().clone();
        let sketch = doc.add_sketch(Plane::Xy);
        let grid = FaceGrid { origin: [0., 0., 14.], u: [1., 0., 0.], normal: [0., 0., 1.] };
        doc.attach_sketch(sketch, stock, name, grid, Plane::Xy, (grid.origin, [0.; 3])).unwrap();
        doc.try_sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();

        assert_eq!(doc.extrusion_inputs(mode, &[sketch]), Ok(Some((sketch, stock))));
        let (root, _) = if mode == CombineMode::Cut {
            let cut = doc.draft_cut(stock, sketch).unwrap().build(&mut engine, &|| false).unwrap();
            doc.commit_cut(cut).unwrap()
        } else {
            doc.extrude_on_body(mode, stock, sketch, DEFAULT_EXTRUSION_DEPTH).unwrap()
        };
        let result = engine.build(&doc.solid_of(root).unwrap()).unwrap();
        let sign = if mode == CombineMode::Cut { -1. } else { 1. };
        assert!(result.exact);
        assert!((result.volume - (mesh.volume + sign * 40. * PI)).abs() < 1e-4, "{}", result.volume);
    }
}
