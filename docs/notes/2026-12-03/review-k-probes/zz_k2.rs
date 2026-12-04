//! Review K, fixh4: a document replaced while things of the old one are in flight. Copied to
//! app/src/visit/tests/zz_k2.rs with `mod zz_k2;` appended to app/src/visit/tests.rs; both removed.
use super::*;
use crate::tests::{temp_place::TempPlace, wait_for_file};

fn other(folder: &TempPlace) -> (std::path::PathBuf, String) {
    let mut d = Document::new();
    for kind in [ShapeKind::Box, ShapeKind::Sphere, ShapeKind::Cylinder, ShapeKind::Box, ShapeKind::Box, ShapeKind::Box, ShapeKind::Box] {
        let id = d.add(kind);
        d.set_position(id, [id as f64 * 50., 0., 0.]);
    }
    let path = folder.join("other.solid");
    d.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    (path, text)
}
fn replace(cx: &mut Cx, app: &mut App, path: &std::path::Path, how: &str) {
    // A fresh copy for every replacement: a file opened by an earlier window of this test is
    // leased, and would be "open in another copy".
    let place = TempPlace::new("zz-k2-copy");
    let fresh = place.join("other.solid");
    std::fs::copy(path, &fresh).unwrap();
    std::mem::forget(place);
    let path = fresh.as_path();
    match how {
        "open_from" => { app.open_from(cx, path.to_path_buf()); if app.s.confirm_discard.is_some() { app.command(cx, Command::Discard(Discard::Open)); } }
        _ => { app.s.open_elsewhere = Some((path.to_path_buf(), Elsewhere::Open(path.to_path_buf()))); app.answer_open_elsewhere(cx, true); }
    }
    wait_for_file(cx, app);
    if app.s.open_elsewhere.is_some() { println!("ZZK2     (open elsewhere)"); app.answer_open_elsewhere(cx, true); wait_for_file(cx, app); }
    let replaced = app.s.doc.items().iter().any(|i| i.name == "Sphere 1");
    println!("ZZK2     replace by {how}: replaced {replaced}; status {:?}; confirm {:?}; file op {}", app.ui.label(cx, ids!(status)).text(), app.s.confirm_discard, app.s.file.is_some());
}
fn after_all(cx: &mut Cx, app: &mut App, label: &str, opened: &str) {
    let ids = |t: &str| Document::from_json(t).unwrap().items().iter().map(|i| i.id).collect::<Vec<_>>();
    let mut log = vec![];
    for exit in ["settle", "Escape", "Delete", "Undo", "Return", "Plane", "click"] {
        match exit {
            "settle" => { drain(cx, app); for _ in 0..50 { app.handle_event(cx, &Event::Signal); app.take_built(cx); } }
            "Escape" => key(cx, app, KeyCode::Escape, false),
            "Delete" => { app.command(cx, Command::Delete); if app.s.delete_question.is_some() { log.push("QUESTION".to_string()); app.command(cx, Command::Delete); } }
            "Undo" => { app.command(cx, Command::Undo); }
            "Return" => key(cx, app, KeyCode::ReturnKey, false),
            "Plane" => { app.command(cx, Command::Plane); key(cx, app, KeyCode::Escape, false); }
            _ => { app.command(cx, Command::Pick(None, false)); }
        }
        let now = app.s.doc.to_json();
        if now != opened {
            log.push(format!("{exit}: CHANGED rows {:?} -> {:?} status {:?}", ids(opened), ids(&now), app.ui.label(cx, ids!(status)).text()));
        }
        if !app.s.selection.is_empty() { log.push(format!("{exit}: selection {:?}", app.s.selection)); }
    }
    println!("ZZK2 {label}: {}", if log.is_empty() { "new document untouched, nothing selected".into() } else { log.join(" | ") });
}

