use super::*;
use crate::tests::{wait_for_file, widget_tree_without_a_window};
use std::{
    fs,
    ops::Deref,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

pub(crate) struct Temp(PathBuf);
impl Temp {
    pub(crate) fn new() -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "solid-working-files-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Deref for Temp {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        settle_recent();
        fs::remove_dir_all(&self.0).unwrap();
    }
}

thread_local! {
    /// Recent threads that shutdown let go; a test lets them finish before it looks.
    pub(super) static DETACHED_RECENT: std::cell::RefCell<Vec<JoinHandle<()>>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn settle_recent() {
    // A registry's Temp can drop while the thread's locals are being destroyed.
    for worker in DETACHED_RECENT.try_with(|d| std::mem::take(&mut *d.borrow_mut())).unwrap_or_default() {
        let _ = worker.join();
    }
}

fn start(root: &Path) -> (Cx, App) {
    let (cx, mut app) = widget_tree_without_a_window();
    app.files = Some(Files::start(root.to_owned(), Timer::empty()).unwrap());
    (cx, app)
}
fn until(cx: &mut Cx, app: &mut App, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + crate::worker_failures::GATE_WAIT;
    while !done(app) {
        app.file_notifications(cx);
        assert!(
            Instant::now() < end,
            "the working files did not reach the awaited state; status: {}",
            app.ui.label(cx, ids!(status)).text()
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn tick(cx: &mut Cx, app: &mut App) {
    app.files.as_mut().unwrap().snapshot(&app.s);
    until(cx, app, |a| a.files.as_ref().unwrap().busy.is_none());
}
fn orphan(app: &mut App) {
    app.files.take().unwrap().finish(false, true);
    settle_recent();
}
fn copies(root: &Path) -> Vec<PathBuf> {
    fs::read_dir(root.join("recovery"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("document.solid"))
        .filter(|p| p.is_file())
        .collect()
}

#[test]
fn an_unreadable_native_file_still_offers_its_recovery_under_a_step_suffix() {
    for suffix in ["solid", "step", "STP"] {
        let root = Temp::new();
        let other = root.join("other.solid");
        Document::new().save(&other).unwrap();
        let (mut cx, mut reader) = start(&root);
        reader.open_from(&mut cx, other.clone());
        wait_for_file(&mut cx, &mut reader);

        let original = root.join(format!("part.{suffix}"));
        Document::new().save(&original).unwrap();
        let (mut writer_cx, mut writer) = start(&root);
        writer.open_from(&mut writer_cx, original.clone());
        wait_for_file(&mut writer_cx, &mut writer);
        writer.s.doc.add(ShapeKind::Cone);
        let latest = writer.s.doc.to_json();
        tick(&mut writer_cx, &mut writer);
        orphan(&mut writer);
        drop(writer);
        if suffix == "STP" {
            fs::write(&original, "{ damaged native file").unwrap();
            // Only a newer recovery copy is offered when the original still exists.
            fs::File::open(&original).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        } else {
            fs::remove_file(&original).unwrap();
        }

        let scan = reader.files.as_ref().unwrap().scan;
        reader.open_from(&mut cx, original.clone());
        wait_for_file(&mut cx, &mut reader);
        assert_eq!(reader.s.path.as_ref(), Some(&other));
        assert!(reader.files.as_ref().unwrap().scan > scan, "No recovery scan for {suffix}");
        until(&mut cx, &mut reader, |a| !a.files.as_ref().unwrap().offers.is_empty());
        reader.command(&mut cx, Command::Discard(Discard::Recover));
        wait_for_file(&mut cx, &mut reader);
        assert_eq!(reader.s.path.as_ref(), Some(&original));
        assert_eq!(reader.s.doc.to_json(), latest);
        orphan(&mut reader);
    }
}

#[test]
fn recovered_untitled_save_uses_the_picker_reply_and_retires_only_after_publication() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Cylinder);
    let text = app.s.doc.to_json();
    tick(&mut cx, &mut app);
    orphan(&mut app);
    let (mut cx, mut app) = start(&root);
    app.scan_first_files();
    until(&mut cx, &mut app, |a| {
        !a.files.as_ref().unwrap().offers.is_empty()
    });
    assert!(app.command(&mut cx, Command::Discard(Discard::Recover)));
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.path.is_none() && app.s.doc.is_modified());
    assert_eq!(app.s.doc.to_json(), text);
    app.command(&mut cx, Command::Save);
    assert!(matches!(app.s.asked, Some(Asked::Save)));
    app.handle_actions(
        &mut cx,
        &[Box::new(FileDialogAction::SaveFileSelected {
            id: id!(dialog),
            path: root.join("named"),
        })],
    );
    wait_for_file(&mut cx, &mut app);
    let dest = root.join("named.solid");
    assert_eq!(fs::read_to_string(&dest).unwrap(), text);
    assert_eq!(app.s.path, Some(dest.clone()));
    assert!(!app.s.doc.is_modified());
    until(&mut cx, &mut app, |_| copies(&root).is_empty());
    orphan(&mut app);
    assert_eq!(
        recent::update(&root, recent::Change::List).unwrap()[0].path,
        dest
    );
}

#[test]
fn recovery_preserves_the_original_save_guard_and_cancelled_or_failed_operations() {
    let root = Temp::new();
    let path = root.join("part.solid");
    Document::new().save(&path).unwrap();
    let (mut cx, mut app) = start(&root);
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    app.s.doc.add(ShapeKind::Cone);
    tick(&mut cx, &mut app);
    app.open_from(&mut cx, root.join("missing.solid"));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(copies(&root).len(), 1);
    orphan(&mut app);
    drop(app);
    fs::write(&path, "Changed outside Solid").unwrap();
    let (mut cx, mut app) = start(&root);
    app.scan_first_files();
    until(&mut cx, &mut app, |a| {
        !a.files.as_ref().unwrap().offers.is_empty()
    });
    app.command(&mut cx, Command::Discard(Discard::Recover));
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.is_modified());
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    assert!(app
        .ui
        .label(&cx, ids!(status))
        .text()
        .contains("changed on disk"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "Changed outside Solid");
    app.command(&mut cx, Command::SaveAs);
    app.handle_actions(
        &mut cx,
        &[Box::new(FileDialogAction::SaveFileCancelled {
            id: id!(dialog),
        })],
    );
    assert!(app.s.doc.is_modified() && copies(&root).len() == 1);
    orphan(&mut app);
}

#[test]
fn rebuilds_and_selection_do_not_write_and_undo_to_clean_suspends_the_old_offer() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    tick(&mut cx, &mut app);
    assert!(copies(&root).is_empty());
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.doc.rename(id, "Final edit before idle");
    tick(&mut cx, &mut app);
    let copy = copies(&root).pop().unwrap();
    let written = fs::metadata(&copy).unwrap().modified().unwrap();
    let ticket = app.files.as_ref().unwrap().ticket;
    app.command(&mut cx, Command::Pick(Some(id), false));
    app.document_changed(&mut cx);
    app.take_built(&mut cx);
    tick(&mut cx, &mut app);
    assert_eq!(app.files.as_ref().unwrap().ticket, ticket);
    assert_eq!(fs::metadata(&copy).unwrap().modified().unwrap(), written);
    assert_eq!(
        Document::open(&copy).unwrap().item(id).unwrap().name,
        "Final edit before idle"
    );
    while app.s.doc.undo() {}
    tick(&mut cx, &mut app);
    assert!(copy.exists());
    orphan(&mut app);
    assert!(recovery::offers(&root, None).unwrap().offers.is_empty());
}

#[test]
fn a_failed_copy_warns_once_retries_and_keeps_the_window_editable() {
    let root = Temp::new();
    let data = root.join("blocked");
    fs::write(&data, "keep").unwrap();
    let (mut cx, mut app) = start(&data);
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    tick(&mut cx, &mut app);
    assert!(app
        .ui
        .label(&cx, ids!(status))
        .text()
        .contains("Could not write the recovery copy"));
    app.command(&mut cx, Command::Add(ShapeKind::Cylinder));
    let next = app.ui.label(&cx, ids!(status)).text();
    tick(&mut cx, &mut app);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), next);
    fs::remove_file(&data).unwrap();
    tick(&mut cx, &mut app);
    assert_eq!(Document::open(&copies(&data)[0]).unwrap().items().len(), 2);
    orphan(&mut app);
}

