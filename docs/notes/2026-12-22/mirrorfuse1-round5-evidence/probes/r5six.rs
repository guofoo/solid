//! Item 6: write the six cylinders of review DN, without a Hole, as a file.
use solid_engine::{Outline, Plane};
use solid_model::{Axis, Document, PatternKind};
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let mut d = Document::new();
    let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
    d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    let seed = d.extrude(s, 10.).unwrap();
    d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
    std::fs::write(out, d.to_json()).unwrap();
}
