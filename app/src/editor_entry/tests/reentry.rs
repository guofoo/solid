//! N-414. Cancel at either side of a worker delivery and enter again.
use super::*;
use dimensions::Pick;

choices!(Delivery, Before, During, After);

pub(super) fn start(doc: Document) -> (Cx, App) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = doc;
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    (cx, app)
}

pub(super) fn hold(app: &mut App, cx: &mut Cx, down: bool) {
    let j = KeyEvent { key_code: KeyCode::KeyJ, modifiers: Default::default(), is_repeat: false, time: 1. };
    app.handle_event(cx, &if down { Event::KeyDown(j) } else { Event::KeyUp(j) });
}

pub(super) fn end(app: &mut App, cx: &mut Cx, reason: End) {
    assert!(app.s.entry.is_some() && part(app, cx), "before {reason:?}: {}", app.status_text());
    match reason {
        End::Escape => transition::key(app, cx, KeyCode::Escape),
        End::Selection => row(app, cx, 1, 1),
        End::Tool => button(app, cx, Tool::Move.button()),
        End::Edited => app.input_scope(cx, |app, cx| {
            app.s.doc.rename(1, "Base");
            app.document_changed(cx);
            app.status(cx, "Renamed to Base");
        }),
        End::Document => app.input_scope(cx, |app, cx| {
            let current = Document::from_json(&app.s.doc.to_json()).unwrap();
            app.replace_document(cx, current);
            app.s.clear_builds();
            app.document_changed(cx);
            app.status(cx, "New document");
        }),
    }
    assert!(app.s.entry.is_none() && part(app, cx), "after {reason:?}: {}", app.status_text());
}

fn rollback(app: &mut App, cx: &mut Cx, way: Entry, parent: ItemId) {
    row(app, cx, if way == Points { parent } else { 8 }, 1);
    assert!(app.command(cx, Command::RollBack));
}

pub(super) fn guide_edit(app: &mut App, cx: &mut Cx, diameter: bool, hole: bool) {
    let first = dimensions::lookup(&app.s.display_geometry(6).unwrap().points, 2).unwrap();
    let mut captions = Vec::new();
    app.ui.widget(cx, ids!(constraint_rows)).children(&mut |_, w| captions.push(w.text()));
    let reference = captions.iter().any(|w| w.contains("100 mm (reference)"));
    if diameter {
        button(app, cx, ids!(sketch_dimension));
        app.s.editor.as_mut().unwrap().picked = vec![Pick::Point(2), Pick::Curve(7)];
        let at = dimensions::Projects::project(&Projection, [-40., -30.]).unwrap();
        app.sketch_pick(cx, at, None, false, false, &Projection);
    } else {
        app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(5)];
        button(app, cx, ids!(release_edge));
    }
    let saved = Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
    let sketch = features::sketch(&saved, 6).unwrap();
    let point = dimensions::lookup(&saved.sketch_geometry(6).unwrap().points, 2).unwrap();
    let right = if diameter {
        sketch.constraints.iter().any(|(_, c)| *c == solid_engine::Constraint::DiameterToLine(2, 7, 75.))
    } else {
        !sketch.is_part_curve(5) && (point[0] - 22.5).abs() < 1e-6 && (point[1] + 6.).abs() < 1e-6
    };
    let receipt = app.status_text();
    button(app, cx, ids!(finish_sketch));
    settle(app, cx);
    let volume = app.s.bodies.get(&7).map(|b| b.mesh.volume);
    assert!(
        right
            && reference
            && (first[0] - 22.5).abs() < 1e-6
            && (first[1] + 6.).abs() < 1e-6
            && (hole || volume.is_some_and(|v| (v - 3600.).abs() < 1e-6)),
        "first {first:?}, 100 mm {reference}, saved {point:?}, edit {right}, volume {volume:?}, {receipt}"
    );
}

