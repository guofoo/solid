//! Review J: the Revolve's bore notices when the profile touches its axis at one point, or leaves it.
use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::Document;
use std::f64::consts::PI;
#[test]
fn review_j_revolve_notices() {
    let mut e = MeshEngine::new();
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Path { start: [0., 0.], segments: vec![
        Segment::Line { to: [10., 0.] }, Segment::Line { to: [10., 20.] }, Segment::Line { to: [0., 20.] }] }).unwrap();
    let r = doc.revolve(s, 360.).unwrap();
    let v = |doc: &Document, e: &mut MeshEngine| e.build(&doc.tagged_solid_of(r).unwrap()).map(|m| format!("{:.6} exact {}", m.volume, m.exact)).map_err(|x| x.message.clone());
    println!("REV solid cylinder: {:?} want {:.6} notices {:?}", v(&doc, &mut e), PI * 2000., doc.revolve_notices());
    let pts = doc.sketch_geometry(s).unwrap().points;
    println!("REV points {pts:?}");
    let top_left = pts.iter().find(|p| p.1 == [0., 20.]).unwrap().0;
    // Move the top-left corner off the axis: the left side now touches the axis at its foot only (a conical hollow).
    let res = doc.sketch_move_point(s, top_left, [5., 20.]);
    println!("REV corner to (5,20): {res:?} {:?} want {:.6} notices {:?} warning {:?}", v(&doc, &mut e), PI * (2000. - 8000. / 48.), doc.revolve_notices(), doc.sketch_axis_warning(s));
    // Back onto the axis.
    let res = doc.sketch_move_point(s, top_left, [0., 20.]);
    println!("REV corner back: {res:?} {:?} notices {:?}", v(&doc, &mut e), doc.revolve_notices());
    // Now move the bottom-left corner off too: a true bore (a cone frustum hollow through).
    let bottom_left = pts.iter().find(|p| p.1 == [0., 0.]).unwrap().0;
    let res = doc.sketch_move_point(s, top_left, [5., 20.]);
    let res2 = doc.sketch_move_point(s, bottom_left, [2., 0.]);
    println!("REV both off: {res:?} {res2:?} {:?} notices {:?}", v(&doc, &mut e), doc.revolve_notices());
    // Cross the axis.
    let res = doc.sketch_move_point(s, bottom_left, [-2., 0.]);
    println!("REV crossing: {res:?} {:?} notices {:?}", v(&doc, &mut e), doc.revolve_notices());
}
