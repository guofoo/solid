//! Review K: extrusions downward and backward, on whichever build this is copied into (v0.34 and main).
use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ExtrusionEnd, Shape, ShapeKind};

fn report(label: &str, d: &Document, id: u64) {
    match MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()) {
        Ok(m) => println!("TURN {label}: volume {:.6} exact {} faces {} min {:?} max {:?}", m.volume, m.exact, m.face_info.len(),
            m.min.map(|v| (v * 1000.).round() / 1000.), m.max.map(|v| (v * 1000.).round() / 1000.)),
        Err(e) => println!("TURN {label}: ERR {}", e.message),
    }
}
fn profile(d: &mut Document, plane: Plane, kind: &str) -> u64 {
    let s = d.add_sketch(plane);
    let o = match kind {
        "L" => Outline::Path { start: [3., 4.], segments: [[23., 4.], [23., 9.], [8., 9.], [8., 19.], [3., 19.]].map(|to| Segment::Line { to }).to_vec() },
        _ => Outline::Path { start: [3., 4.], segments: vec![Segment::Line { to: [13., 4.] }, Segment::Arc { through: [17., 8.], to: [13., 12.] }, Segment::Line { to: [3., 12.] }] },
    };
    d.try_sketch_add(s, o).unwrap();
    s
}
#[test]
fn zzk_turned_extrusions() {
    for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
        for kind in ["L", "arc"] {
            for (case, h, both, draft) in [("up 10", 10., false, 0.), ("down -10", -10., false, 0.), ("mid 10", 10., true, 0.), ("down -10 draft 5", -10., false, 5.), ("up 10 draft 5", 10., false, 5.)] {
                let mut d = Document::new();
                let s = profile(&mut d, plane, kind);
                let e = d.extrude(s, 10.).unwrap();
                d.set_extrude(e, h, both);
                if draft != 0. { let _ = d.set_extrude_draft(e, draft); }
                report(&format!("{plane:?} {kind} extrude {case}"), &d, e);
            }
            for (case, h, end) in [("cut -8", -8., None), ("cut +8", 8., None), ("cut through all down", -8., Some(ExtrusionEnd::ThroughAll)), ("cut through all up", 8., Some(ExtrusionEnd::ThroughAll))] {
                let mut d = Document::new();
                let b = d.add(ShapeKind::Box);
                d.set_shape(b, Shape::Box { width: 60., height: 60., depth: 60. });
                d.set_position(b, [0.; 3]);
                let s = profile(&mut d, plane, kind);
                match d.extrude_on_body(CombineMode::Cut, b, s, h) {
                    Ok((cut, _)) => {
                        if let Some(end) = end { let _ = d.set_extrusion_end(cut, end, None); }
                        report(&format!("{plane:?} {kind} {case}"), &d, cut);
                    }
                    Err(e) => println!("TURN {plane:?} {kind} {case}: not made {e}"),
                }
            }
        }
    }
}