fn retry(way: Entry, outcome: Answer, reason: End, delivery: Delivery, other: bool, extra: bool) {
    let order = if matches!(outcome, Solved | Lost) { Recovery } else { After };
    let (mut doc, id, parent) = fixture(way, outcome, order);
    if extra {
        jobs::add_box(&mut doc);
    }
    if outcome != Waiting {
        assert!(doc.set_extrude(2, 22., false));
    }
    let (mut cx, mut app) = start(doc);
    if outcome == Rolled {
        rollback(&mut app, &mut cx, way, parent);
    }
    // Even a free sketch can be kept in the part by the person's key.
    hold(&mut app, &mut cx, true);
    request(&mut app, &mut cx, way, id, parent);
    match delivery {
        Delivery::Before => {}
        Delivery::During => {
            wait(&mut app, Mail::Nested);
            app.s.gate_release(Mail::Nested);
            app.handle_event(&mut cx, &Event::Signal);
        }
        Delivery::After => settle(&mut app, &mut cx),
    }
    end(&mut app, &mut cx, reason);
    hold(&mut app, &mut cx, false);
    settle(&mut app, &mut cx);
    assert!(part(&app, &cx));
    if reason == End::Tool {
        button(&mut app, &mut cx, Tool::Select.button());
    }
    if outcome == Rolled && !app.s.rolled_rows().contains(&id) {
        rollback(&mut app, &mut cx, way, parent);
    }
    let again = if !other {
        way
    } else if way == Toolbar {
        Row
    } else {
        Toolbar
    };
    let before = app.s.doc.to_json();
    request(&mut app, &mut cx, again, id, parent);
    settle(&mut app, &mut cx);
    assert_eq!(before, app.s.doc.to_json());
    if outcome == Rolled {
        assert!(part(&app, &cx) && app.status_text().to_lowercase().contains("roll forward"), "{}", app.status_text());
        return;
    }
    assert_eq!(app.s.editor.as_ref().map(|e| e.id), Some(id), "{}", app.status_text());
    assert!(app.s.unchecked_editor().is_none());
    match outcome {
        Solved => {
            assert!(app.s.history.omitted_items().contains(&8));
            guide_edit(&mut app, &mut cx, other, way == Points);
        }
        Lost => assert!(app.s.build_failure(id).is_some_and(|e| e.is_lost_curve()), "{}", app.status_text()),
        Waiting => assert!(app.s.history.omitted_items().contains(&3) && app.s.display_pose(id).is_some()),
        Free => assert!(!app.s.doc.sketch_has_support(id)),
        Rolled => unreachable!(),
    }
}

