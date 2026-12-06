use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, ShapeKind};

#[test]
fn a_saved_named_edge_reopens_and_its_duplicate_belongs_to_the_copy() {
    let mut d = Document::new();
    let plate = d.add(ShapeKind::Box);
    let mesh = MeshEngine::new()
        .build(&d.tagged_solid_of(plate).unwrap())
        .unwrap();
    let name = mesh.edge_names[0].clone().unwrap();
    let edge = mesh.edge_info[0].middle;
    let finish = d.fillet(plate, 1., vec![edge]).unwrap();
    d.set_pick_names(finish, vec![Some(name)]);
    let file = d.to_json();
    assert!(file.contains("\"version\": 13") && file.contains("\"pick_names\""));
    let mut opened = Document::from_json(&file).unwrap();
    assert_eq!(opened.items(), d.items());
    let copy = opened.duplicate(&[finish])[0];
    let source = opened.inputs_of(copy)[0].id;
    let copy_name = opened.item(copy).unwrap().pick_names[0].as_ref().unwrap();
    assert!(copy_name.faces.iter().all(|f| f.item == source));
    assert!(
        MeshEngine::new()
            .build(&opened.solid_of(copy).unwrap())
            .unwrap()
            .exact
    );
}

#[test]
fn removing_the_outline_that_owned_a_named_line_never_moves_the_fillet_to_the_remaining_plate() {
    use solid_engine::{Outline, Plane};
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xz);
    let rect = |x| Outline::Rect {
        center: [x, 0.],
        size: [60., 40.],
    };
    let first = doc.sketch_add(sk, rect(0.)).unwrap();
    doc.sketch_add(sk, rect(100.)).unwrap();
    let base = doc.extrude(sk, 10.).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(base).unwrap()).unwrap();
    let edge = mesh.edge_at([30., 10., 0.]).unwrap() as usize;
    let name = mesh.edge_names[edge]
        .clone()
        .expect("the sketch line has its own identity");
    assert!(name.description.contains("Line "));
    let f = doc
        .fillet(base, 1., vec![mesh.edge_info[edge].middle])
        .unwrap();
    doc.set_pick_names(f, vec![Some(name.clone())]);
    assert!(engine.build(&doc.solid_of(f).unwrap()).unwrap().exact);
    assert!(doc.sketch_remove(sk, first));
    let err = engine.build(&doc.solid_of(f).unwrap()).unwrap_err();
    assert!(
        err.message.contains(&name.description) && err.message.contains("is gone"),
        "{err}"
    );
}

#[test]
fn a_missing_face_uses_the_current_name_of_its_owner_after_a_rename() {
    use solid_engine::{Outline, Plane};
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xz);
    let rect = |x| Outline::Rect {
        center: [x, 0.],
        size: [60., 40.],
    };
    let first = d.sketch_add(sk, rect(0.)).unwrap();
    d.sketch_add(sk, rect(100.)).unwrap();
    let base = d.extrude(sk, 10.).unwrap();
    let mut e = MeshEngine::new();
    let m = e.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let i = m.edge_at([30., 10., 0.]).unwrap() as usize;
    let f = d.fillet(base, 1., vec![m.edge_info[i].middle]).unwrap();
    d.set_pick_names(f, vec![m.edge_names[i].clone()]);
    d.rename(base, "Bearing seat");
    d.sketch_remove(sk, first);
    let message = e.build(&d.solid_of(f).unwrap()).unwrap_err().message;
    assert!(
        message.contains("Bearing seat")
            && message.contains("Line ")
            && !message.contains("Extrude 1"),
        "{message}"
    );
}

