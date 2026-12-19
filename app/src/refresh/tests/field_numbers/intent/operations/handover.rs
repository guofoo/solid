//! N-437. A question can take the focus. Can the field get it back?
use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Route {
    Ordinary,
    Close,
    Elsewhere,
    SaveAnyway,
}
use Route::*;

fn draw(t: &mut Table) {
    let body = t.app.ui.widget(&t.cx, ids!(body));
    for _ in 0..3 {
        t.target.draw(&mut t.cx, &body, dvec2(1320., 960.));
    }
}

fn flush_focus(t: &mut Table) {
    let prev = t.cx.keyboard.key_focus();
    t.cx.action(());
    t.cx.handle_actions();
    let focus = t.cx.keyboard.key_focus();
    if focus != prev {
        t.send(Event::KeyFocus(KeyFocusEvent { prev, focus }));
    }
}

fn prepare(route: Route) -> Table {
    let mut s = seed(X);
    let mut doc = Document::from_json(&s.json).unwrap();
    doc.set_position(1, [12.3456789, 0., 0.]);
    s.json = doc.to_json();
    s.shown = "12.345679".into();
    let mut t = Table::new(s);
    t.start();
    t.app.s.doc.rename(1, "Stock");
    t.seed.json = t.app.s.doc.save_snapshot().into_document().to_json();
    t.app.document_changed(&mut t.cx);
    draw(&mut t);
    focus(&mut t.app, &mut t.cx, &t.widget, &t.widget);
    assert!(t.cx.has_key_focus(t.input.area()));
    assert_eq!(t.input.text(), t.seed.shown);
    match route {
        Ordinary => return t,
        Close => {
            assert!(!t.app.request_window_close(&mut t.cx));
            assert!(t.app.ui.view(&t.cx, ids!(close_prompt)).visible());
        }
        Elsewhere | SaveAnyway => {
            let path = t.place.join("other.solid");
            Document::new().save(&path).unwrap();
            let crate::disk::OpenClaim::Held(_lease) =
                crate::disk::claim(&path, None, false).unwrap()
            else {
                panic!()
            };
            if route == Elsewhere {
                t.app.read_document(&mut t.cx, path, true, None);
            } else {
                // A destination already chosen, held only by this test. No file panel.
                t.app
                    .write_document(&mut t.cx, path, WriteMode::Replace, SaveRequest::SaveAs);
            }
            crate::tests::wait_for_file(&mut t.cx, &mut t.app);
            assert!(t.app.ui.view(&t.cx, ids!(open_conflict)).visible());
        }
    }
    flush_focus(&mut t);
    draw(&mut t);
    t
}

fn click_field(t: &mut Table) {
    let window_id = t
        .app
        .ui
        .window(&t.cx, ids!(main_window))
        .window_id()
        .unwrap();
    let abs = t.input.area().rect(&t.cx).center();
    let button = MouseButton::PRIMARY;
    t.send(Event::MouseDown(MouseDownEvent {
        abs,
        button,
        window_id,
        modifiers: Default::default(),
        handled: Default::default(),
        time: 1.,
    }));
    t.send(Event::MouseUp(MouseUpEvent {
        abs,
        button,
        window_id,
        modifiers: Default::default(),
        time: 1.1,
    }));
    flush_focus(t);
}

fn save(t: &mut Table, route: Route, write: bool) -> bool {
    let held = t.input.text();
    // The read conflict only offers Open Anyway or Cancel. Cancel keeps
    // the current document so we can save it. The write conflict has Save Anyway.
    if route != Ordinary {
        let button = if route == Close {
            ids!(close_save)
        } else if route == SaveAnyway {
            ids!(open_anyway)
        } else {
            ids!(cancel_open)
        };
        let uid = t.app.ui.button(&t.cx, button).widget_uid();
        let actions = t
            .cx
            .capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
        t.app.handle_actions(&mut t.cx, &actions);
    }
    if matches!(route, Ordinary | Elsewhere) {
        assert!(t.app.s.open_elsewhere.is_none());
        assert!(t.app.command(&mut t.cx, Command::Save));
    }
    crate::tests::wait_for_file(&mut t.cx, &mut t.app);
    let bytes = std::fs::read_to_string(t.place.join(if route == SaveAnyway {
        "other.solid"
    } else {
        "case.solid"
    }))
    .unwrap();
    let mut expected = Document::from_json(&t.seed.json).unwrap();
    if write {
        expected.set_position(1, [held.parse().unwrap(), 0., 0.]);
    }
    let right = bytes == expected.save_snapshot().into_document().to_json();
    if !right {
        let actual = Document::from_json(&bytes)
            .unwrap()
            .item(1)
            .unwrap()
            .position[0];
        eprintln!(
            "{route:?} held={held} saved={actual} expected={}",
            expected.item(1).unwrap().position[0]
        );
    }
    right
}

