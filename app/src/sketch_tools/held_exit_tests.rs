//! N-273. Repeat the presses in order after a synchronous answer, then
//! queue them behind the real worker before taking its reply.
use super::{step, *};
use makepad_widgets::*;
use std::path::Path;

#[derive(Clone, Copy, Debug)]
enum Press {
    Circle,
    Tree(ItemId),
    Undo,
    Repeat(Act),
}
use Press::*;

const INPUTS: &[&str] = &[
    "tool", "row", "Escape", "Undo", "Save", "again", "another", "two",
];

fn presses(kind: &str, first: Act, other: ItemId) -> Vec<Press> {
    match kind {
        "tool" => vec![Circle],
        "row" => vec![Tree(if matches!(first, Row | Heading | EditRow) {
            1
        } else {
            other
        })],
        "Escape" => vec![Repeat(Escape)],
        "Undo" => vec![Undo],
        "Save" => vec![Repeat(Save)],
        "again" => vec![Repeat(first)],
        "another" => vec![Repeat(if first == Finish { Hole } else { Finish })],
        "two" => vec![Undo, Repeat(Save)],
        _ => unreachable!(),
    }
}

impl Press {
    // Would there still be something to press on the settled window?
    fn available(self, app: &App) -> bool {
        match self {
            Circle | Repeat(Finish | Coincident) => app.s.editor.is_some(),
            Repeat(Escape) => app.s.editor.is_some() || app.s.feature_pick.is_some(),
            Repeat(ApplySweep) => app.s.feature_pick.is_some(),
            _ => true,
        }
    }

    fn send(self, cx: &mut Cx, app: &mut App, other: ItemId) {
        match self {
            Circle => {
                app.command(cx, Command::Sketch(SketchCommand::Tool(SketchTool::Circle)));
            }
            Tree(id) => app.pick_tree_row(cx, id, false, false, false),
            Undo => {
                app.command(cx, Command::Undo);
            }
            // These initial acts start inside the accepted pick. Repeat
            // the outward press, never the internal continuation itself.
            Repeat(PickedHole) => app.pick_tree_row(cx, 1, false, false, false),
            Repeat(ApplySweep) => {
                let uid = app.ui.button(cx, ids!(feature_pick_apply)).widget_uid();
                let actions = cx.capture_actions(|cx| {
                    cx.widget_action(uid, ButtonAction::Clicked(Default::default()))
                });
                app.handle_actions(cx, &actions);
            }
            Repeat(action) => act(cx, app, action, other),
        }
    }
}

struct ResultOfPress {
    editor: Option<(ItemId, SketchTool, bool)>,
    picking: Option<crate::commands::picking::FeaturePicker>,
    selected_rows: Vec<ItemId>,
    revision: u64,
    steps: u64,
    words: String,
    file: Option<Vec<u8>>,
    snapshot: String,
}

fn read(cx: &Cx, app: &App, path: &Path) -> ResultOfPress {
    let file = path.exists().then(|| std::fs::read(path).unwrap());
    ResultOfPress {
        editor: app
            .s
            .editor
            .as_ref()
            .map(|e| (e.id, e.drawing.tool, e.drawing.in_progress())),
        picking: app.s.feature_pick.map(|p| p.tool),
        selected_rows: app.s.inputs().rows().to_vec(),
        revision: app.s.doc.revision(),
        steps: app.s.doc.history_mark(),
        words: status(cx, app).replace(&*path.to_string_lossy(), "<file>"),
        file,
        snapshot: app.s.doc.save_snapshot().into_document().to_json(),
    }
}

fn fixture(source: &str, first: Act, path: &Path) -> (Cx, App) {
    let (mut cx, mut app, _) = open();
    app.s.doc = Document::from_json(source).unwrap();
    app.s.path = Some(path.to_owned());
    draft(&mut app, first, false);
    app.document_changed(&mut cx);
    (cx, app)
}

const OPEN: &str = "Kept as an open path. An outline must be closed to extrude";

