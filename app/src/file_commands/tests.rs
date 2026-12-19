use super::*;
use crate::tests;
use crate::tests::{wait_for_file, widget_tree_without_a_window};

#[test]
fn save_encodes_the_submitted_step_snapshot_on_the_file_worker() {
    let root = crate::working_files::tests::Temp::new();
    let path = root.join("stock.solid");
    let step = include_str!("../../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp");
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (doc, omitted) = Document::from_step(step).unwrap();
    assert!(omitted.is_empty());
    std::fs::write(&path, doc.to_json()).unwrap();
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    let id = app.s.doc.items()[0].id;
    app.s.doc.rename(id, "When Save was pressed");
    app.save(&mut cx);
    assert!(app.s.file.is_some());
    app.s.doc.rename(id, "A later edit");
    wait_for_file(&mut cx, &mut app);
    let written = Document::open(&path).unwrap();
    assert_eq!(written.items()[0].name, "When Save was pressed");
    assert_eq!(written.items()[0].kind, app.s.doc.items()[0].kind);
    assert_eq!(app.s.doc.items()[0].name, "A later edit");
    assert!(app.s.doc.is_modified());
}

#[test]
fn save_refuses_a_document_that_appeared_after_startup() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("first-save"); let path = place.join("first-save.solid");
    app.start_file(&mut cx, path.clone(), FileOperation::Open, |_| Ok(FileResult::NewPath(None)));
    wait_for_file(&mut cx, &mut app);
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let flange = include_bytes!("../../../samples/flange.solid");
    std::fs::write(&path, flange).unwrap();
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    let preserved = std::fs::read(&path).unwrap() == flange;
    std::fs::remove_file(&path).unwrap();
    assert!(preserved, "first Save overwrote the flange");
    assert!(app.s.doc.is_modified());
    assert!(app.ui.label(&cx, ids!(status)).text().contains("appeared on disk"));
}

#[test]
fn explicit_save_as_after_a_conflict_establishes_the_new_disk_version() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let folder = crate::tests::temp_place::TempPlace::new("save-as-conflict");
    let original = folder.join("original.solid");
    let chosen = folder.join("chosen.solid");
    app.s.path = Some(original.clone());
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    std::fs::write(&original, b"independent edit").unwrap();
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.is_modified());
    std::fs::write(&chosen, b"explicitly replaced").unwrap();
    app.s.asked = Some(Asked::Save);
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
        id: id!(dialog), path: chosen.clone(),
    })]);
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.path.as_ref(), Some(&chosen));
    assert!(!app.s.doc.is_modified());
    assert_eq!(Document::open(&chosen).unwrap().items(), app.s.doc.items());
    app.command(&mut cx, Command::Add(ShapeKind::Sphere));
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    assert!(!app.s.doc.is_modified());
    assert_eq!(Document::open(&chosen).unwrap().items(), app.s.doc.items());
    assert_eq!(std::fs::read(original).unwrap(), b"independent edit");
    std::fs::remove_dir_all(folder).unwrap();
}

#[cfg(unix)]
#[test]
fn first_save_reports_a_collision_even_when_the_folder_refuses_staging() {
    use std::os::unix::fs::PermissionsExt;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let folder = crate::tests::temp_place::TempPlace::new("first-collision");
    let path = folder.join("part.solid");
    app.s.path = Some(path.clone());
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    std::fs::write(&path, b"someone else's bytes").unwrap();
    let mode = folder.metadata().unwrap().permissions();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    std::fs::set_permissions(&folder, mode).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"someone else's bytes");
    std::fs::remove_dir_all(folder).unwrap();
    assert!(app.s.doc.is_modified());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(),
        "part.solid appeared on disk after this document was started");
}

#[test]
fn save_refuses_changed_bytes_after_open_and_after_its_own_save() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("external-edit"); let path = place.join("external-edit.solid");
    for saved in [false, true] {
        std::fs::write(&path, include_bytes!("../../../samples/flange.solid")).unwrap();
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        if saved {
            app.command(&mut cx, Command::Add(ShapeKind::Box));
            app.command(&mut cx, Command::Save);
            wait_for_file(&mut cx, &mut app);
            assert!(!app.s.doc.is_modified());
        }
        app.command(&mut cx, Command::Add(ShapeKind::Sphere));
        let mut other = std::fs::read(&path).unwrap();
        other[1] = b' '; // Same size and same inode, still valid JSON.
        std::fs::write(&path, &other).unwrap();
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        let preserved = std::fs::read(&path).unwrap() == other;
        std::fs::remove_file(&path).unwrap();
        assert!(preserved, "ordinary Save overwrote another writer");
        assert!(app.s.doc.is_modified());
        assert!(app.ui.label(&cx, ids!(status)).text().contains("changed on disk"));
    }
}

