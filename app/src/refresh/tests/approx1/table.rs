//! approx1 (decisions N-302, N-303): the rule, in a table made from two lists.
//!
//! The rule: once the engine has answered a recipe finally, no preview of that recipe is taken;
//! what a window shows at rest is the engine's final answer for the document it holds, by
//! whatever route it came to hold it. So for each document every route's cell equals its Open
//! cell (the document's bytes opened in a fresh window).
//!
//! One list is the routes by which a window comes to hold a document (`ROUTES`), taken from what
//! reaches `refresh_document` with a new document or a new view: a file opened
//! (`FileResult::Opened`) or recovered (`FileResult::Recovered`), a file read again after a
//! conflict on disk (`Discard::Reload`), a field typed (`commit_fields`), `Command::Undo`,
//! `Command::Redo`, `Command::RollBack` and `RollForward`, `Command::Suppress`,
//! `Command::RebuildSelected` and the row menu's `Command::Rebuild(id)`, `Command::Delete`,
//! `Command::Visibility`, an edit of another row; and two in which a value is typed while the
//! answers to the edit before it are still held (the gate). The other list is documents
//! (`CASES` in the parent module). Every cell ends at the same document (asserted) and is read as
//! the window holds it when its round of building is over: the kind of what is shown (exact,
//! approximate, failed), the panel's line and the failure's words.
use super::*;
use crate::working_files::tests as working;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Route {
    /// The document's bytes opened in a fresh window.
    Open,
    /// From the document at its base value, the target typed.
    TypedNear,
    /// From the base, the far value typed, then the target.
    TypedFar,
    /// From the base, the target typed, the base typed, then Undo.
    UndoBack,
    /// From the base, the target typed, Undo, then Redo.
    Redo,
    /// From the base, the target typed, rolled back to before the row, then rolled forward.
    RollBackForward,
    /// From the base, the target typed, the row suppressed, then on again.
    SuppressRestore,
    /// From the base, the target typed, the row selected and Rebuild (Ctrl+B).
    Rebuild,
    /// From the base, the target typed, an earlier row edited and edited back.
    EarlierEdited,
    /// From the base, the target typed, the part hidden and shown again.
    HideShow,
    /// From the base, the target typed and the window lost before a save; a fresh window
    /// recovers the copy (`FileResult::Recovered`).
    Recovered,
    /// From the base, the far value typed; another writer puts the target's bytes in the file;
    /// Save meets the conflict and Reload (asked twice) reads the file (`Discard::Reload`).
    Reload,
    /// From the base, the target typed, the row deleted (every row Delete names), then Undo.
    DeleteUndo,
    /// From the base, the target typed, Rebuild from the row's menu (`Command::Rebuild(id)`).
    RebuildRow,
    /// From the base (the row selected), the far value typed and all its display answers held;
    /// the target typed and all its display answers held; then every answer let through one at a
    /// time in the order the gate holds them (the display answers in the order they came, then
    /// the nested worker's, then the histories).
    HeldFar,
    /// As `HeldFar`, but the far value's answers are let through until its final answer for the
    /// part is taken; what the window asks next (the repair view's request when the far value
    /// fails) is held whole while the target is typed; then everything let through as above.
    HeldRepair,
}

pub(super) const ROUTES: [Route; 16] = [Route::Open, Route::TypedNear, Route::TypedFar, Route::UndoBack, Route::Redo,
    Route::RollBackForward, Route::SuppressRestore, Route::Rebuild, Route::EarlierEdited, Route::HideShow,
    Route::Recovered, Route::Reload, Route::DeleteUndo, Route::RebuildRow, Route::HeldFar, Route::HeldRepair];
/// A document probed and found not of the class (no preview of its refused recipe is sent).
pub(super) const PROBED: [Route; 2] = [Route::Open, Route::TypedNear];

