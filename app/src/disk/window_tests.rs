use crate::{tests::{wait_for_file, widget_tree_without_a_window}, *};

fn press(cx: &mut Cx, app: &mut App, button: &[LiveId]) {
    let uid = app.ui.button(cx, button).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

fn save_reply(cx: &mut Cx, app: &mut App, path: PathBuf) {
    app.s.asked = Some(Asked::Save);
    app.handle_actions(cx, &[Box::new(FileDialogAction::SaveFileSelected { id: id!(dialog), path })]);
    wait_for_file(cx, app);
}

#[test]
fn save_as_offers_cancel_and_save_anyway_for_a_held_destination() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let dir = std::env::temp_dir().join(format!("solid-held-save-as-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("other.solid");
    let alias = dir.join("shortcut.solid");
    let mut disk_doc = Document::new();
    disk_doc.add(ShapeKind::Box);
    disk_doc.save(&path).unwrap();
    std::os::unix::fs::symlink("other.solid", &alias).unwrap();
    let disk::OpenClaim::Held(_held) = disk::claim(&path, None, false).unwrap() else { panic!() };
    app.s.doc.add(ShapeKind::Sphere);
    for (chosen, approve) in [(&path, false), (&alias, true)] {
        save_reply(&mut cx, &mut app, chosen.clone());
        assert_eq!(Document::open(&path).unwrap().items(), disk_doc.items(), "replacement before consent");
        assert!(app.ui.view(&cx, ids!(open_conflict)).visible());
        assert_eq!(app.ui.button(&cx, ids!(open_anyway)).text(), "Save Anyway");
        assert!(app.s.doc.is_modified());
        let button = if approve { ids!(open_anyway) } else { ids!(cancel_open) };
        press(&mut cx, &mut app, button);
        wait_for_file(&mut cx, &mut app);
        if approve {
            assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
            assert_eq!(app.s.path.as_ref(), Some(chosen));
            assert!(!app.s.doc.is_modified());
        } else {
            assert_eq!(Document::open(&path).unwrap().items(), disk_doc.items());
            assert!(app.s.path.is_none());
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn registry_failure_allows_open_save_as_and_save_and_warns_once() {
    const CHILD: &str = "SOLID_TEST_BROKEN_REGISTRY";
    const WARNING: &str = "Cannot tell whether the file is open in another copy of Solid";
    if std::env::var_os(CHILD).is_none() {
        for first in ["open", "save-as"] {
            let dir = std::env::temp_dir().join(format!("solid-broken-registry-{}-{first}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("solid-open-documents"), b"leave this alone").unwrap();
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "disk::window_tests::registry_failure_allows_open_save_as_and_save_and_warns_once"])
                .env(CHILD, first).env("TMPDIR", &dir).status().unwrap();
            assert_eq!(std::fs::read(dir.join("solid-open-documents")).unwrap(), b"leave this alone");
            std::fs::remove_dir_all(dir).unwrap();
            assert!(result.success(), "{first}");
        }
        return;
    }
    let (mut cx, mut app) = widget_tree_without_a_window();
    let path = std::env::temp_dir().join("original.solid");
    let copy = path.with_file_name("copy.solid");
    let mut original = Document::new();
    original.add(ShapeKind::Cylinder);
    original.save(&path).unwrap();
    if std::env::var(CHILD).unwrap() == "open" {
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.doc.items(), original.items());
    } else {
        app.s.doc.add(ShapeKind::Cylinder);
        save_reply(&mut cx, &mut app, copy.clone());
        assert_eq!(Document::open(&copy).unwrap().items(), app.s.doc.items());
    }
    assert!(app.ui.label(&cx, ids!(status)).text().contains(WARNING));
    app.s.doc.add(ShapeKind::Sphere);
    save_reply(&mut cx, &mut app, copy.clone());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Saved {}", copy.display()));
    app.s.doc.add(ShapeKind::Box);
    app.save(&mut cx);
    wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&copy).unwrap().items(), app.s.doc.items());
    assert!(!app.s.doc.is_modified());
}

#[cfg(unix)]
#[test]
fn creating_a_dangling_links_target_keeps_its_real_path_leased() {
    for save_as in [true, false] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let dir = std::env::temp_dir().join(format!("solid-dangling-lease-{}-{save_as}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("target.solid");
        let alias = dir.join("first.solid");
        std::os::unix::fs::symlink("second.solid", &alias).unwrap();
        std::os::unix::fs::symlink(&path, dir.join("second.solid")).unwrap();
        if !save_as {
            app.read_document(&mut cx, alias.clone(), true, false);
            wait_for_file(&mut cx, &mut app);
        }
        app.s.doc.add(ShapeKind::Sphere);
        if save_as { save_reply(&mut cx, &mut app, alias.clone()); }
        else { app.save(&mut cx); wait_for_file(&mut cx, &mut app); }
        assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
        assert!(matches!(disk::claim(&path, None, false).unwrap(), disk::OpenClaim::Elsewhere),
            "the new target can be opened without a warning");
        assert!(alias.is_symlink());
        app.new_document(&mut cx);
        assert!(matches!(disk::claim(&path, None, false).unwrap(), disk::OpenClaim::Held(_)));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn changed_file_offers_overwrite_another_name_or_confirmed_reload() {
    for action in ["overwrite", "copy", "reload"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("solid-save-choices-{}-{action}.solid", std::process::id()));
        let copy = path.with_extension("copy.solid");
        let mut other = Document::new();
        other.save(&path).unwrap();
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        app.s.doc.add(ShapeKind::Sphere);
        other.add(ShapeKind::Box);
        other.save(&path).unwrap();
        app.save(&mut cx);
        wait_for_file(&mut cx, &mut app);
        assert!(app.ui.view(&cx, ids!(save_conflict)).visible(), "missing recovery choices");
        match action {
            "overwrite" => {
                press(&mut cx, &mut app, ids!(overwrite_file));
                wait_for_file(&mut cx, &mut app);
                assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
            }
            "copy" => {
                press(&mut cx, &mut app, ids!(conflict_save_as));
                app.ui.text_input(&cx, ids!(conflict_name)).set_text(&mut cx, &copy.to_string_lossy());
                press(&mut cx, &mut app, ids!(save_copy));
                wait_for_file(&mut cx, &mut app);
                assert_eq!(Document::open(&copy).unwrap().items(), app.s.doc.items());
                assert_eq!(Document::open(&path).unwrap().items(), other.items());
                std::fs::remove_file(copy).unwrap();
            }
            _ => {
                press(&mut cx, &mut app, ids!(reload_file));
                assert!(app.s.file.is_none() && app.s.doc.is_modified());
                assert!(app.ui.label(&cx, ids!(status)).text().contains("again"));
                press(&mut cx, &mut app, ids!(reload_file));
                wait_for_file(&mut cx, &mut app);
                assert_eq!(app.s.doc.items(), other.items());
            }
        }
        assert!(!app.ui.view(&cx, ids!(save_conflict)).visible());
        assert!(!app.s.doc.is_modified());
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn a_second_disk_change_needs_a_fresh_overwrite_and_failed_reload_keeps_edits() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let path = std::env::temp_dir().join(format!("solid-second-conflict-{}.solid", std::process::id()));
    app.s.path = Some(path.clone());
    app.s.doc.add(ShapeKind::Sphere);
    std::fs::write(&path, b"first arrival").unwrap();
    app.save(&mut cx);
    wait_for_file(&mut cx, &mut app);
    std::fs::write(&path, b"another writer").unwrap();
    press(&mut cx, &mut app, ids!(overwrite_file));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(std::fs::read(&path).unwrap(), b"another writer");
    assert!(app.ui.view(&cx, ids!(save_conflict)).visible());
    press(&mut cx, &mut app, ids!(reload_file));
    press(&mut cx, &mut app, ids!(reload_file));
    wait_for_file(&mut cx, &mut app);
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not open"));
    assert!(app.s.doc.is_modified());
    assert_eq!(app.s.doc.items()[0].name, "Sphere 1");
    press(&mut cx, &mut app, ids!(overwrite_file));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    assert!(!app.s.doc.is_modified());
    std::fs::remove_file(path).unwrap();
}
