use crate::{tests::widget_tree_without_a_window, *};
use std::time::{Duration, Instant};

#[test]
fn destination_reply_exports_the_bodies_present_after_the_picker_opened() {
    use solid_engine::Engine;
    for format in [export::Format::Step, export::Format::Stl] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("solid-picker-revision-{}.{}", std::process::id(), format.extension()));
        let add = |app: &mut App| {
            let id = app.s.doc.add(ShapeKind::Box);
            let job = app.s.next_job().unwrap();
            let recipe = job.bodies.iter().find(|(root, _)| *root == id).unwrap();
            app.s.accept_body(id, MeshEngine::new().build(&recipe.1));
            id
        };
        add(&mut app);
        app.ask_export(&mut cx, format);
        let limit = Instant::now() + Duration::from_secs(20);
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
    let path = std::env::temp_dir().join(format!("solid-save-picker-revision-{}.solid", std::process::id()));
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
