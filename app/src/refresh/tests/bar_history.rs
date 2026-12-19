//! A bar with a history must agree with a fresh fit of the same message and hint.
//! Draw the actual bar, so yesterday's label rectangles and walks really are there.
use super::*;
use bar_fit::readout;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_viewport::view::PartHit;

#[derive(Clone, Copy, Debug)]
enum Maker { Command, Field, Save, Selected, Hover, Leave, Worker }
use Maker::*;

// The entry points to publish_answer, the selected row's split, part_hover and build_status.
const MAKERS: [Maker; 7] = [Command, Field, Save, Selected, Hover, Leave, Worker];

#[derive(Clone, Copy, Debug)]
enum Change { Appear, ChangeHint, Hide, Narrow, Widen }
use Change::*;
const CHANGES: [Change; 5] = [Appear, ChangeHint, Hide, Narrow, Widen];

#[derive(Clone, Copy, Debug)]
enum Length { Short, Just, Two, Three, Over }
use Length::*;
const LENGTHS: [Length; 5] = [Short, Just, Two, Three, Over];

// Enlarge the last notice, or the receipt alone, using the label to find the
// last one-line message and the first messages of two, three and four lines.
fn message(app: &App, cx: &mut Cx, maker: Maker, rows: usize, width: f64, length: Length, pointer: &str) -> StatusPieces {
    let make = |n: usize| {
        let mut p = StatusPieces {
            receipt: match maker {
                Field => "Renamed to Box", Save => "Saved /parts/Box", Selected => "Selected Box",
                _ => "Fit to view",
            }.into(),
            rows: (1..=rows).map(|i| crate::health::RowPiece { words: format!("Row {i}"), ..Default::default() }).collect(),
            hidden: Default::default(), shown: None, picking: true, prompt: None,
            after: if matches!(maker, Worker) { vec!["Rebuilt".into()] } else { vec![] },
        };
        let end = p.rows.last_mut().map(|p| &mut p.words).unwrap_or(&mut p.receipt);
        if matches!(maker, Field | Save) {
            end.push_str(&"W".repeat(n));
        } else {
            end.push_str(&" plate".repeat(n));
        }
        p
    };
    let lines = |n, cx: &mut Cx| {
        let mut p = make(n);
        if matches!(maker, Hover) { p.receipt.insert_str(0, pointer); }
        app.bar_lines(cx, &p.joined(rows), width)
    };
    let count = match length { Short | Just => 1, Two => 2, Three => 3, Over => 4 };
    let n = if matches!(length, Short) { 0 } else {
        let mut low = 0;
        let mut high = 512;
        while low < high {
            let middle = (low + high) / 2;
            if lines(middle, cx) < count.max(2) { low = middle + 1; } else { high = middle; }
        }
        if matches!(length, Just) { low - 1 } else { low }
    };
    assert_eq!(lines(n, cx), count, "{maker:?} {rows} {width} {length:?}");
    make(n)
}

fn publish(app: &mut App, cx: &mut Cx, maker: Maker, p: &StatusPieces, hit: PartHit) {
    let mut rows = p.rows.iter().map(|p| &p.words);
    match maker {
        Field => app.field_answer(cx, &p.receipt),
        Save => app.receipt(cx, &p.receipt),
        Selected if !p.rows.is_empty() => {
            let note = rows.next().unwrap();
            app.s.receipt_row.replace(Some(crate::selection::PickedRow { piece: crate::health::RowPiece::one(1, note.clone()), prompt: None }));
            app.status(cx, &join_status(&[&p.receipt, note]));
        }
        _ => app.status(cx, &p.receipt),
    }
    // Supply the remaining notices where the tree gives them to the bar.
    if rows.len() > 0 {
        app.edit_status.as_mut().unwrap().notices = rows.cloned().collect();
        app.show_edit_status(cx);
    }
    match maker {
        Worker => app.build_status(cx, p.after[0].clone()),
        Hover | Leave => {
            app.part_hover(cx, Some(hit));
            if matches!(maker, Leave) { app.part_hover(cx, None); }
        }
        _ => {}
    }
}

fn draw(target: &mut UiCheckTarget, app: &mut App, cx: &mut Cx, window: u32) {
    let bar = app.ui.widget(cx, ids!(status_bar));
    // Layout, apply the measured widths, and draw the resulting labels.
    for _ in 0..3 {
        target.draw(cx, &bar, dvec2(window as f64, 40.));
        app.refit_bar(cx);
    }
}