#[test]
fn a_recent_list_that_cannot_be_written_is_reported_once_until_it_works_again() {
    let root = Temp::new();
    fs::create_dir(root.join("recent.lock")).unwrap(); // the list can never be written
    let (jobs, answers) = (channel(), channel());
    let worker = {
        let root = root.to_path_buf();
        let (receive, send) = (jobs.1, answers.0);
        std::thread::spawn(move || run_recent(root, receive, send))
    };
    for name in ["one.solid", "two.solid"] {
        jobs.0.send(Work::Remember(root.join(name))).unwrap();
    }
    jobs.0.send(Work::RecentList).unwrap();
    let failed = |replies: &[Reply]| -> Vec<String> {
        replies.iter().filter_map(|r| match r { Reply::RecentFailed(m) => Some(m.clone()), _ => None }).collect()
    };
    let mut replies = vec![answers.1.recv().unwrap(), answers.1.recv().unwrap()];
    assert!(matches!(replies[1], Reply::Recent(..)), "the list request was not answered");
    assert_eq!(failed(&replies), ["Could not add one.solid to Recent. invalid Recent lock file"]);
    fs::remove_dir(root.join("recent.lock")).unwrap();
    jobs.0.send(Work::Remember(root.join("three.solid"))).unwrap();
    replies.push(answers.1.recv().unwrap());
    assert!(matches!(replies[2], Reply::Recent(..)), "the list did not work again");
    fs::remove_file(root.join("recent.lock")).unwrap();
    fs::create_dir(root.join("recent.lock")).unwrap();
    jobs.0.send(Work::Remember(root.join("four.solid"))).unwrap();
    drop(jobs.0);
    worker.join().unwrap();
    replies.extend(answers.1.try_iter());
    assert_eq!(failed(&replies[3..]), ["Could not add four.solid to Recent. invalid Recent lock file"]);

    // The window shows it in the status line.
    let data = Temp::new();
    fs::create_dir(data.join("recent.lock")).unwrap();
    let (mut cx, mut app) = start(&data);
    app.files.as_ref().unwrap().queue(Work::Remember(data.join("part.solid")));
    let end = Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.ui.label(&cx, ids!(status)).text().contains("Could not add part.solid to Recent") {
        assert!(Instant::now() < end, "no Recent failure in the status: {}", app.ui.label(&cx, ids!(status)).text());
        app.file_notifications(&mut cx);
        std::thread::sleep(Duration::from_millis(2));
    }
    orphan(&mut app);
}

