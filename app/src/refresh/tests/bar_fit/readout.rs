//! N-330. Exercise the drawn labels after Finish installs the readout and again
//! after the face query. Neither the fit nor the displayed prefix is the oracle.
use super::*;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_engine::{Constraint, Engine, Outline, Segment};

const PARTS: &[&str] = &[
    "rect", "axis", "circle", "one", "full", "point", "path", "line", "touch", "overlap",
    "arc", "turn", "free_arc", "number640", "number900", "number1320", "words", "long",
    "mid", "wide", "nested", "holes", "tangent", "marked", "face", "facefull", "facecircle",
    "facearc", "facefree_arc", "facelong", "faceone", "faceturn", "facemid", "facewide",
];

// Three real names that put the window edge between the 1 and the 4 in "has 14".
const NAMES: [&str; 3] = [
    "Top Rear adjustment retainer with centre holes",
    "Forward Deck mounting plate, removable insert, Left adjustment retainer with upper holes",
    "Removable front Deck mounting plate and removable insert with holes for two pins and a pair of stops in the long slot, Left adjustment support with centre holes",
];

pub(in crate::refresh::tests) fn part(case: &str) -> (Cx, App, ItemId) {
    let (mut cx, mut app) = if case == "marked" { broken_bracket() } else { crate::tests::widget_tree_without_a_window() };
    let s = &mut app.s;
    if case == "axis" {
        s.doc = Document::from_json(include_str!("../../../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid")).unwrap();
        return (cx, app, 1);
    }
    let id = if case.starts_with("face") {
        let body = s.doc.add(ShapeKind::Box);
        s.accept_body(body, MeshEngine::new().build(&s.doc.solid_of(body).unwrap()));
        // Inside the stock bounds but away from its face for the negative answer.
        let y = if case == "facemiss" { 10. } else { 20. };
        s.doc.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap()
    } else { s.doc.add_sketch(Plane::Xy) };
    let rect = Outline::Rect { center: [0., 0.], size: [8., 4.] };
    let doc = &mut s.doc;
    match case.strip_prefix("face").unwrap_or(case) {
        "point" => { doc.sketch_add_point(id, [15., 15.], &[]).unwrap(); }
        "line" | "path" => {
            let seg = [Segment::Line { to: [10., 10.] }, Segment::Line { to: [25., 10.] }];
            let n = if case == "line" { 1 } else { 2 };
            doc.sketch_add_path(id, [1., 2.], &seg[..n], &[]).unwrap();
        }
        "arc" | "free_arc" | "turn" => {
            doc.sketch_add(id, sketch_tools::parse_path("-5,0; 0,-5 ~ 5,0; 5,5; -5,5").unwrap()).unwrap();
            if !case.ends_with("free_arc") { doc.sketch_constrain(id, Constraint::Radius(1, 5.)).unwrap(); }
            if case.ends_with("turn") {
                let g = doc.sketch_geometry(id).unwrap();
                let solid_engine::Curve::Arc { center, .. } = g.curves[0].1 else { unreachable!() };
                doc.sketch_constrain(id, Constraint::Fix(center)).unwrap();
            }
        }
        "circle" | "full" | "one" => {
            doc.sketch_add(id, Outline::Circle { center: [2., 1.], radius: 3. }).unwrap();
            if !case.ends_with("circle") { doc.sketch_constrain(id, Constraint::Fix(1)).unwrap(); }
            if case.ends_with("full") { doc.sketch_constrain(id, Constraint::Radius(1, 3.)).unwrap(); }
        }
        kind => {
            let outline = doc.sketch_add(id, rect).unwrap();
            match kind {
                "nested" => {
                    doc.extrude(id, 7.).unwrap();
                    assert!(doc.sketch_remove(id, outline));
                    s.worker = Some(display_worker());
                }
                "holes" | "tangent" => {
                    let centres: &[f64] = if kind == "holes" { &[-1., 1.] } else { &[3.] };
                    for &x in centres {
                        doc.sketch_add(id, Outline::Circle { center: [x, 0.], radius: 1. }).unwrap();
                    }
                }
                "overlap" | "touch" => {
                    let x = if kind == "touch" { 8. } else { 4. };
                    doc.sketch_add(id, Outline::Rect { center: [x, 1.], size: [8., 4.] }).unwrap();
                }
                "long" => doc.rename_row(id, &"W".repeat(200)).unwrap(),
                "words" => doc.rename_row(id, &"Mounting ".repeat(30)).unwrap(),
                "mid" => doc.rename_row(id, "Front plate").unwrap(),
                "wide" => doc.rename_row(id, "Lower spindle housing with upper mounting flange and six tapped holes").unwrap(),
                "rect" | "marked" | "" | "miss" => {}
                _ => {
                    let i = ["number640", "number900", "number1320"].iter().position(|&n| n == kind).unwrap();
                    for x in 10..15 { doc.sketch_add_point(id, [x as f64, 10.], &[]).unwrap(); }
                    doc.rename_row(id, NAMES[i]).unwrap();
                    assert_eq!(doc.sketch_state(id).unwrap().freedom, 14);
                }
            }
        }
    }
    if matches!(case, "marked" | "nested") {
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
    }
    (cx, app, id)
}