#[test]
fn zz_k2_late_answers_and_states_across_a_replacement() {
    for how in ["open_from", "anyway"] {
        // A Fillet built on the worker when the document is replaced.
        let folder = TempPlace::new("zz-k2");
        let (path, _) = other(&folder);
        let (mut cx, mut app, f) = fixture();
        open(&mut cx, &mut app, Tool::Fillet);
        app.command(&mut cx, Command::Part(Some(edge(&f)), false));
        assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
        let pending = app.s.pending_feature_name();
        replace(&mut cx, &mut app, &path, how);
        let opened = app.s.doc.to_json();
        println!("ZZK2 [{how}] Fillet pending {pending:?} at the replacement");
        after_all(&mut cx, &mut app, &format!("[{how}] Fillet on the worker"), &opened);
        // The Delete question standing (Box rows with a Hole built on) when the document is replaced.
        let (mut cx, mut app, f) = fixture();
        app.command(&mut cx, Command::Pick(Some(f.fillet), false));
        app.command(&mut cx, Command::Pick(Some(app.s.doc.inputs_of(f.fillet)[0].id), false));
        app.command(&mut cx, Command::Delete);
        let q = app.s.delete_question.as_ref().map(|q| q.question().to_string());
        replace(&mut cx, &mut app, &path, how);
        let opened = app.s.doc.to_json();
        println!("ZZK2 [{how}] Delete question before the replacement: {q:?}; after: {:?}", app.s.delete_question.as_ref().map(|q| q.question().to_string()));
        after_all(&mut cx, &mut app, &format!("[{how}] Delete question standing"), &opened);
        // A rename typed (no Return) when the document is replaced: does the draft commit in the new one?
        let (mut cx, mut app, f) = fixture();
        app.command(&mut cx, Command::Pick(Some(f.body), false));
        let name = app.ui.text_input(&cx, ids!(name));
        name.set_key_focus(&mut cx);
        name.set_text(&mut cx, "Typed in the old document");
        replace(&mut cx, &mut app, &path, how);
        app.command(&mut cx, Command::Pick(Some(f.body), false));
        let shown = app.ui.text_input(&cx, ids!(name)).text();
        let opened = app.s.doc.to_json();
        let uid = app.ui.text_input(&cx, ids!(name)).widget_uid();
        let text = app.ui.text_input(&cx, ids!(name)).text();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::Returned(text, Default::default())));
        app.handle_actions(&mut cx, &actions);
        let names: Vec<_> = app.s.doc.items().iter().map(|i| i.name.clone()).collect();
        println!("ZZK2 [{how}] a rename typed before the replacement: the new row {} shows {shown:?}; after Return names {names:?}; changed {}", f.body, app.s.doc.to_json() != opened);
        // A sketch open for editing, Roll Back set, a Section on, when the document is replaced.
        let (mut cx, mut app, f) = fixture();
        app.command(&mut cx, Command::Pick(Some(f.points), false));
        app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
        let editing = app.s.editor.as_ref().map(|e| e.id);
        app.s.rollback = Some(f.body);
        replace(&mut cx, &mut app, &path, how);
        println!("ZZK2 [{how}] editor before {editing:?} after {:?}; rollback after {:?}", app.s.editor.as_ref().map(|e| e.id), app.s.rollback);
        let opened = app.s.doc.to_json();
        after_all(&mut cx, &mut app, &format!("[{how}] sketch open and Roll Back set"), &opened);
        // Undo in the new document.
        let (mut cx, mut app, _f) = fixture();
        app.s.doc.add(ShapeKind::Torus);
        app.document_changed(&mut cx);
        replace(&mut cx, &mut app, &path, how);
        let before = app.s.doc.to_json();
        let undone = app.command(&mut cx, Command::Undo);
        println!("ZZK2 [{how}] Undo in the new document: {undone} changed {} status {:?}", app.s.doc.to_json() != before, app.ui.label(&cx, ids!(status)).text());
    }
    // Identity: the same file read twice, and kept through Undo and Redo.
    let folder = TempPlace::new("zz-k2-id");
    let (path, text) = other(&folder);
    let a = Document::from_json(&text).unwrap();
    let b = Document::from_json(&text).unwrap();
    let mut c = Document::open(&path).unwrap();
    let id0 = c.identity();
    c.add(ShapeKind::Box);
    c.undo();
    let id1 = c.identity();
    c.redo();
    println!("ZZK2 identity: two reads {} {} open {}; through Undo/Redo kept {}; new {}", a.identity(), b.identity(), id0, id0 == id1 && id1 == c.identity(), Document::new().identity());
}