fn matrix(delivery: Delivery, extra: bool) {
    let mut failed = vec![];
    let mut count = 0;
    for &outcome in Answer::ALL {
        for &way in Entry::ALL {
            for &reason in End::ALL {
                for other in [false, true] {
                    count += 1;
                    if std::panic::catch_unwind(|| retry(way, outcome, reason, delivery, other, extra)).is_err() {
                        eprintln!("RED {delivery:?} {outcome:?} {way:?} {reason:?} other {other}");
                        failed.push((way, outcome, reason, other));
                    }
                }
            }
        }
    }
    eprintln!("P {delivery:?} extra {extra} {count}, {} red", failed.len());
    assert_eq!((count, count * Delivery::ALL.len()), (300, 900));
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn ended_before_stock() {
    matrix(Delivery::Before, false)
}
#[test]
fn ended_during_stock() {
    matrix(Delivery::During, false)
}
#[test]
fn ended_after_stock() {
    matrix(Delivery::After, false)
}

#[test]
fn extra_body_before() {
    matrix(Delivery::Before, true)
}

#[test]
fn extra_body_during() {
    matrix(Delivery::During, true)
}

#[test]
fn extra_body_after() {
    matrix(Delivery::After, true)
}

choices!(Change, Twice, Unasked, Undo, Redo, FailAgain);

fn changed(way: Entry, change: Change) {
    let (doc, id, parent) = fixture(way, Solved, Recovery);
    let (mut cx, mut app) = start(doc);
    if change != Change::Unasked {
        request(&mut app, &mut cx, way, id, parent);
        end(&mut app, &mut cx, End::Escape);
    }
    settle(&mut app, &mut cx);
    assert!(app.s.history.omitted_items().contains(&8));
    let height = |app: &mut App, cx: &mut Cx, h| {
        assert!(app.s.doc.set_extrude(2, h, false));
        app.document_changed(cx);
        settle(app, cx);
    };
    match change {
        Change::Unasked => {}
        Change::Twice => {
            height(&mut app, &mut cx, 21.);
            height(&mut app, &mut cx, 22.);
        }
        Change::Undo | Change::Redo => {
            height(&mut app, &mut cx, 22.);
            button(&mut app, &mut cx, ids!(undo));
            settle(&mut app, &mut cx);
            if change == Change::Redo {
                button(&mut app, &mut cx, ids!(redo));
                settle(&mut app, &mut cx);
            }
        }
        Change::FailAgain => {
            assert!(app.command(&mut cx, Command::Rebuild(8)));
            settle(&mut app, &mut cx);
        }
    }
    let expected = if matches!(change, Change::Twice | Change::Redo) { 22. } else { 20. };
    assert!(matches!(app.s.doc.item(2).unwrap().kind, solid_model::Kind::Extrude {height,..} if height == expected));
    assert!(app.s.history.omitted_items().contains(&8));
    request(&mut app, &mut cx, way, id, parent);
    settle(&mut app, &mut cx);
    guide_edit(&mut app, &mut cx, false, way == Points);
}

#[test]
fn stock_between_requests() {
    let mut red = vec![];
    for &way in Entry::ALL {
        for &change in Change::ALL {
            if std::panic::catch_unwind(|| changed(way, change)).is_err() {
                red.push((way, change));
            }
        }
    }
    eprintln!("P neighbors 30, {} red", red.len());
    assert_eq!(Entry::ALL.len() * Change::ALL.len(), 30);
    assert!(red.is_empty(), "{red:?}");
}

#[test]
fn stair_after_cancelling() {
    const STAIR: &str = include_str!("../../../../docs/notes/2026-12-06/by-hand-12/parts/stair.solid");
    let mut red = vec![];
    for &way in Entry::ALL {
        for changed in [false, true] {
            if std::panic::catch_unwind(|| {
                let (id, parent, label) = if way == Points { (7, 8, 1) } else { (9, 10, 5) };
                let (mut cx, mut app) = start(Document::from_json(STAIR).unwrap());
                request(&mut app, &mut cx, way, id, parent);
                end(&mut app, &mut cx, End::Escape);
                settle(&mut app, &mut cx);
                if changed {
                    assert!(app.s.doc.set_extrude(2, 302., true));
                    app.document_changed(&mut cx);
                }
                request(&mut app, &mut cx, way, id, parent);
                settle(&mut app, &mut cx);
                assert_eq!(app.s.editor.as_ref().map(|e| e.id), Some(id));
                app.s.editor.as_mut().unwrap().picked = vec![Pick::Label(label)];
                button(&mut app, &mut cx, ids!(release_edge));
                let saved = Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
                assert!(
                    !features::sketch(&saved, id).unwrap().constraints.iter().any(|(key, _)| *key == label),
                    "{}",
                    app.status_text()
                );
                let (point, axis, want) = if way == Points {
                    (2, 0, if changed { 126. } else { 125. })
                } else {
                    (1, 1, if changed { 151. } else { 150. })
                };
                let actual = dimensions::lookup(&saved.sketch_geometry(id).unwrap().points, point).unwrap()[axis];
                assert!((actual - want).abs() < 1e-6, "{actual} expected {want}");
            })
            .is_err()
            {
                red.push((way, changed));
            }
        }
    }
    eprintln!("P stair 12, {} red", red.len());
    assert_eq!(Entry::ALL.len() * 2, 12);
    assert!(red.is_empty(), "{red:?}");
}
