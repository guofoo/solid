//! Review J, second pass: what you typed (v0.33.14), run. A held answer (the failed history of
//! the bracket's Chamfer at 15 mm) is released while a field holds a draft; then Return (or a
//! blur), Save, reopen: which value is in the file? Copied into app/src/refresh/tests/ with a
//! `mod` line in refresh/tests.rs, both removed afterwards.
use super::*;
use crate::tests::{temp_place::TempPlace, wait_for_file};
use solid_engine::Engine;
use std::sync::mpsc;

fn field_action(app: &mut App, cx: &mut Cx, key: LiveId, action: TextInputAction) {
    let uid = app.ui.text_input(cx, &[key]).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, action));
    app.handle_actions(cx, &actions);
}
fn enter(app: &mut App, cx: &mut Cx, key: LiveId) {
    let text = app.ui.text_input(cx, &[key]).text();
    field_action(app, cx, key, TextInputAction::Returned(text, Default::default()));
}
fn type_in(app: &App, cx: &mut Cx, key: LiveId, text: &str) -> TextInputRef {
    let input = app.ui.text_input(cx, &[key]);
    input.set_key_focus(cx);
    input.set_text(cx, text);
    input
}
fn take_failed_history(app: &mut App, cx: &mut Cx) -> history::EvaluatedPart {
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        if let Some(rx) = app.s.history.receive.take() {
            return rx.recv_timeout(crate::worker_failures::GATE_WAIT).expect("waiting for failed history");
        }
        assert!(std::time::Instant::now() < limit, "waiting for the failed root to request history");
        app.take_built(cx);
        std::thread::yield_now();
    }
}
fn deliver(app: &mut App, answer: history::EvaluatedPart) {
    let (tx, rx) = mpsc::channel();
    tx.send(answer).ok().unwrap();
    app.s.history.receive = Some(rx);
}

const PARAMS: [(LiveId, LiveId); 8] = [
    (live_id!(param0), live_id!(param0_label)), (live_id!(param1), live_id!(param1_label)),
    (live_id!(param2), live_id!(param2_label)), (live_id!(param3), live_id!(param3_label)),
    (live_id!(param4), live_id!(param4_label)), (live_id!(param5), live_id!(param5_label)),
    (live_id!(param6), live_id!(param6_label)), (live_id!(param7), live_id!(param7_label)),
];
fn key_for(app: &App, cx: &Cx, label: &str) -> Option<LiveId> {
    PARAMS.iter().find(|(_, l)| app.ui.label(cx, &[*l]).text() == label).map(|(k, _)| *k)
}
fn labels(app: &App, cx: &Cx) -> Vec<String> {
    PARAMS.iter().map(|(_, l)| app.ui.label(cx, &[*l]).text()).collect()
}

/// Parts added to the bracket for the scenarios, each a root of its own.
struct Added { hole: ItemId, pattern: ItemId, boxed: ItemId, revolve: ItemId }
fn add_parts(app: &mut App, cx: &mut Cx) -> Added {
    let doc = &mut app.s.doc;
    let stock = doc.add(ShapeKind::Cylinder);
    doc.set_shape(stock, Shape::Cylinder { radius: 22.5, height: 40. });
    doc.set_position(stock, [0., 0., 200.]);
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let (point, normal) = ([22.5, 0., 0.], [1., 0., 0.]);
    let face = mesh.face_at(point, normal).unwrap();
    let place = mesh.cylinder_hole_pick(solid_engine::MeshHit { part: solid_engine::MeshPart::Face(face), point, normal }).unwrap().unwrap();
    let hole = doc.hole_on_cylinder(stock, place, 4.2).unwrap();
    let seed = doc.add(ShapeKind::Box);
    doc.set_position(seed, [0., 0., -200.]);
    let pattern = doc.pattern(seed, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 45., count: 2 }).unwrap();
    let boxed = doc.add(ShapeKind::Box);
    doc.set_position(boxed, [0., 200., 0.]);
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, solid_engine::Outline::Rect { center: [5., 10.], size: [10., 20.] }).unwrap();
    let revolve = doc.revolve(s, 360.).unwrap();
    doc.set_position(revolve, [0., -300., 0.]);
    app.s.accept_measure(stock, Ok(mesh));
    app.document_changed(cx);
    round(app, cx);
    Added { hole, pattern, boxed, revolve }
}

