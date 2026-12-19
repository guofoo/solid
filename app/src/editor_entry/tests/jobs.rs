//! N-429. Count actual submissions from a settled part, with all
//! deliveries held until after reading the first sentence.
use super::*;
use solid_model::Shape;

choices!(Part, Guide, Visible, Hidden, Resized, Undone, Followed, Stair);
use Part::*;

pub(super) fn add_box(doc: &mut Document) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_position(id, [15., 3., 1.]);
    doc.set_shape(id, Shape::Box { width: 5., height: 5., depth: 5. });
    id
}

// Two different stocks. Line 6 follows a separate extrusion of the same
// rectangle. Line 5 follows Cut 1 through a failing all-edge Fillet.
// Resize the latter, then allow recovery while nobody is waiting.
fn followed(way: Entry) -> (Document, ItemId, ItemId) {
    let (first, _) = GUIDE.split_once(r#", {"id": 3, "name": "Sketch 2""#).unwrap();
    let (_, pair) = first.split_once(r#""items": ["#).unwrap();
    let other = pair
        .replace(r#""id": 1, "name": "Sketch 1""#, r#""id": 10, "name": "Base""#)
        .replace(r#""id": 2, "name": "Extrude 1""#, r#""id": 11, "name": "Stock""#)
        .replace(r#""sketch": 1,"#, r#""sketch": 10,"#);
    let source=GUIDE.replace(r#""next_id": 8"#,r#""next_id": 12"#)
        .replace(r#"{"id": 6, "name": "Sketch 3""#,&format!(r#"{other}, {{"id": 8, "name": "Fillet 1", "fillet":{{"source":5,"radius":200.0,"edges":[]}},"suppressed":false,"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}, {{"id": 6, "name": "Sketch 3""#))
        .replace("[[5, 5, 5], [6, 7, 5]]","[[5, 5, 8], [6, 7, 11]]");
    let (first, last) = source.split_once(r#""faces": [{"item": 2, "role": "side", "curve": 3}"#).unwrap();
    let source = format!(
        r#"{first}"faces": [{{"item": 11, "role": "side", "curve": 3}}{}"#,
        last.replace(r#""item": 2"#, r#""item": 11"#)
    );
    guide_fixture(way, Solved, Recovery, &source)
}

fn cell(way: Entry, part: Part) {
    let (mut doc, id, parent) = match part {
        Stair => {
            let d = Document::from_json(include_str!("../../../../docs/notes/2026-12-06/by-hand-12/parts/stair.solid"))
                .unwrap();
            if way == Points {
                (d, 7, 8)
            } else {
                (d, 9, 10)
            }
        }
        Followed => followed(way),
        _ => fixture(way, Solved, After),
    };
    let added = matches!(part, Visible | Hidden | Resized | Undone).then(|| add_box(&mut doc));
    if part == Hidden {
        doc.set_visible(added.unwrap(), false);
    }
    let (mut cx, mut app) = reentry::start(doc);
    settle(&mut app, &mut cx);
    if matches!(part, Resized | Undone | Followed) {
        if part == Followed {
            assert!(app.s.doc.set_extrude(2, 22., false));
        } else {
            app.s.doc.set_shape(added.unwrap(), Shape::Box { width: 7., height: 5., depth: 5. });
        }
        app.document_changed(&mut cx);
        settle(&mut app, &mut cx);
        if part == Undone {
            button(&mut app, &mut cx, ids!(undo));
            settle(&mut app, &mut cx);
            assert!(matches!(app.s.doc.item(added.unwrap()).unwrap().shape(), Some(Shape::Box { width: 5., .. })));
        }
    }
    row(&mut app, &mut cx, id, 1);
    settle(&mut app, &mut cx);
    let jobs = |app: &App| {
        let g = app.s.gate.as_ref().unwrap();
        (g.root_jobs, g.nested_jobs)
    };
    app.s.gate_hold_all();
    let start = jobs(&app);
    request(&mut app, &mut cx, way, id, parent);
    let bar = app.status_text();
    let sent = jobs(&app);
    let count = (sent.0 - start.0, sent.1 - start.1);
    let (want, first) = match part {
        Followed => ((0, 1), WAIT),
        _ if way == Points => ((0, 0), "Point: click to place a point"),
        _ => ((0, 0), "Pick: click an outline to edit it"),
    };
    eprintln!("opening {part:?} {way:?} {count:?} {}", bar.split(". ").next().unwrap());
    settle(&mut app, &mut cx);
    assert_eq!(app.s.editor.as_ref().map(|e| e.id), Some(id), "{}", app.status_text());
    if part == Followed {
        assert!(app.s.history.omitted_items().contains(&8));
        reentry::guide_edit(&mut app, &mut cx, false, way == Points);
    }
    assert_eq!(count, want, "{part:?} {way:?} {bar}");
    assert!(bar.starts_with(first), "{part:?} {way:?} {bar}");
}
#[test]
fn jobs_at_opening() {
    let mut red = vec![];
    for &part in Part::ALL {
        for &way in Entry::ALL {
            if std::panic::catch_unwind(|| cell(way, part)).is_err() {
                red.push((part, way));
            }
        }
    }
    assert_eq!(Part::ALL.len() * Entry::ALL.len(), 42);
    eprintln!("P jobs 42, {} red", red.len());
    assert!(red.is_empty(), "{red:?}");
}

#[test]
fn walkup_entry_follows_recovered_stock() {
    use solid_engine::{Constraint, Engine, MeshEngine, Outline, Plane, ProjectedCurve};
    use std::collections::HashSet;

    // Box 1 (40x20x30) -> Sketch 1 following front/right edge (x=20) with a 10x10 rect tied to it
    // -> Extrude 1 (height 3, hand volume 300 mm^3) -> resize Box 1 to 60 wide (edge now at x=30)
    // -> failing Fillet 1 (r=200) on Box 1.
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let b = doc.add(ShapeKind::Box);
    doc.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 30.], [0., 0., 0.]).unwrap();
    let query = doc.sketch_projection_query(sk, &[b], &HashSet::new(), &HashSet::new()).unwrap();
    let mesh = engine.build(&query).unwrap();
    let edge = mesh
        .sketch_edges
        .iter()
        .find(|e| {
            e.unique
                && e.source == Some(b)
                && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[0] - 20.).abs() < 1e-3 && (b[0] - 20.).abs() < 1e-3)
        })
        .expect("front/right edge at x=20");
    let c_ref = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    doc.sketch_add(sk, Outline::Rect { center: [15., 0.], size: [10., 10.] }).unwrap();
    let g0 = doc.sketch_geometry(sk).unwrap();
    let sk_ref = features::sketch(&doc, sk).unwrap();
    let p_br = g0
        .points
        .iter()
        .find(|(pid, p)| {
            !sk_ref.is_part_point(*pid)
                && (p[0] - 20.).abs() < 1e-3
                && (p[1] + 5.).abs() < 1e-3
        })
        .unwrap()
        .0;
    let rect_curves: Vec<u32> = g0
        .curves
        .iter()
        .filter(|(cid, _)| !sk_ref.is_part_curve(*cid) && sk_ref.datum_axis(*cid).is_none())
        .map(|(cid, _)| *cid)
        .collect();
    doc.sketch_constrain(sk, Constraint::PointOn(p_br, c_ref)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[0], 10.)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[1], 10.)).unwrap();
    let ext = doc.extrude(sk, 3.).unwrap();
    doc.set_shape(b, Shape::Box { width: 60., height: 20., depth: 30. });
    let fillet = doc.fillet(b, 200., vec![]).unwrap();
    let doc = Document::from_json(&doc.to_json()).unwrap();

    let (mut cx, mut app) = reentry::start(doc);
    settle(&mut app, &mut cx);
    assert!(app.s.history.omitted_items().contains(&fillet), "Fillet 1 must be omitted");
    assert!(
        app.s.history.row(sk).is_none(),
        "Sketch 1 must not fail in history: {:?}",
        app.s.history.row(sk).and_then(|r| r.reason())
    );
    assert!(
        app.s.build_failure(sk).is_none(),
        "Sketch 1 must have no false failure at rest (Law V (f)): {:?}",
        app.s.build_failure(sk)
    );
    let init_vol = app.s.bodies.get(&ext).map(|b| b.mesh.volume);
    assert!(
        init_vol.is_some_and(|v| (v - 300.).abs() < 1e-3),
        "Extrude 1 hand volume at 60 wide is 300 mm^3, got {init_vol:?}"
    );

    row(&mut app, &mut cx, sk, 1);
    settle(&mut app, &mut cx);
    let jobs = |app: &App| {
        let g = app.s.gate.as_ref().unwrap();
        (g.root_jobs, g.nested_jobs)
    };
    app.s.gate_hold_all();
    let start = jobs(&app);
    request(&mut app, &mut cx, Toolbar, sk, ext);
    let first_bar = app.status_text();
    let sent = jobs(&app);
    let count = (sent.0 - start.0, sent.1 - start.1);
    eprintln!("walkup opening {count:?} {first_bar}");
    settle(&mut app, &mut cx);
    let open_bar = app.status_text();
    assert_eq!(app.s.editor.as_ref().map(|e| e.id), Some(sk), "{open_bar}");
    assert!(app.s.build_failure(sk).is_none(), "Sketch 1 failed at opening: {:?}", app.s.build_failure(sk));
    assert!(!first_bar.contains("is gone") && !open_bar.contains("is gone"), "{first_bar} | {open_bar}");
    assert_eq!(count, (0, 1), "walkup matches Followed: recovery omitted Fillet 1 after initial nested check; {first_bar}");

    let shown_br = dimensions::lookup(&app.s.display_geometry(sk).unwrap().points, p_br).unwrap();
    assert!((shown_br[0] - 30.).abs() < 1e-3, "display p_br should be at x=30, got {shown_br:?}");

    app.s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(c_ref)];
    button(&mut app, &mut cx, ids!(release_edge));
    let receipt = app.status_text();
    let saved = Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
    assert!(!features::sketch(&saved, sk).unwrap().is_part_curve(c_ref), "release failed: {receipt}");
    let saved_br = dimensions::lookup(&saved.sketch_geometry(sk).unwrap().points, p_br).unwrap();
    assert!(
        (saved_br[0] - 30.).abs() < 1e-3,
        "saved p_br after Release Reference must be 30 (not 20), got {saved_br:?} (receipt: {receipt})"
    );
    button(&mut app, &mut cx, ids!(finish_sketch));
    settle(&mut app, &mut cx);
    let final_vol = app.s.bodies.get(&ext).map(|b| b.mesh.volume);
    assert!(
        final_vol.is_some_and(|v| (v - 300.).abs() < 1e-3),
        "Extrude 1 after Finish Sketch must be 300 mm^3, got {final_vol:?}"
    );
}
