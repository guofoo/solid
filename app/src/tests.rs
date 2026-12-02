//! The window's test helpers, and the tests that cross several of its areas (in `tests/`).

use super::*;

pub(super) fn wait_for_file(cx: &mut Cx, app: &mut App) {
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while app.s.file.is_some() {
        assert!(std::time::Instant::now() < limit);
        app.finish_file(cx);
        std::thread::yield_now();
    }
}

pub(crate) fn widget_tree_without_a_window() -> (Cx, App) {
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
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tests::deep_history_opens_through_the_window_controller_and_worker"])
                .env(CHILD, chain).status().unwrap();
            assert!(status.success(), "{chain} window controller child exited with {status}");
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
    let path = std::env::temp_dir().join(format!("solid-deep-controller-{}.solid", std::process::id()));
    std::fs::write(&path, json).unwrap();
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    assert_eq!(app.s.tree_rows().len(), 2002);
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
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
