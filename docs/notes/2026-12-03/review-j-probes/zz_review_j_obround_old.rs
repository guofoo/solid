//! Review J: the generic Hole into an extruded obround's round end, on whichever build this is copied into.
use solid_engine::{FacePick, MeshEngine, Outline, Plane, Segment};
use solid_model::Document;
use std::time::Duration;
#[test]
fn review_j_obround_generic_hole() {
    let mut e = MeshEngine::new();
    for (depth, label) in [(Some(10.), "blind 10"), (Some(20.), "blind 20"), (None, "through")] {
        let mut doc = Document::new();
        let s = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(s, Outline::Path { start: [-10., -3.], segments: vec![
            Segment::Line { to: [10., -3.] },
            Segment::Arc { through: [13., 0.], to: [10., 3.] },
            Segment::Line { to: [-10., 3.] },
            Segment::Arc { through: [-13., 0.], to: [-10., -3.] },
        ] }).unwrap();
        let boss = doc.extrude(s, 10.).unwrap();
        let st = e.build_within(&doc.tagged_solid_of(boss).unwrap(), Duration::from_secs(120)).unwrap();
        let h = doc.hole(boss, 2., depth, FacePick { point: [13., 0., 5.], normal: [1., 0., 0.] }).unwrap();
        let r = e.build_within(&doc.tagged_solid_of(h).unwrap(), Duration::from_secs(120));
        match r {
            Ok(m) => println!("OLDGEN {label}: stock {:.6} exact {} removed {:.6} exact {} reason {:?}", st.volume, st.exact, st.volume - m.volume, m.exact, m.approximation_reason()),
            Err(err) => println!("OLDGEN {label}: ERR {}", err.message),
        }
    }
}