#[test]
fn a_save_acknowledging_an_older_revision_keeps_later_edits_at_the_new_destination() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Cone);
    tick(&mut cx, &mut app);
    let old = copies(&root).pop().unwrap();
    let path = root.join("part.solid");
    app.write_document(&mut cx, path.clone(), WriteMode::CreateNew, SaveRequest::SaveAs);
    app.s.doc.add(ShapeKind::Box);
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.is_modified());
    until(&mut cx, &mut app, |a| {
        a.files.as_ref().unwrap().busy.is_none()
    });
    orphan(&mut app);
    assert!(!old.exists());
    let offers = recovery::offers(&root, None).unwrap().offers;
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].original.as_ref(), Some(&path));
    let (doc, baseline) = offers[0].claim().unwrap().read().unwrap();
    assert_eq!(doc.items().len(), 2);
    assert!(baseline.unwrap().matches(&path));
}

#[test]
fn window_tests_leave_inherited_working_files_alone() {
    const CHILD: &str = "SOLID_TEST_INHERITED_DATA";
    if std::env::var_os(CHILD).is_some() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.start_working_files(&mut cx);
        assert!(app.files.is_none(), "test window opened the inherited data directory");
        return;
    }
    let root = Temp::new();
    crate::tests::run_test_in_child("working_files::tests::window_tests_leave_inherited_working_files_alone",
        std::process::Command::new(std::env::current_exe().unwrap()).env(CHILD, "1").env("SOLID_DATA_DIR", &*root));
    assert_eq!(fs::read_dir(&*root).unwrap().count(), 0);
}