#[test]
fn repeating_a_named_hole_carries_its_new_face_location_to_every_copy() {
    use solid_engine::{FacePick, Solid};
    use solid_model::{Axis, PatternKind, Shape};
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    d.set_shape(
        b,
        Shape::Box {
            width: 80.,
            height: 10.,
            depth: 40.,
        },
    );
    d.set_position(b, [0.; 3]);
    let at = FacePick {
        point: [-10., 5., 0.],
        normal: [0., 1., 0.],
    };
    let mut tag = d.new_feature_tag("Hole");
    tag.capture = true;
    let mut engine = MeshEngine::new();
    let m = engine
        .build(
            &Solid::Hole {
                shape: Default::default(),
                solid: Box::new(d.tagged_solid_of(b).unwrap()),
                at,
                diameter: 4.,
                depth: None,
            }
            .tagged(tag),
        )
        .unwrap();
    let h = d.hole(b, 4., None, at).unwrap();
    d.set_pick_names(h, m.captured.clone());
    let row = d
        .pattern(
            h,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 12.,
                count: 2,
            },
        )
        .unwrap();
    d.set_position(b, [25., 0., 0.]);
    let changed = engine.build(&d.solid_of(row).unwrap()).unwrap();
    let hole = std::f64::consts::PI * 4. * 10.;
    let expected = (32000. * 25. - hole * (15. + 27.)) / (32000. - 2. * hole);
    assert!(
        (changed.centre[0] - expected).abs() < 1e-6,
        "{:?} vs {expected}",
        changed.centre
    );
}

