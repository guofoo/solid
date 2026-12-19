use super::*;
use crate::tests::{wait_for_file, widget_tree_without_a_window};
use std::{
    fs,
    ops::Deref,
    time::{Duration, Instant},
};

pub(crate) struct Temp(crate::tests::temp_place::TempPlace);
impl Temp {
    pub(crate) fn new() -> Self {
        Self(crate::tests::temp_place::TempPlace::new("working-files"))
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
    }
}

thread_local! {
    /// Recent threads (and recovery workers of a Quit that did not wait) that shutdown let go;
    /// a test lets them finish before it looks.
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
/// approx1 (N-303): a window with working files kept under `root`, for the route by which a
/// document comes back from its recovery copy.
pub(crate) fn window_with_working_files(root: &Path) -> (Cx, App) {
    start(root)
}
/// The window lost with its last change in a recovery copy and never saved.
pub(crate) fn lost_unsaved(cx: &mut Cx, app: &mut App) {
    tick(cx, app);
    orphan(app);
}
/// A fresh window offered the copy, and the copy taken (Recover).
pub(crate) fn recover_offered(cx: &mut Cx, app: &mut App) {
    app.scan_first_files();
    until(cx, app, |a| !a.files.as_ref().unwrap().offers.is_empty());
    assert!(app.command(cx, Command::Discard(Discard::Recover)));
    wait_for_file(cx, app);
}
/// The working files let go at the end of a test.
pub(crate) fn let_go(app: &mut App) {
    orphan(app);
}
/// toolwrap1 (N-383): a window as a person finds it, with working files under `root`: when
/// `offer`, the recovery of `offered` (a saved part, changed and lost) is offered; when `recent`
/// has rows, Recent was pressed and shows them, the first the latest (each a saved part under
/// `root`).
pub(crate) fn window_with_offer_and_recent(root: &Path, offered: &str, offer: bool, recent: &[&str]) -> (Cx, App) {
    if offer {
        let path = root.join(offered);
        Document::new().save(&path).unwrap();
        let (mut cx, mut writer) = start(root);
        writer.open_from(&mut cx, path);
        wait_for_file(&mut cx, &mut writer);
        writer.s.doc.add(ShapeKind::Cone);
        tick(&mut cx, &mut writer);
        orphan(&mut writer);
    }
    let (mut cx, mut app) = start(root);
    app.scan_first_files();
    if offer {
        until(&mut cx, &mut app, |a| !a.files.as_ref().unwrap().offers.is_empty());
    }
    if !recent.is_empty() {
        for name in recent.iter().rev() {
            let path = root.join(name);
            if !path.exists() {
                Document::new().save(&path).unwrap();
            }
            app.files.as_ref().unwrap().queue(Work::Remember(path));
        }
        let uid = app.ui.widget(&cx, ids!(recent_doc)).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
        app.handle_actions(&mut cx, &actions);
        let names: Vec<String> = recent.iter().map(|n| n.to_string()).collect();
        until(&mut cx, &mut app, |a| {
            let files = a.files.as_ref().unwrap();
            let shown: Vec<String> = files.recent.iter().map(|e| e.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
            files.showing_recent && shown == names
        });
    }
    (cx, app)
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
    // Shutdown may discard a Recent update that is still queued.
    until(&mut cx, &mut app, |a| {
        a.files.as_ref().unwrap().recent.first().is_some_and(|entry| entry.path == dest)
    });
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
        std::thread::spawn(move || run_recent(root, receive, send, Default::default()))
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
fn a_second_save_waits_for_confirmation_and_can_write_the_later_revision() {
    let root = Temp::new();
    let path = root.join("part.solid");
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Box);
    fs::write(&path, doc.to_json()).unwrap();
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    app.s.doc.rename(id, "First");
    app.document_changed(&mut cx);
    assert!(app.command(&mut cx, Command::Save));
    assert!(app.s.file.is_some());
    app.s.doc.rename(id, "Second");
    app.document_changed(&mut cx);
    assert!(!app.command(&mut cx, Command::Save));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Saving"));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&path).unwrap().item(id).unwrap().name, "First");
    assert!(app.s.is_modified());
    assert!(app.command(&mut cx, Command::Save));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&path).unwrap().item(id).unwrap().name, "Second");
    assert!(!app.s.is_modified());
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
    // The child runs the test from its start and makes a Temp of its own, which its exit
    // above never removes: it makes it inside this test's folder, which goes with this test.
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test]).env(HOLDER, root).env("TMPDIR", root)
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
    // The update that waited for its turn is given up as Solid ends, and once the holder
    // lets go it is not begun: no working file is left in the data folder (N-088, N13).
    std::io::Write::write_all(holder.stdin.as_mut().unwrap(), b"x").unwrap();
    assert!(holder.wait().unwrap().success());
    settle_recent();
    let names: Vec<_> = fs::read_dir(&*root).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert!(!names.iter().any(|n| n.ends_with(".saving")), "{names:?}");
    assert!(!recent::update(&root, recent::Change::List).unwrap().iter().any(|e| e.path == path));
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
    // The copy asked for at the Quit is confirmed before a second Quit ends at once
    // (review F, finding 1).
    until_said(&mut cx, &mut app, "Your changes are in the recovery copy");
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
        // The window says the copy is written only once it is (review F, finding 1).
        until_said(&mut cx, &mut app, "Your changes are in the recovery copy");
        assert!(holds_newest(&root), "the held Quit did not bring the recovery copy up to date");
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