#[test]
fn the_same_message_hint_and_width_give_the_same_bar() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let mut target = UiCheckTarget::new(cx);
    let body = app.s.doc.add(ShapeKind::Box);
    app.s.accept_body(body, MeshEngine::new().build(&app.s.doc.solid_of(body).unwrap()));
    app.command(cx, crate::Command::Finish(Finish::Fillet));
    let hit = PartHit { body, part: solid_viewport::Part::Edge(0), point: app.s.bodies[&body].mesh.edge_info[0].middle, normal: [0.; 3] };
    let pick = crate::parts::PickedPart { body, part: hit.part, point: hit.point, normal: hit.normal };
    let pointer = format!("Under the pointer: {}. ", app.s.part_words(&pick).unwrap());
    // The first hover also offers Select Other. A worker speaking under
    // the pointer replaces the base, so leaving must keep that newer report.
    app.status(cx, "Selected Box");
    app.edit_status.as_mut().unwrap().row = Some(crate::selection::PickedRow { piece: crate::health::RowPiece::one(body, "One edge lost".into()), prompt: None });
    app.show_edit_status(cx);
    app.part_hover(cx, Some(hit));
    assert!(app.status_text().ends_with(crate::parts::SELECT_OTHER_TIP));
    app.build_status(cx, "Rebuilt".into());
    app.part_hover(cx, None);
    assert_eq!(app.status_text(), "Selected Box. One edge lost. Rebuilt");
    let hint = app.ui.label(cx, ids!(hint));
    let orbit = hint.text();
    app.s.pick_part(Some(pick), false);
    let edge = app.s.picked_hint().unwrap();
    app.s.pick_part(None, false);
    let mut failures = 0;
    let mut cells = 0;
    for maker in MAKERS {
        let before = failures;
        for (window, _) in bar_fit::ALONE {
            // Measure the history-free reference with the hint giving back its
            // entire walk and spacing, and again with the tool hiding it.
            let mut full_width = |visible| {
                hint.set_visible(cx, visible);
                let mut label = hint.borrow_mut().unwrap();
                label.walk.width = Size::Fixed(0.);
                label.walk.margin.left = -BAR_SPACING;
                drop(label);
                let bar = app.ui.widget(cx, ids!(status_bar));
                target.draw(cx, &bar, dvec2(window as f64, 40.));
                (app.ui.label(cx, ids!(status)).area().rect(cx).size.x,
                    app.ui.view(cx, ids!(status_box)).area().rect(cx).size.x)
            };
            let hidden = full_width(false);
            let visible = full_width(true);
            for rows in [0, 1, 3] {
                for length in LENGTHS {
                    for change in CHANGES {
                        let (width, share) = if matches!(change, Hide) { hidden } else { visible };
                        let p = message(&app, cx, maker, rows, width, length, &pointer);
                        let mut expected = p.clone();
                        if matches!(maker, Hover) { expected.receipt.insert_str(0, &pointer); }
                        let said = expected.joined(rows);
                        let shown = readout::reference(&app, cx, &said, Some(&expected), width);
                        let lines = app.bar_lines(cx, &shown, width);
                        app.status(cx, "Ready");
                        hint.set_visible(cx, !matches!(change, Appear));
                        hint.set_text(cx, &orbit);
                        let start = match change { Narrow => window + 420, Widen => window - 260, _ => window };
                        draw(&mut target, &mut app, cx, start);
                        publish(&mut app, cx, maker, &p, hit);
                        if matches!(change, Narrow | Widen) { draw(&mut target, &mut app, cx, start); }
                        if matches!(change, ChangeHint) { hint.set_text(cx, &edge); }
                        hint.set_visible(cx, !matches!(change, Hide));
                        draw(&mut target, &mut app, cx, window);

                        let room = if hint.visible() && lines == 1 {
                            expected_hint(&app, cx, &shown, share)
                        } else { 0. };
                        let actual = app.ui.label(cx, ids!(status));
                        let text = actual.text();
                        let size = actual.area().rect(cx).size;
                        let drawn = app.bar_lines(cx, &text, size.x);
                        let given = if hint.visible() { hint.area().rect(cx).size.x } else { 0. };
                        cells += 1;
                        assert_eq!(app.status_text(), said);
                        if text != shown || drawn != lines || (given - room).abs() > 0.01 {
                            failures += 1;
                            eprintln!("FAIL {maker:?} {window} {rows} {length:?} {change:?} got {drawn} {given} {text:?} expected {lines} {room} {shown:?}");
                        }
                    }
                }
            }
        }
        eprintln!("bar {maker:?} failed {}", failures - before);
    }
    eprintln!("bar cells {cells}, failed {failures}");
    assert_eq!(cells, 1575);
    assert_eq!(failures, 0);
}

// Price the two runs with the labels, independently of the fitting code.
fn expected_hint(app: &App, cx: &mut Cx, shown: &str, share: f64) -> f64 {
    let status = app.ui.label(cx, ids!(status));
    let hint = app.ui.label(cx, ids!(hint));
    let remaining = share - 7. - 4. - readout::advance(cx, &status, shown);
    if remaining < 48. { return 0.; }
    remaining.min(readout::advance(cx, &hint, &hint.text()).ceil() + 7.)
}

#[derive(Clone, Copy, Debug)]
enum Next { Finish, Positive, Negative, Ordinary(Maker), Saving, Opening, Importing, Close, Quit }