pub(in crate::refresh::tests) fn finish(app: &mut App, cx: &mut Cx, id: ItemId) -> String {
    app.s.set_input_rows(vec![id]);
    app.s.edit_sketch();
    assert!(app.s.editor.is_some());
    let mut note = dimensions::state_note(&app.s.doc, id);
    if app.s.doc.sketch_state(id).unwrap().freedom > 0 &&
        app.s.doc.profile_of(id).is_some_and(|p| !p.outlines.is_empty() && p.overlap_reason().is_none()) {
        note.insert_str(0, "An under-constrained sketch can still be extruded. ");
    }
    app.sketch_command(cx, SketchCommand::Finish);
    note
}

pub(in crate::refresh::tests) fn answer(app: &mut App, cx: &mut Cx, on_face: bool) {
    assert!(app.pending_sketch_hint.is_some());
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.pending_sketch_hint.is_some() {
        assert!(std::time::Instant::now() < until, "waiting for sketch face answer");
        app.take_built(cx);
        std::thread::yield_now();
    }
    assert!(app.status_text().ends_with(if on_face { features::FACE_HINT } else { features::BODY_HINT }));
}

// A fresh bar, with the ordinary hint giving back its entire walk.
pub(in crate::refresh::tests) fn widths() -> [(u32, f64); 3] {
    measured(ALONE.map(|(w, _)| w))
}

pub(in crate::refresh::tests) fn measured(windows: [u32; 3]) -> [(u32, f64); 3] {
    let (mut cx, app) = crate::tests::widget_tree_without_a_window();
    let mut target = UiCheckTarget::new(&mut cx);
    let hint = app.ui.label(&cx, ids!(hint));
    hint.borrow_mut().unwrap().walk.width = Size::Fixed(0.);
    hint.borrow_mut().unwrap().walk.margin.left = -4.;
    let bar = app.ui.widget(&cx, ids!(status_bar));
    windows.map(|w| {
        target.draw(&mut cx, &bar, dvec2(w as f64, 40.));
        (w, app.ui.label(&cx, ids!(status)).area().rect(&cx).size.x)
    })
}

pub(in crate::refresh::tests) fn advance(cx: &mut Cx, label: &LabelRef, text: &str) -> f64 {
    label.borrow().unwrap().draw_text.layout(cx, 0., 0., None, false, Align::default(), text).size_in_lpxs.width as f64
}

// Enumerate the alternatives in order of preference, independently of the
// production searches. Only a status with an oversized first word can split it.
pub(in crate::refresh::tests) fn reference(app: &App, cx: &mut Cx, said: &str, pieces: Option<&StatusPieces>, width: f64) -> String {
    let mut fits = |s: &str| app.bar_lines(cx, s, width) <= 3;
    if fits(said) { return said.into(); }
    let mut text = said.to_owned();
    if let Some(p) = pieces {
        for n in (0..p.rows.len()).rev() {
            text = p.joined(n);
            if fits(&text) { return text; }
        }
    }
    for (end, _) in text.rmatch_indices(char::is_whitespace) {
        let cut = format!("{}…", text[..end].trim_end_matches([',', '.', ':', ';', ' ']));
        if fits(&cut) { return cut; }
    }
    let first = text.split_whitespace().next().unwrap();
    for (end, _) in first.char_indices().rev() {
        let cut = format!("{}…", &first[..end]);
        if fits(&cut) { return cut; }
    }
    "…".into()
}

// Compare the text *and* the final rectangles. A zero-width label still
// returns all its text. The last row alone needs to clear the readout.
pub(in crate::refresh::tests) fn check_drawn(
    app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, name: &str, (w, width): (u32, f64), note: &str,
) -> bool {
    let bar = app.ui.widget(cx, ids!(status_bar));
    for _ in 0..3 {
        target.draw(cx, &bar, dvec2(w as f64, 40.));
        app.refit_bar(cx);
    }
    check_first(app, cx, target, name, (w, width), note)
}

