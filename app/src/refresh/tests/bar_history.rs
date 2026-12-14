//! A bar with a history must agree with a fresh fit of the same message and hint.
//! Draw the actual bar, so yesterday's label rectangles and walks really are there.
use super::*;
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
            rows: (1..=rows).map(|i| format!("Row {i}")).collect(),
            after: if matches!(maker, Worker) { vec!["Rebuilt".into()] } else { vec![] },
        };
        let end = p.rows.last_mut().unwrap_or(&mut p.receipt);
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
    let mut rows = p.rows.iter();
    match maker {
        Field => app.field_answer(cx, &p.receipt),
        Save => app.receipt(cx, &p.receipt),
        Selected if !p.rows.is_empty() => {
            let note = rows.next().unwrap();
            app.s.receipt_row.replace(Some(note.clone()));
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
    app.edit_status.as_mut().unwrap().row = Some("One edge lost".into());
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
                        let shown = app.bar_shows(cx, &said, Some(&expected), width);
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
                            app.hint_room(cx, &shown, &hint.text(), share).unwrap()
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