// Every ordinary write interrupts a real positive face query before it is
// taken. A pending file or close substitutes its own message for the command.
fn interrupt(app: &mut App, cx: &mut Cx, next: Next) {
    let (_sender, receive) = std::sync::mpsc::channel();
    let expected = match next {
        Next::Ordinary(Command) => { app.status(cx, "Fit to view"); "Fit to view" }
        Next::Ordinary(Field) => { app.field_answer(cx, "Renamed to Plate"); "Renamed to Plate" }
        Next::Ordinary(Save) => { app.receipt(cx, "Saved Plate.solid"); "Saved Plate.solid" }
        Next::Ordinary(Selected) => { app.pick(cx, Some(1), false); "Selected Box 1" }
        Next::Ordinary(Worker) => unreachable!("a report belongs to the same answer"),
        Next::Ordinary(Hover | Leave) => {
            app.command(cx, crate::Command::Finish(Finish::Fillet));
            let hit = PartHit { body: 1, part: solid_viewport::Part::Edge(0),
                point: app.s.bodies[&1].mesh.edge_info[0].middle, normal: [0.; 3] };
            app.part_hover(cx, Some(hit));
            if matches!(next, Next::Ordinary(Leave)) {
                app.part_hover(cx, None);
                assert!(!app.status_text().contains("Under the pointer"));
                "Pick edges"
            } else { "Under the pointer" }
        }
        _ => {
            let operation = match next {
                Next::Opening => FileOperation::Open,
                Next::Importing => FileOperation::Import,
                _ => FileOperation::Save,
            };
            app.s.file = Some(PendingFile { path: "Plate.solid".into(), operation, receive });
            if matches!(next, Next::Close) { app.closing = Closing::AfterSave(Discard::Close); }
            if matches!(next, Next::Quit) { app.closing = Closing::AfterCopy(Discard::Quit); }
            app.status(cx, "Front view");
            match next {
                Next::Close => "Close again",
                Next::Quit => "Quit again",
                _ => operation.message(),
            }
        }
    };
    assert!(app.pending_sketch_hint.is_none());
    app.take_built(cx);
    assert!(app.status_text().contains(expected), "{next:?}: {}", app.status_text());
}

#[test]
fn finish_face_answers_and_interruptions_ignore_the_previous_companion() {
    let mut cells = 0;
    let mut failed = 0;
    let routes = [Next::Finish, Next::Positive, Next::Negative, Next::Saving, Next::Opening,
        Next::Importing, Next::Close, Next::Quit].into_iter().chain(MAKERS.map(Next::Ordinary));
    for (w, width) in readout::widths() {
        for prior in ["hint", "readout"] {
            for (direction, start) in [("narrow", w + 420), ("widen", w - 260)] {
                for next in routes.clone() {
                    let part = if matches!(next, Next::Negative) { "facemiss" } else { "face" };
                    let (mut cx, mut app, id) = readout::part(part);
                    let cx = &mut cx;
                    let mut target = UiCheckTarget::new(cx);
                    if prior == "readout" {
                        let other = app.s.doc.add_sketch(Plane::Xy);
                        app.s.doc.sketch_add_point(other, [11., 21.], &[]).unwrap();
                        readout::finish(&mut app, cx, other);
                    } else { app.status(cx, "Ready"); }
                    draw(&mut target, &mut app, cx, start);
                    let note = readout::finish(&mut app, cx, id);
                    draw(&mut target, &mut app, cx, start);
                    assert!(app.pending_sketch_hint.is_some());
                    let name = format!("history/{prior}/{direction}/{next:?}");
                    cells += 1;
                    if matches!(next, Next::Ordinary(Worker)) {
                        app.build_status(cx, "Rebuilt".into());
                        assert!(app.pending_sketch_hint.is_some());
                        assert!(app.status_text().ends_with("Rebuilt"));
                        if !readout::check_drawn(&mut app, cx, &mut target, &name, (w, width), &note) { failed += 1; }
                    } else if matches!(next, Next::Finish | Next::Positive | Next::Negative) {
                        if !matches!(next, Next::Finish) {
                            readout::answer(&mut app, cx, matches!(next, Next::Positive));
                        }
                        if !readout::check_drawn(&mut app, cx, &mut target, &name, (w, width), &note) { failed += 1; }
                    } else {
                        interrupt(&mut app, cx, next);
                        draw(&mut target, &mut app, cx, w);
                        let label = app.ui.label(cx, ids!(status));
                        let hint = app.ui.label(cx, ids!(hint));
                        let (said, pieces) = &app.status_said;
                        let expected = readout::reference(&app, cx, said, pieces.as_ref(), width);
                        let lines = app.bar_lines(cx, &expected, width);
                        let room = if lines == 1 { expected_hint(&app, cx, &expected, width + 1.) } else { 0. };
                        if app.ui.label(cx, ids!(sketch_status)).visible() || !hint.visible() || label.text() != expected ||
                            app.bar_lines(cx, &label.text(), label.area().rect(cx).size.x) != lines ||
                            (hint.area().rect(cx).size.x - room).abs() > 0.01 {
                            failed += 1;
                            eprintln!("FAIL {name} {w}: {} {:?}", label.text(), hint.area().rect(cx));
                        }
                    }
                }
            }
        }
    }
    eprintln!("readout history {cells} cells, {failed} failed");
    assert_eq!((cells, failed), (180, 0));
}
