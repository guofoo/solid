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
        for first in ["open", "save-as", "busy-gate", "busy-open-held"] {
            let dir = std::env::temp_dir().join(format!("solid-broken-registry-{}-{first}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            let registry = dir.join("solid-open-documents");
            if first.starts_with("busy-") { std::fs::create_dir(&registry).unwrap(); }
            else { std::fs::write(&registry, b"leave this alone").unwrap(); }
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "disk::window_tests::registry_failure_allows_open_save_as_and_save_and_warns_once"])
                .env(CHILD, first).env("TMPDIR", &dir).env("SOLID_LOCK_DIR", &registry).status().unwrap();
            if !first.starts_with("busy-") { assert_eq!(std::fs::read(&registry).unwrap(), b"leave this alone"); }
            std::fs::remove_dir_all(dir).unwrap();
            assert!(result.success(), "{first}");
        }
        return;
    }
    disk::Registry::use_parent_directory();
    let (mut cx, mut app) = widget_tree_without_a_window();
    let path = std::env::temp_dir().join("original.solid");
    let copy = path.with_file_name("copy.solid");
    let mut original = Document::new();
    original.add(ShapeKind::Cylinder);
    original.save(&path).unwrap();
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let scenario = std::env::var(CHILD).unwrap();
    let _other = (scenario == "busy-open-held").then(|| disk::claim(&path, None, false).unwrap());
    let gate = if scenario.starts_with("busy-") {
        let gate = std::fs::File::create(disk::Registry::current().join("gate")).unwrap();
        gate.lock().unwrap();
        Some(std::thread::spawn(move || {
            let _ = wait.recv_timeout(std::time::Duration::from_secs(8));
            drop(gate);
        }))
    } else { None };
    if scenario == "open" || scenario == "busy-open-held" {
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.doc.items(), original.items());
    } else {
        app.s.doc.add(ShapeKind::Cylinder);
        save_reply(&mut cx, &mut app, copy.clone());
        assert_eq!(Document::open(&copy).unwrap().items(), app.s.doc.items());
    }
    assert!(app.s.open_document.is_none());
    drop(done);
    if let Some(gate) = gate { gate.join().unwrap(); }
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