// Review F, finding 1: the reviewer's probe. An edit, a Save that does not answer, a Quit that
// asks for a recovery copy, a recovery folder that cannot be written. The window must say
// that the copy was not written and what quitting now loses, before a second Quit ends it.
fn native_quit(cx: &mut Cx, app: &mut App) -> bool {
    let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
    app.handle_event(cx, &event);
    let Event::QuitRequested(request) = event else { unreachable!() };
    request.handled.get()
}

/// Makes `dir` unwritable until the guard drops. Only for a folder the test made.
struct ReadOnly(PathBuf);
impl ReadOnly {
    fn new(dir: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o500)).unwrap();
        Self(dir.to_owned())
    }
}
impl Drop for ReadOnly {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

/// A Save that never answers, as one the file-lock registry holds: the Quit waits for it.
fn hold_a_save(app: &mut App, path: PathBuf) -> std::sync::mpsc::Sender<Result<Result<FileResult, String>, solid_worker::Exit>> {
    let (sender, receive) = channel();
    app.s.file = Some(PendingFile { path, receive, operation: FileOperation::Save });
    sender
}

/// Wait until the status says `words`.
fn until_said(cx: &mut Cx, app: &mut App, words: &str) {
    let end = Instant::now() + crate::worker_failures::GATE_WAIT;
    while !status(cx, app).contains(words) {
        app.file_notifications(cx);
        assert!(Instant::now() < end, "the window did not say {words:?}; it says {:?}", status(cx, app));
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Keeps the recovery worker busy until the returned file is dropped: another window reads an
/// orphaned copy, and the worker's Discard of it waits for that window, ahead of anything
/// queued after it.
fn keep_the_recovery_worker_busy(app: &App, root: &Path) -> fs::File {
    let records = |root: &Path| -> Vec<PathBuf> {
        fs::read_dir(root.join("recovery")).into_iter().flatten().map(|e| e.unwrap().path()).collect()
    };
    let before = records(root);
    let mut orphaned = None;
    recovery::Record::snapshot(&mut orphaned, root, None, None, None, Document::new()).unwrap();
    let dir = records(root).into_iter().find(|d| !before.contains(d)).unwrap();
    drop(orphaned);
    // Only the orphan is offered: the window's own record is held by its owner.
    let offer = recovery::offers(root, None).unwrap().offers.into_iter().next().unwrap();
    let reading = fs::File::open(dir.join("owner")).unwrap();
    reading.lock_shared().unwrap();
    app.files.as_ref().unwrap().queue(Work::Discard(offer));
    reading
}

const SAVING: &str = "Saving ... Solid will close when the file is written.";

#[test]
fn a_held_quit_whose_recovery_copy_cannot_be_written_says_so_before_a_second_quit() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box); // edit A, in the recovery copy
    tick(&mut cx, &mut app);
    let copy = copies(&root).pop().unwrap();
    let record = copy.parent().unwrap().to_owned();
    app.s.doc.add(ShapeKind::Sphere); // edit B, which only a new copy would keep
    let blocked = ReadOnly::new(&record);
    let sender = hold_a_save(&mut app, root.join("part.solid"));
    assert!(native_quit(&mut cx, &mut app), "the first Quit did not wait for the file");
    until(&mut cx, &mut app, |a| a.files.as_ref().unwrap().busy.is_none());
    let said = status(&cx, &app);
    assert!(
        said.starts_with(&format!("{SAVING} Could not write the recovery copy: "))
            && said.ends_with(". Quitting now loses the changes since the last recovery copy. Quit again to close without waiting"),
        "{said}"
    );
    assert!(said.contains("Permission denied"), "the reason the system gave is missing: {said}");
    assert!(!said.contains("is kept") && !said.contains("are in the recovery copy"), "{said}");
    // The person has been told: a second Quit ends, and nothing says the copy is kept.
    assert!(!native_quit(&mut cx, &mut app), "the second Quit was held");
    let note = app.closed_without_waiting(&root.join("part.solid"));
    assert!(note.contains("could not be written (") && note.ends_with("and quitting lost the changes since the last recovery copy"), "{note}");
    assert!(!note.contains("is kept"), "{note}");
    app.handle_event(&mut cx, &Event::Shutdown);
    drop(blocked);
    // What the window said is what is on disk: the copy before edit B, and no other.
    assert_eq!(copies(&root), [copy.clone()]);
    assert_eq!(Document::open(&copy).unwrap().items().len(), 1);
    drop(sender);
}

#[test]
fn a_held_quit_of_a_never_saved_document_without_a_usable_data_folder_says_it_loses_the_document() {
    let root = Temp::new();
    let data = root.join("blocked");
    fs::write(&data, "keep").unwrap(); // the data folder is a file: no copy can be made
    let (mut cx, mut app) = start(&data);
    app.s.doc.add(ShapeKind::Box);
    let sender = hold_a_save(&mut app, root.join("part.solid"));
    assert!(native_quit(&mut cx, &mut app));
    until_said(&mut cx, &mut app, "Could not write the recovery copy: ");
    let said = status(&cx, &app);
    assert!(said.ends_with(". Quitting now loses this document, which has never been saved. Quit again to close without waiting"), "{said}");
    assert!(!native_quit(&mut cx, &mut app), "the second Quit was held");
    let note = app.closed_without_waiting(&root.join("part.solid"));
    assert!(note.ends_with("and quitting lost this document, which has never been saved"), "{note}");
    app.handle_event(&mut cx, &Event::Shutdown);
    assert_eq!(fs::read(&data).unwrap(), b"keep");
    drop(sender);
}

#[test]
fn a_held_quit_after_its_recovery_folder_went_missing_says_it_loses_the_changes_since_the_save() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    let path = root.join("part.solid");
    app.save_to(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    app.s.doc.add(ShapeKind::Sphere);
    tick(&mut cx, &mut app);
    let record = copies(&root).pop().unwrap().parent().unwrap().to_owned();
    fs::remove_dir_all(&record).unwrap();
    let sender = hold_a_save(&mut app, path.clone());
    assert!(native_quit(&mut cx, &mut app));
    until_said(&mut cx, &mut app, "Could not write the recovery copy: ");
    let said = status(&cx, &app);
    assert!(said.ends_with(". Quitting now loses the changes since the last Save. Quit again to close without waiting"), "{said}");
    assert!(!native_quit(&mut cx, &mut app), "the second Quit was held");
    app.handle_event(&mut cx, &Event::Shutdown);
    assert_eq!(Document::open(&path).unwrap().items().len(), 1);
    drop(sender);
}

#[test]
fn a_held_quit_or_close_whose_copy_is_written_says_so_and_a_second_request_ends_with_it_kept() {
    for by_close in [false, true] {
        let root = Temp::new();
        let (mut cx, mut app) = start(&root);
        app.s.doc.add(ShapeKind::Box);
        let sender = hold_a_save(&mut app, root.join("part.solid"));
        if by_close {
            assert!(!app.request_window_close(&mut cx), "the close did not wait for the file");
        } else {
            assert!(native_quit(&mut cx, &mut app), "the first Quit did not wait for the file");
        }
        let again = if by_close { "Close" } else { "Quit" };
        until_said(&mut cx, &mut app, "Your changes are in the recovery copy");
        assert_eq!(status(&cx, &app), format!("{SAVING} Your changes are in the recovery copy. {again} again to close without waiting"));
        assert_eq!(Document::open(&copies(&root)[0]).unwrap().items(), app.s.doc.items());
        if by_close {
            assert!(app.request_window_close(&mut cx), "the second close was held");
        } else {
            assert!(!native_quit(&mut cx, &mut app), "the second Quit was held");
        }
        let note = app.closed_without_waiting(&root.join("part.solid"));
        assert!(note.ends_with("; the recovery copy is kept"), "{note}");
        app.handle_event(&mut cx, &Event::Shutdown);
        assert_eq!(Document::open(&copies(&root)[0]).unwrap().items(), app.s.doc.items());
        drop(sender);
        settle_recent();
    }
}

#[test]
fn a_second_quit_while_the_copy_is_written_waits_for_it_and_then_ends() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    let reading = keep_the_recovery_worker_busy(&app, &root);
    app.s.doc.add(ShapeKind::Box);
    let sender = hold_a_save(&mut app, root.join("part.solid"));
    assert!(native_quit(&mut cx, &mut app));
    assert_eq!(status(&cx, &app), format!("{SAVING} Writing the recovery copy ..."));
    // The copy is not written yet: the second Quit waits for that one write.
    assert!(native_quit(&mut cx, &mut app), "the second Quit ended before the copy was written");
    assert_eq!(app.closing, Closing::AfterCopy(Discard::Quit));
    assert_eq!(
        status(&cx, &app),
        "Saving ... Writing the recovery copy; Solid will close when it is written. Quit again to close now: Quitting now loses this document, which has never been saved"
    );
    let note = app.closed_without_waiting(&root.join("part.solid"));
    assert!(note.ends_with("the recovery copy was not confirmed, and quitting may have lost this document, which has never been saved"), "{note}");
    drop(reading); // the worker goes on: the Discard, then the copy
    until(&mut cx, &mut app, |a| a.closing == Closing::Now);
    assert!(matches!(app.held_copy(), HeldCopy::Written));
    app.handle_event(&mut cx, &Event::Shutdown);
    let written: Vec<_> = copies(&root).into_iter().filter(|c| Document::open(c).is_ok_and(|d| d.items() == app.s.doc.items())).collect();
    assert_eq!(written.len(), 1, "the newest edit is not in a recovery copy at exit");
    drop(sender);
}