#[test]
fn returning_to_a_point_pick_writes_the_original_file_version_and_round_trips() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new()
        .build(&doc.tagged_solid_of(plate).unwrap())
        .unwrap();
    let id = doc
        .fillet(plate, 1., vec![mesh.edge_info[0].middle])
        .unwrap();
    doc.set_pick_names(id, vec![mesh.edge_names[0].clone()]);
    doc.set_pick_names(id, vec![None]);
    let file = doc.to_json();
    assert!(file.contains(r#""version": 10"#) && !file.contains("pick_names"));
    assert_eq!(Document::from_json(&file).unwrap().items(), doc.items());
}

#[test]
fn a_second_row_transports_the_named_entry_through_each_first_row_rotation() {
    use solid_engine::{FacePick, Solid};
    use solid_model::{Axis, PatternKind, Shape};
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(
        plate,
        Shape::Box {
            width: 100.,
            height: 10.,
            depth: 100.,
        },
    );
    doc.set_position(plate, [0.; 3]);
    let at = FacePick {
        point: [-10., 5., 0.],
        normal: [0., 1., 0.],
    };
    let mut tag = doc.new_feature_tag("Hole");
    tag.capture = true;
    let mut engine = MeshEngine::new();
    let drill = Solid::Hole {
        shape: Default::default(),
        solid: doc.tagged_solid_of(plate).unwrap().into(),
        diameter: 4.,
        depth: None,
        at,
    };
    let names = engine.build(&drill.tagged(tag)).unwrap().captured.clone();
    let hole = doc.hole(plate, 4., None, at).unwrap();
    doc.set_pick_names(hole, names);
    let pair = doc
        .pattern(
            hole,
            PatternKind::Circular {
                axis: Axis::Y,
                center: [0.; 3],
                angle: 360.,
                count: 2,
            },
        )
        .unwrap();
    let grid = doc
        .pattern(
            pair,
            PatternKind::Linear {
                axis: Axis::Z,
                spacing: 20.,
                count: 2,
            },
        )
        .unwrap();
    assert_eq!(doc.item(grid).unwrap().kind.whole_body(), Some(false));
    doc.set_position(plate, [3., 0., 0.]);
    let after = engine.build(&doc.solid_of(grid).unwrap()).unwrap();
    let volume = 100000. - 4. * 40. * std::f64::consts::PI;
    assert!((after.volume - volume).abs() < 1e-5, "{}", after.volume);
    // Each turned pair has entries at opposite X coordinates. Only the plate's
    // first moment changes when its centre moves 3 mm.
    assert!(
        (after.centre[0] - 300000. / volume).abs() < 1e-7,
        "{:?}",
        after.centre
    );
    let saved = doc.to_json();
    assert!(saved.contains(r#""version": 14"#));
    let reopened = Document::from_json(&saved).unwrap();
    assert_eq!(reopened.solid_of(grid), doc.solid_of(grid));
}

#[test]
fn requesting_names_keeps_the_flange_samples_validated_exact_body() {
    let doc = Document::from_json(include_str!("../../../samples/flange.solid")).unwrap();
    let root = doc
        .roots()
        .into_iter()
        .find(|item| item.name == "Union 1")
        .unwrap();
    let mesh = MeshEngine::new()
        .build(&doc.tagged_solid_of(root.id).unwrap())
        .unwrap();
    assert!(
        mesh.exact,
        "the flange fell back while its faces were being named"
    );
}

#[test]
fn only_the_live_named_row_requires_the_named_file_format() {
    use solid_engine::FacePick;
    use solid_model::{Axis, PatternKind};
    let mut doc = Document::new();
    let b = doc.add(ShapeKind::Box);
    let m = MeshEngine::new()
        .build(&doc.tagged_solid_of(b).unwrap())
        .unwrap();
    let at = FacePick {
        point: [0., 10., 0.],
        normal: [0., 1., 0.],
    };
    let face = m.face_at(at.point, at.normal).unwrap();
    let h = doc.hole(b, 2., None, at).unwrap();
    doc.set_pick_names(h, vec![m.face_name(face as usize).cloned()]);
    let row = doc
        .pattern(
            h,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 5.,
                count: 2,
            },
        )
        .unwrap();
    let named = doc.to_json();
    assert!(named.contains(r#""version": 13"#));
    assert_eq!(Document::from_json(&named).unwrap().solid_of(row), doc.solid_of(row));
    doc.set_pick_names(h, Vec::new());
    let saved = doc.to_json();
    assert!(saved.contains(r#""version": 10"#) && !saved.contains("pattern_previews"));
    let reopened = Document::from_json(&saved).unwrap();
    assert_eq!(doc.solid_of(row), reopened.solid_of(row));
    assert!(MeshEngine::new().build(&reopened.solid_of(row).unwrap()).is_ok());
    assert_eq!(saved, reopened.to_json());
}

#[test]
fn the_ancestors_at_a_named_edge_end_round_trip_inside_a_live_row() {
    use solid_engine::{PickName, SurfaceName};
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let m = MeshEngine::new()
        .build(&d.tagged_solid_of(b).unwrap())
        .unwrap();
    let mut name: PickName = m.edge_names[0].clone().unwrap();
    let mut ancestor = name.faces[0].clone();
    for _ in 0..10 {
        ancestor = SurfaceName {
            item: b,
            role: "inner face".into(),
            curve: None,
            parents: vec![ancestor],
        };
    }
    name.ends = vec![vec![ancestor], vec![]];
    let f = d.fillet(b, 1., vec![m.edge_info[0].middle]).unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    let plate = d.add(ShapeKind::Box);
    let cut = d
        .combine(solid_model::CombineMode::Cut, &[plate, f])
        .unwrap();
    let row = d
        .pattern(
            cut,
            solid_model::PatternKind::Linear {
                axis: solid_model::Axis::X,
                spacing: 5.,
                count: 2,
            },
        )
        .unwrap();
    let reopened = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(d.item(f).unwrap().pick_names, reopened.item(f).unwrap().pick_names);
    assert_eq!(d.solid_of(row), reopened.solid_of(row));
    let archived = d.to_json();
    d.set_pick_names(f, Vec::new());
    let live = d.to_json();
    let legacy = live.replacen(r#""version": 10"#, &format!(r#""version": 13, "pattern_previews": [{archived}]"#), 1);
    let migrated = Document::from_json(&legacy).unwrap();
    assert_eq!(migrated.to_json(), live);
    assert_eq!(migrated.solid_of(row), d.solid_of(row));

}

#[test]
fn a_saved_nested_union_opens_even_if_its_obsolete_preview_names_a_deleted_seed() {
    let doc = Document::from_json(include_str!("fixtures/nested-save-window.solid")).unwrap();
    let saved = doc.to_json();
    assert!(!saved.contains("pattern_previews") && saved.contains(r#""version": 10"#));
    for obsolete in ["null", r#"{"unrecognized":true}"#] {
        let legacy = saved.replacen(r#""version": 10"#, &format!(r#""version": 11, "pattern_previews": {obsolete}"#), 1);
        assert_eq!(Document::from_json(&legacy).unwrap().to_json(), saved);
    }
    let reopened = Document::from_json(&saved).unwrap();
    let root = reopened.roots()[0];
    assert_eq!(root.name, "Union 1");
    let mesh = MeshEngine::new().build(&reopened.solid_of(root.id).unwrap()).unwrap();
    assert!((mesh.volume - 47987.434).abs() < 0.001);
}

/// Opening a file changes nothing about what it builds: for every file version the reader
/// takes that can hold a named finish pick (27 to 44; 43 is not read), the plain recipe of
/// the reopened file is the recipe of the document that saved it. Two kinds of pick: an
/// end-qualified name in a patterned cut (which the reader now asks the display to
/// observe, in case the first fillet review saved it unmarked), and a named pick beside a
/// point-only one (observed since the point picks were). The display's recipe still
/// carries the observer, so an edit can still adopt what it sees.
#[test]
fn a_reopened_file_builds_the_recipe_it_was_saved_with_at_every_version_that_holds_named_finish_picks() {
    use solid_engine::{PickName, Solid, SurfaceName};
    let mut cells = Vec::new();
    // An end-qualified name, inside a patterned cut.
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let m = MeshEngine::new().build(&d.tagged_solid_of(b).unwrap()).unwrap();
    let mut name: PickName = m.edge_names[0].clone().unwrap();
    let ancestor = SurfaceName { item: b, role: "inner face".into(), curve: None, parents: vec![name.faces[0].clone()] };
    name.ends = vec![vec![ancestor], vec![]];
    let f = d.fillet(b, 1., vec![m.edge_info[0].middle]).unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    let plate = d.add(ShapeKind::Box);
    let cut = d.combine(solid_model::CombineMode::Cut, &[plate, f]).unwrap();
    let row = d
        .pattern(cut, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 5., count: 2 })
        .unwrap();
    cells.push(("end-qualified name in a patterned cut", d, f, vec![f, cut, row]));
    // A named pick beside a point-only one.
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let m = MeshEngine::new().build(&d.tagged_solid_of(b).unwrap()).unwrap();
    let f = d.fillet(b, 1., vec![m.edge_info[0].middle, m.edge_info[1].middle]).unwrap();
    d.set_pick_names(f, vec![m.edge_names[0].clone(), None]);
    cells.push(("named pick beside a point pick", d, f, vec![f]));

    let observed = |s: Option<Solid>| matches!(s, Some(Solid::Tagged { tag, .. }) if tag.legacy.is_some());
    let mut wrong = Vec::new();
    let mut count = 0;
    for (kind, d, finish, rows) in &cells {
        let saved = d.to_json();
        let line = saved.lines().find(|l| l.trim_start().starts_with("\"version\":")).unwrap();
        for version in (27..=44).filter(|v| *v != 43) {
            count += 1;
            let text = saved.replacen(line, &format!("  \"version\": {version},"), 1);
            let reopened = match Document::from_json(&text) {
                Ok(doc) => doc,
                Err(e) => {
                    wrong.push(format!("{kind}, version {version}: not read: {e}"));
                    continue;
                }
            };
            for &id in rows {
                if reopened.solid_of(id) != d.solid_of(id) {
                    wrong.push(format!("{kind}, version {version}: row {id} builds another recipe"));
                }
            }
            if !observed(reopened.tagged_solid_of(*finish)) {
                wrong.push(format!("{kind}, version {version}: the display's recipe observes nothing"));
            }
        }
    }
    assert_eq!(count, 2 * 17);
    assert!(wrong.is_empty(), "{} findings in {count} cells:\n{}", wrong.len(), wrong.join("\n"));
}