fn receipt_parts(first: Act, receipt: String) -> Vec<String> {
    let mut words = Vec::new();
    if first == Save {
        let note = receipt.strip_suffix(". Saved <file>").unwrap();
        assert!(note.starts_with("Path added"), "{note}");
        words.extend([note.to_owned(), "Saved <file>".into()]);
    } else {
        words.push(OPEN.into());
        if receipt != OPEN {
            words.push(
                receipt
                    .strip_prefix(&format!("{OPEN}. "))
                    .unwrap_or(&receipt)
                    .to_owned(),
            );
        }
    }
    words
}

fn cell(source: &str, first: Act, other: ItemId, kind: &str) {
    let run = |here: bool| {
        let place = TempPlace::new("held-exit");
        let path = place.join("drawn.solid");
        let (mut cx, mut app) = fixture(source, first, &path);
        crate::dimension_edit::DRAW_HERE.set(here);
        let before = app.s.doc.revision();
        // N-382. While a double click is still draining, a row or Undo
        // acts on the part. The synchronous control selects the same row
        // without opening it, so it has the very same history to act on.
        let part = here && first == EditRow && matches!(kind, "row" | "Undo" | "two");
        act(&mut cx, &mut app, if part { Row } else { first }, other);
        let mut words = vec![];
        if here {
            answered(&mut cx, &mut app);
            let receipt = read(&cx, &app, &path).words;
            words = receipt_parts(first, receipt);
        } else {
            assert!(app.input_is_held());
            assert_eq!(status(&cx, &app), "Solving sketch");
        }
        for press in presses(kind, first, other) {
            // The old drawing's tool, Escape and Finish have no target
            // after its selection has gone. None is sent to Sketch 2.
            if here && first == EditRow && matches!(press, Circle | Repeat(Escape | Finish)) { continue; }
            if here && !press.available(&app) {
                eprintln!("no remaining target for {press:?}");
                continue;
            }
            // A double click on the sketch already being edited is
            // accepted but pick_item returns without publishing an answer.
            let same_editor = matches!(press, Repeat(EditRow))
                && app.s.editor.as_ref().is_some_and(|e| e.id == other);
            press.send(&mut cx, &mut app, other);
            if here {
                answered(&mut cx, &mut app);
                if !same_editor {
                    words.push(read(&cx, &app, &path).words);
                }
            } else {
                assert_eq!(status(&cx, &app), "Solving sketch");
            }
        }
        crate::dimension_edit::DRAW_HERE.set(false);
        answered(&mut cx, &mut app);
        let mut result = read(&cx, &app, &path);
        if here {
            result.words = if first == EditRow {
                let pick = "Pick: click an outline to edit it";
                let undo = "Undo edit to Sketch 1. Selected Sketch 1. Edit Sketch cancelled. The part was edited";
                let tail = match kind {
                    "row" => "Selected Sketch 1. Edit Sketch cancelled. The selection changed".into(),
                    "Undo" => undo.into(),
                    // N-414. Both presses were already queued when Undo
                    // ended the request. The save reply comes first.
                    "two" => "Undo edit to Sketch 1. Selected Sketch 1. Saved <file>. Edit Sketch cancelled. The part was edited".into(),
                    "Save" => format!("Saved <file>. {pick}"),
                    "again" => format!("Selected Sketch 2. {pick}"),
                    "tool" | "Escape" | "another" => pick.to_owned(),
                    _ => unreachable!(),
                };
                crate::refresh::join_status(&[OPEN, &tail])
            } else { crate::refresh::join_status(&words) };
        }
        // Revisions are allocated globally, even across independent
        // documents. Compare the transition and the exact history step.
        assert_ne!(result.revision, before);
        result
    };
    let expected = run(true);
    let actual = run(false);
    assert_eq!(actual.words, expected.words, "{first:?} {kind}");
    assert_eq!(actual.editor, expected.editor);
    assert!(actual.picking == expected.picking);
    assert_eq!(actual.selected_rows, expected.selected_rows);
    assert_eq!(actual.steps, expected.steps);
    assert!(actual.file == expected.file, "saved bytes {first:?} {kind}");
    assert!(
        actual.snapshot == expected.snapshot,
        "current document {first:?} {kind}"
    );
}