#[test]
fn question_focus_and_save() {
    let mut wrong = 0;
    for route in [Close, Elsewhere, SaveAnyway] {
        for again in [false, true] {
            for undo in [false, true] {
                let mut t = prepare(route);
                assert!(!t.cx.has_key_focus(t.input.area()));
                if again {
                    click_field(&mut t);
                }
                let focused = t.cx.has_key_focus(t.input.area());
                assert_eq!(focused, again);
                let n = t.seed.shown.len();
                t.select(n, n);
                if undo {
                    t.send(text("1"));
                    assert_eq!(
                        t.input.text(),
                        if focused { "12.3456791" } else { "12.345679" }
                    );
                    t.send(key(KeyCode::KeyZ, primary(false)));
                } else {
                    t.send(key(KeyCode::Backspace, Default::default()));
                }
                let write = focused && !undo;
                let held = t.input.text();
                assert_eq!(held, if write { "12.34567" } else { "12.345679" });
                if !save(&mut t, route, write) {
                    eprintln!("{route:?} click={again} undo={undo}");
                    wrong += 1;
                }
            }
        }
    }
    assert_eq!(wrong, 0, "wrong files after the question");
}

// The fourth dispatch is specific to Escape. While a drag is in progress
// changes themselves still take the ordinary route.
fn release(t: &mut Table) {
    let uid = t.app.ui.widget(&t.cx, ids!(viewport)).widget_uid();
    let actions =
        t.cx.capture_actions(|cx| cx.widget_action(uid, ViewportAction::SketchDragEnd));
    t.app.handle_actions(&mut t.cx, &actions);
    assert!(t.app.s.editor.as_ref().unwrap().drag.is_none());
}

fn dragging() -> Table {
    let mut t = Table::new(seed(Length));
    t.start();
    let uid = t.app.ui.widget(&t.cx, ids!(viewport)).widget_uid();
    let actions = t
        .cx
        .capture_actions(|cx| cx.widget_action(uid, ViewportAction::SketchDragBegin { index: 0 }));
    t.app.handle_actions(&mut t.cx, &actions);
    assert!(t.app.s.editor.as_ref().unwrap().drag.is_some());
    t
}

#[test]
fn operations_at_each_handover() {
    let mut wrong = 0;
    let routes = [Ordinary, Close, Elsewhere, SaveAnyway];
    for route in routes {
        for (op, mods) in operations() {
            let mut t = prepare(route);
            if route != Ordinary {
                click_field(&mut t);
            }
            assert!(t.cx.has_key_focus(t.input.area()));
            let last = t.operate(
                op,
                mods,
                2,
                usize::from(!matches!(op, Cancel | Undo | Redo)),
                false,
            );
            let held = t.input.text();
            if matches!(op, Back | Delete | Cut) {
                assert_eq!(held, "12.34567");
            }
            let write = last || held != t.seed.shown;
            if !save(&mut t, route, write) {
                eprintln!("wrong file for {route:?} {op:?} {mods:?}");
                wrong += 1;
            }
        }
    }
    for (op, mods) in operations() {
        let mut t = dragging();
        let last = t.operate(
            op,
            mods,
            2,
            usize::from(!matches!(op, Cancel | Undo | Redo)),
            false,
        );
        let before = t.input.text();
        release(&mut t);
        assert_eq!(t.input.text(), before);
        t.finish(Exit::Save, last, &format!("drag {op:?} {mods:?}"));
        wrong += t.wrong;
    }
    let mut t = dragging();
    let actions = t.cx.capture_actions(|cx| {
        t.app
            .handle_event(cx, &key(KeyCode::Escape, Default::default()))
    });
    assert!(t.input.escaped(&actions));
    t.app.handle_actions(&mut t.cx, &actions);
    release(&mut t);
    assert_eq!(t.seed.shown, t.input.text());
    t.finish(Exit::Save, false, "Escape during an editor drag");
    wrong += t.wrong;
    eprintln!(
        "{} handovers, {wrong} wrong files",
        operations().len() * (routes.len() + 1) + 1
    );
    assert_eq!(wrong, 0);
}

// A widget can send Changed without the window having seen the
// operation. This can set a write, but cannot take one back.
#[test]
fn changed_without_the_event() {
    let mut wrong = 0;
    for (prior, remove, held, write) in [
        (false, true, "12.34567", true),
        (false, false, "12.3456791", true),
        (true, true, "12.345679", true),
        (false, true, "12.345679", false),
    ] {
        let mut t = prepare(Ordinary);
        let n = t.seed.shown.len();
        t.select(n, n);
        if prior {
            t.send(text("1"));
        } else if !write {
            t.select(0, 0);
        }
        let event = if remove {
            key(KeyCode::Backspace, Default::default())
        } else {
            text("1")
        };
        let actions =
            t.cx.capture_actions(|cx| t.widget.handle_event(cx, &event, &mut Scope::empty()));
        assert_eq!(t.input.changed(&actions).as_deref(), Some(held));
        t.app.handle_actions(&mut t.cx, &actions);
        if !save(&mut t, Ordinary, write) {
            wrong += 1;
        }
    }
    assert_eq!(wrong, 0, "wrong files from Changed alone");
}