#[test]
fn remote_defaults_never_enable_personal_storage() {
    assert!(recovery::data_dir(true, None).is_none());
    assert!(recovery::data_dir(true, Some("".into())).is_none());
    let tmp = Temp::new();
    assert_eq!(
        recovery::data_dir(true, Some(tmp.as_os_str().to_owned())).as_deref(),
        Some(&*tmp)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_normal_mac_launch_uses_application_support_and_an_override_wins() {
    let expected = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support/Solid"));
    assert_eq!(recovery::data_dir(false, None), expected);
    let private = Temp::new();
    assert_eq!(
        recovery::data_dir(false, Some(private.as_os_str().to_owned())).as_deref(),
        Some(&*private)
    );
}

#[test]
fn an_in_progress_chain_recovers_its_completed_segments_without_committing_the_live_sketch() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    let drawing = &mut app.s.editor.as_mut().unwrap().drawing;
    drawing.choose(SketchTool::Path);
    for point in [[0., 0.], [5., 0.], [5., 4.]] {
        drawing.place(
            point,
            0.01,
            sketch_tools::Placement {
                point: None,
                free: true,
            },
        );
    }
    let live = app.s.doc.to_json();
    tick(&mut cx, &mut app);
    assert_eq!(app.s.doc.to_json(), live);
    assert!(app.s.editor.as_ref().unwrap().drawing.in_progress());
    let copy = Document::open(&copies(&root)[0]).unwrap();
    assert_eq!(copy.sketch_paths(id).iter().map(Vec::len).sum::<usize>(), 2);
    orphan(&mut app);
}

#[test]
fn a_recovered_planned_path_never_replaces_a_file_that_appeared_during_the_outage() {
    let root = Temp::new();
    let path = root.join("planned.solid");
    let (mut cx, mut app) = start(&root);
    app.read_document(&mut cx, path.clone(), true, None);
    wait_for_file(&mut cx, &mut app);
    app.s.doc.add(ShapeKind::Box);
    tick(&mut cx, &mut app);
    orphan(&mut app);
    fs::write(&path, "another document").unwrap();
    let (mut cx, mut app) = start(&root);
    app.scan_first_files();
    until(&mut cx, &mut app, |a| {
        !a.files.as_ref().unwrap().offers.is_empty()
    });
    app.command(&mut cx, Command::Discard(Discard::Recover));
    wait_for_file(&mut cx, &mut app);
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    assert!(app
        .ui
        .label(&cx, ids!(status))
        .text()
        .contains("appeared on disk"));
    assert!(app.s.doc.is_modified());
    assert_eq!(fs::read(&path).unwrap(), b"another document");
    orphan(&mut app);
}

#[test]
fn new_needs_confirmation_and_retires_only_its_own_copy() {
    let root = Temp::new();
    let (mut cx, mut first) = start(&root);
    first.s.doc.add(ShapeKind::Sphere);
    tick(&mut cx, &mut first);
    let other = copies(&root).pop().unwrap();
    orphan(&mut first);
    let (mut cx, mut current) = start(&root);
    current.s.doc.add(ShapeKind::Box);
    tick(&mut cx, &mut current);
    let new = Command::Discard(Discard::New);
    assert!(!current.command(&mut cx, new));
    current.command(&mut cx, Command::Fit);
    assert!(!current.command(&mut cx, new));
    assert_eq!(copies(&root).len(), 2);
    assert!(current.command(&mut cx, new));
    assert!(!current.s.is_modified());
    until(&mut cx, &mut current, |_| copies(&root) == [other.clone()]);
    orphan(&mut current);
    assert_eq!(Document::open(&other).unwrap().items()[0].name, "Sphere 1");
}

#[cfg(unix)]
#[test]
fn recovery_remembers_the_planned_target_of_a_dangling_link() {
    for retarget in [false, true] {
        let root = Temp::new();
        let link = root.join("planned.solid");
        let target = root.join("target.solid");
        let other = root.join("other.solid");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let (mut cx, mut app) = start(&root);
        app.read_document(&mut cx, link.clone(), true, None);
        wait_for_file(&mut cx, &mut app);
        app.s.doc.add(ShapeKind::Box);
        tick(&mut cx, &mut app);
        orphan(&mut app);
        drop(app);
        if retarget {
            fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(&other, &link).unwrap();
        }
        let (mut cx, mut app) = start(&root);
        app.scan_first_files();
        until(&mut cx, &mut app, |a| !a.files.as_ref().unwrap().offers.is_empty());
        app.command(&mut cx, Command::Discard(Discard::Recover));
        wait_for_file(&mut cx, &mut app);
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        assert!(link.is_symlink());
        assert!(!other.exists());
        assert_eq!(app.s.doc.is_modified(), retarget);
        if retarget {
            assert!(!target.exists() && app.s.save_conflict.is_some());
        } else {
            assert_eq!(Document::open(&target).unwrap().items()[0].name, "Box 1");
        }
        orphan(&mut app);
    }
}

fn shutdown_with_failed_save(start_save: impl FnOnce(&mut Cx, &mut App, PathBuf)) {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    tick(&mut cx, &mut app);
    let copy = copies(&root).pop().unwrap();
    let bytes = fs::read(&copy).unwrap();
    start_save(&mut cx, &mut app, root.join("part.solid"));
    app.clean_close = true;
    app.handle_event(&mut cx, &Event::Shutdown);
    assert!(app.s.is_modified());
    assert_eq!(copies(&root), [copy.clone()]);
    assert_eq!(fs::read(copy).unwrap(), bytes);
}

#[test]
fn shutdown_keeps_the_recovery_copy_after_a_write_error() {
    shutdown_with_failed_save(|cx, app, path| {
        app.save_to(cx, path.join("absent-parent/part.solid"));
    });
}

#[test]
fn shutdown_keeps_the_recovery_copy_after_a_file_worker_panic() {
    shutdown_with_failed_save(|cx, app, path| {
        app.start_file(cx, path, FileOperation::Save, |_| panic!("injected save panic"));
    });
}

#[test]
fn shutdown_keeps_the_recovery_copy_after_disconnection() {
    shutdown_with_failed_save(|_, app, path| {
        let (sender, receive) = channel();
        drop(sender);
        app.s.file = Some(PendingFile { path, receive, operation: FileOperation::Save });
    });
}

#[test]
fn shutdown_keeps_the_recovery_copy_when_save_needs_another_decision() {
    shutdown_with_failed_save(|cx, app, path| {
        fs::write(&path, b"another file").unwrap();
        app.save_to(cx, path);
    });
}

#[test]
fn shutdown_acknowledges_only_the_revision_that_reached_disk() {
    for edited in [false, true] {
        let root = Temp::new();
        let (mut cx, mut app) = start(&root);
        app.s.doc.add(ShapeKind::Cone);
        tick(&mut cx, &mut app);
        let path = root.join("part.solid");
        app.save_to(&mut cx, path.clone());
        if edited {
            app.s.doc.add(ShapeKind::Box);
        }
        app.clean_close = true;
        app.handle_event(&mut cx, &Event::Shutdown);
        assert_eq!(Document::open(&path).unwrap().items().len(), 1);
        assert_eq!(app.s.path.as_ref(), Some(&path));
        assert_eq!(app.s.doc.is_modified(), edited);
        if edited {
            let offers = recovery::offers(&root, None).unwrap().offers;
            assert_eq!(offers.len(), 1);
            assert_eq!(offers[0].original.as_deref(), Some(path.as_path()));
            assert_eq!(offers[0].claim().unwrap().read().unwrap().0.items().len(), 2);
        } else {
            assert!(copies(&root).is_empty());
        }
    }
}

#[test]
fn shutdown_waits_for_the_last_recovery_copy_behind_a_slow_queue() {
    let root = Temp::new();
    // An orphaned copy that another window is reading for 4 s: the worker's Discard
    // of it waits for that window, ahead of the final recovery copy in its queue.
    let mut orphaned = None;
    recovery::Record::snapshot(&mut orphaned, &root, None, None, None, Document::new()).unwrap();
    drop(orphaned);
    let offer = recovery::offers(&root, None).unwrap().offers.pop().unwrap();
    let owner = fs::read_dir(root.join("recovery")).unwrap().next().unwrap().unwrap().path().join("owner");
    let reading = fs::File::open(owner).unwrap();
    reading.lock_shared().unwrap();
    let holder = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        drop(reading);
    });
    let (mut cx, mut app) = start(&root);
    app.files.as_ref().unwrap().queue(Work::Discard(offer));
    app.s.doc.add(ShapeKind::Box);
    app.handle_event(&mut cx, &Event::Shutdown);
    let written = copies(&root);
    assert_eq!(written.len(), 1, "shutdown returned before the recovery copy was written");
    assert_eq!(Document::open(&written[0]).unwrap().items(), app.s.doc.items());
    holder.join().unwrap();
}