#[test]
fn file_operations_keep_the_live_document_until_the_ui_accepts_the_result() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let place = crate::tests::temp_place::TempPlace::new("busy"); let path = place.join("busy.solid");
    app.save_to(&mut cx, path.clone());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
    assert!(app.s.doc.is_modified());
    assert!(!app.command(&mut cx, Command::Delete));
    assert!(!app.command(&mut cx, Command::Discard(Discard::Close)));
    assert_eq!(app.s.doc.items().len(), 1);
    wait_for_file(&mut cx, &mut app);
    assert!(!app.s.doc.is_modified());
    app.command(&mut cx, Command::Add(ShapeKind::Sphere));
    app.open_from(&mut cx, path.clone());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Opening ...");
    assert!(!app.command(&mut cx, Command::Undo));
    assert_eq!(app.s.doc.items().len(), 2);
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.doc.items().len(), 1);
    std::fs::remove_file(&path).unwrap();
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not open"));
    assert_eq!(app.s.doc.items().len(), 1);
    app.save_to(&mut cx, path.join("missing/part.solid"));
    wait_for_file(&mut cx, &mut app);
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not save"));
    assert_eq!(app.s.path, Some(path));
}

#[test]
fn a_waiting_file_worker_leaves_view_commands_live_and_preserves_the_busy_status() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let ui_thread = std::thread::current().id();
    let (release, wait) = std::sync::mpsc::channel();
    app.start_file(&mut cx, PathBuf::from("pending.solid"), FileOperation::Save, move |_| {
        assert_ne!(std::thread::current().id(), ui_thread);
        // Held until the test lets it go (or ends and drops its end).
        let _ = wait.recv();
        Err("Could not save pending.solid".into())
    });
    app.handle_signal(&mut cx);
    let button = app.ui.button(&cx, ids!(display_wireframe));
    let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
    app.handle_actions(&mut cx, &actions);
    assert_eq!(app.s.display, solid_viewport::Display::Wireframe);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
    release.send(()).unwrap();
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Could not save pending.solid");
}