#[test]
fn a_second_quit_while_the_copy_is_written_stays_to_say_it_failed_and_a_third_ends() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    tick(&mut cx, &mut app);
    let record = copies(&root).pop().unwrap().parent().unwrap().to_owned();
    app.s.doc.add(ShapeKind::Sphere);
    let reading = keep_the_recovery_worker_busy(&app, &root);
    let blocked = ReadOnly::new(&record);
    let sender = hold_a_save(&mut app, root.join("part.solid"));
    assert!(native_quit(&mut cx, &mut app));
    assert!(native_quit(&mut cx, &mut app), "the second Quit ended before the copy was answered");
    drop(reading);
    until_said(&mut cx, &mut app, "Could not write the recovery copy: ");
    assert_eq!(app.closing, Closing::AfterSave(Discard::Quit), "Solid ended without saying the copy failed");
    assert!(status(&cx, &app).ends_with(". Quitting now loses the changes since the last recovery copy. Quit again to close without waiting"));
    assert!(!native_quit(&mut cx, &mut app), "the Quit after the notice was held");
    app.handle_event(&mut cx, &Event::Shutdown);
    drop(blocked);
    drop(sender);
}

#[test]
fn a_held_copy_whose_writer_has_gone_is_a_copy_not_written() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    let reading = keep_the_recovery_worker_busy(&app, &root);
    app.s.doc.add(ShapeKind::Box);
    let sender = hold_a_save(&mut app, root.join("part.solid"));
    assert!(native_quit(&mut cx, &mut app));
    assert!(native_quit(&mut cx, &mut app));
    // The writer goes: a thread that has ended stands in for the stopped worker.
    let ended = std::thread::spawn(|| {});
    while !ended.is_finished() {
        std::thread::yield_now();
    }
    let worker = std::mem::replace(&mut app.files.as_mut().unwrap().worker, ended);
    app.recovery_stopped(&mut cx);
    assert!(app.files.is_none());
    assert_eq!(app.closing, Closing::AfterSave(Discard::Quit));
    let said = status(&cx, &app);
    assert_eq!(said, format!("{SAVING} Could not write the recovery copy: Solid is not keeping recovery copies in this window. Quitting now loses this document, which has never been saved. Quit again to close without waiting"));
    assert!(!native_quit(&mut cx, &mut app));
    drop(reading);
    worker.join().unwrap(); // the real worker, let go with its queue, finishes before the folder goes
    drop(sender);
}