#[derive(Clone, Copy, PartialEq)]
enum Exit { Return, Blur }

/// One run. `target` is selected, `field` found by its label (or a fixed key), `text` typed;
/// the held answer is released (`older`: after another committed edit), then the exit; Save;
/// reopen; `read` the value from the file.
fn run(label: &str, older: bool, exit: Exit, interpose: &dyn Fn(&mut App, &mut Cx),
       target: &dyn Fn(&Added) -> ItemId, field: &dyn Fn(&App, &Cx) -> Option<LiveId>, text: &str,
       read: &dyn Fn(&Document, &Added) -> String) -> String {
    let (mut cx, mut app) = opened(BRACKET);
    let added = add_parts(&mut app, &mut cx);
    let folder = TempPlace::new("review-j2-typed");
    let path = folder.join("bracket.solid");
    app.s.path = Some(path.clone());
    let id = target(&added);
    // The held answer: the failed history of Chamfer 1 at 15 mm.
    type_size(&mut app, &mut cx, CHAMFER, "15");
    let answer = take_failed_history(&mut app, &mut cx);
    if older {
        let message = crate::fields::apply_field(&mut app.s.doc, 1, Field::Name, "Base sketch");
        app.status(&mut cx, &message);
        app.document_changed(&mut cx);
        app.take_built(&mut cx);
    }
    let answer_older = answer.document != app.s.doc.revision();
    app.pick(&mut cx, Some(id), false);
    let Some(key) = field(&app, &cx) else {
        return format!("TYPED {label}: field not found; labels {:?}", labels(&app, &cx));
    };
    let before = read(&app.s.doc, &added);
    let input = type_in(&app, &mut cx, key, text);
    interpose(&mut app, &mut cx);
    deliver(&mut app, answer);
    round(&mut app, &mut cx);
    let shown_after_answer = input.text();
    match exit {
        Exit::Return => enter(&mut app, &mut cx, key),
        Exit::Blur => {
            app.ui.widget(&cx, ids!(viewport)).set_key_focus(&mut cx);
            field_action(&mut app, &mut cx, key, TextInputAction::KeyFocusLost);
        }
    }
    round(&mut app, &mut cx);
    let shown_after_exit = app.ui.text_input(&cx, &[key]).text();
    app.command(&mut cx, Command::Save);
    app.replay_deferred_input(&mut cx);
    wait_for_file(&mut cx, &mut app);
    let saved = Document::open(&path).map(|d| read(&d, &added)).unwrap_or_else(|e| format!("open: {e}"));
    let ok = shown_after_answer == text && saved.contains(text);
    format!("TYPED {label} [{} answer, {}]: before {before}; typed {text}; field after the answer {shown_after_answer:?}; after exit {shown_after_exit:?}; file holds {saved} {}",
        if answer_older { "older" } else { "same-revision" }, if exit == Exit::Return { "Return" } else { "blur" }, if ok { "KEPT" } else { "LOST OR CHANGED" })
}

fn none(_: &mut App, _: &mut Cx) {}

