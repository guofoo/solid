use crate::{tests::widget_tree_without_a_window, *};
use std::time::Instant;

#[test]
fn destination_reply_exports_the_bodies_present_after_the_picker_opened() {
    use solid_engine::Engine;
    for format in [export::Format::Step, export::Format::Stl] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let place = crate::tests::temp_place::TempPlace::new("picker-revision"); let path = place.join(format!("picker-revision.{}", format.extension()));
        let add = |app: &mut App| {
            let id = app.s.doc.add(ShapeKind::Box);
            let job = app.s.next_job().unwrap();
            let recipe = job.bodies.iter().find(|(root, _)| *root == id).unwrap();
            app.s.accept_body(id, MeshEngine::new().build(&recipe.1));
            id
        };
        add(&mut app);
        app.ask_export(&mut cx, format);
        let limit = Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.asked.is_none() {
            assert!(Instant::now() < limit);
            app.show_export_dialog_when_ready(&mut cx);
            std::thread::yield_now();
        }
        let second = add(&mut app);
        let building = app.s.bodies.remove(&second).unwrap();
        app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
            id: id!(dialog), path: path.clone(),
        })]);
        assert!(!path.exists());
        app.s.bodies.insert(second, building);
        while !app.ui.label(&cx, ids!(status)).text().starts_with("Exported") {
            assert!(Instant::now() < limit, "{}", app.ui.label(&cx, ids!(status)).text());
            app.handle_signal(&mut cx);
            std::thread::yield_now();
        }
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Exported 2 bodies to {}", path.display()));
        match format {
            export::Format::Stl => assert_eq!(u32::from_le_bytes(bytes[80..84].try_into().unwrap()), 24),
            export::Format::Step => assert_eq!(std::str::from_utf8(&bytes).unwrap().matches("MANIFOLD_SOLID_BREP(").count(), 2),
        }
    }
}

#[test]
fn save_picker_snapshots_the_document_at_the_reply() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("save-picker-revision"); let path = place.join("save-picker-revision.solid");
    app.s.doc.add(ShapeKind::Box);
    app.s.asked = Some(Asked::Save);
    app.s.doc.add(ShapeKind::Cylinder);
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
        id: id!(dialog), path: path.clone(),
    })]);
    crate::tests::wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_destination_chosen_for_a_rebuild_is_guarded_while_waiting_for_the_mesh() {
    use solid_engine::Engine;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("rebuild-guard"); let path = place.join("rebuild-guard.stl");
    std::fs::write(&path, b"old export").unwrap();
    let id = app.s.doc.add(ShapeKind::Box);
    let first = app.s.next_job().unwrap();
    app.s.accept_body(id, MeshEngine::new().build(&first.bodies[0].1));
    app.ask_export(&mut cx, export::Format::Stl);
    let limit = Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.asked.is_none() {
        assert!(Instant::now() < limit);
        app.show_export_dialog_when_ready(&mut cx);
    }
    let second = app.s.doc.add(ShapeKind::Box);
    let build = app.s.next_job().unwrap();
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
        id: id!(dialog), path: path.clone(),
    })]);
    crate::tests::wait_for_file(&mut cx, &mut app);
    std::fs::write(&path, b"independent edit").unwrap();
    let (_, recipe) = build.bodies.iter().find(|(id, _)| *id == second).unwrap();
    app.s.accept_body(second, MeshEngine::new().build(recipe));
    loop {
        assert!(Instant::now() < limit);
        app.handle_signal(&mut cx);
        let status = app.ui.label(&cx, ids!(status)).text();
        if status.starts_with("Exported") || status.starts_with("Could not write") { break; }
    }
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(bytes == b"independent edit", "rebuilding the STL replaced the updated destination");
}

#[test]
fn exchange_restores_the_actual_file_that_arrived_for_either_format() {
    use super::{checked_output, Format};
    use std::{cell::Cell, fs};
    for format in [Format::Step, Format::Stl] {
        let dir = crate::tests::temp_place::TempPlace::new(&format!("export-exchange-{}", format.extension()));
        let path = dir.join(format!("part.{}", format.extension()));
        let arriving = dir.join("arriving");
        fs::write(&path, b"old export").unwrap();
        let checked = checked_output(&path, None, format, WriteMode::Replace).unwrap();
        if format == Format::Step { Document::new().save(&arriving).unwrap(); }
        else { fs::write(&arriving, b"old export").unwrap(); }
        let expected = fs::read(&arriving).unwrap();
        let original_inode = std::os::unix::fs::MetadataExt::ino(&arriving.metadata().unwrap());
        let first = Cell::new(true);
        let result = checked.write(b"export bytes", |stage, destination| {
            if first.replace(false) { fs::rename(&arriving, destination)?; }
            crate::disk::exchange(stage, destination)
        });
        assert!(result.unwrap_err().contains("changed on disk"));
        assert_eq!(fs::read(&path).unwrap(), expected);
        assert_eq!(std::os::unix::fs::MetadataExt::ino(&path.metadata().unwrap()), original_inode);
        assert_eq!(dir.read_dir().unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn step_reply_commits_the_displayed_property_before_checking_the_revision() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let place = crate::tests::temp_place::TempPlace::new("step-reply-field"); let path = place.join("step-reply-field.step");
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    // A STEP solid is named after its part: select the part's heading, whose field is its name.
    let part = app.s.inputs().rows()[0];
    app.pick_item(&mut cx, Some(part), false, true);
    app.ask_export(&mut cx, export::Format::Step);
    let limit = Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.asked.is_none() {
        assert!(Instant::now() < limit);
        app.show_export_dialog_when_ready(&mut cx);
    }
    app.type_into_field(&app.ui.text_input(&cx, ids!(name)), &mut cx, "Current part");
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
        id: id!(dialog), path: path.clone(),
    })]);
    while !app.ui.label(&cx, ids!(status)).text().starts_with("Exported") {
        assert!(Instant::now() < limit, "{}", app.ui.label(&cx, ids!(status)).text());
        app.handle_signal(&mut cx);
    }
    let bytes = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(bytes.contains("MANIFOLD_SOLID_BREP('Current part'"), "STEP contains the previous part name");
    assert_eq!(app.s.doc.part_name(part).as_deref(), Some("Current part"));
}

#[test]
fn a_panicking_encoder_releases_each_export_format_and_reports_a_reason() {
    use super::{spawn_encoder, PendingExport};
    use solid_engine::Engine;

    let (mut cx, mut app) = widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let recipe = app.s.doc.tagged_solid_of(stock).unwrap();
    app.s.accept_body(stock, MeshEngine::new().build(&recipe));
    for format in [super::Format::Stl, super::Format::Step] {
        app.s.preparing_stl = Some(PendingExport {
            format, revision: app.s.doc.revision(),
            receive: spawn_encoder(format, || panic!("test: export job")).unwrap(),
        });
        if format == super::Format::Step {
            // An edit can supersede ordinary replies. A dead encoder still owes a reason.
            app.s.doc.set_position(stock, [2., 0., 0.]);
        }
        let limit = Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.preparing_stl.is_some() {
            assert!(Instant::now() < limit);
            app.show_export_dialog_when_ready(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("The {} export worker panicked", format.label()));
        assert!(app.s.asked.is_none());
        app.s.prepare_export(format).unwrap();
        loop {
            assert!(Instant::now() < limit);
            if let Some(ready) = app.s.prepared_stl() {
                assert_eq!(ready.unwrap().bodies, 1);
                break;
            }
            std::thread::yield_now();
        }
    }
}