#[test]
fn a_held_quit_with_no_unsaved_change_or_no_recovery_says_what_it_loses() {
    // No change since the last Save: nothing to write, nothing lost.
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    let path = root.join("part.solid");
    app.save_to(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    let sender = hold_a_save(&mut app, path.clone());
    assert!(native_quit(&mut cx, &mut app));
    until_said(&mut cx, &mut app, "There are no unsaved changes");
    assert_eq!(status(&cx, &app), format!("{SAVING} There are no unsaved changes. Quit again to close without waiting"));
    assert!(!native_quit(&mut cx, &mut app));
    assert!(app.closed_without_waiting(&path).ends_with("there were no unsaved changes"));
    app.handle_event(&mut cx, &Event::Shutdown);
    drop(sender);
    // A window that keeps no recovery copies (a scripted run without a data folder).
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    let sender = hold_a_save(&mut app, root.join("other.solid"));
    assert!(!app.request_window_close(&mut cx));
    assert_eq!(status(&cx, &app), format!("{SAVING} Could not write the recovery copy: Solid is not keeping recovery copies in this window. Closing now loses this document, which has never been saved. Close again to close without waiting"));
    assert!(app.request_window_close(&mut cx), "the second close was held");
    assert!(app.closed_without_waiting(&root.join("other.solid")).contains("could not be written"));
    drop(sender);
}

#[test]
fn a_save_that_answers_between_the_two_quits_closes_with_the_file_written() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box);
    tick(&mut cx, &mut app);
    let record = copies(&root).pop().unwrap().parent().unwrap().to_owned();
    app.s.doc.add(ShapeKind::Sphere);
    let blocked = ReadOnly::new(&record);
    let path = root.join("part.solid");
    app.save_to(&mut cx, path.clone()); // a real Save, answered when the window next looks
    assert!(native_quit(&mut cx, &mut app));
    until_said(&mut cx, &mut app, "Could not write the recovery copy: ");
    drop(blocked); // so that the Save can retire the old copy
    wait_for_file(&mut cx, &mut app); // the Save answers: Solid closes, nothing is lost
    assert_eq!(app.closing, Closing::No);
    assert!(app.clean_close && !app.s.is_modified());
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    app.handle_event(&mut cx, &Event::Shutdown);
    assert!(copies(&root).is_empty());
}