/// A document at its base, the row and field whose value is changed, the target, a far value,
/// an earlier row's field with a changed value and its own, and the routes it is read by.
pub(super) struct Case {
    pub(super) name: &'static str,
    pub(super) text: fn() -> String,
    pub(super) row: &'static str,
    pub(super) field: usize,
    pub(super) base: &'static str,
    pub(super) target: &'static str,
    pub(super) far: &'static str,
    pub(super) earlier: (&'static str, usize, &'static str, &'static str),
    pub(super) routes: &'static [Route],
    /// The row sits in a part inside another (a Union of it): the cell also reads the inner
    /// part's row in the tree and its panel line, not only the outer part's.
    pub(super) inner: bool,
}

fn by_name(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no row {name}")).id
}

/// The row selected as a person selects it (its panel holds the field), the round over.
fn selected(app: &mut App, cx: &mut Cx, name: &str) -> ItemId {
    let id = by_name(app, name);
    if app.s.props_item != Some(id) {
        app.pick(cx, Some(id), false);
        round(app, cx);
    }
    id
}

/// The value typed into the selected row's field: its receipt written, the document refreshed.
fn type_value(app: &mut App, cx: &mut Cx, id: ItemId, field: usize, text: &str) {
    let message = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(field), text);
    app.s.receipt_holds.set(crate::health::Holds { own: Some(id), ..app.s.receipt_holds.get() });
    app.status(cx, &message);
    app.document_changed(cx);
}

/// A field typed as a person types it, the round over.
fn typed(app: &mut App, cx: &mut Cx, name: &str, field: usize, text: &str) {
    let id = selected(app, cx, name);
    type_value(app, cx, id, field, text);
    round(app, cx);
}

fn command(app: &mut App, cx: &mut Cx, command: Command) {
    app.command(cx, command);
    round(app, cx);
}

/// Until every display answer the present request will give is in the gate.
fn held_whole(app: &mut App, what: &str) {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.gate_has_all(Answer::Display) == Some(false) {
        crate::tests::worker_notice::wait(end, format_args!("every display answer of {what} in the gate"));
    }
}

/// One message let through and taken.
fn let_one_through(app: &mut App, cx: &mut Cx, kind: Answer) {
    app.s.gate_release_some(kind, 1);
    app.take_built(cx);
    app.s.gate_hold_all();
}

/// Every answer let through one at a time, in the order the gate holds them, until the round is
/// over; then the gate taken away.
fn let_all_through(app: &mut App, cx: &mut Cx, what: &str) {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        if let Some(&kind) = app.s.gate_waiting().first() {
            let_one_through(app, cx, kind);
            continue;
        }
        // What the gate does not hold (a replacement of a body already drawn) is taken too.
        app.take_built(cx);
        if quiet(app) { break; }
        assert!(std::time::Instant::now() < end, "{what}: the round did not end");
        crate::tests::worker_notice::wait(end, format_args!("an answer in {what}"));
    }
    app.s.gate = None;
    round(app, cx);
}

/// The document's bytes at the target, as the model writes them.
pub(super) fn target_text(case: &Case) -> String {
    let mut doc = Document::from_json(&(case.text)()).unwrap();
    let id = doc.items().iter().find(|i| i.name == case.row).unwrap().id;
    let before = doc.to_json();
    let message = crate::fields::apply_field(&mut doc, id, Field::Size(case.field), case.target);
    assert_ne!(doc.to_json(), before, "{}: the target is refused: {message}", case.name);
    doc.to_json()
}

/// A window, with working files under `files` when given, the file opened, its round over.
fn window(path: &std::path::Path, files: Option<&std::path::Path>) -> (Cx, App) {
    let (mut cx, mut app) = match files {
        Some(root) => working::window_with_working_files(root),
        None => crate::tests::widget_tree_without_a_window(),
    };
    app.s.worker = Some(display_worker());
    app.open_from(&mut cx, path.to_owned());
    crate::tests::wait_for_file(&mut cx, &mut app);
    round(&mut app, &mut cx);
    (cx, app)
}

