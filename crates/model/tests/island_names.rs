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
                shape: Default::default(),
                solid: d.tagged_solid_of(base).unwrap().into(),
                diameter: 4.,
                depth: Some(2.),
                at,
            }
            .tagged(tag),
        )
        .unwrap();

    let h = d.hole(base, 4., Some(2.), at).unwrap();
    d.set_pick_names(h, start.captured.clone());
    let second = d.sketch_add(sk, rect(100.)).unwrap();
    assert_ne!(first, second);

    assert!(
        e.build(&d.solid_of(h).unwrap()).is_ok(),
        "adding a separate island must keep the first cap"
    );
    assert!(d.sketch_remove(sk, first));
    let src = e.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let hit = src.named_face_pick(start.captured[0].as_ref().unwrap(), at, false);
    let end = e.build(&d.solid_of(h).unwrap());

    assert!(hit.unwrap_err().message.contains("gone"));
    assert!(end.unwrap_err().message.contains("gone"));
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

    let f = d.fillet(ext, 1., vec![m.edge_info[idx].middle]).unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    assert!(e.build(&d.solid_of(f).unwrap()).is_ok());
    assert!(d.sketch_remove(sk, gone));

    assert!(e
        .build(&d.solid_of(f).unwrap())
        .unwrap_err()
        .message
        .contains("gone"));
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
    assert!(b
        .named_edge_index(saved)
        .unwrap_err()
        .message
        .contains("gone"));

    let original = e.build(&d.solid_of(f).unwrap());
    let duplicate = e.build(&d.solid_of(copy).unwrap());

    assert!(original.is_err());
    assert!(duplicate.is_err());
}