#[test]
fn two_windows_with_unsaved_work_each_say_what_became_of_their_own_copy() {
    let root = Temp::new();
    let (mut cx1, mut one) = start(&root);
    let (mut cx2, mut two) = start(&root);
    one.s.doc.add(ShapeKind::Box);
    tick(&mut cx1, &mut one);
    let record = copies(&root).pop().unwrap().parent().unwrap().to_owned();
    one.s.doc.add(ShapeKind::Sphere);
    two.s.doc.add(ShapeKind::Cone);
    two.s.doc.add(ShapeKind::Cylinder);
    let blocked = ReadOnly::new(&record);
    let s1 = hold_a_save(&mut one, root.join("one.solid"));
    let s2 = hold_a_save(&mut two, root.join("two.solid"));
    assert!(native_quit(&mut cx1, &mut one) && native_quit(&mut cx2, &mut two));
    until_said(&mut cx1, &mut one, "Could not write the recovery copy: ");
    until_said(&mut cx2, &mut two, "Your changes are in the recovery copy");
    assert!(!native_quit(&mut cx1, &mut one) && !native_quit(&mut cx2, &mut two));
    one.handle_event(&mut cx1, &Event::Shutdown);
    two.handle_event(&mut cx2, &Event::Shutdown);
    drop(blocked);
    let kept: Vec<_> = copies(&root).iter().map(|c| Document::open(c).unwrap().items().len()).collect();
    assert_eq!(kept.len(), 2);
    assert!(kept.contains(&1) && kept.contains(&2), "{kept:?}");
    drop((s1, s2));
}

