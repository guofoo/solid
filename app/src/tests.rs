//! The window's test helpers, and the tests that cross several of its areas (in `tests/`).

use super::*;

pub(crate) mod worker_notice;

/// THREAD_EXTENDED_INFO begins with user and system CPU in nanoseconds.
/// Read our own thread only, just before its exit.
#[cfg(all(feature = "testtime", target_os = "macos"))]
pub(crate) fn thread_times() -> Option<(u64, u64)> {
    extern "C" {
        fn pthread_self() -> *mut std::ffi::c_void;
        fn pthread_mach_thread_np(thread: *mut std::ffi::c_void) -> u32;
        fn thread_info(thread: u32, flavor: i32, info: *mut i32, count: *mut u32) -> i32;
    }
    let mut info = [0_u64; 32];
    let mut count = (std::mem::size_of_val(&info) / 4) as u32;
    // SAFETY: pthread_self is live throughout the call. The output is aligned
    // for the two u64 fields and count bounds the write in units of i32.
    let rc = unsafe {
        thread_info(pthread_mach_thread_np(pthread_self()), 5, info.as_mut_ptr().cast(), &mut count)
    };
    (rc == 0 && count >= 4).then_some((info[0], info[1]))
}

/// Identify the replies consumed together before the next published take.
#[cfg(feature = "testtime")]
pub(crate) fn delivered(state: &State, kind: &str, id: Option<ItemId>, last: bool) {
    let name = id.and_then(|id| state.doc.item(id)).map(|item| item.name.as_str());
    solid_engine::testtime::delivery(combine::TAKES.get() + 1, kind, id, name, last);
}

#[cfg(feature = "testtime")]
pub(crate) fn record_take(app: &App, cx: &Cx) {
    if !std::thread::current().name().is_some_and(|s| s.starts_with("refresh::tests::")) { return; }
    // Exclude this diagnostic read from the window's own mark-walk count.
    let marks = combine::tree::MARKS.get();
    let rows: Vec<_> = app.s.tree_rows().into_iter().map(|row| row.name).collect();
    combine::tree::MARKS.set(marks);
    solid_engine::testtime::observation("take", combine::TAKES.get(), &app.ui.label(cx, ids!(status)).text(), &rows);
}

/// N-633: a field asked for the keys waits for the frame that draws it, and the window holds
/// what is typed meanwhile. A tree with no window never draws: a test that settles on held input
/// draws the asked field here, as the window's frame would; the window then gives it the keys and
/// the held input back (`App::field_keys_frame`), after the platform's turn that lands the focus
/// (`Event::KeyFocus`, then the window's own actions, its `ResumeInput` among them). Nothing when
/// no field waits.
pub(crate) fn frame_for_asked_field(cx: &mut Cx, app: &mut App) {
    let Some(key) = app.field_keys_asked() else { return };
    let widget = app.ui.widget(cx, &[key]);
    let mut target = makepad_widgets::ui_checks::UiCheckTarget::new(cx);
    target.draw(cx, &widget, dvec2(170., 32.));
    let mut actions = cx.capture_actions(|cx| app.field_keys_frame(cx));
    for _ in 0..100 {
        let prev = cx.keyboard.key_focus();
        cx.action(());
        cx.handle_actions();
        let focus = cx.keyboard.key_focus();
        if focus != prev {
            let event = Event::KeyFocus(KeyFocusEvent { prev, focus });
            let moved = cx.capture_actions(|cx| app.handle_event(cx, &event));
            actions.extend(moved);
        }
        if actions.is_empty() {
            if focus == prev { break; }
            continue;
        }
        let event = Event::Actions(std::mem::take(&mut actions));
        actions = cx.capture_actions(|cx| app.handle_event(cx, &event));
    }
}

pub(super) fn wait_for_file(cx: &mut Cx, app: &mut App) {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Wait);
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.file.is_some() {
        assert!(std::time::Instant::now() < limit, "the file operation did not finish: {}", app.ui.label(cx, ids!(status)).text());
        app.finish_file(cx);
        if app.s.file.is_some() {
            crate::tests::worker_notice::wait(limit, format_args!("the pending file operation"));
        }
    }
}

/// Runs the test `name` of this test binary in a child process set up by `command` (its
/// program, environment and any extra arguments), and fails unless the child ran exactly that
/// one test and it passed. A test that was moved or renamed would otherwise run nothing in the
/// child, which ends with success.
pub(crate) fn run_test_in_child(name: &str, command: &mut std::process::Command) -> std::process::Output {
    let output = command.arg("--exact").arg(name).output().unwrap();
    let out = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && out.contains("running 1 test") && out.contains("test result: ok. 1 passed"),
        "the child process did not run {name} alone and pass ({}):\n{out}\n{err}",
        output.status,
    );
    output
}

#[path = "../../crates/model/tests/support/temp_place.rs"]
pub(crate) mod temp_place;

pub(crate) fn widget_tree_without_a_window() -> (Cx, App) {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Window);
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let app = cx.with_vm(|vm| {
        let value = App::script_mod(vm);
        App::script_from_value(vm, value)
    });
    (cx, app)
}

#[test]
fn deep_history_opens_through_the_window_controller_and_worker() {
    const CHILD: &str = "SOLID_DEEP_WINDOW_CONTROLLER_TEST";
    let Ok(chain) = std::env::var(CHILD) else {
        for chain in ["shell", "mixed"] {
            run_test_in_child("tests::deep_history_opens_through_the_window_controller_and_worker",
                std::process::Command::new(std::env::current_exe().unwrap()).env(CHILD, chain));
        }
        return;
    };
    let mut doc = Document::new();
    doc.add(ShapeKind::Box);
    let mut json = doc.to_json();
    let end = json.rfind(']').unwrap();
    json.truncate(end);
    for id in 2..=2001 {
        use std::fmt::Write;
        let (tag, fields) = match (chain.as_str(), id % 4) {
            ("mixed", 0) => ("pattern", r#""type":"linear","axis":"x","count":2,"spacing":4"#),
            ("mixed", 1) => ("pattern", r#""type":"circular","axis":"z","count":3,"angle":360,"center":[0,0,0]"#),
            ("mixed", 2) => ("mirror", r#""plane":"yz","offset":4,"keep":true"#),
            _ => ("shell", r#""thickness":1,"open":null"#),
        };
        write!(json, r#",{{"id":{id},"name":"{tag} {id}","{tag}":{{"source":{},{fields}}},"suppressed":true,"position":[0.001,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#, id - 1).unwrap();
    }
    json.push_str("]}");
    let place = crate::tests::temp_place::TempPlace::new("deep-controller"); let path = place.join("deep-controller.solid");
    std::fs::write(&path, json).unwrap();
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.tree_rows().len(), 2002);
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.s.bodies.contains_key(&2001) {
        assert!(std::time::Instant::now() < limit, "worker did not return the root");
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let mesh = &app.s.bodies[&2001].mesh;
    let center_x = (mesh.min[0] + mesh.max[0]) * 0.5;
    assert!((center_x - 1.999).abs() < 0.001, "placed source center is {center_x}");
    app.save_to(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    std::fs::remove_file(path).unwrap();
}

mod window;

mod toolbar_wrap;

mod new_features;

mod clocks;
mod seam;
pub(crate) mod sources;
pub(crate) use sources::code_alone;
mod temp_places;
mod demo_lines;
mod focus_held;

pub(crate) mod status;