pub(in crate::refresh::tests) fn check_first(
    app: &App, cx: &mut Cx, target: &mut UiCheckTarget, name: &str, (w, width): (u32, f64), note: &str,
) -> bool {
    let bar = app.ui.widget(cx, ids!(status_bar));
    let runs = target.draw(cx, &bar, dvec2(w as f64, 40.));
    let status = app.ui.label(cx, ids!(status));
    let readout = app.ui.label(cx, ids!(sketch_status));
    let (said, pieces) = &app.status_said;
    let expected = reference(app, cx, said, pieces.as_ref(), width);
    let layout = |s: &str, cx: &mut Cx| status.borrow().unwrap().draw_text.layout(cx, 0., 0., Some(width as f32), true, Align::default(), s);
    let lines = layout(&expected, cx);
    let count = lines.rows.len();
    let last = lines.rows.last().unwrap().width_without_hanging_in_lpxs() as f64;
    let step = layout("A\nB", cx).size_in_lpxs.height as f64 - layout("A", cx).size_in_lpxs.height as f64;
    let mut measure = |text: &str| advance(cx, &readout, text);
    let beside = width - last - 4.;
    let below = count < 3 && measure(note) > beside;
    let space = if below { width } else { beside };
    let want = if measure(note) <= space { note.to_owned() } else {
        note.rmatch_indices(char::is_whitespace).map(|(end, _)| format!("{}…", note[..end].trim_end()))
            .find(|s| measure(s) <= space).unwrap_or_default()
    };
    let show = readout.visible();
    let text = if show { readout.text() } else { String::new() };
    let s = status.area().rect(cx);
    let r = readout.area().rect(cx);
    let actual = if s.size.x <= 0. { 0 } else { (s.size.y / step).round() as usize };
    let dy = r.pos.y - s.pos.y;
    let expected_dy = step * (count - 1 + usize::from(below)) as f64;
    let placed = !show || ((dy - expected_dy).abs() < 1. && r.size.y < 1.5 * step && r.pos.y + r.size.y <= 40. &&
        r.pos.x >= s.pos.x - 0.1 && r.pos.x + r.size.x <= w as f64 + 0.1 &&
        (below || r.pos.x >= s.pos.x + last + 3.9));
    let ok = status.text() == expected && s.pos.y + s.size.y <= 40. && actual == count && (s.size.x - width).abs() < 0.1 &&
        !app.ui.label(cx, ids!(hint)).visible() && text == want && show == !want.is_empty() &&
        placed && count + usize::from(below) <= 3 && runs.len() == 1 + usize::from(show)
        && runs.iter().all(|run| !run.truncated && !run.declared_empty);
    if !ok {
        eprintln!("FAIL\t{name}\t{w}\t{actual}\t{}\t{text}\t{s:?}\t{r:?}\t{count}\t{expected}\t{want}\tbelow={below} dy={dy}/{expected_dy} runs={}", status.text(), runs.len());
    }
    ok
}

#[test]
fn finish_and_face_answer_share_at_most_three_rows() {
    let widths = widths();
    let (mut cells, mut failed) = (0, 0);
    for &case in PARTS {
        let (mut cx, mut app, id) = part(case);
        let mut target = UiCheckTarget::new(&mut cx);
        let note = finish(&mut app, &mut cx, id);
        if case == "marked" { assert!(app.status_text().contains("Extrude 1 failed")); }
        for event in ["finish", "reply"] {
            if event == "reply" {
                if !case.starts_with("face") { continue; }
                answer(&mut app, &mut cx, true);
            }
            for size in widths {
                let name = format!("fit/{case}/{event}");
                cells += 1;
                if !check_drawn(&mut app, &mut cx, &mut target, &name, size, &note) { failed += 1; }
            }
        }
    }
    eprintln!("readout fit {cells} cells, {failed} failed");
    assert_eq!((cells, failed), (132, 0));
}

// The original windows cut 14 after the first digit without any mark.
// Move the edge to allow "1…", then to just below and just above "14…".
#[test]
fn the_ellipsis_cannot_turn_fourteen_into_one() {
    let (mut cells, mut failed) = (0, 0);
    for (w, width) in widths() {
        let case = format!("number{w}");
        let (mut cx, mut app, id) = part(&case);
        let mut target = UiCheckTarget::new(&mut cx);
        let note = finish(&mut app, &mut cx, id);
        let before = note.split_once("14 degrees").unwrap().0;
        let label = app.ui.label(&cx, ids!(sketch_status));
        let mut edge = |n| (advance(&mut cx, &label, &format!("{before}{n}…")) + w as f64 - width).ceil() as u32;
        let whole = edge(14);
        for size in measured([edge(1), whole - 1, whole]) {
            let name = format!("digits/{case}");
            cells += 1;
            if !check_drawn(&mut app, &mut cx, &mut target, &name, size, &note) { failed += 1; }
        }
    }
    eprintln!("readout digits {cells} cells, {failed} failed");
    assert_eq!((cells, failed), (9, 0));
}

