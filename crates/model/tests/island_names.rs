use solid_engine::{Engine, FacePick, MeshEngine};
use solid_model::Document;
#[test]
fn a_drilled_cap_keeps_the_outline_that_generated_its_island() {
    use solid_engine::{Outline, Plane, Solid};
    let mut d = Document::new();
    let mut e = MeshEngine::new();
    let sk = d.add_sketch(Plane::Xz);
    let rect = |x| Outline::Rect {
        center: [x, 0.],
        size: [40., 20.],
    };
    let first = d.sketch_add(sk, rect(0.)).unwrap();
    let base = d.extrude(sk, 10.).unwrap();
    let at = FacePick {
        point: [4., 10., 2.],
        normal: [0., 1., 0.],
    };
    let mut tag = d.new_feature_tag("Hole");
    tag.capture = true;
    let start = e
        .build(
            &Solid::Hole {
                solid: d.tagged_solid_of(base).unwrap().into(),
                diameter: 4.,
                depth: Some(2.),
                at,
            }
            .tagged(tag),
        )
        .unwrap();
    eprintln!(
        "captured {:?}, initial centre {:?}",
        start.captured, start.centre
    );
    let h = d.hole(base, 4., Some(2.), at).unwrap();
    d.set_pick_names(h, start.captured.clone());
    let second = d.sketch_add(sk, rect(100.)).unwrap();
    eprintln!("outline IDs old={first}, new={second}");
    assert!(
        e.build(&d.solid_of(h).unwrap()).is_ok(),
        "adding a separate island must keep the first cap"
    );
    assert!(d.sketch_remove(sk, first));
    let src = e.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let hit = src.named_face_pick(start.captured[0].as_ref().unwrap(), at, false);
    let end = e.build(&d.solid_of(h).unwrap());
    eprintln!(
        "after delete hit {:?}, built {:?}",
        hit,
        end.as_ref().map(|m| (m.exact, m.centre))
    );
    assert!(end.is_err());
}