#[test]
fn open_reports_adjustments_in_the_window_and_save_clears_the_modified_state() {
    use solid_engine::{Constraint, Outline};
    let (mut cx, mut app) = widget_tree_without_a_window();
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    doc.sketch_constrain(sketch, Constraint::Radius(1, 5.)).unwrap();
    let place = crate::tests::temp_place::TempPlace::new("adjust-window"); let path = place.join("adjust-window.solid");
    std::fs::write(&path, doc.to_json().replace(r#""value": 5.0"#, r#""value": 10.0"#)).unwrap();
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    let message = app.ui.label(&cx, ids!(status)).text();
    assert!(message.starts_with(&format!("Opened {}. ", path.file_name().unwrap().to_string_lossy())), "{message}");
    assert!(message.contains("Sketch 1 was adjusted to meet its dimensions. It moved by at most 5 mm"), "{message}");
    assert!(app.s.doc.is_modified());
    app.save_to(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert!(!app.s.doc.is_modified());
    assert!(Document::open(&path).unwrap().open_notes().is_empty());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn export_panel_reply_uses_the_save_worker_and_keeps_the_document_modified() {
    use solid_engine::Engine;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("export-worker"); let path = place.join("export-worker.stl");
    let document = path.with_extension("solid");
    app.s.path = Some(document.clone());
    let id = app.s.doc.add(ShapeKind::Box);
    let job = app.s.next_job().unwrap();
    app.s.accept_body(id, MeshEngine::new().build(&job.bodies[0].1));
    app.s.prepare_stl().unwrap();
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    let stl = loop {
        if let Some(result) = app.s.prepared_stl() { break result.unwrap(); }
        assert!(std::time::Instant::now() < limit, "the STL was not prepared");
        std::thread::yield_now();
    };
    app.s.asked = Some(Asked::Export(app.s.doc.revision(), stl));
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
        id: id!(dialog), path: path.clone(),
    })]);
    assert!(app.s.file.is_some(), "the panel callback completed the write inline");
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
    assert!(!app.command(&mut cx, Command::Delete));
    assert!(!app.command(&mut cx, Command::Discard(Discard::Close)));
    assert!(app.command(&mut cx, Command::Fit));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Exported 1 body to {}", path.display()));
    assert!(app.s.doc.is_modified());
    assert_eq!(app.s.path, Some(document));
    assert_eq!(std::fs::read(&path).unwrap().len(), 84 + 12 * 50);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn export_dialog_answers_report_cancellation_success_and_write_errors() {
    use solid_engine::Engine;
    use std::time::Instant;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    let job = app.s.next_job().unwrap();
    app.s.accept_body(id, MeshEngine::new().build(&job.bodies[0].1));
    let folder = crate::tests::temp_place::TempPlace::new("stl-dialog");
    let path = folder.join("export.stl");
    let missing = folder.join("missing").join("export.stl");
    let document = folder.join("source");
    app.save_to(&mut cx, document.clone());
    wait_for_file(&mut cx, &mut app);
    let original = std::fs::read(&document).unwrap();
    for (answer, expected) in [
        (FileDialogAction::SaveFileCancelled { id: id!(dialog) }, "STL export cancelled".into()),
        (FileDialogAction::SaveFileSelected { id: id!(dialog), path: document.clone() },
            "The STL output is the open document".into()),
        (FileDialogAction::SaveFileSelected { id: id!(dialog), path: path.with_extension("") },
            format!("Exported 1 body to {}", path.display())),
        (FileDialogAction::SaveFileSelected { id: id!(dialog), path: missing.clone() },
            format!("Could not write {}", missing.display())),
    ] {
        app.command(&mut cx, Command::ExportStl);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Preparing STL");
        let deadline = Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.asked.is_none() {
            assert!(Instant::now() < deadline, "the STL encoder did not finish");
            app.show_export_dialog_when_ready(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Choose where to export the STL");
        app.handle_actions(&mut cx, &[Box::new(answer)]);
        wait_for_file(&mut cx, &mut app);
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with(&expected));
        if expected == "STL export cancelled" { assert!(!path.exists()); }
    }
    assert_eq!(std::fs::read(&path).unwrap().len(), 84 + 12 * 50);
    assert!(!missing.exists());
    assert_eq!(std::fs::read(document).unwrap(), original);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_chooser_and_launch_path_offer_the_same_open_conflict_choice() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("open-choice"); let path = place.join("open-choice.solid");
    let mut on_disk = Document::new();
    on_disk.add(ShapeKind::Cylinder);
    on_disk.save(&path).unwrap();
    let disk::OpenClaim::Held(_other) = disk::claim(&path, None, false).unwrap() else { panic!() };
    for launch in [true, false] {
        app.s.doc.add(ShapeKind::Box);
        let revision = app.s.doc.revision();
        if launch {
            app.read_document(&mut cx, path.clone(), true, None);
        } else {
            app.s.asked = Some(Asked::Open(revision));
            app.handle_actions(&mut cx, &[Box::new(FileDialogAction::FileSelected {
                id: id!(dialog), paths: vec![path.clone()],
            })]);
        }
        wait_for_file(&mut cx, &mut app);
        assert!(app.ui.view(&cx, ids!(open_conflict)).visible());
        assert!(app.ui.label(&cx, ids!(open_conflict_text)).text().contains("is already open in another copy of Solid"));
        assert_eq!(app.s.doc.revision(), revision);
        let button = if launch { ids!(cancel_open) } else { ids!(open_anyway) };
        let uid = app.ui.button(&cx, button).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
        app.handle_actions(&mut cx, &actions);
        assert!(!app.ui.view(&cx, ids!(open_conflict)).visible());
        if launch {
            assert!(app.s.file.is_none());
            assert_eq!(app.s.doc.revision(), revision);
        } else {
            wait_for_file(&mut cx, &mut app);
            assert_eq!(app.s.doc.items(), on_disk.items());
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn only_a_dialog_name_without_an_extension_gets_a_suffix() {
    let path = PathBuf::from("bracket");
    assert_eq!(dialog_destination(path.clone(), "solid").0, PathBuf::from("bracket.solid"));
    let path = PathBuf::from("bracket.part");
    assert_eq!(dialog_destination(path.clone(), "solid").0, path);
}

#[test]
fn a_non_unicode_launch_path_keeps_its_original_bytes() {
    #[cfg(unix)]
    {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let path = OsString::from_vec(b"bracket-\xff".to_vec());
        assert_eq!(launch_path([OsString::from("--remote"), path.clone()].into_iter()), Some(PathBuf::from(path)));
    }
}

#[test]
fn a_failed_save_disarms_new_and_preserves_the_active_document() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    let new = Command::Discard(Discard::New);
    assert!(!app.command(&mut cx, new));
    // An empty path has no file name, so this failure is independent of filesystem permissions.
    app.s.path = Some(PathBuf::new());
    assert!(app.command(&mut cx, Command::Save));
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.is_modified());
    assert!(app.s.doc.item(id).is_some());
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not save"));
    assert!(!app.command(&mut cx, new));
}

#[cfg(test)]
#[test]
fn file_dialog_replies_respect_the_rendered_name_field() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    let place = crate::tests::temp_place::TempPlace::new("reply-field"); let path = place.join("reply-field.solid");
    let name = app.ui.text_input(&mut cx, ids!(name));
    name.set_key_focus(&mut cx);
    app.type_into_field(&name, &mut cx, "Before save");
    app.s.asked = Some(Asked::Save);
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected { id: id!(dialog), path: path.clone() })]);
    tests::wait_for_file(&mut cx, &mut app);
    let saved = Document::open(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(saved.item(id).unwrap().name, "Before save");
    app.type_into_field(&name, &mut cx, "After save");
    app.s.asked = Some(Asked::Open(app.s.doc.revision()));
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::FileSelected { id: id!(dialog), paths: vec![path] })]);
    assert_eq!(app.s.doc.item(id).unwrap().name, "After save");
    assert_eq!(app.s.confirm_discard, Some(Discard::Open));
}