fn matrix(case: Case) {
    let (_, mut app, other, _) = background(case);
    app.s.doc.sketch_add_point(1, [-70., -60.], &[]).unwrap();
    let source = app.s.doc.to_json();
    let mut failed = vec![];
    for &first in CALLERS.iter().flat_map(|c| c.3) {
        for &kind in INPUTS {
            eprintln!("held {case:?} {first:?} {kind}");
            if std::panic::catch_unwind(|| cell(&source, first, other, kind)).is_err() {
                crate::dimension_edit::DRAW_HERE.set(false);
                failed.push((first, kind));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn at_the_work_bound() {
    matrix(Case::Boundary(20));
}
#[test]
fn at_the_old_floor() {
    matrix(Case::Boundary(64));
}

fn pending(first: Act, path: &Path) -> (Cx, App, ItemId) {
    let (mut cx, mut app, other, _) = background(Case::Boundary(20));
    app.s.path = Some(path.to_owned());
    draft(&mut app, first, false);
    app.document_changed(&mut cx);
    act(&mut cx, &mut app, first, other);
    assert_eq!(status(&cx, &app), "Solving sketch");
    assert!(app.input_is_held());
    (cx, app, other)
}

#[test]
fn two_path_saves_consume_two_different_answers() {
    let place = TempPlace::new("two-path-saves");
    let path = place.join("paths.solid");
    let (mut cx, mut app, other) = pending(Save, &path);
    answered(&mut cx, &mut app);
    let first = read(&cx, &app, &path);
    assert!(first.words.contains("Path added"), "{}", first.words);
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    assert_eq!(d.tool, SketchTool::Path);
    for p in [[-60., -40.], [-60., -20.]] {
        assert_eq!(step(d, Step::P(p)), Effect::Preview);
    }
    act(&mut cx, &mut app, Save, other);
    answered(&mut cx, &mut app);
    let second = read(&cx, &app, &path);
    let doc = Document::open(&path).unwrap();
    assert_eq!(crate::features::sketch(&doc, 1).unwrap().curves.len(), 24);
    assert_eq!(second.words, "Path added: 1 vertical. Saved <file>");
    assert_ne!(first.file, second.file);
    assert_eq!(second.file.unwrap(), second.snapshot.as_bytes());
    assert!(!app.s.editor.as_ref().unwrap().drawing.in_progress());
}

#[test]
fn a_finish_waiting_for_its_answer_cannot_finish_a_replacement_draft() {
    let place = TempPlace::new("replacement");
    let (mut cx, mut app, _) = pending(Finish, &place.join("old.solid"));
    // Separate reply delivery and replay as a focus transition can do.
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.dimension_edit.is_some() {
        assert!(
            std::time::Instant::now() < until,
            "waiting for the original open path"
        );
        app.finish_dimension_edit(&mut cx);
        std::thread::yield_now();
    }
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    assert!(d.path_ready());
    d.choose(SketchTool::Line);
    assert_eq!(step(d, Step::P([-50., -50.])), Effect::Preview);
    assert_eq!(step(d, Step::P([-25., -50.])), Effect::Preview);
    let before = app.s.doc.to_json();
    app.status(&mut cx, "Replacement line");
    answered(&mut cx, &mut app);
    assert_eq!(status(&cx, &app), "Replacement line");
    assert!(app.s.editor.as_ref().unwrap().drawing.in_progress());
    assert!(before == app.s.doc.to_json());
}

#[test]
fn changed_document_keeps_the_open_chain_and_cancels_finish() {
    let place = TempPlace::new("changed");
    let (mut cx, mut app, other) = pending(Finish, &place.join("changed.solid"));
    // Mechanism only. Normal input is held until the answer arrives.
    app.s.doc.sketch_add_point(other, [1., 1.], &[]).unwrap();
    let before = app.s.doc.to_json();
    let chain = app.s.editor.as_ref().unwrap().drawing.segments.clone();
    answered(&mut cx, &mut app);
    assert_eq!(
        status(&cx, &app),
        "The sketch changed. The chain is still open. The command was not carried out"
    );
    assert!(!app.input_is_held());
    let d = &app.s.editor.as_ref().unwrap().drawing;
    assert!(!d.path_ready());
    assert_eq!(d.segments, chain);
    assert!(before == app.s.doc.to_json());
}

#[path = "held_value_tests.rs"]
mod values;

#[path = "held_key_tests.rs"]
mod keys;

#[path = "held_view_tests.rs"]
mod views;
