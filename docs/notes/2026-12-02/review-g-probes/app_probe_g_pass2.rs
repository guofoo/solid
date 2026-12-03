//! Review G probes: a second thing asked for before a dimension's solve has answered.
//! Throw-away; removed before the review ends.
use super::*;
use std::fmt::Write as _;

const N: usize = 80;

fn large_sketch_json() -> String {
    let (mut points, mut curves, mut dims, mut outlines) = (String::new(), String::new(), String::new(), String::new());
    for i in 1..=N {
        let d = if i == 1 { "" } else { "," };
        write!(points, r#"{d}{{"id":{i},"at":[{},0]}}"#, 5 * i).unwrap();
        write!(curves, r#"{d}{{"id":{i},"number":{i},"type":"circle","center":{i},"radius":1}}"#).unwrap();
        write!(dims, r#"{d}{{"id":{i},"number":{i},"type":"diameter","curve":{i},"value":2}}"#).unwrap();
        write!(outlines, r#"{d}{{"id":{i},"curves":[{i}]}}"#).unwrap();
    }
    let next = N + 1;
    format!(r#"{{
        "format":"solid-document","version":31,"units":"mm","next_id":2,
        "items":[{{"id":1,"name":"Sketch 1","position":[0,0,0],"rotation":[0,0,0],
        "color":[138,160,186],"visible":true,"sketch":{{"plane":"xy",
        "points":[{points}],"curves":[{curves}],"constraints":[{dims}],
        "outlines":[{outlines}],"next_ids":[{next},{next},{next}]}}}}]
    }}"#)
}

fn setup() -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(&large_sketch_json()).unwrap();
    app.s.selection = vec![1];
    app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    (cx, app)
}

fn field_of(app: &App, k: u32) -> Option<LiveId> {
    app.s.shown_fields.iter().find(|(_, f, _)| matches!(f, Field::Dimension(j) if *j == k)).map(|f| f.0)
}

fn commit(cx: &mut Cx, app: &mut App, k: u32, text: &str) -> bool {
    app.pick_label(cx, k as u64, false, None);
    let field = field_of(app, k).expect("the dimension's field");
    app.ui.text_input(cx, &[field]).set_text(cx, text);
    app.commit_fields(cx, None)
}

fn settle(cx: &mut Cx, app: &mut App) {
    // Second pass: the queue replays on a frame; without a window, drive it as the
    // engineer's own tests do (handle_signal, then replay).
    let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
    while app.input_is_held() || app.s.file.is_some() {
        assert!(std::time::Instant::now() < deadline, "waiting for the dimension worker and the queue");
        app.handle_signal(cx);
        app.replay_deferred_input(cx);
        std::thread::yield_now();
    }
}

fn value(app: &App, k: u32) -> String { app.s.doc.sketch_constraint_name(1, k).unwrap() }
fn status(cx: &Cx, app: &App) -> String { app.ui.label(cx, ids!(status)).text() }

#[test]
#[ignore]
fn g1_a_second_value_in_the_same_field_before_the_answer() {
    let (mut cx, mut app) = setup();
    assert!(commit(&mut cx, &mut app, 1, "2.5"));
    assert!(app.dimension_edit.is_some());
    let field = field_of(&app, 1).unwrap();
    app.ui.text_input(&cx, &[field]).set_text(&mut cx, "3.5");
    let second = app.commit_fields(&mut cx, None);
    let reply = app.commit_reply_field(&mut cx);
    settle(&mut cx, &mut app);
    let shown = field_of(&app, 1).map(|f| app.ui.text_input(&cx, &[f]).text());
    eprintln!("G1 second commit accepted: {second}; reply {reply:?}; document {}; field shows {shown:?}; status {:?}", value(&app, 1), status(&cx, &app));
}

#[test]
#[ignore]
fn g2_a_value_on_another_dimension_before_the_answer() {
    let (mut cx, mut app) = setup();
    assert!(commit(&mut cx, &mut app, 1, "2.5"));
    // The label click on dimension 2 reaches pick_label only through actions that are held;
    // drive it directly as if it had got through, then type and press Return.
    app.pick_label(&mut cx, 2, false, None);
    let f2 = field_of(&app, 2);
    if let Some(f2) = f2 {
        app.ui.text_input(&cx, &[f2]).set_text(&mut cx, "4");
    }
    let second = app.commit_fields(&mut cx, None);
    settle(&mut cx, &mut app);
    let shown2 = field_of(&app, 2).map(|f| app.ui.text_input(&cx, &[f]).text());
    eprintln!("G2 field 2 present: {}; second accepted {second}; documents d1 {} d2 {}; field 2 shows {shown2:?}; status {:?}",
        f2.is_some(), value(&app, 1), value(&app, 2), status(&cx, &app));
}

#[test]
#[ignore]
fn g3_undo_before_the_answer() {
    let (mut cx, mut app) = setup();
    assert!(commit(&mut cx, &mut app, 1, "2.5"));
    app.command(&mut cx, Command::Undo);
    let during = value(&app, 1);
    settle(&mut cx, &mut app);
    let after = value(&app, 1);
    let more_undo = app.s.doc.undo();
    let redo = app.s.doc.redo();
    let after_redo = value(&app, 1);
    eprintln!("G3 during {during}; after answer+queued Undo {after}; another undo possible {more_undo}; redo {redo} -> {after_redo}");
}

#[test]
#[ignore]
fn g4_delete_key_then_save_before_the_answer() {
    let root = crate::working_files::tests::Temp::new();
    let path = root.join("large.solid");
    std::fs::write(&path, large_sketch_json()).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    app.s.selection = vec![1];
    app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    // An earlier, separate edit that the person wants saved.
    app.s.doc.rename(1, "Renamed before");
    app.document_changed(&mut cx);
    assert!(commit(&mut cx, &mut app, 1, "2.5"));
    // Return put the key focus on the view; Delete reaches the sketch's key handler.
    app.pick_label(&mut cx, 5, false, None);
    let deleted = app.sketch_key(&mut cx, KeyCode::Delete, false);
    let after_delete = status(&cx, &app);
    app.command(&mut cx, Command::Save);
    let queued = app.dimension_edit.is_some();
    settle(&mut cx, &mut app);
    let saving = app.s.file.is_some();
    settle(&mut cx, &mut app);
    let on_disk = std::fs::read_to_string(&path).unwrap();
    eprintln!("G4 delete handled {deleted} ({after_delete:?}); queued after the solve {queued:?}; Save started {saving}; \
        disk has rename {}; window modified {}; d1 {}; status {:?}",
        on_disk.contains("Renamed before"), app.s.is_modified(), value(&app, 1), status(&cx, &app));
}

#[test]
#[ignore]
fn g5_finish_sketch_and_save_before_the_answer() {
    let root = crate::working_files::tests::Temp::new();
    let path = root.join("large.solid");
    std::fs::write(&path, large_sketch_json()).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    app.s.selection = vec![1];
    app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    assert!(commit(&mut cx, &mut app, 1, "2.5"));
    app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
    app.command(&mut cx, Command::Save);
    settle(&mut cx, &mut app);
    crate::tests::wait_for_file(&mut cx, &mut app);
    let on_disk = Document::open(&path).unwrap();
    eprintln!("G5 editor open {}; disk d1 {}; window d1 {}; modified {}; status {:?}",
        app.s.editor.is_some(), on_disk.sketch_constraint_name(1, 1).unwrap(), value(&app, 1), app.s.is_modified(), status(&cx, &app));
}

#[test]
#[ignore]
fn g6_values_that_cannot_be_solved() {
    for text in ["0", "-3", "abc", "1e9"] {
        let (mut cx, mut app) = setup();
        let before = app.s.doc.revision();
        let started = commit(&mut cx, &mut app, 1, text);
        let pending = app.dimension_edit.is_some();
        settle(&mut cx, &mut app);
        let shown = field_of(&app, 1).map(|f| app.ui.text_input(&cx, &[f]).text());
        eprintln!("G6 {text:?}: started {started} on worker {pending}; changed {}; d1 {}; field {shown:?}; status {:?}",
            app.s.doc.revision() != before, value(&app, 1), status(&cx, &app));
    }
}

#[test]
#[ignore]
fn g7_two_edits_in_a_row_are_two_undo_steps() {
    let (mut cx, mut app) = setup();
    assert!(commit(&mut cx, &mut app, 1, "2.5"));
    settle(&mut cx, &mut app);
    assert!(commit(&mut cx, &mut app, 2, "3"));
    settle(&mut cx, &mut app);
    let both = (value(&app, 1), value(&app, 2));
    app.command(&mut cx, Command::Undo);
    let one = (value(&app, 1), value(&app, 2));
    app.command(&mut cx, Command::Undo);
    let two = (value(&app, 1), value(&app, 2));
    eprintln!("G7 after both {both:?}; one Undo {one:?}; two Undos {two:?}");
}


#[test]
#[ignore]
fn g9_edit_and_save_again_while_a_save_is_being_written() {
    let root = crate::working_files::tests::Temp::new();
    let path = root.join("plate.solid");
    let mut doc = Document::new();
    doc.add(solid_model::ShapeKind::Box);
    std::fs::write(&path, doc.to_json()).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    let id = app.s.doc.items()[0].id;
    app.s.doc.rename(id, "First");
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Save);
    let first = app.s.file.is_some();
    app.s.doc.rename(id, "Second");
    app.document_changed(&mut cx);
    let refused = app.command(&mut cx, Command::Save);
    let words = status(&cx, &app);
    crate::tests::wait_for_file(&mut cx, &mut app);
    let disk1 = Document::open(&path).unwrap().items()[0].name.clone();
    let modified1 = app.s.is_modified();
    let after1 = status(&cx, &app);
    app.command(&mut cx, Command::Save);
    crate::tests::wait_for_file(&mut cx, &mut app);
    let disk2 = Document::open(&path).unwrap().items()[0].name.clone();
    eprintln!("G9 first started {first}; second Save while writing returned {refused} saying {words:?}; after first: disk {disk1:?} modified {modified1} status {after1:?}; third Save: disk {disk2:?} modified {}", app.s.is_modified());
}

// ---- Second pass: one step to the side, with the engineer's test gate holding the worker.

fn gated(app: &mut App) -> std::sync::mpsc::Sender<()> {
    let (release, gate) = std::sync::mpsc::channel();
    app.dimension_gate = Some(gate);
    release
}

fn type_into(cx: &mut Cx, app: &mut App, k: u32, text: &str) -> bool {
    let field = field_of(app, k).expect("field");
    app.ui.text_input(cx, &[field]).set_text(cx, text);
    app.commit_fields(cx, None)
}

fn on_disk(path: &std::path::Path) -> Document { Document::open(path).unwrap() }

fn saved_large() -> (crate::working_files::tests::Temp, std::path::PathBuf, Cx, App) {
    let root = crate::working_files::tests::Temp::new();
    let path = root.join("large.solid");
    std::fs::write(&path, large_sketch_json()).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    app.s.selection = vec![1];
    app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    (root, path, cx, app)
}

#[test]
#[ignore]
fn n1_three_values_in_a_row() {
    let (mut cx, mut app) = setup();
    app.pick_label(&mut cx, 1, false, None);
    let release = gated(&mut app);
    type_into(&mut cx, &mut app, 1, "2.5");
    type_into(&mut cx, &mut app, 1, "3.5");
    type_into(&mut cx, &mut app, 1, "4.5");
    let during = value(&app, 1);
    drop(release.send(()));
    settle(&mut cx, &mut app);
    let end = value(&app, 1);
    let mut steps = Vec::new();
    while app.s.doc.undo() { steps.push(value(&app, 1)); }
    let shown = field_of(&app, 1).map(|f| app.ui.text_input(&cx, &[f]).text());
    eprintln!("N1 during {during}; end {end}; undo walk {steps:?}; field {shown:?}; status {:?}", status(&cx, &app));
}

#[test]
#[ignore]
fn n2_value_delete_save_quit() {
    let (_root, path, mut cx, mut app) = saved_large();
    app.s.doc.rename(1, "Renamed before");
    app.document_changed(&mut cx);
    app.pick_label(&mut cx, 5, false, None);
    let release = gated(&mut app);
    app.pick_label(&mut cx, 1, false, None);
    type_into(&mut cx, &mut app, 1, "2.5");
    app.pick_label(&mut cx, 5, false, None);
    app.sketch_key(&mut cx, KeyCode::Delete, false);
    app.command(&mut cx, Command::Save);
    let quit_now = app.allow_close(&mut cx, Discard::Quit);
    let during = (value(&app, 1), app.s.doc.sketch_constraint_name(1, 5).is_some());
    drop(release.send(()));
    settle(&mut cx, &mut app);
    let disk = on_disk(&path);
    eprintln!("N2 quit answered at once {quit_now}; during {during:?}; disk name {:?} d1 {:?} d5 present {}; window d1 {} d5 present {}; modified {}; clean_close {}; status {:?}",
        disk.items()[0].name, disk.sketch_constraint_name(1, 1), disk.sketch_constraint_name(1, 5).is_some(),
        value(&app, 1), app.s.doc.sketch_constraint_name(1, 5).is_some(), app.s.is_modified(), app.clean_close, status(&cx, &app));
}

#[test]
#[ignore]
fn n3_value_undo_redo() {
    let (mut cx, mut app) = setup();
    app.pick_label(&mut cx, 1, false, None);
    let release = gated(&mut app);
    type_into(&mut cx, &mut app, 1, "2.5");
    app.command(&mut cx, Command::Undo);
    app.command(&mut cx, Command::Redo);
    drop(release.send(()));
    settle(&mut cx, &mut app);
    let end = value(&app, 1);
    let undo = app.s.doc.undo();
    let after_undo = value(&app, 1);
    let undo2 = app.s.doc.undo();
    eprintln!("N3 end {end}; one more undo {undo} -> {after_undo}; another {undo2}; status {:?}", status(&cx, &app));
}

#[test]
#[ignore]
fn n4_finish_sketch_twice() {
    let (mut cx, mut app) = setup();
    app.pick_label(&mut cx, 1, false, None);
    let release = gated(&mut app);
    type_into(&mut cx, &mut app, 1, "2.5");
    app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
    app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
    drop(release.send(()));
    settle(&mut cx, &mut app);
    let undo_name = app.s.doc.undo_description();
    eprintln!("N4 editor open {}; d1 {}; items {}; next undo {:?}; status {:?}",
        app.s.editor.is_some(), value(&app, 1), app.s.doc.items().len(), undo_name, status(&cx, &app));
}

#[test]
#[ignore]
fn n6_worker_fails_in_the_middle() {
    let (_root, path, mut cx, mut app) = saved_large();
    app.s.doc.rename(1, "Renamed before");
    app.document_changed(&mut cx);
    app.pick_label(&mut cx, 1, false, None);
    let release = gated(&mut app);
    type_into(&mut cx, &mut app, 1, "2.5");
    type_into(&mut cx, &mut app, 1, "3.5");
    app.command(&mut cx, Command::Save);
    drop(release); // the gate's sender goes: the worker panics on its expect
    settle(&mut cx, &mut app);
    let disk = on_disk(&path);
    eprintln!("N6 window d1 {}; disk name {:?} d1 {:?}; modified {}; status {:?}",
        value(&app, 1), disk.items()[0].name, disk.sketch_constraint_name(1, 1), app.s.is_modified(), status(&cx, &app));
}
