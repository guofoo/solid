use solid_engine::{Engine, FacePick, MeshEngine, Solid};
use solid_model::{Document, ShapeKind};
#[test]
fn a_removed_counterbore_keeps_its_last_user_name_even_after_reopen() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let pick = |y| FacePick {
        point: [0., y, 0.],
        normal: [0., 1., 0.],
    };
    let outer = d.hole(b, 10., Some(2.), pick(10.)).unwrap();
    let mut e = MeshEngine::new();
    let m = e.build(&d.tagged_solid_of(outer).unwrap()).unwrap();
    let floor = m.face_at([0., 8., 0.], [0., 1., 0.]).unwrap();
    assert!(m.face_name(floor as usize).is_some());

    let mut t = d.new_feature_tag("Hole");
    t.capture = true;
    let m = e
        .build(
            &Solid::Hole {
                shape: Default::default(),
                solid: d.tagged_solid_of(outer).unwrap().into(),
                diameter: 3.,
                depth: Some(2.),
                at: pick(8.),
            }
            .tagged(t),
        )
        .unwrap();
    assert!(m.captured[0].is_some());
    let nested = d.hole(outer, 3., Some(2.), pick(8.)).unwrap();
    d.set_pick_names(nested, m.captured.clone());
    d.rename(outer, "Counterbore");

    assert!(e.build(&d.solid_of(nested).unwrap()).is_ok());
    assert!(d.release(outer));
    let other = d.add(ShapeKind::Box);
    let other_hole = d.hole(other, 5., None, pick(10.)).unwrap();
    d.rename(other_hole, "Hole 1");

    assert_eq!(d.item(other_hole).unwrap().name, "Hole 1");
    let err = e.build(&d.solid_of(nested).unwrap()).unwrap_err();

    assert!(err.message.contains("Counterbore (removed)"), "{err}");
    let reopened = Document::from_json(&d.to_json()).unwrap();
    let err = e.build(&reopened.solid_of(nested).unwrap()).unwrap_err();
    assert!(err.message.contains("Counterbore (removed)"), "{err}");
}

#[test]
fn an_older_saved_description_marks_an_already_missing_owner_as_removed() {
    use solid_engine::{PickName, SurfaceName};
    let mut d = Document::new();
    let gone = d.add(ShapeKind::Box);
    let base = d.add(ShapeKind::Box);
    let at = FacePick {
        point: [0., 10., 0.],
        normal: [0., 1., 0.],
    };
    let h = d.hole(base, 4., None, at).unwrap();
    let pick = PickName::new(
        vec![SurfaceName {
            item: gone,
            role: "top".into(),
            curve: None,
            parents: vec![],
        }],
        "the top of Former Plate".into(),
    );
    d.set_pick_names(h, vec![Some(pick)]);
    d.remove(&[gone]);
    let old = d.to_json().replace("removed_owners", "unrecorded");
    let opened = Document::from_json(&old).unwrap();
    let failure = MeshEngine::new()
        .build(&opened.solid_of(h).unwrap())
        .unwrap_err();
    assert!(
        failure.message.contains("Former Plate") && failure.message.contains("removed"),
        "{failure}"
    );
}