/// Another live copy of Solid that keeps `recent.lock` until `release` tells it to let go (or
/// the test ends and closes its stdin). In the child process (started by `test`) this holds
/// the lock and never returns.
fn recent_held_elsewhere(test: &str, root: &Path) -> std::process::Child {
    const HOLDER: &str = "SOLID_TEST_RECENT_HOLDER";
    if let Some(root) = std::env::var_os(HOLDER) {
        let root = PathBuf::from(root);
        let lock = fs::File::create(root.join("recent.lock")).unwrap();
        lock.lock().unwrap();
        fs::write(root.join("holder-ready"), []).unwrap();
        let _ = std::io::Read::read(&mut std::io::stdin(), &mut [0]);
        std::process::exit(0);
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test]).env(HOLDER, root)
        .stdin(std::process::Stdio::piped()).spawn().unwrap();
    let end = Instant::now() + crate::worker_failures::GATE_WAIT;
    while !root.join("holder-ready").exists() {
        assert!(child.try_wait().unwrap().is_none() && Instant::now() < end, "the holder did not start");
        std::thread::sleep(Duration::from_millis(10));
    }
    child
}

/// End the holder, then wait for the Recent update it held up, so nothing writes
/// into the test's folder after it is removed.
fn release(mut holder: std::process::Child, root: &Path, remembered: &Path) {
    std::io::Write::write_all(holder.stdin.as_mut().unwrap(), b"x").unwrap();
    assert!(holder.wait().unwrap().success());
    let end = Instant::now() + crate::worker_failures::GATE_WAIT;
    while !recent::update(root, recent::Change::List).unwrap().iter().any(|e| e.path == remembered) {
        assert!(Instant::now() < end, "the held Recent update was not applied");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_held_recent_list_does_not_delay_a_recovery_copy() {
    let root = Temp::new();
    let mut holder = recent_held_elsewhere("working_files::tests::a_held_recent_list_does_not_delay_a_recovery_copy", &root);
    let (mut cx, mut app) = start(&root);
    let opened = root.join("opened.solid");
    app.files.as_ref().unwrap().queue(Work::Remember(opened.clone()));
    app.s.doc.add(ShapeKind::Box);
    app.files.as_mut().unwrap().snapshot(&app.s);
    // The holder keeps the list until it is told to let go, below: the copy is written
    // while it still holds it.
    let end = Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.files.as_ref().unwrap().busy.is_some() {
        app.file_notifications(&mut cx);
        assert!(Instant::now() < end, "the recovery copy was not written while the Recent list was held");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(copies(&root).len(), 1);
    assert!(holder.try_wait().unwrap().is_none(), "the Recent list's holder let go before the copy was written");
    release(holder, &root, &opened);
    orphan(&mut app);
}

#[test]
fn quit_of_a_saved_document_does_not_wait_for_a_held_recent_list() {
    let root = Temp::new();
    let mut holder = recent_held_elsewhere("working_files::tests::quit_of_a_saved_document_does_not_wait_for_a_held_recent_list", &root);
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    let path = root.join("part.solid");
    app.save_to(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app); // queues Remember, which waits for the list
    assert!(!app.s.doc.is_modified());
    app.handle_event(&mut cx, &Event::Shutdown);
    assert!(holder.try_wait().unwrap().is_none(), "Quit waited for the Recent list's holder to end");
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    release(holder, &root, &path);
}

#[test]
fn a_second_quit_during_a_save_that_never_replies_ends_at_once_and_keeps_the_copy() {
    // The writer is alive and never answers. Only the person can end the wait (N-078).
    let (sender, receive) = channel();
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    tick(&mut cx, &mut app);
    let copy = copies(&root).pop().unwrap();
    let bytes = fs::read(&copy).unwrap();
    app.s.file = Some(PendingFile { path: root.join("part.solid"), receive, operation: FileOperation::Save });
    let quit = |cx: &mut Cx, app: &mut App| {
        let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
        app.handle_event(cx, &event);
        let Event::QuitRequested(request) = event else { unreachable!() };
        request.handled.get()
    };
    assert!(quit(&mut cx, &mut app), "the first Quit did not wait for the file");
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Solid will close when the file is written"));
    assert!(!quit(&mut cx, &mut app), "the second Quit was held");
    app.handle_event(&mut cx, &Event::Shutdown);
    assert!(app.s.is_modified());
    assert_eq!(copies(&root), [copy.clone()]);
    assert_eq!(fs::read(copy).unwrap(), bytes);
    drop(sender);
}

// Review E, S2/F4: the reviewer's probe, changed to ruling 6. A Quit or a close held by a
// Save brings the recovery copy up to date at once; a second Quit ends at once and the copy
// with the newest edit is already there.
#[test]
fn a_held_quit_or_close_brings_the_recovery_copy_up_to_date_and_a_second_quit_keeps_it() {
    for by_close in [false, true] {
        let (sender, receive) = channel();
        let root = Temp::new();
        let (mut cx, mut app) = start(&root);
        app.s.doc.add(ShapeKind::Box); // edit A, in the recovery copy
        tick(&mut cx, &mut app);
        app.s.doc.add(ShapeKind::Sphere); // edit B, newer than the copy
        let newest = app.s.doc.items().to_vec();
        let holds_newest = |root: &Path| copies(root).iter()
            .any(|c| Document::open(c).is_ok_and(|d| d.items() == newest));
        assert!(!holds_newest(&root));
        // A Save that does not answer.
        app.s.file = Some(PendingFile { path: root.join("part.solid"), receive, operation: FileOperation::Save });
        let quit = |cx: &mut Cx, app: &mut App| {
            let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
            app.handle_event(cx, &event);
            let Event::QuitRequested(request) = event else { unreachable!() };
            request.handled.get()
        };
        if by_close {
            assert!(!app.request_window_close(&mut cx), "the close did not wait for the file");
        } else {
            assert!(quit(&mut cx, &mut app), "the first Quit did not wait for the file");
        }
        let end = Instant::now() + crate::worker_failures::GATE_WAIT;
        while !holds_newest(&root) {
            assert!(Instant::now() < end, "the held Quit did not bring the recovery copy up to date");
            app.file_notifications(&mut cx);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(app.s.file.is_some(), "the Save was answered");
        assert!(!quit(&mut cx, &mut app), "the second Quit was held");
        app.handle_event(&mut cx, &Event::Shutdown);
        assert!(holds_newest(&root), "the newest edit is in neither the file nor a recovery copy at exit");
        drop(sender);
        settle_recent();
    }
}

#[test]
fn open_import_and_reload_retire_the_old_copy_only_after_the_replacement_arrives() {
    for kind in [Discard::Open, Discard::Import, Discard::Reload] {
        let root = Temp::new();
        let (mut cx, mut app) = start(&root);
        app.s.doc.add(ShapeKind::Box);
        tick(&mut cx, &mut app);
        let old = copies(&root).pop().unwrap();
        let path = root.join(if kind == Discard::Import { "other.stp" } else { "other.solid" });
        for readable in [false, true] {
            if readable {
                if kind == Discard::Import {
                    fs::write(&path, include_bytes!("../../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp")).unwrap();
                } else {
                    Document::new().save(&path).unwrap();
                }
            }
            if kind == Discard::Reload {
                app.s.save_conflict = Some((path.clone(), Err("changed on disk".into())));
            }
            let cmd = Command::Discard(kind);
            assert!(!app.command(&mut cx, cmd));
            assert!(old.exists());
            if kind != Discard::Reload {
                app.s.asked = Some(Asked::OpenSelected(path.clone()));
            }
            assert!(app.command(&mut cx, cmd));
            wait_for_file(&mut cx, &mut app);
            if readable {
                until(&mut cx, &mut app, |_| !old.exists());
            } else {
                assert_eq!(Document::open(&old).unwrap().items(), app.s.doc.items());
            }
        }
        orphan(&mut app);
    }
}
