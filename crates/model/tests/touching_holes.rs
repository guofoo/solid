//! The document's own path for two touching holes of one sketch on a plate's face (truth2): the
//! cut holds the volume of two holes, as the engine's touching_tools tests hold it for each
//! neighbour. It read "about 8,972 mm3" where the part is 13,457.5.
use solid_engine::{Engine, MeshEngine, Outline};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::f64::consts::PI;

#[test]
fn two_touching_holes_cut_from_a_face_sketch_hold_the_volume_of_two_holes() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 60., height: 6., depth: 40. });
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., 3., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    for x in [-5., 5.] {
        doc.sketch_add(sketch, Outline::Circle { center: [x, 0.], radius: 5. }).unwrap();
    }
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, plate, sketch, -6.).unwrap();
    let body = engine.build(&doc.tagged_solid_of(cut).unwrap()).unwrap_or_else(|e| panic!("{e}"));
    let expected = 60. * 6. * 40. - 2. * PI * 25. * 6.;
    assert!((body.volume - expected).abs() < 1e-3 * expected, "{} mm3 (exact: {}) where it is {expected}", body.volume, body.exact);
}