/// The window, its round over, after this route to the case's target.
pub(super) fn reach(case: &Case, route: Route, place: &crate::tests::temp_place::TempPlace) -> (Cx, App) {
    let stem = format!("{}-{route:?}", case.name.replace(' ', "-"));
    let path = place.join(format!("{stem}.solid"));
    std::fs::write(&path, if route == Route::Open { target_text(case) } else { (case.text)() }).unwrap();
    let files = place.join(format!("{stem}-files"));
    let (mut cx, mut app) = window(&path, (route == Route::Recovered).then_some(files.as_path()));
    let (app_, cx_) = (&mut app, &mut cx);
    let row = by_name(app_, case.row);
    match route {
        Route::Open => {}
        Route::TypedNear => typed(app_, cx_, case.row, case.field, case.target),
        Route::TypedFar => {
            typed(app_, cx_, case.row, case.field, case.far);
            typed(app_, cx_, case.row, case.field, case.target);
        }
        Route::UndoBack => {
            typed(app_, cx_, case.row, case.field, case.target);
            typed(app_, cx_, case.row, case.field, case.base);
            command(app_, cx_, Command::Undo);
        }
        Route::Redo => {
            typed(app_, cx_, case.row, case.field, case.target);
            command(app_, cx_, Command::Undo);
            command(app_, cx_, Command::Redo);
        }
        Route::RollBackForward => {
            typed(app_, cx_, case.row, case.field, case.target);
            app_.pick(cx_, Some(row), false);
            command(app_, cx_, Command::RollBack);
            assert!(app_.s.rollback.is_some(), "{}: rolled back", case.name);
            command(app_, cx_, Command::RollForward);
        }
        Route::SuppressRestore => {
            typed(app_, cx_, case.row, case.field, case.target);
            app_.pick(cx_, Some(row), false);
            command(app_, cx_, Command::Suppress(true));
            app_.pick(cx_, Some(row), false);
            command(app_, cx_, Command::Suppress(false));
        }
        Route::Rebuild => {
            typed(app_, cx_, case.row, case.field, case.target);
            app_.pick(cx_, Some(row), false);
            command(app_, cx_, Command::RebuildSelected);
        }
        Route::EarlierEdited => {
            typed(app_, cx_, case.row, case.field, case.target);
            let (earlier, field, changed, own) = case.earlier;
            typed(app_, cx_, earlier, field, changed);
            typed(app_, cx_, earlier, field, own);
        }
        Route::HideShow => {
            typed(app_, cx_, case.row, case.field, case.target);
            let root = crate::combine::root_of(&app_.s.doc, row).unwrap().id;
            command(app_, cx_, Command::Visibility(root, false));
            command(app_, cx_, Command::Visibility(root, true));
        }
        Route::Recovered => {
            typed(app_, cx_, case.row, case.field, case.target);
            working::lost_unsaved(cx_, app_);
            drop((cx, app));
            // Only a copy newer than its original is offered while the original is there.
            std::fs::File::options().write(true).open(&path).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
            let (c, a) = working::window_with_working_files(&files);
            (cx, app) = (c, a);
            app.s.worker = Some(display_worker());
            working::recover_offered(&mut cx, &mut app);
            assert_eq!(app.s.path.as_deref(), Some(path.as_path()), "{}: recovered as its file", case.name);
            round(&mut app, &mut cx);
        }
        Route::Reload => {
            typed(app_, cx_, case.row, case.field, case.far);
            std::fs::write(&path, target_text(case)).unwrap();
            app_.save(cx_);
            crate::tests::wait_for_file(cx_, app_);
            assert!(app_.s.save_conflict.is_some(), "{}: Save meets the file changed on disk", case.name);
            assert!(!app_.command(cx_, Command::Discard(Discard::Reload)), "{}: Reload asks first", case.name);
            assert!(app_.command(cx_, Command::Discard(Discard::Reload)));
            crate::tests::wait_for_file(cx_, app_);
            round(app_, cx_);
        }
        Route::DeleteUndo => {
            typed(app_, cx_, case.row, case.field, case.target);
            app_.pick(cx_, Some(row), false);
            app_.command(cx_, Command::Delete);
            if app_.s.delete_question.is_some() {
                app_.command(cx_, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
            }
            round(app_, cx_);
            assert!(app_.s.doc.item(row).is_none(), "{}: the row is deleted", case.name);
            command(app_, cx_, Command::Undo);
        }
        Route::RebuildRow => {
            typed(app_, cx_, case.row, case.field, case.target);
            command(app_, cx_, Command::Rebuild(row));
        }
        Route::HeldFar | Route::HeldRepair => {
            let id = selected(app_, cx_, case.row);
            app_.s.gate = Some(AnswerGate::holding_all());
            type_value(app_, cx_, id, case.field, case.far);
            held_whole(app_, "the far value");
            if route == Route::HeldRepair {
                let root = crate::combine::root_of(&app_.s.doc, row).unwrap().id;
                let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
                while !app_.s.root_builds.finalized.contains(&root) {
                    assert!(app_.s.gate_waiting().contains(&Answer::Display), "{}: the far value's final answer is in the gate", case.name);
                    let_one_through(app_, cx_, Answer::Display);
                    assert!(std::time::Instant::now() < end);
                }
                held_whole(app_, "what the window asks after the far value's final answer");
            }
            type_value(app_, cx_, id, case.field, case.target);
            held_whole(app_, "the target");
            let_all_through(app_, cx_, &format!("{} by {route:?}", case.name));
        }
    }
    // Every cell ends with the row selected, its panel read as a person reads it.
    if app.s.props_item != Some(row) {
        app.pick(&mut cx, Some(row), false);
        round(&mut app, &mut cx);
    }
    (cx, app)
}

/// What the window holds for the case's row's part: the kind, the panel's line, the words.
pub(super) fn read(app: &App, case: &Case) -> String {
    let row = by_name(app, case.row);
    let root = crate::combine::root_of(&app.s.doc, row).unwrap().id;
    let item = app.s.doc.item(root).unwrap();
    let failure = [row, root].iter().find_map(|id| app.s.failures.get(id)).map(|e| e.message.clone());
    let kind = match (&failure, app.s.bodies.get(&root)) {
        (Some(_), _) => "failed",
        (None, None) => "no body",
        (None, Some(b)) if b.mesh.exact => "exact",
        (None, Some(_)) => "approximate",
    };
    // No words leave the cell ending at its last bar, with no space after it.
    let cell = format!("{kind} | {} | {}", app.s.measure(item), failure.unwrap_or_default()).trim_end().to_string();
    if !case.inner { return cell; }
    assert_ne!(row, root, "{}: the row is inside another part", case.name);
    let shown = app.s.tree_rows().into_iter().find(|r| r.id == row).map_or_else(|| "not in the tree".to_string(), |r| r.name);
    format!("{cell} | inner row {shown} | inner panel {}", app.s.measure(app.s.doc.item(row).unwrap()))
}

/// The cells of one case, by its routes, each checked to end at the target document.
pub(super) fn rows_of(case: &Case) -> Vec<String> {
    let place = crate::tests::temp_place::TempPlace::new("approx1-table");
    let target = Document::from_json(&target_text(case)).unwrap();
    case.routes.iter().map(|&route| {
        let (_cx, mut app) = reach(case, route, &place);
        assert_eq!(app.s.doc.items(), target.items(), "{} by {route:?} ends at another document", case.name);
        assert!(app.s.rollback.is_none(), "{} by {route:?} ends rolled back", case.name);
        let cell = format!("{} | {route:?} | {}", case.name, read(&app, case));
        if app.files.is_some() { working::let_go(&mut app); }
        cell
    }).collect()
}