/// The id of a process that has ended.
fn ended_process() -> u32 {
    let mut child = std::process::Command::new("/usr/bin/true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

#[test]
fn a_working_file_goes_when_its_writer_has_ended_and_never_while_it_lives() {
    // N-088, finding N13 of the fifth by-hand session. Decided on the writer, not on age.
    let root = Temp::new();
    let record = root.join("recovery").join("abc");
    fs::create_dir_all(&record).unwrap();
    let ended = ended_process();
    let parent = std::os::unix::process::parent_id();
    let name = |pid: u32, n: u32| format!(".solid.{pid}.{n}.saving");
    let files = [
        root.join(name(ended, 0)),
        record.join(name(ended, 3)),
        root.join(name(std::process::id(), 0)),
        root.join(name(parent, 1)),
        root.join("recent"),
        root.join(".solid.x.0.saving"),
    ];
    for f in &files { fs::write(f, "x").unwrap(); }
    assert_eq!(working_file_writer(std::ffi::OsStr::new(&name(ended, 0))), Some(ended));
    assert!(!writer_alive(ended) && writer_alive(parent) && writer_alive(std::process::id()));
    assert_eq!(sweep(&root).unwrap(), 2);
    let kept: Vec<bool> = files.iter().map(|f| f.exists()).collect();
    assert_eq!(kept, [false, false, true, true, true, true]);
}

#[test]
fn the_working_files_of_an_unclean_end_go_once_its_recovery_is_answered() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Cylinder);
    tick(&mut cx, &mut app);
    orphan(&mut app);
    let left = root.join(format!(".solid.{}.0.saving", ended_process()));
    fs::write(&left, "a Recent list half written").unwrap();
    let (mut cx, mut app) = start(&root);
    app.scan_first_files();
    until(&mut cx, &mut app, |a| !a.files.as_ref().unwrap().offers.is_empty());
    // Offered and not yet answered: everything stays as the unclean end left it.
    app.file_notifications(&mut cx);
    assert!(left.exists() && !app.files.as_ref().unwrap().swept);
    app.discard_offer(&mut cx);
    app.discard_offer(&mut cx);
    until(&mut cx, &mut app, |a| a.files.as_ref().unwrap().offers.is_empty());
    until(&mut cx, &mut app, |_| !left.exists());
    app.files.take().unwrap().finish(false, true);
    // With nothing to offer, the next start removes one at once.
    fs::write(&left, "x").unwrap();
    let (mut cx, mut app) = start(&root);
    app.scan_first_files();
    until(&mut cx, &mut app, |_| !left.exists());
    app.files.take().unwrap().finish(false, true);
}

#[test]
fn once_solid_is_ending_the_recent_list_is_not_begun_again_and_leaves_no_working_file() {
    let root = Temp::new();
    let closing = recent::Closing::default();
    let first = root.join("first.solid");
    recent::update_until(&root, recent::Change::Remember(&first), &closing).unwrap();
    closing.close();
    let later = root.join("later.solid");
    assert!(recent::update_until(&root, recent::Change::Remember(&later), &closing).is_err());
    let names: Vec<_> = fs::read_dir(&*root).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert!(!names.iter().any(|n| n.ends_with(".saving")), "{names:?}");
    let listed = recent::update(&root, recent::Change::List).unwrap();
    assert_eq!(listed.len(), 1);
}