#[test]
fn review_j2_typed_scenarios() {
    let mut lines = vec![];
    let by = |name: &'static str| move |app: &App, cx: &Cx| key_for(app, cx, name);
    let fixed = |key: LiveId| move |_: &App, _: &Cx| Some(key);
    let radial = |d: &Document, a: &Added| format!("{:?}", d.cylinder_hole(a.hole).map(|c| (c.from_end, c.angle)));
    let pattern = |d: &Document, a: &Added| format!("{:?}", d.item(a.pattern).map(|i| match &i.kind { solid_model::Kind::Pattern { pattern, .. } => format!("{pattern:?}"), _ => String::new() }));
    let place = |d: &Document, a: &Added| format!("{:?} {:?}", d.item(a.boxed).map(|i| i.position), d.item(a.boxed).map(|i| i.rotation));
    let name2 = |d: &Document, _: &Added| d.item(2).map(|i| i.name.clone()).unwrap_or_default();
    let revolve = |d: &Document, a: &Added| format!("{:?}", d.item(a.revolve).map(|i| match &i.kind { solid_model::Kind::Revolve { angle, .. } => *angle, _ => f64::NAN }));
    let extrude = |d: &Document, _: &Added| format!("{:?}", d.item(11).map(|i| match &i.kind { solid_model::Kind::Extrude { height, .. } => *height, _ => f64::NAN }));
    let undo = |app: &mut App, cx: &mut Cx| { app.command(cx, Command::Undo); };
    let delete_bar = |app: &mut App, cx: &mut Cx| { app.command(cx, Command::Delete); };
    for older in [true, false] {
        for exit in [Exit::Return, Exit::Blur] {
            lines.push(run("1 radial From end", older, exit, &none, &|a| a.hole, &by("From end"), "12", &radial));
            lines.push(run("1 radial Angle", older, exit, &none, &|a| a.hole, &by("Angle"), "39", &radial));
            lines.push(run("2 pattern Count", older, exit, &none, &|a| a.pattern, &by("Count"), "4", &pattern));
            lines.push(run("2 pattern Spacing", older, exit, &none, &|a| a.pattern, &by("Spacing"), "51", &pattern));
            lines.push(run("4 rename", older, exit, &none, &|_| 2, &fixed(live_id!(name)), "Gusset", &name2));
            lines.push(run("5 placement X", older, exit, &none, &|a| a.boxed, &fixed(live_id!(pos_x)), "3.5", &place));
            lines.push(run("5 rotation Y", older, exit, &none, &|a| a.boxed, &fixed(live_id!(rot_y)), "35", &place));
            lines.push(run("7 Revolve Angle", older, exit, &none, &|a| a.revolve, &by("Angle"), "270", &revolve));
            lines.push(run("7 Extrude 3 depth", older, exit, &none, &|_| 11, &|app: &App, cx: &Cx| key_for(app, cx, "Depth").or_else(|| Some(live_id!(param1))), "7", &extrude));
        }
        // 6: Undo and the Delete bar while a draft is held (Return after).
        lines.push(run("6 Undo while typing the rename", older, Exit::Return, &undo, &|_| 2, &fixed(live_id!(name)), "Gusset", &name2));
        lines.push(run("6 Delete bar opened while typing the rename", older, Exit::Return, &delete_bar, &|_| 2, &fixed(live_id!(name)), "Gusset", &name2));
    }
    for l in &lines { println!("{l}"); }
}

