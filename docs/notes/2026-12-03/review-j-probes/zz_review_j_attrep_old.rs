//! Review J: a boss and a cut from a "(fixed)" sketch, then the part moved and turned by its placement.
use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{CombineMode, Document};
use std::f64::consts::PI;
fn plate() -> (Document, u64) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [60., 40.] }).unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    (d, plate)
}
#[test]
fn review_j_attached_replace_to_other_part() {
    use solid_model::{Shape, ShapeKind};
    let mut e = MeshEngine::new();
    let (mut d, stock) = plate();
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(other, [100., 10., 0.]);
    let pm = e.build(&d.tagged_solid_of(stock).unwrap()).unwrap();
    let face = pm.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = pm.sketch_support(face).unwrap();
    let frame = pm.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    let (root, _tool) = d.extrude_on_body(CombineMode::Union, stock, s, 3.).unwrap();
    let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
    println!("ATTREP before: part volume {:.6} max {:?}", m.volume, m.max);
    let om = e.build(&d.tagged_solid_of(other).unwrap()).unwrap();
    let face = om.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = om.sketch_support(face).unwrap();
    let frame = om.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let r = d.attach_sketch(s, other, name, grid, plane, (frame.position, frame.rotation));
    println!("ATTREP attach to another part: {r:?}");
    for id in d.roots().iter().filter(|i| i.is_body()).map(|i| i.id).collect::<Vec<_>>() {
        match e.build(&d.tagged_solid_of(id).unwrap()) {
            Ok(m) => println!("ATTREP   root {id}: volume {:.6} min {:?} max {:?}", m.volume, m.min, m.max),
            Err(err) => println!("ATTREP   root {id}: ERR {}", err.message),
        }
    }
}
