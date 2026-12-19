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