#[test]
fn save_goes_on_without_the_lease_while_another_process_holds_the_gate_for_ten_seconds() {
    // The lease is a courtesy (N-053): a busy registry never keeps a person from saving.
    const HOLDER: &str = "SOLID_TEST_GATE_HOLDER";
    if let Some(ready) = std::env::var_os(HOLDER) {
        disk::Registry::use_parent_directory();
        let gate = std::fs::File::create(disk::Registry::current().join("gate")).unwrap();
        gate.lock().unwrap();
        std::fs::write(&ready, []).unwrap();
        std::thread::spawn(|| { let _ = std::io::Read::read(&mut std::io::stdin(), &mut [0]); std::process::exit(0) });
        std::thread::sleep(std::time::Duration::from_secs(10));
        std::process::exit(0);
    }
    let dir = std::env::temp_dir().join(format!("solid-busy-gate-save-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("part.solid");
    Document::new().save(&path).unwrap();
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.open_document.is_some());
    let registry = disk::Registry::current();
    let ready = dir.join("ready");
    let mut holder = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "disk::window_tests::save_goes_on_without_the_lease_while_another_process_holds_the_gate_for_ten_seconds"])
        .env(HOLDER, &ready).env("SOLID_LOCK_DIR", &*registry)
        .stdin(std::process::Stdio::piped()).spawn().unwrap();
    let start = std::time::Instant::now();
    while !ready.exists() {
        assert!(holder.try_wait().unwrap().is_none(), "the gate holder ended early");
        assert!(start.elapsed() < std::time::Duration::from_secs(30));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    app.s.doc.add(ShapeKind::Box);
    let saving = std::time::Instant::now();
    app.save(&mut cx);
    wait_for_file(&mut cx, &mut app);
    let took = saving.elapsed();
    assert!(holder.try_wait().unwrap().is_none(), "Save waited for the gate's holder to end");
    eprintln!("Save with the gate held took {took:?}");
    assert!(took >= std::time::Duration::from_secs(2), "Save did not try the gate first");
    let status = app.ui.label(&cx, ids!(status)).text();
    assert!(status.contains("Cannot tell whether the file is open in another copy of Solid"), "{status}");
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    assert!(!app.s.doc.is_modified());
    std::io::Write::write_all(holder.stdin.as_mut().unwrap(), b"x").unwrap();
    assert!(holder.wait().unwrap().success());
    std::fs::remove_dir_all(dir).unwrap();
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
            app.read_document(&mut cx, alias.clone(), true, None);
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

#[test]
fn open_anyway_does_not_approve_another_held_target_after_a_link_moves() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let dir = std::env::temp_dir().join(format!("solid-open-retarget-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("shortcut.solid");
    let targets = [dir.join("one.solid"), dir.join("two.solid")];
    let _leases = targets.each_ref().map(|p| {
        Document::new().save(p).unwrap();
        let disk::OpenClaim::Held(lease) = disk::claim(p, None, false).unwrap() else { panic!() };
        lease
    });
    std::os::unix::fs::symlink(&targets[0], &path).unwrap();
    app.s.doc.add(ShapeKind::Box);
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert!(app.ui.view(&cx, ids!(open_conflict)).visible());
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&targets[1], &path).unwrap();
    press(&mut cx, &mut app, ids!(open_anyway));
    wait_for_file(&mut cx, &mut app);
    assert!(app.ui.view(&cx, ids!(open_conflict)).visible(), "the second target had no approval");
    assert_eq!(app.s.doc.items()[0].name, "Box 1");
    press(&mut cx, &mut app, ids!(open_anyway));
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.items().is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_hard_link_warns_for_the_current_file_and_releases_the_displaced_inode() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let dir = std::env::temp_dir().join(format!("solid-hardlink-lease-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("part.solid");
    let old = dir.join("before.solid");
    let new = dir.join("after.solid");
    Document::new().save(&path).unwrap();
    std::fs::hard_link(&path, &old).unwrap();
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert!(matches!(disk::claim(&old, None, false).unwrap(), disk::OpenClaim::Elsewhere));
    app.s.doc.add(ShapeKind::Box);
    app.save(&mut cx);
    wait_for_file(&mut cx, &mut app);
    std::fs::hard_link(&path, &new).unwrap();
    assert!(matches!(disk::claim(&new, None, false).unwrap(), disk::OpenClaim::Elsewhere));
    assert!(matches!(disk::claim(&old, None, false).unwrap(), disk::OpenClaim::Held(_)));
    let (mut other_cx, mut other) = widget_tree_without_a_window();
    other.s.doc.add(ShapeKind::Cone);
    save_reply(&mut other_cx, &mut other, new.clone());
    assert!(other.ui.view(&other_cx, ids!(open_conflict)).visible());
    assert_eq!(Document::open(&new).unwrap().items(), app.s.doc.items());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn save_anyway_keeps_a_later_edit_to_the_held_destination() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let path = std::env::temp_dir().join(format!("solid-save-anyway-race-{}.solid", std::process::id()));
    let mut other = Document::new();
    other.save(&path).unwrap();
    let disk::OpenClaim::Held(_held) = disk::claim(&path, None, false).unwrap() else { panic!() };
    app.s.doc.add(ShapeKind::Box);
    save_reply(&mut cx, &mut app, path.clone());
    other.add(ShapeKind::Sphere);
    other.save(&path).unwrap();
    press(&mut cx, &mut app, ids!(open_anyway));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&path).unwrap().items(), other.items());
    assert!(app.s.doc.is_modified() && app.s.path.is_none());
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Choose the destination again"));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn overwrite_and_save_copy_include_the_property_still_being_edited() {
    for copy in [false, true] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("solid-recovery-draft-{}-{copy}.solid", std::process::id()));
        let copy_path = path.with_extension("copy.solid");
        app.s.path = Some(path.clone());
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        std::fs::write(&path, b"another file").unwrap();
        app.save(&mut cx);
        wait_for_file(&mut cx, &mut app);
        if copy {
            press(&mut cx, &mut app, ids!(conflict_save_as));
            app.ui.text_input(&cx, ids!(conflict_name)).set_text(&mut cx, &copy_path.to_string_lossy());
        }
        app.ui.text_input(&cx, ids!(param0)).set_text(&mut cx, "71");
        press(&mut cx, &mut app, if copy { ids!(save_copy) } else { ids!(overwrite_file) });
        wait_for_file(&mut cx, &mut app);
        let saved = Document::open(if copy { &copy_path } else { &path }).unwrap();
        assert!(saved.to_json().contains(r#""width": 71.0"#), "saved the previous Width");
        if copy { std::fs::remove_file(copy_path).unwrap(); }
        std::fs::remove_file(path).unwrap();
    }
}
