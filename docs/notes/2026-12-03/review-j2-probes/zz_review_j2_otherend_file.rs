//! Review J, second pass: write the file for the Other end window runs. A cylinder (r 22.5, height
//! 40, axis Y, centred) with 24 small boxes cut from its top end (a slow input), and a radial Hole
//! 15 from the lower end.
use solid_engine::{Engine, MeshEngine, MeshHit, MeshPart};
use solid_model::{CombineMode, Document, Shape, ShapeKind};

#[test]
fn review_j2_write_other_end_file() {
    let out = std::env::var("REVIEWJ_OUT").unwrap();
    let mut doc = Document::new();
    let c = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c, Shape::Cylinder { radius: 22.5, height: 40. });
    doc.set_position(c, [0.; 3]);
    let mut tools = vec![c];
    for k in 0..6 {
        let a = (k as f64 * 60.).to_radians();
        let b = doc.add(ShapeKind::Box);
        doc.set_shape(b, Shape::Box { width: 3., height: 4., depth: 3. });
        doc.set_position(b, [12. * a.cos(), 20., 12. * a.sin()]);
        tools.push(b);
    }
    let body = doc.combine(CombineMode::Cut, &tools).unwrap();
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let (point, normal) = ([22.5, -5., 0.], [1., 0., 0.]);
    let face = mesh.face_at(point, normal).unwrap();
    let pick = mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal }).unwrap().unwrap();
    println!("OTHER pick {:?} '{}' exact {}", pick.location, pick.guide.end, mesh.exact);
    let h = doc.hole_on_cylinder(body, pick, 4.).unwrap();
    println!("OTHER hole {h} cylinder {c} body {body}");
    doc.save(std::path::Path::new(&out)).unwrap();
}
