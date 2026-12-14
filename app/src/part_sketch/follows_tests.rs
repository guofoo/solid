//! Widen the Box on the display worker and release the edge from the pose in Edit Sketch.
//! Both the point and the file must match the v0.34.3 window (review AQ).
use crate::*;
use solid_model::{Document, Shape};

const REF: &str = include_str!("../../../crates/model/tests/shown-as-tag/ref.solid");
/// What the tag's window saved after Width 50, Edit Sketch, the centreline, Release Reference.
const RELEASED: &str = include_str!("../../../crates/model/tests/shown-as-tag/rel-edge.solid");

/// Replies from the workers until nothing is building and `ready` holds.
fn settle(cx: &mut Cx, app: &mut App, what: &str, ready: impl Fn(&App) -> bool) {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        app.take_built(cx);
        let quiet = app.s.root_builds.pending.is_empty() && app.s.nested_builds.pending.is_empty()
            && !app.s.tree_rows().iter().any(|r| r.name.contains("(checking)") || r.build_note.is_some());
        if quiet && ready(app) { return; }
        assert!(std::time::Instant::now() < until, "{what}: waiting for the window to settle: {:?}",
            app.s.tree_rows().iter().map(|r| r.name.clone()).collect::<Vec<_>>());
        std::thread::yield_now();
    }
}

#[test]
fn the_editor_shows_and_releases_the_pose_the_tag_resolves_once_the_box_is_widened() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(REF).unwrap();
    app.s.worker = Some(crate::replies::display_worker());
    app.document_changed(&mut cx);
    settle(&mut cx, &mut app, "open", |_| true);
    app.s.doc.set_shape(1, Shape::Box { width: 50., height: 20., depth: 30. });
    app.document_changed(&mut cx);
    settle(&mut cx, &mut app, "Width 50", |_| true);
    let failed: Vec<_> = app.s.tree_rows().into_iter().filter(|r| r.name.ends_with("(failed)")).map(|r| r.name).collect();
    assert!(failed.is_empty(), "the tag marks no row failed: {failed:?}");
    app.command(&mut cx, Command::Pick(Some(2), false));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    assert!(app.s.editor.is_some(), "Edit Sketch");
    settle(&mut cx, &mut app, "the editor's pose", |app| app.s.display_pose(2).is_some());
    let shown = app.s.display_geometry(2).unwrap();
    let p3 = shown.points.iter().find(|r| r.0 == 3).unwrap().1;
    assert_eq!(p3, [-25., -10.], "the editor's Point 3 is the tag's, on the Box's new left edge");
    app.s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(1)];
    app.command(&mut cx, Command::Sketch(SketchCommand::Part(part_sketch::Action::Release)));
    let said = app.ui.label(&cx, ids!(status)).text();
    assert!(said.starts_with("Released the curve"), "Release Reference: {said}");
    app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
    assert!(app.s.editor.is_none(), "Finish Sketch");
    settle(&mut cx, &mut app, "Finish Sketch", |_| true);
    let saved = app.s.doc.save_snapshot().into_document().to_json();
    assert!(saved == RELEASED, "the file saved is not the tag's:\n{saved}");
}

/// Review AQ's fifth read. The model table checks the unrounded mesh volumes.
/// These are the selected Union's actual Properties lines, including the facet correction.
#[test]
fn both_bosses_show_the_tags_dimensions_and_volume_before_and_after_release() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/model/tests/follows-as-tag");
    for (part, root, expected) in [
        ("box", 4, "about 30 x 20 x 40 mm, about 18500 mm3"),
        ("arc", 5, "about 44 x 24 x 20 mm, about 9824 mm3"),
    ] {
        for stage in ["from-tag", "tag-release"] {
            let file = format!("{part}-{stage}.solid");
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let text = std::fs::read_to_string(folder.join(&file)).unwrap();
            app.s.doc = Document::from_json(&text).unwrap();
            app.s.worker = Some(crate::replies::display_worker());
            app.document_changed(&mut cx);
            settle(&mut cx, &mut app, &file, |_| true);
            app.command(&mut cx, Command::Pick(Some(root), false));
            let item = app.s.doc.item(root).unwrap();
            let readout = app.s.measure_readout(item);
            assert_eq!(readout.numbers.as_deref(), Some(expected), "{file}");
        }
    }
}
