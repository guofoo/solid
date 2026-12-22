//! Cross the two summary exits with the order in which the window takes
//! the display worker, a geometry worker report and the sketch face answer.
use super::*;
use crate::answer_gate::{AnswerGate, ANSWERS};
use solid_engine::{Constraint, Outline};
use std::sync::mpsc;
use crate::worker_failures::GATE_WAIT;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Arrival { Health, Report, Face }
use Arrival::*;

fn orders() -> Vec<Vec<Arrival>> {
    let answers = [Health, Report, Face];
    let mut orders = vec![vec![]];
    for first in answers {
        orders.push(vec![first]);
        for second in answers {
            if second != first { orders.push(vec![first, second]); }
        }
    }
    orders
}

fn chain(app: &mut App, cx: &mut Cx) {
    press(app, cx, ids!(sketch_line));
    let uid = app.ui.solid_viewport(cx, ids!(viewport)).widget_uid();
    for point in [[9., 9.], [16., 13.], [22., 7.]] {
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, ViewportAction::SketchClick {
            point, raw: point, reach: 0.1, additive: false, snap: solid_viewport::Snap::Free, double: false,
        }));
        app.handle_actions(cx, &actions);
    }
    assert!(app.s.editor.as_ref().unwrap().drawing.in_progress());
    key(app, cx, KeyCode::Escape);
    let end = std::time::Instant::now() + GATE_WAIT;
    while app.input_is_held() {
        assert!(std::time::Instant::now() < end, "waiting for Escape to finish the chain");
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_signal(cx);
    }
}

fn exit(app: &mut App, cx: &mut Cx, row: bool, with_field: bool) {
    let mut actions = Vec::new();
    if with_field {
        let name = app.ui.text_input(cx, ids!(name));
        name.set_key_focus(cx);
        app.type_into_field(&name, cx, "Top plate");
        actions = cx.capture_actions(|cx| cx.widget_action(name.widget_uid(), TextInputAction::KeyFocusLost));
    }
    if row {
        let tree = app.ui.object_list(cx, ids!(object_list));
        let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((1, false))).unwrap();
        let uid = tree.portal_list(cx, ids!(list)).widget_uid();
        actions.extend(cx.capture_actions(|cx| cx.widget_action(uid, PortalListAction::ItemClicked {
            item_id: Some(index), abs: Default::default(), taps: 1, modifiers: Default::default(),
        })));
    } else {
        let uid = app.ui.button(cx, ids!(finish_sketch)).widget_uid();
        actions.extend(cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default()))));
    }
    app.handle_actions(cx, &actions);
    assert!(app.s.editor.is_none(), "{}", app.status_text());
    if with_field { assert!(app.status_text().contains("Top plate:"), "{}", app.status_text()); }
    if row { assert!(app.status_text().contains("Selected Box 1"), "{}", app.status_text()); }
}

// The real geometry worker's failure channel, as in replacement's lost-worker test.
// The query has already returned into its held mailbox before this worker exits.
fn report(app: &mut App, cx: &mut Cx) {
    let viewport = app.ui.solid_viewport(cx, ids!(viewport));
    let (release, blocked) = mpsc::channel::<()>();
    viewport.prepare_replacement(move || {
        let _ = blocked.recv();
        panic!("test geometry worker stopped");
    });
    let (callback, called) = mpsc::channel();
    viewport.prepare_replacement(move || { let _ = callback.send(()); });
    drop(release);
    assert_eq!(called.recv_timeout(GATE_WAIT), Err(mpsc::RecvTimeoutError::Disconnected));
    app.take_built(cx);
}