#[test]
fn a_recovery_copy_keeps_the_committed_name_while_its_field_keeps_the_draft() {
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    let id = app.s.doc.add(ShapeKind::Box);
    app.pick(&mut cx, Some(id), false);
    app.files.as_mut().unwrap().snapshot(&app.s);
    let field = app.ui.text_input(&cx, ids!(name));
    field.set_key_focus(&mut cx);
    app.type_into_field(&field, &mut cx, "Mount");
    until(&mut cx, &mut app, |a| a.files.as_ref().unwrap().busy.is_none());
    assert_eq!(Document::open(&copies(&root)[0]).unwrap().item(id).unwrap().name, "Box 1");
    assert_eq!(field.text(), "Mount");
    let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
        TextInputAction::Returned(field.text(), Default::default())));
    app.handle_actions(&mut cx, &actions);
    tick(&mut cx, &mut app);
    assert_eq!(Document::open(&copies(&root)[0]).unwrap().item(id).unwrap().name, "Mount");
    orphan(&mut app);
}

/// seed1, round 3, item 4 (N-242): a document swapped in by Recent or by recovery, its Mirror
/// idle (the link with Cut 1 off), says nothing of it, from a window whose document had nothing
/// idle; its row is marked.
#[test]
fn a_recent_or_recovered_document_with_idle_repeats_says_nothing_of_them() {
    let link = || {
        let mut doc = Document::from_json(include_str!("../../../crates/model/tests/seed_off/by-hand-13-c-link.solid")).unwrap();
        assert!(doc.set_suppressed(5, true));
        doc
    };
    let check = |cx: &Cx, app: &App, what: &str| {
        let status = app.ui.label(cx, ids!(status)).text();
        assert!(!status.contains("nothing while"), "{what}: {status}");
        let rows: Vec<String> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
        assert!(rows.iter().any(|r| r == "Mirror 1 (Cut 1 is suppressed)"), "{what}: {rows:?}");
    };
    // Recent: the link, then a document with nothing idle, then the link from Recent.
    let root = Temp::new();
    let idle = root.join("link.solid");
    link().save(&idle).unwrap();
    let plain = root.join("plain.solid");
    Document::new().save(&plain).unwrap();
    let (mut cx, mut app) = start(&root);
    app.open_from(&mut cx, idle.clone());
    wait_for_file(&mut cx, &mut app);
    check(&cx, &app, "opened");
    app.open_from(&mut cx, plain.clone());
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.idle_seen, Some(Vec::new()));
    until(&mut cx, &mut app, |a| a.files.as_ref().unwrap().recent.iter().any(|e| e.path == idle));
    let index = app.files.as_ref().unwrap().recent.iter().position(|e| e.path == idle).unwrap();
    app.command(&mut cx, Command::Discard(Discard::Recent(index)));
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.path.as_ref(), Some(&idle));
    check(&cx, &app, "from Recent");
    orphan(&mut app);
    // Recovery: the link left with a change, recovered into a window that refreshed an empty
    // document first.
    let root = Temp::new();
    let (mut cx, mut app) = start(&root);
    app.s.doc = link();
    app.s.doc.add(ShapeKind::Cone);
    tick(&mut cx, &mut app);
    orphan(&mut app);
    let (mut cx, mut app) = start(&root);
    app.document_changed(&mut cx);
    assert_eq!(app.s.idle_seen, Some(Vec::new()));
    app.scan_first_files();
    until(&mut cx, &mut app, |a| !a.files.as_ref().unwrap().offers.is_empty());
    assert!(app.command(&mut cx, Command::Discard(Discard::Recover)));
    wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.items().iter().any(|i| i.name == "Cone 1"), "not the recovered document");
    check(&cx, &app, "recovered");
    orphan(&mut app);
}