#[test]
fn a_hole_keeps_its_item_coordinates_as_one_end_grows_and_its_face_rises() {
    use solid_engine::{Outline, Plane, Solid};
    let mut doc=Document::new();
    let mut engine=MeshEngine::new();
    let sk=doc.add_sketch(Plane::Xz);
    let rect=doc.sketch_add(sk,Outline::Rect {center:[0.;2],size:[100.,60.]}).unwrap();
    let plate=doc.extrude(sk,10.).unwrap();
    let at=FacePick {point:[-40.,10.,20.],normal:[0.,1.,0.]};
    let mut tag=doc.new_feature_tag("Hole"); tag.capture=true;
    let cut=engine.build(&Solid::Hole {shape: Default::default(),solid:doc.tagged_solid_of(plate).unwrap().into(), at,
        diameter:4.,depth:Some(3.)}.tagged(tag)).unwrap();
    let h=doc.hole(plate,4.,Some(3.),at).unwrap();
    doc.set_pick_names(h,cut.captured.clone());
    let mut text=doc.to_json();
    // Move just the left pair of sketch points to lengthen the plate toward -X.
    text=text.replace("[-50.0,","[-150.0,").replace("\"height\": 10.0","\"height\": 18.0");
    let grown=Document::from_json(&text).unwrap();
    let face=engine.build(&grown.tagged_solid_of(plate).unwrap()).unwrap();
    let pick=face.named_face_pick(grown.item(h).unwrap().pick_names[0].as_ref().unwrap(),at,false).unwrap();
    assert_eq!(pick.point,[-40.,18.,20.], "outline {rect}: a change of centre cannot move the hole");
    assert!(engine.build(&grown.solid_of(h).unwrap()).unwrap().exact);
    let legacy=text.replace(r#""version": 14"#,r#""version": 13"#)
        .replace(r#""anchor":[-40.0, 10.0, 20.0]"#,r#""offset":[-40.0,-20.0]"#);
    assert!(legacy.contains(r#""offset""#), "{legacy}");
    let mut migrated=Document::from_json(&legacy).unwrap();
    assert!(!migrated.is_modified(), "reading a saved offset is not a document edit");
    let name=migrated.item(h).unwrap().pick_names[0].as_ref().unwrap();
    assert_eq!(face.named_face_pick(name,at,false).unwrap().point,[-90.,18.,20.]);
    let untouched = migrated.to_json();
    assert!(untouched.contains(r#""version": 13"#) && name.offset().is_some());
    // Editing the Hole fixes the resolved centre in its owner. An untouched v13
    // file has only the offset from the face centre, even after saving again.
    let longer_legacy=Document::from_json(&untouched.replace("[-150.0,", "[-250.0,")).unwrap();
    let changed_face=engine.build(&longer_legacy.tagged_solid_of(plate).unwrap()).unwrap();
    assert_eq!(changed_face.named_face_pick(longer_legacy.item(h).unwrap().pick_names[0].as_ref().unwrap(),at,false).unwrap().point,[-140.,18.,20.]);
    let grid = solid_engine::HolePlacement::new(&face, solid_engine::placement_matrix([0.; 3], [0.; 3]), at, Some(name)).unwrap();
    assert!(migrated.set_hole_on_face(h, 6., Some(3.), Some(&grid)));
    assert_eq!(migrated.undo_description().as_deref(), Some("edit to Hole 1"));
    let saved=migrated.to_json();
    let longer=Document::from_json(&saved.replace("[-150.0,", "[-250.0,")).unwrap();
    let moved=engine.build(&longer.tagged_solid_of(plate).unwrap()).unwrap();
    assert_eq!(moved.named_face_pick(longer.item(h).unwrap().pick_names[0].as_ref().unwrap(),at,false).unwrap().point,[-90.,18.,20.]);
}

#[test]
fn removing_corner_rounds_keeps_the_hole_on_its_piece_of_the_grooved_plate() {
    for border in [10, 11] {
        let mut doc = Document::from_json(include_str!("fixtures/recheck-border.solid")).unwrap();
        let mut engine = MeshEngine::new();
        let mut check = |doc: &Document| {
            let cut = engine.build(&doc.tagged_solid_of(16).unwrap()).unwrap();
            let name = doc.item(17).unwrap().pick_names[0].as_ref().unwrap();
            let face = cut.named_face_index(name).unwrap();
            let solid_model::Kind::Hole { at, .. } = doc.item(17).unwrap().kind else { panic!("expected Hole 3") };
            let entry = cut.named_face_pick(name, at, false).unwrap();
            assert_eq!(Some(face as u32), cut.face_at(entry.point, entry.normal));
            let drilled = engine.build(&doc.solid_of(17).unwrap()).unwrap();
            assert!((cut.volume - drilled.volume - std::f64::consts::PI * 2.5_f64.powi(2) * 10.).abs() < 1e-4);
        };
        check(&doc);
        assert!(doc.set_suppressed(border, true));
        check(&doc);
        assert!(doc.set_suppressed(border, false));
        check(&doc);
        assert!(doc.release(border));
        check(&doc);
    }
}

#[test]
fn neither_triangle_inherits_a_split_rectangles_cap_in_either_drawing_order() {
    use solid_engine::{Outline, Plane, Segment};
    use solid_model::DrawRelation::Shared;
    for first in [0, 1] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xz);
        let old = doc.sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [40., 20.] }).unwrap();
        let stock = doc.extrude(sketch, 10.).unwrap();
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let at = FacePick { point: [0., 10., 9.], normal: [0., 1., 0.] };
        let name = mesh.face_name(mesh.face_at(at.point, at.normal).unwrap() as usize).unwrap().clone();
        let hole = doc.hole(stock, 1., None, at).unwrap();
        doc.set_pick_names(hole, vec![Some(name)]);
        doc.sketch_remove_curve(sketch, 2).unwrap();
        doc.sketch_remove_curve(sketch, 4).unwrap();
        for i in [first, 1-first] {
            let g = doc.sketch_geometry(sketch).unwrap();
            let (a, b) = g.curves.iter().find(|(id, _)| *id == [1, 3][i]).unwrap().1.ends().unwrap();
            let at = |p| g.points.iter().find(|(id, _)| *id == p).unwrap().1;
            doc.sketch_add_path(sketch, at(a), &[
                Segment::Line { to: [0., at(a)[1] / 2.] }, Segment::Line { to: at(b) }
            ], &[Shared(0, a), Shared(2, b)]).unwrap();
            let drawn = doc.to_json();
            assert!(doc.undo());
            assert!(doc.redo());
            assert_eq!(doc.to_json(), drawn);
            doc = Document::from_json(&drawn).unwrap();
        }
        let solid_model::Kind::Sketch(s) = &doc.item(sketch).unwrap().kind else { unreachable!() };
        assert_eq!(s.outlines.len(), 2);
        assert!(s.outlines.iter().all(|(id, _)| *id != old));
        assert!(engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap_err().message.contains("gone"));
    }
}