#[cfg(test)]
#[test]
fn a_dirty_window_close_waits_for_one_of_three_answers_and_cancel_keeps_the_edit() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let window = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
    let request_close = |app: &mut App, cx: &mut Cx| {
        let accepted = std::rc::Rc::new(std::cell::Cell::new(true));
        app.handle_event(cx, &Event::WindowCloseRequested(WindowCloseRequestedEvent {
            window_id: window, accept_close: accepted.clone(),
        }));
        accepted.get()
    };
    let choose = |app: &mut App, cx: &mut Cx, path: &[LiveId]| {
        let button = app.ui.button(cx, path);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(cx, &actions);
    };
    assert!(request_close(&mut app, &mut cx));
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let before = app.s.doc.to_json();
    assert!(!request_close(&mut app, &mut cx));
    assert!(app.ui.view(&cx, ids!(close_prompt)).visible(), "the first close must present choices");
    for (path, text) in [(ids!(close_save), "Save"), (ids!(close_discard), "Do Not Save"), (ids!(close_cancel), "Cancel")] {
        assert_eq!(app.ui.button(&cx, path).text(), text);
    }
    assert!(!request_close(&mut app, &mut cx));
    choose(&mut app, &mut cx, ids!(close_cancel));
    assert!(!app.ui.view(&cx, ids!(close_prompt)).visible());
    assert!(app.s.is_modified());
    assert_eq!(app.s.doc.to_json(), before);
    assert!(!request_close(&mut app, &mut cx));
    choose(&mut app, &mut cx, ids!(close_discard));
    assert!(app.clean_close);
    // The platform may route the window's own close back as a request: it must pass.
    assert!(request_close(&mut app, &mut cx));
    assert!(!app.ui.view(&cx, ids!(close_prompt)).visible());
}