#[test]
fn zz_k2_late_hole_and_cut_and_the_question_to_save() {
    for how in ["open_from", "anyway"] {
        for which in ["Hole", "Extrude Cut"] {
            let folder = TempPlace::new("zz-k2b");
            let (path, _) = other(&folder);
            let (mut cx, mut app, f) = fixture();
            match which {
                "Hole" => { app.command(&mut cx, Command::Part(Some(top_face(&f)), false)); app.command(&mut cx, Command::Finish(Finish::Hole)); }
                _ => { app.command(&mut cx, Command::Pick(Some(f.profile), false)); app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Cut))); }
            }
            let pending = app.s.pending_feature_name();
            let status = app.ui.label(&cx, ids!(status)).text();
            replace(&mut cx, &mut app, &path, how);
            let opened = app.s.doc.to_json();
            println!("ZZK2 [{how}] {which} pending {pending:?} ({status}) at the replacement");
            after_all(&mut cx, &mut app, &format!("[{how}] {which} on the worker"), &opened);
        }
    }
    // A Fillet made just before New: is the person asked to save it?
    let (mut cx, mut app, f) = fixture();
    let folder = TempPlace::new("zz-k2c");
    let path = folder.join("made.solid");
    app.s.path = Some(path.clone());
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    open(&mut cx, &mut app, Tool::Fillet);
    app.command(&mut cx, Command::Part(Some(edge(&f)), false));
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    drain(&mut cx, &mut app);
    let made = app.s.doc.items().len();
    app.command(&mut cx, Command::Discard(Discard::New));
    println!("ZZK2 a Fillet made, then New: rows {made}; asked {:?}; status {:?}; still the old document {}", app.s.confirm_discard, app.ui.label(&cx, ids!(status)).text(), app.s.doc.items().len() == made);
}

#[test]
fn zz_k2_edges_finish_on_the_worker_across_a_replacement() {
    for how in ["open_from", "anyway"] {
        let folder = TempPlace::new("zz-k2d");
        let (path, _) = other(&folder);
        let (mut cx, mut app, f) = fixture();
        select_control(&mut cx, &mut app, &f, Control::FilletRow);
        open(&mut cx, &mut app, Tool::Edges);
        reach(&mut cx, &mut app, &f, Tool::Edges, Stage::FirstPick);
        app.command(&mut cx, Command::FinishEdges);
        let status = app.ui.label(&cx, ids!(status)).text();
        let pending = app.s.pending_feature_name();
        replace(&mut cx, &mut app, &path, how);
        let opened = app.s.doc.to_json();
        println!("ZZK2 [{how}] Edges Finish pressed ({status}; pending {pending:?}) before the replacement; edge edit after {}", app.s.edge_edit.is_some());
        after_all(&mut cx, &mut app, &format!("[{how}] Edges Finish on the worker"), &opened);
        // And a fresh Fillet in the new document right after: does a stale Edges answer land on it?
        let b = app.s.doc.items().iter().find(|i| i.name == "Box 2").unwrap().id;
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
        let corner = mesh.edge_info[0].middle;
        let fil = app.s.doc.fillet(b, 1., vec![corner]).unwrap();
        app.document_changed(&mut cx);
        let before = app.s.doc.to_json();
        drain(&mut cx, &mut app);
        for _ in 0..50 { app.handle_event(&mut cx, &Event::Signal); app.take_built(&mut cx); }
        println!("ZZK2 [{how}] a new Fillet {fil} in the new document: unchanged by any late answer {}", app.s.doc.to_json() == before);
    }
}
