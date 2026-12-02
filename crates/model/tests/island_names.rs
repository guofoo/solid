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

#[test]
fn duplicating_a_failed_finish_keeps_deleted_curve_ids_retired() {
    use solid_engine::{Outline, Plane};
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xz);
    let rect = |x| Outline::Rect {
        center: [x, 0.],
        size: [40., 20.],
    };
    d.sketch_add(sk, rect(0.)).unwrap();
    let gone = d.sketch_add(sk, rect(100.)).unwrap();
    let ext = d.extrude(sk, 10.).unwrap();
    let mut e = MeshEngine::new();
    let m = e.build(&d.tagged_solid_of(ext).unwrap()).unwrap();
    let idx = m.edge_at([120., 10., 0.]).unwrap() as usize;
    let name = m.edge_name(idx).unwrap();
    eprintln!("old {:?}", name);
    let f = d.fillet(ext, 1., vec![m.edge_info[idx].middle]).unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    assert!(e.build(&d.solid_of(f).unwrap()).is_ok());
    assert!(d.sketch_remove(sk, gone));
    eprintln!(
        "failed before duplicate {:?}",
        e.build(&d.solid_of(f).unwrap()).map(|m| m.volume)
    );
    let copy = d.duplicate(&[f])[0];
    let copied_base = d.inputs_of(copy)[0].id;
    let copied_sketch = d.inputs_of(copied_base)[0].id;
    d.sketch_add(copied_sketch, rect(200.)).unwrap();
    d.sketch_add(sk, rect(200.)).unwrap();
    assert_eq!(
        d.sketch_geometry(sk).unwrap().curves,
        d.sketch_geometry(copied_sketch).unwrap().curves,
        "the two independent sketches must reserve deleted curve ids"
    );
    let b = e.build(&d.tagged_solid_of(copied_base).unwrap()).unwrap();
    let saved = d.item(copy).unwrap().pick_names[0].as_ref().unwrap();
    let now = b.named_edge_index(saved);
    eprintln!(
        "copy newly resolved to {:?}",
        now.as_ref().map(|&id| b.edge_info[id].middle)
    );
    let original = e.build(&d.solid_of(f).unwrap());
    let duplicate = e.build(&d.solid_of(copy).unwrap());
    eprintln!(
        "original after new rect {:?}, copy {:?}",
        original.as_ref().map(|m| m.volume),
        duplicate.as_ref().map(|m| (m.exact, m.volume))
    );
    assert!(original.is_err());
    assert!(duplicate.is_err());
}
