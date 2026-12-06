//! A row is marked failed for as long as the current build fails it (delete4, ruling 3). The
//! ninth by-hand session's plate after "Delete Union 1 only" has a row of each kind that fails:
//! a Rib whose line no longer reaches the part, a Hole whose sketch failed, a sketch whose
//! projected curve is gone, and a Chamfer whose edges are gone. The table runs the build again
//! with nothing changed, in every way the window can, each after the failed Hole was selected
//! (which builds its input, Rib 1, as a part of its own), and asserts on the tree's mark, the
//! count of failed rows and the words the selected row says.
use crate::*;
use solid_model::Document;

const PLATE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid");

/// The ways the window builds the part again with nothing changed.
#[derive(Clone, Copy, Debug)]
enum Again { EditSketchAndFinish, EditEdgesAndCancel, UndoThenRedo, SuppressAndUnsuppressAnother, SaveAndReopen }
const AGAIN: [Again; 5] = [Again::EditSketchAndFinish, Again::EditEdgesAndCancel, Again::UndoThenRedo,
    Again::SuppressAndUnsuppressAnother, Again::SaveAndReopen];

/// The failed rows, by kind, and words of each one's own reason, in the order they are selected:
/// the Hole first, which builds Rib 1 as a part of its own.
const FAILED: [(&str, &str); 4] = [
    ("Hole 1", "its sketch Sketch 4 failed"),
    ("Rib 1", "Rib is open"),
    ("Sketch 4", "Extrude 2 (removed) edge"),
    ("Chamfer 1", "Chamfer 1"),
];

fn by_name(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap().id
}

/// Replies from the workers until nothing is building or being checked, and the part's own
/// history has answered.
fn settle(cx: &mut Cx, app: &mut App, what: &str) {
    let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        app.take_built(cx);
        let rows = app.s.tree_rows();
        let quiet = app.s.root_builds.pending.is_empty() && app.s.nested_builds.pending.is_empty()
            && (app.s.failures.is_empty() || app.s.history.parts.contains_key(&root))
            // Every history asked for in this round has answered (refreshflake: a body built
            // as a part of its own has a history of its own).
            && app.s.history.request.as_ref().is_none_or(|(revision, document, roots)| *revision != app.s.root_builds.revision
                || *document != app.s.doc.revision() || roots.iter().all(|id| app.s.history.parts.contains_key(id)))
            && !rows.iter().any(|r| r.name.contains("(checking)") || r.build_note.is_some());
        if quiet { return; }
        assert!(std::time::Instant::now() < until, "{what}: waiting for the build to settle: {:?}",
            rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>());
        std::thread::yield_now();
    }
}

fn select(cx: &mut Cx, app: &mut App, name: &str) {
    let id = by_name(app, name);
    app.command(cx, Command::Pick(Some(id), false));
    settle(cx, app, &format!("selecting {name}"));
}

fn again(cx: &mut Cx, app: &mut App, way: Again) {
    match way {
        Again::EditSketchAndFinish => {
            select(cx, app, "Sketch 4");
            assert!(app.command(cx, Command::Sketch(SketchCommand::Edit)));
            assert!(app.s.editor.is_some(), "{way:?}: the sketch did not open");
            app.command(cx, Command::Sketch(SketchCommand::Finish));
            assert!(app.s.editor.is_none(), "{way:?}: the sketch did not close");
        }
        // The failed Chamfer's edges opened for editing, and Cancel.
        Again::EditEdgesAndCancel => {
            select(cx, app, "Chamfer 1");
            app.command(cx, Command::EditEdges);
            assert!(app.s.edge_edit.is_some(), "{way:?}: Edit Edges did not open: {}", app.ui.label(cx, ids!(status)).text());
            app.command(cx, Command::CancelEdges);
            assert!(!app.s.edge_edit.is_some(), "{way:?}: Cancel did not close Edit Edges");
        }
        Again::UndoThenRedo => {
            app.command(cx, Command::Undo);
            settle(cx, app, "Undo");
            app.command(cx, Command::Redo);
        }
        Again::SuppressAndUnsuppressAnother => {
            select(cx, app, "Fillet 1");
            app.command(cx, Command::Suppress(true));
            settle(cx, app, "Suppress");
            app.command(cx, Command::Suppress(false));
        }
        Again::SaveAndReopen => {
            let saved = app.s.doc.to_json();
            app.replace_document(cx, Document::from_json(&saved).unwrap());
            app.s.clear_builds();
            app.document_changed(cx);
        }
    }
    settle(cx, app, &format!("{way:?}"));
}

/// The plate after "Delete Union 1 only", in the window, built.
fn plate_after_only() -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(PLATE).unwrap();
    app.s.worker = Some(crate::replies::display_worker());
    app.document_changed(&mut cx);
    let union = by_name(&app, "Union 1");
    app.s.doc.delete_rows(&[union], &Default::default()).unwrap();
    app.document_changed(&mut cx);
    settle(&mut cx, &mut app, "Delete Union 1 only");
    (cx, app)
}

/// Every failed row is marked, the count is the history's, and each selected row says its own
/// reason, after `way`.
fn check(cx: &mut Cx, app: &mut App, label: &str) -> Vec<String> {
    let mut faults = vec![];
    marks(app, label, &mut faults);
    for (name, own) in FAILED {
        let id = by_name(app, name);
        app.command(cx, Command::Pick(Some(id), false));
        settle(cx, app, &format!("{label}: selecting {name}"));
        let status = app.ui.label(cx, ids!(status)).text();
        let words = app.s.failure_text(id).unwrap_or_default();
        if !status.starts_with(&format!("Selected {name}.")) || !status.contains(own) {
            faults.push(format!("{label}: selected {name}, the status says \"{status}\""));
        }
        if !words.contains(own) { faults.push(format!("{label}: {name}'s words are \"{words}\"")); }
        // Selecting a failed row builds its inputs to show them; the marks stay.
        marks(app, &format!("{label}, {name} selected"), &mut faults);
    }
    faults
}

/// The tree marks the four failed rows, and the part's history counts as many.
fn marks(app: &App, label: &str, faults: &mut Vec<String>) {
    let marked: Vec<_> = app.s.tree_rows().into_iter().filter(|r| !r.heading && r.name.ends_with("(failed)")).map(|r| r.name).collect();
    let expected: Vec<_> = FAILED.iter().map(|(name, _)| format!("{name} (failed)")).collect();
    let mut sorted = marked.clone();
    sorted.sort();
    let mut wanted = expected.clone();
    wanted.sort();
    if sorted != wanted { faults.push(format!("{label}: the tree marks {marked:?}, where {expected:?} fail")); }
    let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let counted = app.s.history.parts.get(&root).map_or(0, |h| h.failed_items(&app.s.doc).count());
    if counted != marked.len() { faults.push(format!("{label}: the history counts {counted} failed rows, the tree marks {}", marked.len())); }
}

#[test]
fn a_failed_row_stays_marked_and_says_its_own_reason_when_the_build_runs_again_with_nothing_changed() {
    let mut faults = vec![];
    for way in AGAIN {
        let (mut cx, mut app) = plate_after_only();
        faults.extend(check(&mut cx, &mut app, &format!("before {way:?}")));
        // The failed Hole selected: its input, Rib 1, is built as a part of its own.
        select(&mut cx, &mut app, "Hole 1");
        again(&mut cx, &mut app, way);
        faults.extend(check(&mut cx, &mut app, &format!("after {way:?}")));
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