#[cfg(test)]
#[test]
fn close_save_waits_for_publication_and_a_conflict_keeps_the_document_open() {
    let place = crate::tests::temp_place::TempPlace::new("close-save"); let path = place.join("close-save.solid");
    Document::new().save(&path).unwrap();
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    tests::wait_for_file(&mut cx, &mut app);
    let save_and_close = |cx: &mut Cx, app: &mut App| {
        assert!(!app.request_window_close(cx));
        let button = app.ui.button(cx, ids!(close_save));
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(cx, &actions);
        assert!(app.s.file.is_some());
        assert!(!app.clean_close);
    };

    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let external = format!("{}\n", std::fs::read_to_string(&path).unwrap());
    std::fs::write(&path, &external).unwrap();
    save_and_close(&mut cx, &mut app);
    tests::wait_for_file(&mut cx, &mut app);
    assert!(app.s.save_conflict.is_some());
    assert!(app.close_prompt.is_none());
    assert!(!app.clean_close);
    assert!(app.s.is_modified());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), external);

    app.close_save_choices(&mut cx);
    app.open_from(&mut cx, path.clone());
    tests::wait_for_file(&mut cx, &mut app);
    app.command(&mut cx, Command::Add(ShapeKind::Sphere));
    save_and_close(&mut cx, &mut app);
    tests::wait_for_file(&mut cx, &mut app);
    assert!(app.clean_close);
    assert!(!app.s.is_modified());
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn native_quit_checks_unsaved_changes_and_waits_for_file_work() {
    fn quit_is_held(cx: &mut Cx, app: &mut App) -> bool {
        let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
        app.handle_event(cx, &event);
        let Event::QuitRequested(request) = event else { unreachable!() };
        let ops = cx.take_platform_ops();
        assert_eq!(ops.contains(&makepad_widgets::makepad_platform::CxOsOp::CancelQuit), request.handled.get());
        request.handled.get()
    }
    fn close_is_held(cx: &mut Cx, app: &mut App) -> bool {
        let accept_close = std::rc::Rc::new(std::cell::Cell::new(true));
        let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
        app.handle_event(cx, &Event::WindowCloseRequested(WindowCloseRequestedEvent {
            window_id, accept_close: accept_close.clone(),
        }));
        !accept_close.get()
    }
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    assert!(!quit_is_held(&mut cx, &mut app));
    assert!(!close_is_held(&mut cx, &mut app));
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    assert!(quit_is_held(&mut cx, &mut app));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("unsaved changes"));
    assert!(!quit_is_held(&mut cx, &mut app));
    assert!(close_is_held(&mut cx, &mut app));
    assert!(close_is_held(&mut cx, &mut app));
    assert!(app.ui.view(&cx, ids!(close_prompt)).visible());
    app.cancel_close_prompt(&mut cx);

    let place = crate::tests::temp_place::TempPlace::new("quit"); let path = place.join("quit.solid");
    use makepad_widgets::makepad_platform::CxOsOp;
    // A quit during a Save is held, says so, and closes once the file is written (N-078).
    app.save_to(&mut cx, path.clone());
    assert!(quit_is_held(&mut cx, &mut app));
    // This window keeps no recovery copies, and says what quitting now would lose (review F,
    // finding 1).
    assert_eq!(app.ui.label(&cx, ids!(status)).text(),
        "Saving ... Solid will close when the file is written. Could not write the recovery copy: \
         Solid is not keeping recovery copies in this window. Quitting now loses this document, \
         which has never been saved. Quit again to close without waiting");
    tests::wait_for_file(&mut cx, &mut app);
    assert!(cx.take_platform_ops().contains(&CxOsOp::Quit), "Solid did not close once the file was written");
    assert!(!quit_is_held(&mut cx, &mut app));
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    // So does closing the window.
    app.command(&mut cx, Command::Add(ShapeKind::Cone));
    app.save_to(&mut cx, path.clone());
    assert!(close_is_held(&mut cx, &mut app));
    assert!(app.ui.label(&cx, ids!(status)).text().ends_with("Close again to close without waiting"));
    tests::wait_for_file(&mut cx, &mut app);
    assert!(cx.take_platform_ops().contains(&CxOsOp::Quit), "Solid did not close once the file was written");
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    // A Save that fails keeps the window open to say why.
    app.command(&mut cx, Command::Add(ShapeKind::Sphere));
    app.save_to(&mut cx, path.with_file_name("solid-quit-missing-folder").join("part.solid"));
    assert!(quit_is_held(&mut cx, &mut app));
    tests::wait_for_file(&mut cx, &mut app);
    assert!(!cx.take_platform_ops().contains(&CxOsOp::Quit), "Solid closed after a failed Save");
    assert!(app.ui.label(&cx, ids!(status)).text().ends_with("Solid did not close"));
    assert!(app.s.doc.is_modified());
    app.open_from(&mut cx, path.clone());
    assert!(quit_is_held(&mut cx, &mut app));
    assert!(close_is_held(&mut cx, &mut app));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Opening ...");
    tests::wait_for_file(&mut cx, &mut app);
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn open_rechecks_a_feature_committed_while_the_chooser_was_up() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let sketch = app.s.doc.add_sketch(Plane::Yz);
    app.s.doc.sketch_add(sketch, solid_engine::Outline::Rect { center: [5., 6.], size: [2., 4.] }).unwrap();
    // One centreline: Revolve takes it without asking (N-088).
    app.s.doc.sketch_add_curve(sketch, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([0., 0.]), b: solid_model::SketchPoint::At([0., 1.]) }).unwrap();
    let place = crate::tests::temp_place::TempPlace::new("open-feature"); let original = place.join("open-feature.solid");
    let other = original.with_extension("other.solid");
    app.s.doc.save(&original).unwrap();
    Document::new().save(&other).unwrap();
    app.pick(&mut cx, Some(sketch), false);
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    let open = Command::Discard(Discard::Open);
    assert!(app.command(&mut cx, open));
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.inputs().rows() == [sketch] {
        assert!(std::time::Instant::now() < deadline, "the Revolve was not built");
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert!(app.s.doc.is_modified());
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::FileSelected {
        id: id!(dialog), paths: vec![other.clone()],
    })]);
    assert!(app.s.file.is_none(), "the choice discarded the newly built Revolve");
    assert_eq!(app.s.doc.items().len(), 2);
    assert!(app.s.doc.can_undo());
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Click Open again to discard"));
    assert!(app.command(&mut cx, open));
    tests::wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.items().is_empty());
    assert_eq!(app.s.path.as_ref(), Some(&other));
    std::fs::remove_file(original).unwrap();
    std::fs::remove_file(other).unwrap();
}