fn cell(kind: &str, row: bool, prior: &str, arrivals: &[Arrival], size: (u32, f64)) -> bool {
    let name = format!("{kind}, row={row}, {prior}, {arrivals:?}, {}", size.0);
    let (source, count) = match prior {
        "one" => (FAILED, 1),
        "three" => (THREE, 3),
        _ => (BOX, 0),
    };
    let mut doc = Document::from_json(source).unwrap();
    let sketch = doc.add_sketch_placed(Plane::Xz, [0., 5., 0.], [0.; 3]).unwrap();
    doc.sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
    if kind == "full" {
        doc.sketch_constrain(sketch, Constraint::Fix(1)).unwrap();
        doc.sketch_constrain(sketch, Constraint::Radius(1, 3.)).unwrap();
    }
    // An otherwise healthy union. Moving its second input apart will
    // produce a new piece of health, held until after the summary.
    let tool = arrivals.contains(&Health).then(|| {
        let a = doc.add(ShapeKind::Box);
        let b = doc.add(ShapeKind::Box);
        doc.set_position(a, [0.; 3]);
        doc.set_position(b, [10., 0., 0.]);
        doc.combine(solid_model::CombineMode::Union, &[a, b]).unwrap();
        b
    });
    let (mut cx, mut app) = orders::opened_as_saved(&doc.to_json());
    let cx = &mut cx;
    round(&mut app, cx);
    assert_eq!(app.status_text().matches(" failed").count(), count, "{name}: {}", app.status_text());
    if let Some(id) = tool {
        click(&mut app, cx, id, false, false, 1);
        app.s.gate = Some(AnswerGate::holding_all());
        type_field(&mut app, cx, Field::Position(0), "90", true);
        assert!(!app.s.root_builds.pending.is_empty(), "{name}: {}", app.status_text());
    }
    click(&mut app, cx, sketch, false, false, 2);
    assert!(app.s.editor.is_some());
    if kind == "mixed" {
        chain(&mut app, cx);
        if tool.is_none() { settle(&mut app, cx); }
    }
    let mut target = UiCheckTarget::new(cx);
    draw(&mut app, cx, &mut target, size.0);
    exit(&mut app, cx, row, prior == "receipt");
    if kind == "mixed" { assert!(app.status_text().contains("and 1 path"), "{name}: {}", app.status_text()); }
    let mut note = dimensions::state_note(&app.s.doc, sketch);
    if kind != "full" { note.insert_str(0, "An under-constrained sketch can still be extruded. "); }
    let mut passed = true;
    let check = |app: &App, cx: &mut Cx, target: &mut UiCheckTarget, seen: &[Arrival]| {
        let words = app.status_text();
        // A change starts a new round. While a history is held the
        // former failures can still be marked checking (N-137).
        let failed = app.s.tree_rows().iter().filter(|r| r.mark == Mark::Failed).count();
        let rebuilding = tool.is_some() && !seen.contains(&Health);
        let correct = (rebuilding || failed == count) && words.matches(" failed").count() == failed &&
            words.contains("The bodies do not touch") == seen.contains(&Health) &&
            words.contains("The section and geometry worker panicked") == seen.contains(&Report) &&
            words.contains(features::FACE_HINT) == seen.contains(&Face) &&
            words.contains(features::BODY_HINT) != seen.contains(&Face) &&
            words.contains("Selected Box 1") == row &&
            app.status_said.1.as_ref().is_some_and(|p| p.rows.len() == failed + usize::from(seen.contains(&Health)));
        if !correct { eprintln!("FAIL {name} after {seen:?}: {words}"); }
        readout::check_first(app, cx, target, &name, size, &note) && correct
    };
    passed &= check(&app, cx, &mut target, &[]);
    let (send, held) = mpsc::channel();
    let (_, receive) = app.pending_sketch_hint.as_mut().expect("a real face query");
    let mut answer = std::mem::replace(receive, held).recv_timeout(GATE_WAIT).expect("waiting for face query");
    assert!(answer.is_some(), "{name}");
    for (i, arrival) in arrivals.iter().enumerate() {
        match arrival {
            Health => {
                for kind in ANSWERS { app.s.gate_release(kind); }
                settle(&mut app, cx);
            }
            Report => report(&mut app, cx),
            Face => {
                let _ = send.send(answer.take());
                app.take_built(cx);
            }
        }
        passed &= check(&app, cx, &mut target, &arrivals[..=i]);
    }
    // A key with no command of its own must end the note too. An answer
    // arriving after that input cannot bring it or its summary back.
    let before = app.status_text();
    key(&mut app, cx, KeyCode::KeyJ);
    let _ = send.send(answer.take());
    app.take_built(cx);
    if app.ui.label(cx, ids!(sketch_status)).visible() || app.pending_sketch_hint.is_some() ||
        app.status_text() != before || !app.ui.label(cx, ids!(hint)).visible() {
        eprintln!("FAIL {name} next key: {}", app.status_text());
        passed = false;
    }
    passed
}

fn first_draw_each_arrival_then_another_input(window: u32) {
    let mut cells = 0;
    let mut failed = 0;
    for size in readout::measured(WINDOWS).into_iter().filter(|size| size.0 == window) {
        for kind in ["under", "full", "mixed"] {
            for row in [false, true] {
                for prior in ["nothing", "receipt", "one", "three"] {
                    for arrivals in orders() {
                        cells += 1;
                        if !cell(kind, row, prior, &arrivals, size) { failed += 1; }
                    }
                }
            }
        }
    }
    eprintln!("finish: {window} points, {cells} cells, {failed} failed");
    assert_eq!(failed, 0);
}

#[test]
fn narrow() { first_draw_each_arrival_then_another_input(760); }
#[test]
fn middle() { first_draw_each_arrival_then_another_input(1000); }
#[test]
fn wide() { first_draw_each_arrival_then_another_input(1320); }

#[test]
fn selecting_a_failed_row_keeps_its_piece_after_the_face_answer() {
    let (mut cx, mut app) = orders::opened_as_saved(include_str!(
        "../../../../../docs/notes/2026-12-14/barfit4-stage1-evidence/parts/face3.solid.unchecked"));
    round(&mut app, &mut cx);
    click(&mut app, &mut cx, 40, false, false, 2);
    click(&mut app, &mut cx, 21, false, false, 1);
    let before = app.status_said.1.clone().unwrap();
    assert_eq!(before.rows.len(), 3);
    assert_eq!(before.rows[0].owners, [21]);
    assert!(before.rows[0].words.contains("Press Use Pick"));
    let end = std::time::Instant::now() + GATE_WAIT;
    while app.pending_sketch_hint.is_some() {
        assert!(std::time::Instant::now() < end, "waiting for the face under Sketch 6");
        app.take_built(&mut cx);
    }
    assert!(app.status_text().contains(&format!("{}. Selected Fillet 2", features::FACE_HINT)), "{}", app.status_text());
    assert_eq!(app.status_said.1.as_ref().unwrap().rows, before.rows);
    let mut target = UiCheckTarget::new(&mut cx);
    let words = draw(&mut app, &mut cx, &mut target, 760);
    assert!(words.ends_with("There is more: select another marked row in the tree to read it"), "{words}");
}