fn click(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let button = app.ui.button(cx, path);
    let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

#[test]
fn review_j2_typed_more() {
    let mut lines = vec![];
    for older in [true, false] {
        // 6b: Edges opened on Fillet 1 while its radius is being typed.
        let edges = |app: &mut App, cx: &mut Cx| { app.command(cx, Command::EditEdges); };
        let fillet = |d: &Document, _: &Added| format!("{:?}", d.item(13).map(|i| match &i.kind { solid_model::Kind::Fillet { radius, .. } => *radius, _ => f64::NAN }));
        lines.push(run("6 Edges opened while typing Fillet 1's radius", older, Exit::Return, &edges, &|_| 13,
            &|app: &App, cx: &Cx| key_for(app, cx, "Radius").or(Some(live_id!(param0))), "3", &fillet));
        // 7b: Cut 1's depth typed, then its End changed (as the list does) before the answer.
        let end_through = |app: &mut App, cx: &mut Cx| {
            let r = app.s.doc.set_extrusion_end(12, solid_model::ExtrusionEnd::ThroughAll, None);
            println!("TYPED     (End set to Through All: {r:?})");
            app.document_changed(cx);
        };
        let cut = |d: &Document, _: &Added| format!("{:?}", d.extrusion_settings(12).map(|s| (s.end, s.height)));
        lines.push(run("7 Cut 1 depth, End changed to Through All before the answer", older, Exit::Return, &end_through, &|_| 12,
            &|app: &App, cx: &Cx| { println!("TYPED     Cut 1 labels {:?}", labels(app, cx)); key_for(app, cx, "Depth").or_else(|| key_for(app, cx, "Blind depth")).or(Some(live_id!(param1))) }, "7", &cut));
    }
    for l in &lines { println!("{l}"); }
}

#[test]
fn review_j2_typed_row_revolve_cut_reload() {
    for older in [true, false] {
        // 2b: a Sketch Row's count, edited on an existing row, while the held answer lands.
        let (mut cx, mut app) = opened(BRACKET);
        let folder = TempPlace::new("review-j2-row");
        let path = folder.join("bracket.solid");
        app.s.path = Some(path.clone());
        type_size(&mut app, &mut cx, CHAMFER, "15");
        let answer = take_failed_history(&mut app, &mut cx);
        if older { app.s.doc.rename(1, "Base sketch"); app.document_changed(&mut cx); }
        app.s.new_sketch(Plane::Xy);
        let id = app.s.editor.as_ref().unwrap().id;
        app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [15., 300.], radius: 2. }).unwrap();
        app.s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(1)];
        app.document_changed(&mut cx);
        click(&mut app, &mut cx, ids!(sketch_row));
        for (path, text) in [(ids!(copy_count), "5"), (ids!(copy_spacing), "12"), (ids!(copy_direction), "X")] {
            let field = app.ui.text_input(&cx, path);
            field.set_text(&mut cx, text);
            let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(), TextInputAction::Returned(text.into(), Default::default())));
            app.handle_actions(&mut cx, &actions);
        }
        let made = app.s.doc.profile_of(id).map(|p| p.outlines.len());
        app.s.select_sketch(Some(dimensions::Pick::Curve(1)), false);
        app.document_changed(&mut cx);
        let count = type_in(&app, &mut cx, live_id!(copy_count), "7");
        deliver(&mut app, answer);
        round(&mut app, &mut cx);
        let shown = count.text();
        enter(&mut app, &mut cx, live_id!(copy_count));
        enter(&mut app, &mut cx, live_id!(copy_spacing));
        let outlines = app.s.doc.profile_of(id).map(|p| p.outlines.len());
        app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
        app.command(&mut cx, Command::Save);
        app.replay_deferred_input(&mut cx);
        wait_for_file(&mut cx, &mut app);
        let saved = Document::open(&path).ok().and_then(|d| d.profile_of(id).map(|p| p.outlines.len()));
        println!("TYPED 2 Sketch Row count [{}]: row made with {made:?} outlines; typed 7; field after the answer {shown:?}; outlines after Return {outlines:?}; file holds {saved:?} outlines {}",
            if older { "older answer" } else { "same-revision answer" }, if saved == Some(7) { "KEPT" } else { "LOST OR CHANGED" });

        // 7c: a Revolve Cut's Angle.
        let (mut cx, mut app) = opened(BRACKET);
        let folder = TempPlace::new("review-j2-rcut");
        let path = folder.join("bracket.solid");
        app.s.path = Some(path.clone());
        let b = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(b, [0., 200., 0.]);
        let s = app.s.doc.add_sketch(Plane::Xy);
        app.s.doc.try_sketch_add(s, solid_engine::Outline::Rect { center: [1.5, 200.], size: [3., 6.] }).unwrap();
        let made = app.s.doc.revolve_on_body(solid_model::CombineMode::Cut, b, s, solid_model::RevolveAxis::Vertical, 360.);
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
        let Ok((cut, tool)) = made else { println!("TYPED 7 Revolve Cut: not made {made:?}"); continue };
        type_size(&mut app, &mut cx, CHAMFER, "15");
        let answer = take_failed_history(&mut app, &mut cx);
        if older { app.s.doc.rename(1, "Base sketch"); app.document_changed(&mut cx); }
        app.pick(&mut cx, Some(cut), false);
        let key = key_for(&app, &cx, "Angle");
        let Some(key) = key else { println!("TYPED 7 Revolve Cut: no Angle field; labels {:?}", labels(&app, &cx)); continue };
        let field = type_in(&app, &mut cx, key, "180");
        deliver(&mut app, answer);
        round(&mut app, &mut cx);
        let shown = field.text();
        enter(&mut app, &mut cx, key);
        app.command(&mut cx, Command::Save);
        app.replay_deferred_input(&mut cx);
        wait_for_file(&mut cx, &mut app);
        let angle = |d: &Document| d.item(tool).map(|i| match &i.kind { solid_model::Kind::Revolve { angle, .. } => *angle, _ => f64::NAN });
        let saved = Document::open(&path).ok().and_then(|d| angle(&d));
        println!("TYPED 7 Revolve Cut Angle [{}]: typed 180; field after the answer {shown:?}; file holds {saved:?} {}",
            if older { "older answer" } else { "same-revision answer" }, if saved == Some(180.) { "KEPT" } else { "LOST OR CHANGED" });

        // 8: the file reloaded from disk (Reload) while a rename is typed; then the held answer.
        let (mut cx, mut app) = opened(BRACKET);
        let folder = TempPlace::new("review-j2-reload");
        let path = folder.join("bracket.solid");
        app.s.path = Some(path.clone());
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        type_size(&mut app, &mut cx, CHAMFER, "15");
        let answer = take_failed_history(&mut app, &mut cx);
        let mut disk = Document::open(&path).unwrap();
        disk.rename(2, "Disk name");
        disk.save(&path).unwrap();
        app.pick(&mut cx, Some(2), false);
        let field = type_in(&app, &mut cx, live_id!(name), "Gusset");
        app.command(&mut cx, Command::Discard(Discard::Reload));
        wait_for_file(&mut cx, &mut app);
        let after_reload = field.text();
        let doc_name = app.s.doc.item(2).map(|i| i.name.clone());
        deliver(&mut app, answer);
        round(&mut app, &mut cx);
        let shown = field.text();
        enter(&mut app, &mut cx, live_id!(name));
        app.command(&mut cx, Command::Save);
        app.replay_deferred_input(&mut cx);
        wait_for_file(&mut cx, &mut app);
        let saved = Document::open(&path).ok().and_then(|d| d.item(2).map(|i| i.name.clone()));
        println!("TYPED 8 Reload while typing a rename: field after Reload {after_reload:?} (document reads {doc_name:?}); after the old answer {shown:?}; status {:?}; file holds {saved:?}",
            app.ui.label(&cx, ids!(status)).text());
        if !older { break; }
    }
}

