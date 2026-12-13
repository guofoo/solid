//! approx1, stage 1, point 3 (decision N-302): the class, in a table made from two lists.
//!
//! The rule: what the window shows after an edit is what it shows when the saved file is
//! opened. One list is the routes by which a window comes to show a document (`ROUTES`, taken
//! from what reaches `refresh_document` with a new document or a new view: a file opened
//! (`FileResult::Opened`), a field typed (`commit_fields`), `Command::Undo`, `Command::Redo`,
//! `Command::RollBack` and `RollForward`, `Command::Suppress`, `Command::RebuildSelected`,
//! `Command::Visibility`, an edit of another row). The other is documents at a state where the
//! exact build and the triangle preview can differ (`CASES`). Every cell ends at the same
//! document (asserted) and is read as the window holds it when its round of building is over:
//! the kind of what is shown (exact, approximate, failed), the panel's line and the failure's
//! words. A row in which two routes disagree is a finding: the rows that disagree today are
//! pinned in `DISAGREE`, every cell in `cells.txt`.
use super::*;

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
}

pub(super) const ROUTES: [Route; 10] = [Route::Open, Route::TypedNear, Route::TypedFar, Route::UndoBack, Route::Redo,
    Route::RollBackForward, Route::SuppressRestore, Route::Rebuild, Route::EarlierEdited, Route::HideShow];

/// A document at its base (built exact), the row and field whose value is changed, the
/// target, a far value, and an earlier row's field with a changed value and its own.
pub(super) struct Case {
    pub(super) name: &'static str,
    pub(super) text: fn() -> String,
    pub(super) row: &'static str,
    pub(super) field: usize,
    pub(super) base: &'static str,
    pub(super) target: &'static str,
    pub(super) far: &'static str,
    pub(super) earlier: (&'static str, usize, &'static str, &'static str),
}

fn by_name(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no row {name}")).id
}

/// A field typed as a person types it: the row selected (its panel holds the field), the
/// value typed, its receipt written, the document refreshed, the round over.
fn typed(app: &mut App, cx: &mut Cx, name: &str, field: usize, text: &str) {
    let id = by_name(app, name);
    if app.s.props_item != Some(id) {
        app.pick(cx, Some(id), false);
        round(app, cx);
    }
    let message = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(field), text);
    app.s.receipt_holds.set(crate::health::Holds { own: Some(id), ..app.s.receipt_holds.get() });
    app.status(cx, &message);
    app.document_changed(cx);
    round(app, cx);
}

fn command(app: &mut App, cx: &mut Cx, command: Command) {
    app.command(cx, command);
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

fn window(text: &str, place: &crate::tests::temp_place::TempPlace, name: &str) -> (Cx, App) {
    let path = place.join(name);
    std::fs::write(&path, text).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    app.open_from(&mut cx, path);
    crate::tests::wait_for_file(&mut cx, &mut app);
    round(&mut app, &mut cx);
    (cx, app)
}

/// The window, its round over, after this route to the case's target.
pub(super) fn reach(case: &Case, route: Route, place: &crate::tests::temp_place::TempPlace) -> (Cx, App) {
    let file = format!("{}-{route:?}.solid", case.name.replace(' ', "-"));
    let (mut cx, mut app) = if route == Route::Open { window(&target_text(case), place, &file) } else { window(&(case.text)(), place, &file) };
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
    format!("{kind} | {} | {}", app.s.measure(item), failure.unwrap_or_default())
}

/// The rows of one case, each cell checked to end at the target document.
pub(super) fn rows(case: &Case) -> Vec<String> {
    let place = crate::tests::temp_place::TempPlace::new("approx1-table");
    let target = Document::from_json(&target_text(case)).unwrap();
    ROUTES.iter().map(|&route| {
        let (_cx, app) = reach(case, route, &place);
        assert_eq!(app.s.doc.items(), target.items(), "{} by {route:?} ends at another document", case.name);
        assert!(app.s.rollback.is_none(), "{} by {route:?} ends rolled back", case.name);
        format!("{} | {route:?} | {}", case.name, read(&app, case))
    }).collect()
}