#[cfg(test)]
#[test]
fn final_shutdown_waits_for_an_unacknowledged_save() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let place = crate::tests::temp_place::TempPlace::new("final-save"); let path = place.join("final-save.solid");
    // A slow writer: it is alive and has work for longer than any deadline (4 s).
    let revision = app.s.doc.revision();
    let save = app.s.doc.prepare_save(&path).unwrap();
    app.start_file(&mut cx, path.clone(), FileOperation::Save, move |_| {
        std::thread::sleep(std::time::Duration::from_secs(4));
        let version = save.write_recorded(WriteMode::CreateNew, |stage, dest, _| {
            std::fs::rename(stage, dest).map_err(|e| e.to_string())
        })?;
        Ok(FileResult::Saved(revision, None, version, None))
    });
    app.handle_event(&mut cx, &Event::Shutdown);
    assert!(app.s.file.is_none(), "shutdown left the file worker detached");
    assert!(path.exists(), "shutdown returned before the file was written");
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    assert!(!app.s.doc.is_modified());
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn remote_quit_bypasses_discard_and_shutdown_finishes_the_save() {
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None::<App>));
    let handler = slot.clone();
    let mut cx = Cx::new(Box::new(move |cx, event| {
        if let Some(app) = handler.borrow_mut().as_mut() { app.handle_event(cx, event); }
    }));
    let mut app = cx.with_vm(|vm| {
        let value = App::script_mod(vm);
        App::script_from_value(vm, value)
    });
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    *slot.borrow_mut() = Some(app);
    let remote_quit = |cx: &mut Cx| {
        let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::App));
        cx.dispatch_injected("", &event);
        let Event::QuitRequested(request) = event else { unreachable!() };
        assert!(!request.handled.get(), "the remote quit was held");
        assert!(!cx.take_platform_ops().contains(&makepad_widgets::makepad_platform::CxOsOp::CancelQuit));
    };
    remote_quit(&mut cx);
    assert!(cx.request_quit(QuitReason::App), "the native request must ask on the same dirty document");
    cx.take_platform_ops();

    let place = crate::tests::temp_place::TempPlace::new("remote-save"); let path = place.join("remote-save.solid");
    slot.borrow_mut().as_mut().unwrap().save_to(&mut cx, path.clone());
    remote_quit(&mut cx);
    {
        let mut state = slot.borrow_mut();
        let app = state.as_mut().unwrap();
        app.handle_event(&mut cx, &Event::Shutdown);
        assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
        app.open_from(&mut cx, path.clone());
    }
    remote_quit(&mut cx);
    tests::wait_for_file(&mut cx, slot.borrow_mut().as_mut().unwrap());
    std::fs::remove_file(path).unwrap();
}
