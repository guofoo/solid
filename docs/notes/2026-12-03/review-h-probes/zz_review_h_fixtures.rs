//! Review H throw-away: fixtures for the window probes, and volumes against hand figures.
use solid_engine::{Engine, FacePick, MeshEngine, HoleShape};
use solid_model::{Document, Shape, ShapeKind, HoleSpec};
use std::f64::consts::PI;

const OUT: &str = "/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewH/fx";

fn plate_hole_fillet_chamfer(counterbore: bool) -> (Document, f64) {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    let hole = doc.hole(plate, 4., None, FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    let mut bore = PI * 4. * 10.;
    if counterbore {
        let spec = HoleSpec { size: None, tapped: false, shape: HoleShape::Counterbore { diameter: 8., depth: 3. } };
        assert!(doc.set_hole_spec(hole, spec, 4., None));
        bore = PI * 4. * 7. + PI * 16. * 3.;
    }
    let fillet = doc.fillet(hole, 2., vec![[0., 5., 30.]]).unwrap();
    let _chamfer = doc.chamfer(fillet, 1., vec![[0., -5., -30.]]).unwrap();
    (doc, bore)
}

#[test]
fn review_h_write_fixtures() {
    for (cb, name) in [(false, "hole-fillet-chamfer"), (true, "cbore-fillet-chamfer")] {
        let (doc, bore) = plate_hole_fillet_chamfer(cb);
        let last = doc.items().iter().find(|i| i.name == "Chamfer 1").unwrap().id;
        let mesh = MeshEngine::new().build(&doc.tagged_solid_of(last).unwrap()).unwrap();
        let hand = 60000. - bore - (1. - PI / 4.) * 4. * 100. - 0.5 * 100.;
        eprintln!("{name}: exact={} volume={:.4} hand={:.4} diff={:.5}", mesh.exact, mesh.volume, hand, mesh.volume - hand);
        std::fs::write(format!("{OUT}/{name}.solid"), doc.to_json()).unwrap();
    }
}

#[test]
fn review_h_write_boss_fixture() {
    use solid_model::CombineMode;
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 100., height: 10., depth: 60. });
    let boss = doc.add(ShapeKind::Cylinder);
    doc.set_shape(boss, Shape::Cylinder { radius: 8., height: 10. });
    doc.set_position(boss, [20., 10., 0.]);
    let part = doc.combine(CombineMode::Union, &[stock, boss]).unwrap();
    let _hole = doc.hole(part, 4., None, FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    std::fs::write(format!("{OUT}/boss-hole.solid"), doc.to_json()).unwrap();
}

#[test]
fn review_h_write_sketch_hole_fixture() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    doc.sketch_add_point(sketch, [-40., 10.], &[]).unwrap();
    doc.sketch_add_point(sketch, [-40., -10.], &[]).unwrap();
    let hole = doc.hole_at_sketch_points(plate, sketch, HoleSpec::default(), 4., None).unwrap();
    let fillet = doc.fillet(hole, 2., vec![[0., 5., 30.]]).unwrap();
    let m = MeshEngine::new().build(&doc.tagged_solid_of(fillet).unwrap()).unwrap();
    eprintln!("sketch-hole fixture: exact={} volume={:.4} hand={:.4}", m.exact, m.volume, 60000. - 2. * PI * 4. * 10. - (1. - PI / 4.) * 4. * 100.);
    std::fs::write(format!("{OUT}/sketch-hole-fillet.solid"), doc.to_json()).unwrap();
}
