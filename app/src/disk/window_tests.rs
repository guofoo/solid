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