#[test]
fn dragging_the_constrained_corner_keeps_the_canvas_in_place() {
    use solid_viewport::Snap;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let cx = &mut cx;
    let id = app.s.doc.add_sketch(Plane::Xy);
    app.s.doc.sketch_add(id, Outline::Rect { center: [20., 20.], size: [40., 40.] }).unwrap();
    app.s.doc.sketch_constrain_many(id, &[Constraint::Fix(1), Constraint::Length(1, 40.)]).unwrap();
    app.s.set_input_rows(vec![id]);
    app.s.edit_sketch();
    app.document_changed(cx);
    let body = app.ui.widget(cx, ids!(body));
    let view = app.ui.widget(cx, ids!(viewport));
    let mut target = UiCheckTarget::new(cx);
    let mut draw = |cx: &mut Cx, app: &mut App| {
        for _ in 0..3 {
            target.draw(cx, &body, dvec2(640., 900.));
            app.refit_bar(cx);
        }
        view.area().rect(cx)
    };
    let canvas = draw(cx, &mut app);
    assert!(canvas.size.x > 0. && canvas.size.y > 0.);
    let mut send = |app: &mut App, action| {
        let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
        app.handle_actions(cx, &actions);
        assert_eq!(draw(cx, app), canvas, "{}", app.status_text());
        app.ui.label(cx, ids!(status)).area().rect(cx).size.y
    };
    send(&mut app, ViewportAction::SketchDragBegin { index: 2 });
    let mut heights = Vec::new();
    for point in [[40.,46.], [40.,52.], [50.,59.], [56.,52.], [40.,48.], [40.,46.], [37.,45.]] {
        heights.push(send(&mut app, ViewportAction::SketchDrag { point, snap: Snap::Free, reach: 1. }));
        assert!(app.status_text().starts_with("Point 3 at"), "{}", app.status_text());
    }
    send(&mut app, ViewportAction::SketchDragEnd);
    assert!(heights[2] > heights[1] && heights[4] < heights[3], "{heights:?}");
}

// Review BF: these answers are written out, independent of both the token
// search and the measured reference above. Draw once at the known width
// after Finish, before a later draw's refit can hide a missing readout.
#[test]
fn first_draw_keeps_numbers_whole() {
    let cases = [
        ("number640", 640, "An under-constrained sketch can still be extruded. Top Rear adjustment retainer with centre holes…"),
        ("number900", 900, "An under-constrained sketch can still be extruded. Forward Deck mounting plate, removable insert, Left adjustment retainer with upper holes…"),
        ("number1320", 1320, "An under-constrained sketch can still be extruded. Removable front Deck mounting plate and removable insert with holes for two pins and a pair of stops in the long slot, Left adjustment support with centre holes…"),
        ("Load 1\u{a0}400 N", 390, "An under-constrained sketch can still be extruded. Load…"),
        ("Load 1\u{2007}400 N", 390, "An under-constrained sketch can still be extruded. Load…"),
        ("Load 1\u{202f}400 N", 390, "An under-constrained sketch can still be extruded. Load…"),
        ("22.5", 354, "An under-constrained sketch can still be extruded.…"),
        ("-14", 354, "An under-constrained sketch can still be extruded.…"),
        ("Bracket 14", 396, "An under-constrained sketch can still be extruded. Bracket…"),
    ];
    let mut failures = 0;
    for (name, width, expected) in cases {
        let numbered = name.starts_with("number");
        let (mut cx, mut app, id) = part(if numbered { name } else { "rect" });
        if !numbered { app.s.doc.rename_row(id, name).unwrap(); }
        if name == "Bracket 14" {
            let other = app.s.doc.add_sketch(Plane::Xy);
            app.s.doc.rename_row(other, "Bracket").unwrap();
        }
        let bar = app.ui.widget(&cx, ids!(status_bar));
        let size = dvec2(width as f64, 40.);
        let mut target = UiCheckTarget::new(&mut cx);
        target.draw(&mut cx, &bar, size);
        finish(&mut app, &mut cx, id);
        let runs = target.draw(&mut cx, &bar, size);
        let label = app.ui.label(&cx, ids!(sketch_status));
        let shown = label.text();
        if !label.visible() || shown != expected || runs.len() != 2 ||
            runs.iter().any(|r| r.truncated || r.declared_empty) {
            failures += 1;
            eprintln!("FAIL {name:?} {width}: visible={} {shown:?}, expected {expected:?}", label.visible());
        }
    }
    eprintln!("first draw: {} cells, {failures} failed", cases.len());
    assert_eq!(failures, 0);
}
