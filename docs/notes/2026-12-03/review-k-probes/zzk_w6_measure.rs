//! Review K, words6: Measure on the designer's sheave, a set-screw Hole's rim and the hub's free end face.
use super::*;
#[test]
fn zzk_w6_sheave_rim_to_end_face() {
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid")).unwrap();
    let root = 14;
    let mesh = MeshEngine::new().build_within(&s.doc.tagged_solid_of(root).unwrap(), std::time::Duration::from_secs(900)).unwrap();
    println!("W6M exact {} volume {:.3}", mesh.exact, mesh.volume);
    let end = mesh.face_at([30., 10., 0.], [1., 0., 0.]).or_else(|| mesh.face_at([30., 0., 10.], [1., 0., 0.]));
    println!("W6M end face {end:?}");
    let mut rims = Vec::new();
    for x in [23. - 1.65, 23. + 1.65] {
        for p in [[x, 15., 0.], [x, -15., 0.], [x, 0., 15.], [x, 0., -15.]] {
            if let Some(e) = mesh.edge_at(p) { rims.push((e, p)); }
        }
    }
    println!("W6M rim edges found {rims:?}");
    s.accept_body(root, Ok(mesh.clone()));
    for &(e, p) in &rims {
        for order in [0, 1] {
            let mut m = Measurement::default();
            let rim = Hit { body: root, part: Some(Part::Edge(e)), point: p };
            let face = Hit { body: root, part: Some(Part::Face(end.unwrap())), point: [30., 10., 0.] };
            let (a, b) = if order == 0 { (rim, face) } else { (face, rim) };
            let first = m.pick(s.measurement_point(a).unwrap());
            let second = m.pick(s.measurement_point(b).unwrap());
            println!("W6M rim edge {e} at {p:?}, order {order}: first {first:?} | second {second:?}");
        }
    }
}