#[test]
fn review_j2_typed_end_and_delete() {
    // 7d: Cut 1 made Blind first; depth 7 typed; End then chosen Through All; the held answer; Return.
    for older in [true, false] {
        let (mut cx, mut app) = opened(BRACKET);
        app.s.doc.set_extrusion_end(12, solid_model::ExtrusionEnd::Blind, None).unwrap();
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
        let folder = TempPlace::new("review-j2-end");
        let path = folder.join("bracket.solid");
        app.s.path = Some(path.clone());
        type_size(&mut app, &mut cx, CHAMFER, "15");
        let answer = take_failed_history(&mut app, &mut cx);
        if older { app.s.doc.rename(1, "Base sketch"); app.document_changed(&mut cx); }
        app.pick(&mut cx, Some(12), false);
        let key = key_for(&app, &cx, "Depth").unwrap();
        let field = type_in(&app, &mut cx, key, "7");
        app.s.doc.set_extrusion_end(12, solid_model::ExtrusionEnd::ThroughAll, None).unwrap();
        app.document_changed(&mut cx);
        let shown_after_end = field.text();
        deliver(&mut app, answer);
        round(&mut app, &mut cx);
        let shown = field.text();
        enter(&mut app, &mut cx, key);
        let status = app.ui.label(&cx, ids!(status)).text();
        app.command(&mut cx, Command::Save);
        app.replay_deferred_input(&mut cx);
        wait_for_file(&mut cx, &mut app);
        let saved = Document::open(&path).ok().and_then(|d| d.extrusion_settings(12).map(|s| (s.end, s.height)));
        println!("TYPED 7 End chosen after typing depth [{}]: field after End {shown_after_end:?}, after the answer {shown:?}; status after Return {status:?}; file holds {saved:?}",
            if older { "older" } else { "same-revision" });
    }
    // 6c: is the Delete bar really open when the draft is held?
    let (mut cx, mut app) = opened(BRACKET);
    app.pick(&mut cx, Some(2), false);
    let field = type_in(&app, &mut cx, live_id!(name), "Gusset");
    app.command(&mut cx, Command::Delete);
    println!("TYPED 6 Delete pressed with a draft: question open {} status {:?} field {:?} name in doc {:?}", app.s.delete_question.is_some(), app.ui.label(&cx, ids!(status)).text(), field.text(), app.s.doc.item(2).map(|i| i.name.clone()));
}
