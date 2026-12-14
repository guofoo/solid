//! status1 (decisions N-137 and N-139): what the status says after an edit is a function of
//! the document's state. One table, generated from three lists (documents, edits, what follows
//! the edit), each cell built through the window as a person drives it; after the edit has
//! settled, an oracle written here reads only the tree's rows (name, failed, waiting,
//! suppressed, rolled back) and says what the status may claim:
//! - every part with a row marked failed is said (its first failed row, in the tree's order),
//!   or counted after the first three; a part whose rows only wait is counted in its cause's
//!   part; no other part is said to fail;
//! - each claim is true of the rows ("Every other feature of Part 1 is built", "that is not
//!   suppressed", "before X", "N features wait for it", "X and N other features failed",
//!   "Showing X", "Nothing of P is shown");
//! - the edit's receipt is there, once, at the start;
//! - "Showing X" names a row the tree does not mark, and the body on the screen is that row's.
//! Cells by name (the review's findings 1 to 4 and N-139's three cases) are taken in every order
//! of the kinds of answer and settle on one string. At each take, `notices` compares short
//! counts and the panel warnings of combinations and repeats with the bar (N-175).
pub(super) mod notices;
use super::*;
use super::orders::{self, Order};
use crate::answer_gate::Answer;
use std::collections::{HashMap, HashSet};

const TWOFAIL: &str = include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/twofail.solid");
const ENCLOSURE: &str = include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/enc.solid");

fn by_name(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no row {name}")).id
}

fn find(app: &App, name: &str) -> Option<ItemId> {
    app.s.doc.items().iter().find(|i| i.name == name).map(|i| i.id)
}

/// A field typed as a person types it: its receipt written, the document refreshed.
fn typed(app: &mut App, cx: &mut Cx, name: &str, field: Field, text: &str) -> String {
    let id = by_name(app, name);
    let message = crate::fields::apply_field(&mut app.s.doc, id, field, text);
    // The field's row is the receipt's own, as `FieldExit::finish_displayed`'s callers say (N-165),
    // by the same rule (a rename has none, N-175 (2)).
    app.s.receipt_holds.set(crate::health::Holds { own: crate::health::Holds::field_own(field, id), ..app.s.receipt_holds.get() });
    app.status(cx, &message);
    app.document_changed(cx);
    message
}

fn size(app: &mut App, cx: &mut Cx, name: &str, field: usize, text: &str) -> String { typed(app, cx, name, Field::Size(field), text) }

fn settled(app: &mut App, cx: &mut Cx) { round(app, cx); }

/// A row of a failing part and the sizes that keep its failure and repair it.
#[derive(Clone, Copy)]
struct Sized { row: &'static str, field: usize, keeps: &'static str, repairs: Option<&'static str> }

/// A document, as it stands before the edit, and the rows its edits act on.
struct Doc {
    name: &'static str,
    start: fn() -> (Cx, App),
    /// A failing row.
    fail: Option<Sized>,
    /// A built row and a size that makes it fail.
    breaks: Option<(&'static str, usize, &'static str)>,
    /// A row of another part, failing or not, with sizes.
    other: Option<Sized>,
    /// A built finishing row (to suppress, to rename).
    built: Option<&'static str>,
}

fn twofail() -> (Cx, App) {
    let (mut cx, mut app) = orders::opened_as_saved(TWOFAIL);
    settled(&mut app, &mut cx);
    (cx, app)
}

fn bracket() -> (Cx, App) { opened(BRACKET) }

fn bracket_chamfer_fails() -> (Cx, App) {
    let (mut cx, mut app) = opened(BRACKET);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    settled(&mut app, &mut cx);
    (cx, app)
}

fn bracket_first_row_fails() -> (Cx, App) {
    let (mut cx, mut app) = opened(BRACKET);
    break_first_profile(&mut app, &mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

/// A Box with a Fillet as its last row, the Fillet too large.
fn last_row_fails() -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    let part = app.s.doc.add(ShapeKind::Box);
    app.s.doc.fillet(part, 1., vec![]).unwrap();
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    size(&mut app, &mut cx, "Fillet 1", 0, "50");
    settled(&mut app, &mut cx);
    (cx, app)
}

/// twofail with Box 1 low (Fillet 1 fails in its middle) and Hole 1 switched off.
fn failing_and_suppressed() -> (Cx, App) {
    let (mut cx, mut app) = orders::twofail_built();
    size(&mut app, &mut cx, "Box 1", 1, "2");
    settled(&mut app, &mut cx);
    let hole = by_name(&app, "Hole 1");
    app.s.doc.set_suppressed(hole, true);
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

fn rolled_back_below_the_failure() -> (Cx, App) {
    let (mut cx, mut app) = orders::rolled_back_bracket();
    type_size(&mut app, &mut cx, CHAMFER, "15");
    settled(&mut app, &mut cx);
    (cx, app)
}

fn rolled_back_above_the_failure() -> (Cx, App) {
    let (mut cx, mut app) = bracket_chamfer_fails();
    app.pick(&mut cx, Some(CHAMFER), false);
    app.command(&mut cx, Command::RollBack);
    settled(&mut app, &mut cx);
    (cx, app)
}

fn alike() -> (Cx, App) {
    let (mut cx, mut app) = orders::bracket_and_two_boxes();
    for name in ["Fillet 2", "Fillet 3"] { size(&mut app, &mut cx, name, 0, "50"); }
    settled(&mut app, &mut cx);
    (cx, app)
}

/// `n` parts, each a Box with a Fillet too large.
fn failing_boxes(n: usize) -> (Cx, App) {
    let (cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    let (mut cx, mut app) = orders::with_boxes((cx, app), n, false);
    for i in 1..=n {
        let id = by_name(&app, &format!("Fillet {i}"));
        let _ = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), "50");
    }
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

fn three_failing() -> (Cx, App) { failing_boxes(3) }
fn five_failing() -> (Cx, App) { failing_boxes(5) }

fn beside_a_part_that_waits() -> (Cx, App) {
    let (mut cx, mut app) = bracket_with_a_satellite(false);
    break_first_profile(&mut app, &mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

const FILLET_KEEPS: &str = "4";

const DOCS: [Doc; 13] = [
    Doc { name: "one part, nothing failing", start: bracket, fail: None, breaks: Some(("Chamfer 1", 0, "15")), other: None, built: Some("Chamfer 1") },
    Doc { name: "a failing row in the middle", start: bracket_chamfer_fails, fail: Some(Sized { row: "Chamfer 1", field: 0, keeps: "14", repairs: Some("1") }),
        breaks: Some(("Fillet 1", 0, "50")), other: None, built: Some("Fillet 1") },
    Doc { name: "the first row failing", start: bracket_first_row_fails, fail: Some(Sized { row: "Extrude 1", field: 0, keeps: "12", repairs: None }),
        breaks: None, other: None, built: None },
    Doc { name: "the last row failing", start: last_row_fails, fail: Some(Sized { row: "Fillet 1", field: 0, keeps: "60", repairs: Some("1") }),
        breaks: Some(("Box 1", 0, "1")), other: None, built: None },
    Doc { name: "a failing row and a suppressed row", start: failing_and_suppressed, fail: Some(Sized { row: "Fillet 1", field: 0, keeps: FILLET_KEEPS, repairs: Some("1") }),
        breaks: Some(("Box 2", 1, "2")), other: Some(Sized { row: "Fillet 2", field: 0, keeps: "50", repairs: Some("1") }), built: Some("Fillet 2") },
    Doc { name: "rolled back below the failure", start: rolled_back_below_the_failure, fail: Some(Sized { row: "Chamfer 1", field: 0, keeps: "14", repairs: Some("1") }),
        breaks: Some(("Fillet 1", 0, "50")), other: None, built: Some("Fillet 1") },
    Doc { name: "rolled back above the failure", start: rolled_back_above_the_failure, fail: None,
        breaks: Some(("Fillet 1", 0, "50")), other: None, built: Some("Fillet 1") },
    Doc { name: "two parts each failing (twofail as saved)", start: twofail, fail: Some(Sized { row: "Fillet 1", field: 0, keeps: FILLET_KEEPS, repairs: Some("1") }),
        breaks: None, other: Some(Sized { row: "Fillet 2", field: 0, keeps: FILLET_KEEPS, repairs: Some("1") }), built: None },
    Doc { name: "two parts failing alike", start: alike, fail: Some(Sized { row: "Fillet 2", field: 0, keeps: "60", repairs: Some("1") }),
        breaks: Some(("Chamfer 1", 0, "15")), other: Some(Sized { row: "Fillet 3", field: 0, keeps: "60", repairs: Some("1") }), built: Some("Chamfer 1") },
    Doc { name: "three failing parts", start: three_failing, fail: Some(Sized { row: "Fillet 1", field: 0, keeps: "60", repairs: Some("1") }),
        breaks: None, other: Some(Sized { row: "Fillet 3", field: 0, keeps: "60", repairs: Some("1") }), built: None },
    Doc { name: "five failing parts", start: five_failing, fail: Some(Sized { row: "Fillet 1", field: 0, keeps: "60", repairs: Some("1") }),
        breaks: None, other: Some(Sized { row: "Fillet 5", field: 0, keeps: "60", repairs: Some("1") }), built: None },
    Doc { name: "a failing part beside a part that only waits", start: beside_a_part_that_waits, fail: Some(Sized { row: "Extrude 1", field: 0, keeps: "12", repairs: None }),
        breaks: None, other: Some(Sized { row: "Extrude 4", field: 0, keeps: "6", repairs: None }), built: None },
    Doc { name: "two parts, nothing failing (twofail built)", start: orders::twofail_built, fail: None, breaks: Some(("Box 1", 1, "2")),
        other: Some(Sized { row: "Fillet 2", field: 0, keeps: "50", repairs: Some("1") }), built: Some("Fillet 2") },
];

#[derive(Clone, Copy, Debug)]
enum Edit {
    Keeps, Repairs, Breaks, OtherKeeps, OtherRepairs, OtherBreaks,
    SuppressFailing, UnsuppressFailing, SuppressBuilt, SuppressLast,
    Delete, DeleteOnly, RollBackAbove, RollForward,
    RenameFullStop, RenameInside, Hide, Show,
    NewBuilds, NewFails, WritesNothing, Reopen,
}

const EDITS: [Edit; 22] = [
    Edit::Keeps, Edit::Repairs, Edit::Breaks, Edit::OtherKeeps, Edit::OtherRepairs, Edit::OtherBreaks,
    Edit::SuppressFailing, Edit::UnsuppressFailing, Edit::SuppressBuilt, Edit::SuppressLast,
    Edit::Delete, Edit::DeleteOnly, Edit::RollBackAbove, Edit::RollForward,
    Edit::RenameFullStop, Edit::RenameInside, Edit::Hide, Edit::Show,
    Edit::NewBuilds, Edit::NewFails, Edit::WritesNothing, Edit::Reopen,
];

/// What follows the edit: nothing, Undo, or Undo then Redo.
#[derive(Clone, Copy, Debug)]
enum Then { Nothing, Undo, UndoRedo }
const THEN: [Then; 3] = [Then::Nothing, Then::Undo, Then::UndoRedo];

/// The receipt that stands now, as the window holds it.
fn receipt(app: &App) -> String { app.edit_status.as_ref().map(|e| e.answer.clone()).unwrap_or_default() }

fn select(app: &mut App, cx: &mut Cx, name: &str) -> Option<()> {
    let id = find(app, name)?;
    app.pick(cx, Some(id), false);
    Some(())
}

/// The receipt the window holds, when it begins with one of the words the table expects for
/// the command; otherwise words no status begins with, so that the cell fails and says why
/// (review AI, finding 6: the table states its receipts, and an empty one fails).
fn stated(app: &App, expected: &[String]) -> String {
    let words = receipt(app);
    if !words.is_empty() && expected.iter().any(|e| words.starts_with(e.as_str())) { return words; }
    format!("(no receipt beginning {expected:?}: the window holds {words:?})")
}

fn suppress(app: &mut App, cx: &mut Cx, name: &str, value: bool) -> Option<String> {
    select(app, cx, name)?;
    let id = find(app, name)?;
    app.command(cx, Command::Suppress(value));
    // A row the command cannot switch is not this cell's: read from the document, not the words.
    if app.s.doc.item(id)?.suppressed != value { return None; }
    Some(stated(app, &[format!("{name} {}", if value { "suppressed" } else { "enabled" })]))
}

/// The last row of the first part, when it can be switched off.
fn last_row(app: &App) -> Option<String> {
    let root = app.s.doc.roots().into_iter().find(|r| r.is_body())?;
    (root.kind.is_modifier() || root.kind.repeatable()).then(|| root.name.clone())
}

/// Make the edit; its receipt, or `None` where the document has nothing it acts on.
fn edit(app: &mut App, cx: &mut Cx, doc: &Doc, edit: Edit) -> Option<String> {
    let typed_row = |app: &mut App, cx: &mut Cx, sized: Option<Sized>, keep: bool| -> Option<String> {
        let s = sized?;
        let text = if keep { s.keeps } else { s.repairs? };
        find(app, s.row)?;
        Some(size(app, cx, s.row, s.field, text))
    };
    match edit {
        Edit::Keeps => typed_row(app, cx, doc.fail, true),
        Edit::Repairs => typed_row(app, cx, doc.fail, false),
        Edit::Breaks => { let (row, field, text) = doc.breaks?; Some(size(app, cx, row, field, text)) }
        Edit::OtherKeeps => typed_row(app, cx, doc.other, true),
        Edit::OtherRepairs => typed_row(app, cx, doc.other, false),
        Edit::OtherBreaks => { let s = doc.other?; Some(size(app, cx, s.row, s.field, "50")) }
        Edit::SuppressFailing => suppress(app, cx, doc.fail?.row, true),
        Edit::UnsuppressFailing => {
            suppress(app, cx, doc.fail?.row, true)?;
            settled(app, cx);
            suppress(app, cx, doc.fail?.row, false)
        }
        Edit::SuppressBuilt => suppress(app, cx, doc.built?, true),
        Edit::SuppressLast => { let last = last_row(app)?; suppress(app, cx, &last, true) }
        Edit::Delete | Edit::DeleteOnly => {
            select(app, cx, doc.fail?.row)?;
            app.command(cx, Command::Delete);
            match (app.s.delete_question.is_some(), edit) {
                (true, Edit::Delete) => app.command(cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All)),
                // The question offers "only" where the row can go alone; the first row of a part
                // cannot (its refusal is Delete's, not this table's).
                (true, _) if app.s.delete_question.as_ref().is_some_and(|plan| plan.alone_label().is_none()) => return None,
                (true, _) => app.command(cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::Alone)),
                (false, Edit::Delete) => true,
                (false, _) => return None,
            };
            let row = doc.fail?.row;
            Some(stated(app, &[format!("Removed {row}"), "Deleted ".into()]))
        }
        Edit::RollBackAbove => {
            let row = doc.fail?.row;
            select(app, cx, row)?;
            app.command(cx, Command::RollBack);
            app.s.rollback.is_some().then(|| stated(app, &[format!("Rolled back to before {row}. Roll Forward shows the whole part")]))
        }
        Edit::RollForward => {
            if app.s.rollback.is_none() {
                select(app, cx, doc.fail.map_or("Chamfer 1", |f| f.row))?;
                app.command(cx, Command::RollBack);
                app.s.rollback?;
                settled(app, cx);
            }
            app.command(cx, Command::RollForward);
            Some(stated(app, &["Rolled forward to the whole part".into()]))
        }
        Edit::RenameFullStop => Some(typed(app, cx, doc.built?, Field::Name, "Boss. Left")),
        Edit::RenameInside => {
            // A built row named as the start of the failing row's name ("Fillet" beside "Fillet 1").
            let inside = doc.fail?.row.rsplit_once(' ')?.0;
            let row = doc.built.or(doc.breaks.map(|b| b.0))?;
            Some(typed(app, cx, row, Field::Name, inside))
        }
        Edit::Hide | Edit::Show => {
            let row = doc.fail.map(|f| f.row).or(doc.built)?;
            let root = crate::combine::root_of(&app.s.doc, by_name(app, row))?.id;
            app.command(cx, Command::Visibility(root, false));
            let part = app.s.doc.part_name(root).unwrap_or_else(|| row.to_owned());
            if matches!(edit, Edit::Show) {
                settled(app, cx);
                app.command(cx, Command::Visibility(root, true));
                return Some(stated(app, &[format!("Shown {part}")]));
            }
            Some(stated(app, &[format!("Hidden {part}")]))
        }
        Edit::NewBuilds => {
            app.s.doc.add(ShapeKind::Box);
            app.status(cx, "Added a box");
            app.document_changed(cx);
            Some("Added a box".into())
        }
        Edit::NewFails => {
            let part = app.s.doc.add(ShapeKind::Box);
            let fillet = app.s.doc.fillet(part, 1., vec![]).unwrap();
            let _ = crate::fields::apply_field(&mut app.s.doc, fillet, Field::Size(0), "50");
            app.status(cx, "Added a box with a fillet");
            app.document_changed(cx);
            Some("Added a box with a fillet".into())
        }
        Edit::WritesNothing => {
            // The reviewer's edit: a field applied and the document refreshed, no status of its own.
            app.status(cx, "Before");
            settled(app, cx);
            let (row, field, text) = match (doc.fail, doc.breaks) {
                (Some(s), _) => (s.row, s.field, s.repairs.unwrap_or(s.keeps)),
                (None, Some(b)) => b,
                (None, None) => return None,
            };
            let id = by_name(app, row);
            let _ = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(field), text);
            app.document_changed(cx);
            Some("Before".into())
        }
        Edit::Reopen => {
            let saved = app.s.doc.to_json();
            app.replace_document(cx, Document::from_json(&saved).unwrap());
            app.s.clear_builds();
            app.receipt(cx, "Opened a copy");
            app.document_changed(cx);
            Some("Opened a copy".into())
        }
    }
}

/// What follows the edit, and its receipt (Undo's and Redo's own words).
fn then(app: &mut App, cx: &mut Cx, then: Then, receipt_now: String) -> Option<String> {
    match then {
        Then::Nothing => Some(receipt_now),
        Then::Undo | Then::UndoRedo => {
            if !app.s.doc.can_undo() { return None; }
            app.command(cx, Command::Undo);
            if matches!(then, Then::Undo) { return Some(stated(app, &["Undo".into()])); }
            settled(app, cx);
            app.command(cx, Command::Redo);
            Some(stated(app, &["Redo".into()]))
        }
    }
}

// The oracle. It reads the tree's rows as the tree shows them.

#[derive(Clone, Debug, PartialEq)]
enum Shown { Failed, Waiting(String), Suppressed, RolledBack, Checking, Plain }

#[derive(Clone, Debug)]
struct Row { name: String, shown: Shown, depth: usize }

#[derive(Debug)]
struct Part { name: String, rows: Vec<Row>, visible: bool }

fn read_tree(doc: &Document, rows: &[crate::object_list::ObjectRow]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for row in rows {
        if row.heading { parts.push(Part { name: row.name.clone(), rows: Vec::new(), visible: row.visible }); continue; }
        let name = &doc.item(row.id).unwrap().name;
        let shown = match row.mark {
            Mark::Failed => Shown::Failed,
            Mark::Waiting(id) => Shown::Waiting(doc.item(id).unwrap().name.clone()),
            Mark::Checking => Shown::Checking,
            Mark::Suppressed => Shown::Suppressed,
            Mark::RolledBack => Shown::RolledBack,
            Mark::Built | Mark::Building | Mark::Idle(_) => Shown::Plain,
        };
        let visible = row.visible;
        let row = Row { name: name.to_owned(), shown, depth: row.depth };
        if row.depth == 0 { parts.push(Part { name: row.name.clone(), rows: vec![row], visible }); }
        else if let Some(part) = parts.last_mut() { part.rows.push(row); }
    }
    parts
}

/// Where `name` stands in `text` as a whole name (not followed by more of a name).
fn whole(text: &str, name: &str) -> Vec<usize> {
    text.match_indices(name).map(|(at, _)| at)
        .filter(|&at| !text[at + name.len()..].starts_with(|c: char| c.is_alphanumeric())
            && (at == 0 || !text[..at].ends_with(|c: char| c.is_alphanumeric())))
        .collect()
}

fn oracle(receipt: &str, status: &str, tree: &[Part]) -> Vec<String> {
    let mut faults = Vec::new();
    // The receipt, once, at the start.
    let health = if receipt.is_empty() { status } else {
        match status.strip_prefix(receipt) {
            Some(rest) => {
                if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with(". ")) {
                    faults.push(format!("the receipt \"{receipt}\" is not whole at the start: {status}"));
                }
                if status.matches(receipt).count() != 1 { faults.push(format!("the receipt \"{receipt}\" is said more than once: {status}")); }
                rest
            }
            None => { faults.push(format!("the status does not begin with the receipt \"{receipt}\": {status}")); return faults; }
        }
    };
    let failing: Vec<&Part> = tree.iter().filter(|p| p.rows.iter().any(|r| r.shown == Shown::Failed)).collect();
    let first = |p: &Part| p.rows.iter().find(|r| r.shown == Shown::Failed).unwrap().name.clone();
    let failed_names: Vec<String> = tree.iter().flat_map(|p| &p.rows).filter(|r| r.shown == Shown::Failed).map(|r| r.name.clone()).collect();
    // Every failing part said, the first three by name, the rest counted.
    for (i, part) in failing.iter().enumerate() {
        let name = first(part);
        let said = whole(health, &name).len();
        if i < 3 && said == 0 { faults.push(format!("{} fails ({name}) and is not said: {status}", part.name)); }
        if i >= 3 && said > 0 { faults.push(format!("{} is said past the first three: {status}", part.name)); }
    }
    let more = failing.len().saturating_sub(3);
    let counted = match more { 0 => None, 1 => Some("1 more part has failed features".to_owned()), n => Some(format!("{n} more parts have failed features")) };
    match counted {
        Some(words) if !health.contains(&words) => faults.push(format!("\"{words}\" is not said: {status}")),
        None if health.contains(" more part") => faults.push(format!("a count of parts is said with {} failing: {status}", failing.len())),
        _ => {}
    }
    // A part whose rows only wait: for a row the tree marks failed (counted there), or said.
    for part in tree.iter().filter(|p| !failing.iter().any(|f| f.name == p.name)) {
        for row in part.rows.iter() {
            if let Shown::Waiting(cause) = &row.shown {
                if !failed_names.contains(cause) && !health.contains(&format!("{} waits for {cause}", row.name)) {
                    faults.push(format!("{} waits for {cause}, which no part says: {status}", row.name));
                }
            }
        }
    }
    // No row the tree does not mark failed is said to fail.
    for row in tree.iter().flat_map(|p| &p.rows).filter(|r| r.shown != Shown::Failed) {
        for at in whole(health, &row.name) {
            let after = &health[at + row.name.len()..];
            if [" failed", " lost", " could not be built"].iter().any(|c| after.starts_with(c))
                || after.starts_with(" and ") && after.split(". ").next().is_some_and(|s| s.contains(" failed")) {
                faults.push(format!("{} is said to fail, the tree has it {:?}: {status}", row.name, row.shown));
            }
        }
    }
    // Each claim true of the rows.
    for part in tree {
        let others = || part.rows.iter().filter(|r| r.shown != Shown::Failed);
        for (words, allowed) in [(format!("Every other feature of {} is built", part.name), &[Shown::Plain][..]),
            (format!("Every other feature of {} that is not suppressed is built", part.name), &[Shown::Plain, Shown::Suppressed][..])] {
            if !whole(health, &words).is_empty() {
                if let Some(row) = others().find(|r| !allowed.contains(&r.shown)) {
                    faults.push(format!("\"{words}\", and the tree has {} {:?}: {status}", row.name, row.shown));
                }
            }
        }
        for anchor in part.rows.iter() {
            for (words, allowed) in [(format!("Every other feature before {} is built", anchor.name), &[Shown::Plain, Shown::RolledBack][..]),
                (format!("Every other feature before {} that is not suppressed is built", anchor.name), &[Shown::Plain, Shown::RolledBack, Shown::Suppressed][..])] {
                if !whole(health, &words).is_empty() {
                    if anchor.shown != Shown::RolledBack { faults.push(format!("\"{words}\", and {} is not rolled back: {status}", anchor.name)); }
                    if let Some(row) = others().find(|r| !allowed.contains(&r.shown)) {
                        faults.push(format!("\"{words}\", and the tree has {} {:?}: {status}", row.name, row.shown));
                    }
                }
            }
        }
        // A hidden part shows nothing: no "Showing X" and no "Nothing of P is shown" is said of
        // it, "P is hidden" stands there instead, and is said of no part on the screen (N-159).
        if !part.visible {
            if !whole(health, &format!("Nothing of {} is shown", part.name)).is_empty() {
                faults.push(format!("nothing of {} is said to be shown, and it is hidden: {status}", part.name));
            }
            for row in &part.rows {
                if !whole(health, &format!("Showing {}", row.name)).is_empty() {
                    faults.push(format!("Showing {}, and {} is hidden: {status}", row.name, part.name));
                }
            }
            if part.rows.iter().rev().find(|r| r.depth == 1).is_some_and(|r| r.shown == Shown::Failed)
                && !part.rows.iter().any(|r| matches!(r.shown, Shown::Waiting(_)))
                && whole(health, &format!("{} is hidden", part.name)).is_empty() {
                faults.push(format!("{} is hidden, its last row failed, and the status does not say it is hidden: {status}", part.name));
            }
        } else if !whole(health, &format!("{} is hidden", part.name)).is_empty() {
            faults.push(format!("{} is said to be hidden, and it is shown: {status}", part.name));
        }
        // Nothing of the part is shown only when its last row (the body the part shows) did not build.
        if !whole(health, &format!("Nothing of {} is shown", part.name)).is_empty()
            && part.rows.iter().rev().find(|r| r.depth == 1).is_some_and(|r| r.shown == Shown::Plain) {
            faults.push(format!("nothing of {} is said to be shown, and its last row built: {status}", part.name));
        }
        for row in &part.rows {
            for at in whole(health, &format!("Showing {}", row.name)) {
                let _ = at;
                if row.shown != Shown::Plain { faults.push(format!("Showing {}, which the tree has {:?}: {status}", row.name, row.shown)); }
            }
            let prefix = format!("{} and ", row.name);
            for at in whole(health, &row.name) {
                let Some(rest) = health[at..].strip_prefix(&prefix) else { continue };
                let words: Vec<&str> = rest.split_whitespace().take(4).collect();
                if let [n, "other", "features" | "feature", "failed" | "failed."] = words.as_slice() {
                    let n: usize = n.parse().unwrap_or(usize::MAX);
                    let all = part.rows.iter().filter(|r| r.shown == Shown::Failed).count();
                    if n + 1 != all { faults.push(format!("{} and {n} other features failed, and the tree marks {all} in {}: {status}", row.name, part.name)); }
                }
            }
        }
    }
    // Every count of waiting rows is the tree's, for the part whose failure precedes it.
    for (at, _) in health.match_indices(" wait") {
        let head = &health[..at];
        let Some(n) = head.rsplit(' ').next().and_then(|n| n.parse::<usize>().ok()) else { continue };
        let Some(part) = failing.iter().filter_map(|p| whole(head, &first(p)).last().map(|&i| (i, p))).max_by_key(|(i, _)| *i).map(|(_, p)| p) else {
            faults.push(format!("{n} wait, for no failing part said before: {status}"));
            continue;
        };
        let causes: Vec<&String> = part.rows.iter().filter(|r| r.shown == Shown::Failed).map(|r| &r.name).collect();
        let shown = tree.iter().flat_map(|p| &p.rows).filter(|r| matches!(&r.shown, Shown::Waiting(c) if causes.contains(&c))).count();
        if n != shown { faults.push(format!("{n} said to wait for {causes:?}, the tree shows {shown}: {status}")); }
    }
    faults
}

/// "Showing X": the body on the screen is X's.
fn shown_body(app: &App, status: &str) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, _) in status.match_indices("Showing ") {
        let rest = &status[at + "Showing ".len()..];
        let Some(item) = app.s.doc.items().iter().filter(|i| rest.starts_with(&i.name)).max_by_key(|i| i.name.len()) else {
            faults.push(format!("Showing a row that is not in the document: {status}"));
            continue;
        };
        let found = app.s.history.parts.iter().find(|(_, h)| h.rows.get(&item.id).is_some_and(|r| r.mesh.is_some()));
        let Some((&root, history)) = found else { faults.push(format!("Showing {}, which no history built: {status}", item.name)); continue };
        let (Some(shown), Some(own)) = (history.rows[&root].mesh.as_ref(), history.rows[&item.id].mesh.as_ref()) else {
            faults.push(format!("Showing {}: no body on the screen: {status}", item.name));
            continue;
        };
        if (shown.volume - own.volume).abs() > 1e-9 * own.volume.abs().max(1.) {
            faults.push(format!("Showing {}, and the body on the screen ({}) is not its ({}): {status}", item.name, shown.volume, own.volume));
        }
        if app.s.bodies.get(&root).is_some_and(|b| (b.mesh.volume - own.volume).abs() > 1e-9 * own.volume.abs().max(1.)) {
            faults.push(format!("Showing {}, and the window shows another body: {status}", item.name));
        }
    }
    faults
}

/// One cell: the document, the edit and what follows, settled; the oracle's faults, or `None`
/// where the edit does not apply.
fn cell(doc: &Doc, edit_kind: Edit, after: Then) -> Option<Vec<String>> {
    #[cfg(feature = "testtime")]
    let fixture = solid_engine::testtime::fixture(doc.name);
    let (mut cx, mut app) = (doc.start)();
    settled(&mut app, &mut cx);
    #[cfg(feature = "testtime")]
    drop(fixture);
    let words = edit(&mut app, &mut cx, doc, edit_kind)?;
    let words = if matches!(after, Then::Nothing) { words } else {
        settled(&mut app, &mut cx);
        then(&mut app, &mut cx, after, words)?
    };
    settled(&mut app, &mut cx);
    let status = app.ui.label(&cx, ids!(status)).text();
    let rows = app.s.tree_rows();
    notices::check(&app, &status);
    let mut faults = oracle(&words, &status, &read_tree(&app.s.doc, &rows));
    // Every edit of the table has a receipt (review AI, finding 6).
    if words.is_empty() { faults.push(format!("the edit has no receipt: {status}")); }
    faults.extend(shown_body(&app, &status));
    Some(faults.into_iter().map(|f| format!("{} / {edit_kind:?} / {after:?}: {f}", doc.name)).collect())
}

fn run_table(docs: std::ops::Range<usize>) {
    let mut faults = Vec::new();
    let (mut cells, mut failed) = (0, 0);
    for doc in &DOCS[docs] {
        for edit in EDITS {
            for after in THEN {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cell(doc, edit, after)));
                match outcome {
                    Ok(None) => continue,
                    Ok(Some(found)) => {
                        cells += 1;
                        for fault in &found { eprintln!("FAULT {fault}"); }
                        if !found.is_empty() { failed += 1; faults.extend(found); }
                    }
                    Err(_) => { cells += 1; failed += 1; faults.push(format!("{} / {edit:?} / {after:?}: panicked (above)", doc.name)); }
                }
            }
        }
    }
    #[cfg(feature = "testtime")]
    solid_engine::testtime::count(cells);
    eprintln!("health table: {cells} cells, {failed} with faults");
    assert!(faults.is_empty(), "{failed} of {cells} cells:\n{}", faults.join("\n"));
}

#[test]
fn health_one_part_nothing_failing() { run_table(0..1); }

#[test]
fn health_a_failing_row_in_the_middle() { run_table(1..2); }

#[test]
fn health_the_first_row_failing() { run_table(2..3); }

#[test]
fn health_the_last_row_failing() { run_table(3..4); }

#[test]
fn health_a_failing_row_and_a_suppressed_row() { run_table(4..5); }

#[test]
fn health_rolled_back_below_the_failure() { run_table(5..6); }

#[test]
fn health_rolled_back_above_the_failure() { run_table(6..7); }

#[test]
fn health_twofail_as_saved() { run_table(7..8); }

#[test]
fn health_two_parts_failing_alike() { run_table(8..9); }

#[test]
fn health_three_failing_parts() { run_table(9..10); }

#[test]
fn health_five_failing_parts() { run_table(10..11); }

#[test]
fn health_a_failing_part_beside_a_part_that_only_waits() { run_table(11..12); }

#[test]
fn health_twofail_built() { run_table(12..13); }

// The cells by name, in every order of the kinds of answer: one settled string.

/// A named cell: the start, the edit (its receipt), and what the settled status must contain
/// and must not.
struct Named {
    name: &'static str,
    start: fn() -> (Cx, App),
    edit: fn(&mut App, &mut Cx) -> String,
    has: &'static [&'static str],
    not: &'static [&'static str],
    /// The row the edit acted on: its full count is the receipt's (N-165, point 4).
    own: Option<&'static str>,
    /// Rows whose panel, once the round has settled and the row is selected, must say these
    /// words (N-180: the row's panel says its notice wherever it stands).
    panel: &'static [(&'static str, &'static str)],
}

fn every_order(named: &Named) -> Vec<String> {
    let mut faults = Vec::new();
    let mut settled_on: Vec<(Order, String)> = Vec::new();
    for order in orders::orders(1) {
        #[cfg(feature = "testtime")]
        let fixture = solid_engine::testtime::fixture(named.name);
        let (mut cx, mut app) = (named.start)();
        settled(&mut app, &mut cx);
        #[cfg(feature = "testtime")]
        drop(fixture);
        // The gate in place before the edit, the history the start settled on counted as
        // taken: an edit that asks for no history is not waited on for one.
        app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
        app.s.gate_release(crate::answer_gate::Answer::History);
        app.s.gate_hold_all();
        let words = (named.edit)(&mut app, &mut cx);
        if words.is_empty() { faults.push(format!("{}, {order:?}: the edit has no receipt", named.name)); }
        // The status the edit leaves before any answer is taken: a row it says failed is one
        // the tree marks failed then (review AD, finding 3: an edit that writes nothing leaves
        // the old sentence; held by the status made after an edit).
        let left = app.ui.label(&cx, ids!(status)).text();
        for row in app.s.tree_rows().into_iter().filter(|r| !r.heading) {
            let name = &app.s.doc.item(row.id).unwrap().name;
            if left.contains(&format!("{name} failed")) && row.mark != Mark::Failed {
                faults.push(format!("{}, {order:?}: before any answer the status says {name} failed and the tree shows \"{}\": {left}", named.name, row.name));
            }
        }
        let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| orders::round_in_order(&mut app, &mut cx, order, 1)));
        if taken.is_err() { faults.push(format!("{}, {order:?}: the round panicked", named.name)); continue; }
        settled(&mut app, &mut cx);
        let status = app.ui.label(&cx, ids!(status)).text();
        let rows = app.s.tree_rows();
        for fault in oracle(&words, &status, &read_tree(&app.s.doc, &rows)).into_iter().chain(shown_body(&app, &status)) {
            faults.push(format!("{}, {order:?}: {fault}", named.name));
        }
        for has in named.has {
            if status.matches(has).count() != 1 { faults.push(format!("{}, {order:?}: \"{has}\" is not said once: {status}", named.name)); }
        }
        faults.extend(notices_against_tree(&app, &status, &words, named.own).into_iter().map(|f| format!("{}, {order:?}: {f}", named.name)));
        for not in named.not {
            if status.contains(not) { faults.push(format!("{}, {order:?}: \"{not}\" is said: {status}", named.name)); }
        }
        eprintln!("ORDER {}, {order:?}: {status}", named.name);
        settled_on.push((order, status));
        for (row, words) in named.panel {
            let Some(id) = find(&app, row) else { faults.push(format!("{}, {order:?}: no row {row}", named.name)); continue };
            app.pick(&mut cx, Some(id), false);
            let panel = app.ui.label(&cx, ids!(selection_note)).text();
            if panel.matches(words).count() != 1 { faults.push(format!("{}, {order:?}: {row}'s panel does not say \"{words}\" once: {panel}", named.name)); }
        }
    }
    if let Some((_, first)) = settled_on.first() {
        for (order, status) in &settled_on[1..] {
            if status != first { faults.push(format!("{}: {order:?} settles on \"{status}\", the first order on \"{first}\"", named.name)); }
        }
    }
    faults
}

fn run_named(cells: &[Named]) {
    let mut faults = Vec::new();
    for named in cells {
        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| every_order(named)))
            .unwrap_or_else(|_| vec![format!("{}: panicked (above)", named.name)]);
        eprintln!("named cell {}: {} faults", named.name, found.len());
        faults.extend(found);
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

fn twofail_box2_high(app: &mut App, cx: &mut Cx) -> String { size(app, cx, "Box 2", 1, "20") }

fn twofail_box2_high_then_hole_off() -> (Cx, App) {
    let (mut cx, mut app) = twofail();
    twofail_box2_high(&mut app, &mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

fn hole_off(app: &mut App, cx: &mut Cx) -> String { suppress(app, cx, "Hole 1", true).unwrap() }

/// Chamfer 1 (failing at 15 mm, settled) repaired by a field applied with no status of its own:
/// the receipt that stands is the last command's.
fn chamfer_repaired_unsaid(app: &mut App, cx: &mut Cx) -> String {
    let _ = crate::fields::apply_field(&mut app.s.doc, CHAMFER, Field::Size(0), "1");
    app.document_changed(cx);
    receipt(app)
}

fn alike_start() -> (Cx, App) { orders::bracket_and_two_boxes() }

fn both_boxes_fail(app: &mut App, cx: &mut Cx) -> String {
    for name in ["Fillet 2", "Fillet 3"] {
        let id = by_name(app, name);
        let _ = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), "50");
    }
    app.status(cx, "Both fillets 50 mm");
    app.document_changed(cx);
    "Both fillets 50 mm".into()
}

fn enclosure_hole_off() -> (Cx, App) {
    let (mut cx, mut app) = orders::opened_as_saved(ENCLOSURE);
    settled(&mut app, &mut cx);
    suppress(&mut app, &mut cx, "Hole 1", true).unwrap();
    settled(&mut app, &mut cx);
    (cx, app)
}

fn hole_on(app: &mut App, cx: &mut Cx) -> String { suppress(app, cx, "Hole 1", false).unwrap() }

fn chamfer_beside_four_holes(app: &mut App, cx: &mut Cx) -> String { size(app, cx, "Chamfer 1", 0, "2") }

/// A plate with a Hole at four points of a sketch on its top.
fn plate_with_four_holes() -> (Cx, App) { plate(true) }

/// The plate with its sketch of four points and no Hole yet (the start of v0.31's step 2).
fn plate_with_four_points() -> (Cx, App) { plate(false) }

fn plate(hole: bool) -> (Cx, App) {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    let plate = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_shape(plate, solid_model::Shape::Box { width: 100., height: 10., depth: 60. });
    app.s.doc.set_position(plate, [0.; 3]);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(plate).unwrap()).unwrap();
    let top = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(top as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = app.s.doc.add_sketch(plane);
    app.s.doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    for at in [[-40., 20.], [-40., -20.], [40., 20.], [40., -20.]] { app.s.doc.sketch_add_point(sketch, at, &[]).unwrap(); }
    if hole { app.s.doc.hole_at_sketch_points(plate, sketch, solid_model::HoleSpec::default(), 4., None).unwrap(); }
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

/// Hole pressed with the sketch selected: one Hole at its four points.
fn hole_at_the_points(app: &mut App, cx: &mut Cx) -> String {
    select(app, cx, "Sketch 1").unwrap();
    app.command(cx, Command::Finish(crate::finish::Finish::Hole));
    let receipt = app.ui.label(cx, ids!(status)).text();
    assert!(receipt.starts_with("Created Hole 1: at the 4 points of sketch 1"), "{receipt}");
    "Created Hole 1: at the 4 points of sketch 1".into()
}

fn plate_hole_off() -> (Cx, App) {
    let (mut cx, mut app) = plate_with_four_holes();
    suppress(&mut app, &mut cx, "Hole 1", true).unwrap();
    settled(&mut app, &mut cx);
    (cx, app)
}

/// A fifth point of the Hole's sketch off the plate: one hole has nothing to cut.
fn point_off_plate(app: &mut App, cx: &mut Cx) -> String {
    let sketch = by_name(app, "Sketch 1");
    app.s.doc.sketch_add_point(sketch, [80., 0.], &[]).unwrap();
    app.status(cx, "Point added");
    app.document_changed(cx);
    "Point added".into()
}

fn plate_with_a_point_off() -> (Cx, App) {
    let (mut cx, mut app) = plate_with_four_holes();
    point_off_plate(&mut app, &mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
}

fn rename_plate(app: &mut App, cx: &mut Cx) -> String { typed(app, cx, "Box 1", Field::Name, "Plate") }

fn rename_hole(app: &mut App, cx: &mut Cx) -> String { typed(app, cx, "Hole 1", Field::Name, "Corner holes") }

fn sketch_opened(app: &mut App, cx: &mut Cx) -> String {
    app.command(cx, Command::Sketch(crate::features::SketchCommand::New(solid_engine::Plane::Xy)));
    app.ui.label(cx, ids!(status)).text()
}

fn fifth_point(app: &mut App, cx: &mut Cx) -> String {
    let sketch = by_name(app, "Sketch 1");
    app.s.doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
    app.status(cx, "Point added");
    app.document_changed(cx);
    "Point added".into()
}

const FINDINGS: [Named; 4] = [
    Named { name: "finding 1: twofail, Box 2 repaired, Fillet 1 still fails", start: twofail, edit: twofail_box2_high,
        has: &["Fillet 1 failed"], not: &["Fillet 2"], own: Some("Box 2"), panel: &[] },
    Named { name: "finding 2: Hole 1 suppressed beside the failing Fillet 1", start: twofail_box2_high_then_hole_off, edit: hole_off,
        has: &["Every other feature of Part 1 that is not suppressed is built"], not: &["Every other feature of Part 1 is built"], own: Some("Hole 1"), panel: &[] },
    Named { name: "finding 3: an edit that writes nothing clears the failure", start: bracket_chamfer_fails, edit: chamfer_repaired_unsaid,
        has: &[], not: &["failed"], own: None, panel: &[] },
    Named { name: "finding 4: two parts failing alike, both said", start: alike_start, edit: both_boxes_fail,
        has: &["Fillet 2 failed", "Fillet 3 failed"], not: &[], own: None, panel: &[] },
];

/// N-139's three cases as N-165 rules them: a full count is the tree's, and the bar's only in
/// the receipt of the command whose own row it is.
const NOTICES: [Named; 9] = [
    Named { name: "N-139 1: Hole 1 switched on under Mirror 1 and Mirror 2", start: enclosure_hole_off, edit: hole_on,
        has: &[], not: &["Mirror 1:", "Mirror 2:"], own: Some("Hole 1"), panel: &[] },
    Named { name: "N-139 2: a Chamfer typed beside a Hole of four", start: bracket, edit: chamfer_beside_four_holes,
        has: &[], not: &["holes cut"], own: Some("Chamfer 1"), panel: &[] },
    Named { name: "N-139 3: a point added to the sketch a Hole reads", start: plate_with_four_holes, edit: fifth_point,
        has: &[], not: &["Hole 1:", "5 of 5"], own: None, panel: &[] },
    Named { name: "own: Hole 1 of four switched on", start: plate_hole_off, edit: hole_on,
        has: &["Hole 1 enabled. 4 of 4 holes cut"], not: &["Hole 1:"], own: Some("Hole 1"), panel: &[] },
    Named { name: "own: a Hole made at a sketch's four points", start: plate_with_four_points, edit: hole_at_the_points,
        has: &["Created Hole 1: at the 4 points of sketch 1. 4 of 4 holes cut"], not: &["Hole 1: 4 of 4"], own: Some("Hole 1"), panel: &[] },
    Named { name: "short: a fifth point off the plate", start: plate_with_four_holes, edit: point_off_plate,
        has: &["Point added. Hole 1: 4 of 5 holes cut"], not: &[], own: None, panel: &[] },
    Named { name: "short: a rename beside a short count", start: plate_with_a_point_off, edit: rename_plate,
        has: &["Renamed to Plate. Hole 1: 4 of 5 holes cut"], not: &[], own: Some("Plate"), panel: &[] },
    // N-175 (2), smalls2 D.1: a rename's receipt is the rename alone, not its row's full count.
    Named { name: "own: a rename of a Hole of four, all cut", start: plate_with_four_holes, edit: rename_hole,
        has: &["Renamed to Corner holes"], not: &["4 of 4"], own: None, panel: &[] },
    Named { name: "short: a sketch opened beside a short count", start: plate_with_a_point_off, edit: sketch_opened,
        has: &[], not: &["4 of 5"], own: None, panel: &[] },
];

#[test]
fn the_reviewers_findings_in_every_order() { run_named(&FINDINGS); }

#[test]
fn a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order() { run_named(&NOTICES); }

// N-165 and N-180 (refgone2): a stored edge found with an end it was picked at no longer at it.
// Both kinds ("ends elsewhere", "end face gone") say that what was picked is no longer what is
// made, so both are health (`short`, N-165's first kind). Cells by the table's own lists: the
// rows that store an edge (a Fillet, a Chamfer, a sketch's line), each in both kinds, and the
// two kinds of command (another row's, a rename; the row's own, its selection). After another
// row's command the bar says the notice once, after the receipt, by the row's name, as it says
// a short count; the receipt of the row's own command says it once, and the health does not
// say it again; the row's panel says it, whatever came before. Edges' receipt, the row's other
// own command, is held in `edge_edit::tests` (`edges_counts_each_kind_of_unheld_end_by_edge`).
// No row both counts and stores an edge (counts are Holes' and patterns'), so the row with both
// has no cell here.

const S1H0: &str = include_str!("../../../../docs/notes/2026-12-07/review-ag-2-parts/s1-h0-left-line-dragged-to-6.solid");
const H4: &str = include_str!("../../../../docs/notes/2026-12-06/review-ag-parts/h4-hole-deleted.solid");
const B1: &str = include_str!("../../../../docs/notes/2026-12-07/review-ag-2-parts/b1-bracket-circle-60.solid");
const LINK_H1: &str = include_str!("../../../../docs/notes/2026-12-07/review-ag-3-parts/h1-link-curve5-redrawn-says-ends-elsewhere.solid");

/// The words of each row's notice, as its panel says them (review AG's parts; the Chamfer's
/// block is made below).
macro_rules! fillet_elsewhere { () => { "The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to end, 44 mm. Open Edges and press Return to keep it as it is now" } }
macro_rules! fillet_gone { () => { "The edge Extrude 1 edge (Line 1 / end) ended at Extrude 2 (removed) where it was picked, and that face is gone; it is rounded from end to end, 100 mm now. Open Edges and press Return to keep it as it is now" } }
macro_rules! chamfer_elsewhere { () => { "The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is bevelled from end to end, 100 mm. Open Edges and press Return to keep it as it is now" } }
macro_rules! chamfer_gone { () => { "The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is bevelled from end to end, 65 mm now. Open Edges and press Return to keep it as it is now" } }
macro_rules! b1_sketch { () => { "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now" } }
macro_rules! b1_fillet { () => { "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the end of Extrude 2 and the end of Extrude 2, the copy of Mirror 1 where it was picked; it is rounded from end to end, 100 mm. Open Edges and press Return to keep it as it is now" } }
macro_rules! h1_sketch { () => { "The edge at Extrude 1 top / Extrude 3 Circle 1 ended at the side of Extrude 1 along a curve no longer in its sketch where it was picked, and that face is gone; the edge is 39.931 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now" } }

/// G1 (review AG): the block's left line dragged past the hole; Fillet 1 ends elsewhere.
fn g1_fillet() -> (Cx, App) { orders::opened_as_saved(S1H0) }
/// The hole deleted (review AG): Fillet 1's end face is gone.
fn hole_deleted_fillet() -> (Cx, App) { orders::opened_as_saved(H4) }
/// The bracket at 60 (review AG): the slot's Sketch 4 and Fillet 1 end elsewhere.
fn bracket_at_60() -> (Cx, App) { orders::opened_as_saved(B1) }
/// The link's line drawn again on its own ends (review AG's H1): Sketch 4's end face is gone.
fn link_line_drawn_again() -> (Cx, App) { orders::opened_as_saved(LINK_H1) }

/// A 100 x 40 x 20 block, one Cut of two r5 circles on its front line at x -20 and 20, and a
/// 1 mm Chamfer on the left piece of the top front edge (25 mm), stored by its name. Moved:
/// both circles moved into the block (their walls still made), the front edge is whole, 100
/// mm, and ends elsewhere (a circle moved alone leaves a piece still cut by the other, which
/// N-151 refuses). Deleted: the left circle deleted, its end face gone, the piece runs to the
/// right circle's wall, 65 mm. Bevelled whole either way: the volume against the hand figure.
fn chamfer_on_a_piece(moved: bool) -> (Cx, App) {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(solid_engine::Plane::Xy);
    for x in [-20., 20.] { d.sketch_add(s2, solid_engine::Outline::Circle { center: [x, -20.], radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(solid_model::CombineMode::Cut, &[e1, e2]).unwrap();
    let at = [-40., -20., 20.];
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cut).unwrap()).unwrap();
    let name = mesh.edge_name(mesh.edge_at(at).unwrap() as usize).unwrap();
    let chamfer = app.s.doc.chamfer(cut, 1., vec![at]).unwrap();
    app.s.doc.set_pick_names(chamfer, vec![Some(name)]);
    let g = app.s.doc.sketch_geometry(s2).unwrap();
    let circles: Vec<_> = g.curves.iter().filter_map(|(id, c)| match c {
        solid_engine::Curve::Circle { center, .. } => g.points.iter().find(|p| p.0 == *center).map(|p| (*id, *center, p.1[0])),
        _ => None,
    }).collect();
    assert_eq!(circles.len(), 2);
    for &(id, centre, x) in &circles {
        if moved { app.s.doc.sketch_move_point(s2, centre, [x, 0.]).unwrap(); }
        else if x < 0. { app.s.doc.sketch_remove_curve(s2, id).unwrap(); }
    }
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    let hole = std::f64::consts::PI * 25. * 20.;
    let by_hand = if moved { 80000. - 2. * hole - 100. * 0.5 } else { 80000. - hole / 2. - 65. * 0.5 };
    let body = &app.s.bodies[&chamfer];
    // The bevel's end on the right circle's curved wall is a little off a square end.
    assert!(body.current && body.mesh.exact && (body.mesh.volume - by_hand).abs() < 0.01,
        "{} by hand {by_hand}; {:?}", body.mesh.volume, app.s.failure_text(chamfer));
    (cx, app)
}

fn chamfer_ends_elsewhere() -> (Cx, App) { chamfer_on_a_piece(true) }
fn chamfer_end_face_gone() -> (Cx, App) { chamfer_on_a_piece(false) }

fn rename_box(app: &mut App, cx: &mut Cx) -> String { typed(app, cx, "Box 1", Field::Name, "Block") }
fn rename_cut(app: &mut App, cx: &mut Cx) -> String { typed(app, cx, "Cut 1", Field::Name, "Notches") }
fn rename_plane(app: &mut App, cx: &mut Cx) -> String { typed(app, cx, "Plane 1", Field::Name, "Datum") }
fn rename_sketch_2(app: &mut App, cx: &mut Cx) -> String { typed(app, cx, "Sketch 2", Field::Name, "Bosses") }

/// The row selected in the tree: the receipt, as the bar shows it.
fn selected(app: &mut App, cx: &mut Cx, name: &str) -> String {
    select(app, cx, name).unwrap();
    app.ui.label(cx, ids!(status)).text()
}
fn select_fillet(app: &mut App, cx: &mut Cx) -> String { selected(app, cx, "Fillet 1") }
fn select_chamfer(app: &mut App, cx: &mut Cx) -> String { selected(app, cx, "Chamfer 1") }
fn select_sketch_4(app: &mut App, cx: &mut Cx) -> String { selected(app, cx, "Sketch 4") }

const UNHELD_FILLETS: [Named; 4] = [
    Named { name: "unheld: a Fillet that ends elsewhere, another row renamed", start: g1_fillet, edit: rename_box,
        has: &["Renamed to Block", concat!("Fillet 1: ", fillet_elsewhere!())], not: &[], own: Some("Block"),
        panel: &[("Fillet 1", fillet_elsewhere!())] },
    Named { name: "unheld: a Fillet that ends elsewhere, selected", start: g1_fillet, edit: select_fillet,
        has: &[fillet_elsewhere!()], not: &["Fillet 1: The edge"], own: None, panel: &[("Fillet 1", fillet_elsewhere!())] },
    Named { name: "unheld: a Fillet whose end face is gone, another row renamed", start: hole_deleted_fillet, edit: rename_box,
        has: &["Renamed to Block", concat!("Fillet 1: ", fillet_gone!())], not: &[], own: Some("Block"),
        panel: &[("Fillet 1", fillet_gone!())] },
    Named { name: "unheld: a Fillet whose end face is gone, selected", start: hole_deleted_fillet, edit: select_fillet,
        has: &[fillet_gone!()], not: &["Fillet 1: The edge"], own: None, panel: &[("Fillet 1", fillet_gone!())] },
];

const UNHELD_CHAMFERS: [Named; 3] = [
    Named { name: "unheld: a Chamfer that ends elsewhere, another row renamed", start: chamfer_ends_elsewhere, edit: rename_cut,
        has: &["Renamed to Notches", concat!("Chamfer 1: ", chamfer_elsewhere!())], not: &[], own: Some("Notches"),
        panel: &[("Chamfer 1", chamfer_elsewhere!())] },
    Named { name: "unheld: a Chamfer whose end face is gone, another row renamed", start: chamfer_end_face_gone, edit: rename_cut,
        has: &["Renamed to Notches", concat!("Chamfer 1: ", chamfer_gone!())], not: &[], own: Some("Notches"),
        panel: &[("Chamfer 1", chamfer_gone!())] },
    Named { name: "unheld: a Chamfer whose end face is gone, selected", start: chamfer_end_face_gone, edit: select_chamfer,
        has: &[chamfer_gone!()], not: &["Chamfer 1: The edge"], own: None, panel: &[("Chamfer 1", chamfer_gone!())] },
];

const UNHELD_SKETCHES: [Named; 4] = [
    Named { name: "unheld: a sketch and a Fillet that end elsewhere, another row renamed", start: bracket_at_60, edit: rename_plane,
        has: &["Renamed to Datum", concat!("Sketch 4: ", b1_sketch!()), concat!("Fillet 1: ", b1_fillet!())], not: &[], own: Some("Datum"),
        panel: &[("Sketch 4", b1_sketch!()), ("Fillet 1", b1_fillet!())] },
    Named { name: "unheld: a sketch that ends elsewhere, selected", start: bracket_at_60, edit: select_sketch_4,
        has: &[b1_sketch!(), concat!("Fillet 1: ", b1_fillet!())], not: &["Sketch 4: The edge"], own: None,
        panel: &[("Sketch 4", b1_sketch!())] },
    Named { name: "unheld: a sketch whose end face is gone, another row renamed", start: link_line_drawn_again, edit: rename_sketch_2,
        has: &["Renamed to Bosses", concat!("Sketch 4: ", h1_sketch!())], not: &[], own: Some("Bosses"),
        panel: &[("Sketch 4", h1_sketch!())] },
    Named { name: "unheld: a sketch whose end face is gone, selected", start: link_line_drawn_again, edit: select_sketch_4,
        has: &[h1_sketch!()], not: &["Sketch 4: The edge"], own: None, panel: &[("Sketch 4", h1_sketch!())] },
];

#[test]
fn an_unheld_end_is_health_on_a_fillet_in_every_order() { run_named(&UNHELD_FILLETS); }

#[test]
fn an_unheld_end_is_health_on_a_chamfer_in_every_order() { run_named(&UNHELD_CHAMFERS); }

#[test]
fn an_unheld_end_is_health_on_a_sketch_in_every_order() { run_named(&UNHELD_SKETCHES); }

// N-294 (refsay1, stage 2): a sketch on a free plane says an end no longer held as a sketch on
// a face does (review AL's `driven-0`), and a sketch's line on an edge picked whole that has
// split says so, on either kind of sketch, with the length of the nearer piece it follows. The
// same oracle: the row's caption, its panel, and the bar once, in the tree's order.

const DRIVEN_0: &str = include_str!("../../../../docs/notes/2026-12-12/review-al-5-evidence/parts/driven-0.solid.unchecked");

macro_rules! driven_sketch { () => { "The edge Extrude 1 edge (start / Line 1) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now" } }
macro_rules! split_sketch { () => { "The edge Extrude 1 edge (Line 1 / end) has split; the line follows the piece nearer where it was, 55 mm now. Edit Sketch, click its line, press Replace Reference and click the piece it should follow" } }

/// Review AL's `driven-0` (its fifth read, item 1): Sketch 2's opening moved from (20, -20) to
/// (20, 0), so Sketch 5's line, on a free plane, follows the whole top front edge and Extrude 5
/// goes from 65 x 60 x 3 to 100 x 60 x 3, 11700 to 18000 mm3, by the reviewer's hand.
fn driven_0_opening_moved() -> (Cx, App) {
    let (mut cx, mut app) = orders::opened_as_saved(DRIVEN_0);
    settled(&mut app, &mut cx);
    let extrude = by_name(&app, "Extrude 5");
    assert!((app.s.bodies[&extrude].mesh.volume - 11700.).abs() < 1e-3, "{}", app.s.bodies[&extrude].mesh.volume);
    let s2 = by_name(&app, "Sketch 2");
    let g = app.s.doc.sketch_geometry(s2).unwrap();
    let centre = g.curves.iter().find_map(|(_, c)| match c {
        solid_engine::Curve::Circle { center, .. } if g.points.iter().any(|p| p.0 == *center && p.1 == [20., -20.]) => Some(*center),
        _ => None,
    }).unwrap();
    app.s.doc.sketch_move_point(s2, centre, [20., 0.]).unwrap();
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    let body = &app.s.bodies[&extrude];
    assert!(body.current && (body.mesh.volume - 18000.).abs() < 1e-3, "{}", body.mesh.volume);
    (cx, app)
}

/// A 100 x 40 x 20 block cut by an r5 circle inside it at (10, 0); Sketch 3, on the block's top
/// (`on_face`) or on a free plane at z 40, holds its line on the whole top front edge, 100 mm,
/// with a 12 mm wide rectangle Equal to it, extruded 3 (36 mm3 a mm of line). The circle moved
/// onto the front line, (10, -20): the edge splits into -50..5 and 15..50, and the line follows
/// the piece nearer where it was, -50..5 (N-135, step 5): 55 mm, 1980 mm3 by hand.
fn a_sketch_on_a_whole_edge_that_splits(on_face: bool) -> (Cx, App) {
    use solid_engine::{Constraint, Engine, Outline, Plane};
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    d.sketch_add(s2, Outline::Circle { center: [10., 0.], radius: 5. }).unwrap();
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(solid_model::CombineMode::Cut, &[e1, e2]).unwrap();
    let part = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cut).unwrap()).unwrap();
    let d = &mut app.s.doc;
    let top = || {
        let face = part.face_at([0., 10., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = part.sketch_support(face).unwrap();
        let frame = part.resolve_sketch_plane(&name, &grid, plane).unwrap();
        (name, grid, plane, frame)
    };
    let sk = if on_face {
        let (name, grid, plane, frame) = top();
        let id = d.add_sketch(plane);
        d.attach_sketch(id, cut, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        id
    } else { d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap() };
    d.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [100., 12.] }).unwrap();
    let edges = if on_face {
        let (name, _, _, frame) = top();
        part.project_edges(&name, frame).unwrap()
    } else {
        MeshEngine::new().build(&d.sketch_projection_query(sk, &[cut], &Default::default(), &Default::default()).unwrap()).unwrap().sketch_edges.to_vec()
    };
    let e = edges.iter().find(|e| e.unique && e.name.faces.len() == 2 && e.name.faces.iter().any(|f| f.role == "top")
        && matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { a, b }) if (a[1] + 20.).abs() < 1e-5 && (b[1] + 20.).abs() < 1e-5
            && (a[0] - b[0]).abs() > 100. - 1e-5))
        .expect("the whole top front edge").clone();
    let line = d.edit_on_part(sk, None, |d| d.convert_edges(sk, &[e], true)).unwrap()[0];
    d.edit_on_part(sk, None, |d| d.sketch_constrain_many(sk, &[Constraint::Equal(1, line), Constraint::Length(2, 12.)])).unwrap();
    let x = d.extrude(sk, 3.).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    assert!((app.s.bodies[&x].mesh.volume - 3600.).abs() < 1e-3, "{}", app.s.bodies[&x].mesh.volume);
    let g = app.s.doc.sketch_geometry(s2).unwrap();
    let centre = g.points.iter().find(|p| p.1 == [10., 0.]).unwrap().0;
    app.s.doc.sketch_move_point(s2, centre, [10., -20.]).unwrap();
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    let body = &app.s.bodies[&x];
    assert!(body.current && (body.mesh.volume - 1980.).abs() < 1e-3, "{}", body.mesh.volume);
    (cx, app)
}

/// Review AL's eleventh read, finding 4 (N-316, its `mixed.solid`): a sketch on a free plane at z
/// 40 holding two lines, the front edge's piece 5..50 (by its ends, between an r5 circle at
/// (0, -20) and the block's end) and the whole rear edge (y 20), with a 12 mm wide rectangle
/// Equal to the front line, extruded 3: 45 mm, 1620 mm3. The first circle moved inside, (0, 0),
/// and the second, (10, 9), onto the rear line, (10, 20): the front line follows the whole
/// edge, 100 mm (3600 mm3, by hand), and ends elsewhere; the rear edge splits into -50..5 and
/// 15..50 and its line follows the nearer piece, 55 mm. Each sentence is followed by its own
/// door, each said once: the same edge kept for the first, a piece to follow for the second.
fn a_sketch_with_one_edge_longer_and_another_split() -> (Cx, App) {
    use solid_engine::{Constraint, Engine, Outline, Plane};
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    for c in [[0., -20.], [10., 9.]] { d.sketch_add(s2, Outline::Circle { center: c, radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(solid_model::CombineMode::Cut, &[e1, e2]).unwrap();
    let sk = d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap();
    d.sketch_add(sk, Outline::Rect { center: [-27.5, 0.], size: [45., 12.] }).unwrap();
    let edges = MeshEngine::new().build(&d.sketch_projection_query(sk, &[cut], &Default::default(), &Default::default()).unwrap()).unwrap().sketch_edges.to_vec();
    let line_at = |y: f64, from: f64, to: f64| edges.iter().find(|e| e.unique && e.name.faces.len() == 2 && e.name.faces.iter().any(|f| f.role == "top")
        && matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { a, b }) if (a[1] - y).abs() < 1e-5 && (b[1] - y).abs() < 1e-5
            && (a[0].min(b[0]) - from).abs() < 1e-5 && (a[0].max(b[0]) - to).abs() < 1e-5))
        .unwrap_or_else(|| panic!("no edge at y {y} from {from} to {to}")).clone();
    let (front, rear) = (line_at(-20., 5., 50.), line_at(20., -50., 50.));
    let lines = d.edit_on_part(sk, None, |d| d.convert_edges(sk, &[front, rear], true)).unwrap();
    d.edit_on_part(sk, None, |d| d.sketch_constrain_many(sk, &[Constraint::Equal(1, lines[0]), Constraint::Length(2, 12.)])).unwrap();
    let x = d.extrude(sk, 3.).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    assert!((app.s.bodies[&x].mesh.volume - 1620.).abs() < 1e-3, "{}", app.s.bodies[&x].mesh.volume);
    let g = app.s.doc.sketch_geometry(s2).unwrap();
    for (from, to) in [([0., -20.], [0., 0.]), ([10., 9.], [10., 20.])] {
        let centre = g.points.iter().find(|p| p.1 == from).unwrap().0;
        app.s.doc.sketch_move_point(s2, centre, to).unwrap();
    }
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    let body = &app.s.bodies[&x];
    assert!(body.current && (body.mesh.volume - 3600.).abs() < 1e-3, "{}", body.mesh.volume);
    (cx, app)
}

macro_rules! mixed_sketch { () => { "The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now. The edge Extrude 1 edge (Line 3 / end) has split; the line follows the piece nearer where it was, 55 mm now. Edit Sketch, click its line, press Replace Reference and click the piece it should follow" } }

fn face_sketch_split() -> (Cx, App) { a_sketch_on_a_whole_edge_that_splits(true) }
fn plane_sketch_split() -> (Cx, App) { a_sketch_on_a_whole_edge_that_splits(false) }
fn select_sketch_3(app: &mut App, cx: &mut Cx) -> String { selected(app, cx, "Sketch 3") }
fn select_sketch_5(app: &mut App, cx: &mut Cx) -> String { selected(app, cx, "Sketch 5") }

const SAID_IN_STAGE_2: [Named; 8] = [
    Named { name: "both: a sketch with one edge longer and another split, another row renamed", start: a_sketch_with_one_edge_longer_and_another_split, edit: rename_cut,
        has: &["Renamed to Notches", concat!("Sketch 3: ", mixed_sketch!())], not: &[], own: Some("Notches"),
        panel: &[("Sketch 3", mixed_sketch!())] },
    Named { name: "both: a sketch with one edge longer and another split, selected", start: a_sketch_with_one_edge_longer_and_another_split, edit: select_sketch_3,
        has: &[mixed_sketch!()], not: &["Sketch 3: The edge"], own: None, panel: &[("Sketch 3", mixed_sketch!())] },
    Named { name: "unheld: a sketch on a free plane that ends elsewhere, another row renamed", start: driven_0_opening_moved, edit: rename_cut,
        has: &["Renamed to Notches", concat!("Sketch 5: ", driven_sketch!())], not: &[], own: Some("Notches"),
        panel: &[("Sketch 5", driven_sketch!())] },
    Named { name: "unheld: a sketch on a free plane that ends elsewhere, selected", start: driven_0_opening_moved, edit: select_sketch_5,
        has: &[driven_sketch!()], not: &["Sketch 5: The edge"], own: None, panel: &[("Sketch 5", driven_sketch!())] },
    Named { name: "split: a sketch on a face whose whole edge split, another row renamed", start: face_sketch_split, edit: rename_cut,
        has: &["Renamed to Notches", concat!("Sketch 3: ", split_sketch!())], not: &[], own: Some("Notches"),
        panel: &[("Sketch 3", split_sketch!())] },
    Named { name: "split: a sketch on a face whose whole edge split, selected", start: face_sketch_split, edit: select_sketch_3,
        has: &[split_sketch!()], not: &["Sketch 3: The edge"], own: None, panel: &[("Sketch 3", split_sketch!())] },
    Named { name: "split: a sketch on a free plane whose whole edge split, another row renamed", start: plane_sketch_split, edit: rename_cut,
        has: &["Renamed to Notches", concat!("Sketch 3: ", split_sketch!())], not: &[], own: Some("Notches"),
        panel: &[("Sketch 3", split_sketch!())] },
    Named { name: "split: a sketch on a free plane whose whole edge split, selected", start: plane_sketch_split, edit: select_sketch_3,
        has: &[split_sketch!()], not: &["Sketch 3: The edge"], own: None, panel: &[("Sketch 3", split_sketch!())] },
];

#[test]
fn a_free_plane_sketch_s_unheld_end_and_a_split_whole_edge_are_health_in_every_order() {
    run_named(&SAID_IN_STAGE_2);
    // The row's caption, as the tree shows it.
    for (start, row, caption) in [(driven_0_opening_moved as fn() -> (Cx, App), "Sketch 5", "ends elsewhere"),
        (face_sketch_split, "Sketch 3", "edge split"), (plane_sketch_split, "Sketch 3", "edge split")] {
        let (_cx, app) = start();
        let rows = app.s.tree_rows();
        assert!(rows.iter().any(|r| r.name == format!("{row} ({caption})")), "{row}: {:?}", rows.iter().map(|r| &r.name).collect::<Vec<_>>());
    }
}

fn count_in(caption: &str) -> Option<(usize, usize)> {
    let (_, rest) = caption.split_once(" (")?;
    let count = rest.trim_end_matches(')').rsplit(", ").next()?.strip_suffix(" cut")?;
    let (cut, of) = count.split_once(" of ")?;
    Some((cut.parse().ok()?, of.parse().ok()?))
}

/// The counts the tree shows ("Mirror 1 (2 of 2 cut)"), by row, for rows not marked failed
/// (a failed row's count is its failure's reason).
fn tree_counts(app: &App) -> HashMap<String, (usize, usize)> {
    app.s.tree_rows().into_iter().filter(|r| !r.heading && matches!(r.mark, Mark::Built | Mark::Building)).filter_map(|r| {
        let name = &app.s.doc.item(r.id)?.name;
        Some((name.clone(), count_in(r.name.strip_prefix(name)?)?))
    }).collect()
}

/// Short notices are checked against the tree and panels. A full count
/// follows only its own receipt, without the row name. A row with no
/// count on the tree has none on the bar.
fn notices_against_tree(app: &App, status: &str, receipt: &str, own: Option<&str>) -> Vec<String> {
    let mut faults = Vec::new();
    notices::check(app, status);
    let counts = tree_counts(app);
    for item in app.s.doc.items() {
        let said = status.split(&format!("{}: ", item.name)).skip(1).filter(|rest| by_count(rest)).count();
        match counts.get(&item.name) {
            Some(&(cut, of)) if cut < of => continue, // checked with the other short rows above
            Some(&(cut, of)) => {
                if said > 0 { faults.push(format!("the tree shows {} ({cut} of {of}), full, and the status says it by name: {status}", item.name)); }
                if own == Some(item.name.as_str()) && !status.starts_with(&format!("{receipt}. {cut} of {of} ")) {
                    faults.push(format!("the tree shows the receipt's own row {} ({cut} of {of}) and the receipt does not say it: {status}", item.name));
                }
            }
            None => if said > 0 { faults.push(format!("{} is said with a count the tree does not show: {status}", item.name)) },
        }
    }
    if own.is_none_or(|own| !counts.get(own).is_some_and(|(cut, of)| cut == of)) {
        // No own full count: nothing after the receipt is a bare count.
        if let Some(rest) = status.strip_prefix(receipt).and_then(|r| r.strip_prefix(". ")) {
            if by_count(rest) { faults.push(format!("a count follows the receipt \"{receipt}\", whose own row shows none: {status}")); }
        }
    }
    faults
}

fn by_count(rest: &str) -> bool {
    matches!(rest.split_whitespace().take(3).collect::<Vec<_>>().as_slice(),
        [n, "of", m] if n.parse::<usize>().is_ok() && m.parse::<usize>().is_ok())
}

/// Every order of the kinds of answer for the long-build cells: one message at a time in turn,
/// or each kind whole in turn.
const LONG_ORDERS: [(bool, [Answer; 3]); 12] = {
    use Answer::*;
    let kinds = [[Display, Nested, History], [Display, History, Nested], [Nested, Display, History],
        [Nested, History, Display], [History, Display, Nested], [History, Nested, Display]];
    [(false, kinds[0]), (false, kinds[1]), (false, kinds[2]), (false, kinds[3]), (false, kinds[4]), (false, kinds[5]),
     (true, kinds[0]), (true, kinds[1]), (true, kinds[2]), (true, kinds[3]), (true, kinds[4]), (true, kinds[5])]
};

/// Take the answers in this order, every final answer of a withheld body left in the gate,
/// until nothing else is to come; after every take the status is read against the tree.
fn take_with_long_build(app: &mut App, cx: &mut Cx, (whole, kinds): (bool, [Answer; 3]), own: Option<&str>,
    receipt: &str, faults: &mut Vec<String>, label: &str) {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Gate);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    let withheld = app.s.gate.as_ref().unwrap().withheld.clone();
    #[cfg(feature = "testtime")]
    let mut wait_span = None;
    let mut next = 0;
    loop {
        let waiting = app.s.gate_waiting();
        let Some(at) = (0..3).map(|i| (next + i) % 3).find(|&i| waiting.contains(&kinds[i])) else {
            #[cfg(feature = "testtime")]
            wait_span.get_or_insert_with(|| solid_engine::testtime::span(solid_engine::testtime::Phase::Wait));
            let pending: Vec<ItemId> = app.s.root_builds.pending.iter().chain(&app.s.nested_builds.pending).copied().collect();
            let history = app.s.history.request.as_ref().is_none_or(|(revision, document, roots)| *revision != app.s.root_builds.revision
                || *document != app.s.doc.revision() || roots.iter().all(|id| app.s.history.parts.contains_key(id)));
            if history && pending.iter().all(|id| withheld.contains(id)) { break; }
            let before = combine::TAKES.get();
            notices::take(app, cx);
            assert!(std::time::Instant::now() < end, "{label}: nothing came and the round is not over");
            if combine::TAKES.get() == before {
                crate::tests::worker_notice::wait(end, format_args!("{label} pending display, nested or history answer"));
            }
            continue;
        };
        #[cfg(feature = "testtime")]
        drop(wait_span.take());
        next = at + 1;
        if whole { app.s.gate_release(kinds[at]) } else { app.s.gate_release_some(kinds[at], 1) }
        notices::take(app, cx);
        app.s.gate_hold_all();
        let status = app.ui.label(cx, ids!(status)).text();
        if !status.starts_with(receipt) { faults.push(format!("{label}: the receipt \"{receipt}\" is not at the start: {status}")); }
        // While a sketch or a question holds the bar, the bar is its words alone (N-159, N-163).
        let held = app.s.editor.is_some() || app.s.delete_question.is_some() || app.s.confirm_discard.is_some();
        if held && status != receipt { faults.push(format!("{label}: a sketch or a question holds the bar, and it reads: {status}")); }
        faults.extend(notices_against_tree(app, &status, receipt, own).into_iter().map(|f| format!("{label}: {f}")));
    }
}

/// N-159 and N-165 (review AI, finding 1): at every take, while a long build the tree does not
/// show is still pending, the counts in the status are what the tree shows now (a short one
/// said, a full one the tree's or its own receipt's); an edit made meanwhile gets only its own
/// words and the health, then and once the long build has ended. The long build is modelled by
/// the gate: the final answers of every body but the rows that count holes stay in it.
fn notice_said_in_the_take_the_tree_shows_it(named: &Named) {
    let mut faults = Vec::new();
    // SOLID_LONG_ORDERS=n takes the first n orders only (an evidence run); every order by default.
    let orders = std::env::var("SOLID_LONG_ORDERS").ok().and_then(|n| n.parse().ok()).unwrap_or(LONG_ORDERS.len());
    {
        for order in LONG_ORDERS.into_iter().take(orders) {
            let label = format!("{}, {order:?}", named.name);
            #[cfg(feature = "testtime")]
            let fixture = solid_engine::testtime::fixture(named.name);
            let (mut cx, mut app) = (named.start)();
            settled(&mut app, &mut cx);
            #[cfg(feature = "testtime")]
            drop(fixture);
            app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
            app.s.gate_release(Answer::History);
            app.s.gate_hold_all();
            let counted = |item: &solid_model::Item| item.kind.repeatable() || matches!(item.kind, solid_model::Kind::Hole { .. });
            let withheld: HashSet<ItemId> = app.s.doc.items().iter().filter(|i| i.is_body() && !counted(i)).map(|i| i.id).collect();
            app.s.gate.as_mut().unwrap().withheld = withheld;
            #[cfg(feature = "testtime")]
            app.s.gate.as_ref().unwrap().record_holds();
            let words = (named.edit)(&mut app, &mut cx);
            take_with_long_build(&mut app, &mut cx, order, named.own, &words, &mut faults, &format!("{label}, the edit"));
            let status = app.ui.label(&cx, ids!(status)).text();
            for not in named.not {
                if status.contains(not) { faults.push(format!("{label}: \"{not}\" is said while the long build is pending: {status}")); }
            }
            // A second edit, of a row that counts nothing, before the long build ends.
            let Some(row) = app.s.doc.items().iter().find(|i| i.is_body() && !counted(i)).map(|i| i.name.clone()) else { continue };
            let renamed = typed(&mut app, &mut cx, &row, Field::Name, "Renamed row");
            take_with_long_build(&mut app, &mut cx, order, Some("Renamed row"), &renamed, &mut faults, &format!("{label}, a later rename"));
            app.s.gate.as_mut().unwrap().withheld.clear();
            #[cfg(feature = "testtime")]
            app.s.gate.as_ref().unwrap().record_holds();
            for answer in crate::answer_gate::ANSWERS { app.s.gate_release(answer); }
            settled(&mut app, &mut cx);
            let status = app.ui.label(&cx, ids!(status)).text();
            faults.extend(notices_against_tree(&app, &status, &renamed, Some("Renamed row")).into_iter().map(|f| format!("{label}, the rename settled: {f}")));
            eprintln!("LONG {label}: {status}");
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

#[test]
fn a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_mirrors() {
    notice_said_in_the_take_the_tree_shows_it(&NOTICES[0]);
}

#[test]
fn a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer() {
    notice_said_in_the_take_the_tree_shows_it(&NOTICES[1]);
}

#[test]
fn a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_point() {
    notice_said_in_the_take_the_tree_shows_it(&NOTICES[2]);
}

/// Review AI's second read, findings A to D, as cells (N-165, point 5), on the enclosure: a
/// first edit (or none), then a second command before the first's answers have all come, the
/// answers then taken in every order; at every take the status is the second command's words
/// and the health the tree shows, and nothing else.
struct Quick {
    name: &'static str,
    /// The start, settled or (A) not.
    start: fn() -> (Cx, App),
    /// The first edit, with its own row; its answers stay in the gate.
    first: Option<(fn(&mut App, &mut Cx) -> String, Option<&'static str>)>,
    /// Before the second command, the first's answers taken until only the long builds wait (C).
    counts_first: bool,
    /// The second command: its words, its own row.
    then: fn(&mut App, &mut Cx) -> Option<String>,
    own: Option<&'static str>,
}

fn enclosure_opened() -> (Cx, App) { orders::opened_as_saved(ENCLOSURE) }

/// The enclosure with Hole 1 off and a row renamed: modified when Hole 1 is switched on again,
/// so New asks.
fn enclosure_modified_hole_off() -> (Cx, App) {
    let (mut cx, mut app) = enclosure_hole_off();
    typed(&mut app, &mut cx, "Sketch 7", Field::Name, "Sketch Y");
    settled(&mut app, &mut cx);
    (cx, app)
}

fn rename_sketch_6(app: &mut App, cx: &mut Cx) -> Option<String> { Some(typed(app, cx, "Sketch 6", Field::Name, "Sketch Z")) }
fn suppress_mirror_2(app: &mut App, cx: &mut Cx) -> Option<String> { suppress(app, cx, "Mirror 2", true) }
fn fillet_50(app: &mut App, cx: &mut Cx) -> Option<String> { Some(size(app, cx, "Fillet 1", 0, "50")) }
fn select_sketch_6(app: &mut App, cx: &mut Cx) -> Option<String> { select(app, cx, "Sketch 6")?; Some(app.ui.label(cx, ids!(status)).text()) }
fn delete_cancelled(app: &mut App, cx: &mut Cx) -> Option<String> {
    select(app, cx, "Hole 1")?;
    app.command(cx, Command::Delete);
    app.s.delete_question.as_ref()?;
    app.command(cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::No));
    Some(app.ui.label(cx, ids!(status)).text())
}
fn sketch_cue(app: &mut App, cx: &mut Cx) -> Option<String> {
    app.command(cx, Command::Sketch(crate::features::SketchCommand::New(solid_engine::Plane::Xy)));
    app.s.editor.as_ref()?;
    Some(app.ui.label(cx, ids!(status)).text())
}
fn delete_question(app: &mut App, cx: &mut Cx) -> Option<String> {
    select(app, cx, "Hole 1")?;
    app.command(cx, Command::Delete);
    app.s.delete_question.as_ref()?;
    Some(app.ui.label(cx, ids!(status)).text())
}
fn new_question(app: &mut App, cx: &mut Cx) -> Option<String> {
    if app.command(cx, Command::Discard(crate::state::Discard::New)) { return None; }
    Some(app.ui.label(cx, ids!(status)).text())
}

const HOLE_ON: Option<(fn(&mut App, &mut Cx) -> String, Option<&'static str>)> = Some((hole_on, Some("Hole 1")));

const QUICK: [Quick; 9] = [
    Quick { name: "A: opened, Sketch 6 renamed at once", start: enclosure_opened, first: None, counts_first: false, then: rename_sketch_6, own: Some("Sketch Z") },
    Quick { name: "B: Hole 1 on, Sketch 6 renamed at once", start: enclosure_hole_off, first: HOLE_ON, counts_first: false, then: rename_sketch_6, own: Some("Sketch Z") },
    Quick { name: "B: Hole 1 on, Mirror 2 suppressed at once", start: enclosure_hole_off, first: HOLE_ON, counts_first: false, then: suppress_mirror_2, own: Some("Mirror 2") },
    Quick { name: "B: Hole 1 on, Fillet 1 at 50 mm at once", start: enclosure_hole_off, first: HOLE_ON, counts_first: false, then: fillet_50, own: Some("Fillet 1") },
    Quick { name: "C: Hole 1 on, the counts shown, Sketch 6 selected", start: enclosure_hole_off, first: HOLE_ON, counts_first: true, then: select_sketch_6, own: None },
    Quick { name: "C: Hole 1 on, the counts shown, Delete cancelled", start: enclosure_hole_off, first: HOLE_ON, counts_first: true, then: delete_cancelled, own: None },
    Quick { name: "D: Hole 1 on, a sketch opened at once", start: enclosure_hole_off, first: HOLE_ON, counts_first: false, then: sketch_cue, own: None },
    Quick { name: "D: Hole 1 on, Delete's question at once", start: enclosure_hole_off, first: HOLE_ON, counts_first: false, then: delete_question, own: None },
    Quick { name: "D: Hole 1 on, New's question at once", start: enclosure_modified_hole_off, first: HOLE_ON, counts_first: false, then: new_question, own: None },
];

fn quick_cell(quick: &Quick) {
    let mut faults = Vec::new();
    let mut settled_on: Vec<String> = Vec::new();
    let orders = std::env::var("SOLID_LONG_ORDERS").ok().and_then(|n| n.parse().ok()).unwrap_or(LONG_ORDERS.len());
    for order in LONG_ORDERS.into_iter().take(orders) {
        let label = format!("{}, {order:?}", quick.name);
        let (mut cx, mut app) = (quick.start)();
        app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
        let counted = |item: &solid_model::Item| item.kind.repeatable() || matches!(item.kind, solid_model::Kind::Hole { .. });
        if let Some((first, own)) = quick.first {
            app.s.gate_release(Answer::History);
            app.s.gate_hold_all();
            let words = first(&mut app, &mut cx);
            if quick.counts_first {
                let withheld: HashSet<ItemId> = app.s.doc.items().iter().filter(|i| i.is_body() && !counted(i)).map(|i| i.id).collect();
                app.s.gate.as_mut().unwrap().withheld = withheld;
                #[cfg(feature = "testtime")]
                app.s.gate.as_ref().unwrap().record_holds();
                take_with_long_build(&mut app, &mut cx, order, own, &words, &mut faults, &format!("{label}, the first edit"));
            }
        }
        let Some(words) = (quick.then)(&mut app, &mut cx) else { faults.push(format!("{label}: the second command did not apply")); continue };
        take_with_long_build(&mut app, &mut cx, order, quick.own, &words, &mut faults, &format!("{label}, the second command"));
        app.s.gate.as_mut().unwrap().withheld.clear();
        #[cfg(feature = "testtime")]
        app.s.gate.as_ref().unwrap().record_holds();
        take_with_long_build(&mut app, &mut cx, order, quick.own, &words, &mut faults, &format!("{label}, the long builds"));
        #[cfg(feature = "testtime")]
        solid_engine::testtime::gate([false; 3], &HashSet::new());
        app.s.gate = None;
        settled(&mut app, &mut cx);
        let status = app.ui.label(&cx, ids!(status)).text();
        let held = app.s.editor.is_some() || app.s.delete_question.is_some() || app.s.confirm_discard.is_some();
        if held && status != words { faults.push(format!("{label}: settled, a sketch or a question holds the bar, and it reads: {status}")); }
        if !held {
            faults.extend(oracle(&words, &status, &read_tree(&app.s.doc, &app.s.tree_rows())).into_iter().map(|f| format!("{label}, settled: {f}")));
        }
        faults.extend(notices_against_tree(&app, &status, &words, quick.own).into_iter().map(|f| format!("{label}, settled: {f}")));
        eprintln!("QUICK {label}: {status}");
        settled_on.push(status);
    }
    if settled_on.iter().any(|s| *s != settled_on[0]) { faults.push(format!("{}: the orders settle on {} strings: {settled_on:?}", quick.name, settled_on.iter().collect::<HashSet<_>>().len())); }
    eprintln!("quick cell {}: {} faults", quick.name, faults.len());
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

#[test] fn finding_a_an_edit_at_once_after_opening() { quick_cell(&QUICK[0]); }
#[test] fn finding_b_a_rename_before_the_last_edit_s_counts() { quick_cell(&QUICK[1]); }
#[test] fn finding_b_a_suppress_before_the_last_edit_s_counts() { quick_cell(&QUICK[2]); }
#[test] fn finding_b_a_failing_size_before_the_last_edit_s_counts() { quick_cell(&QUICK[3]); }
#[test] fn finding_c_a_selection_after_the_counts() { quick_cell(&QUICK[4]); }
#[test] fn finding_c_a_cancel_after_the_counts() { quick_cell(&QUICK[5]); }
#[test] fn finding_d_a_sketch_s_cue() { quick_cell(&QUICK[6]); }
#[test] fn finding_d_delete_s_question() { quick_cell(&QUICK[7]); }
#[test] fn finding_d_new_s_question() { quick_cell(&QUICK[8]); }

/// The enclosure's three D cells have full counts only. Here a short count
/// arrives while New holds the bar. STATUS1_OUT_HOLD must expose it, as in
/// the named cell that opens a sketch beside an already short count.
#[test]
fn finding_d_new_while_a_short_count_arrives() {
    let question = "This document has unsaved changes. Click New again to discard them";
    for order in orders::orders(1) {
        let (mut cx, mut app) = plate_with_four_holes();
        app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
        app.s.gate_release(Answer::History);
        app.s.gate_hold_all();
        point_off_plate(&mut app, &mut cx);
        assert_eq!(new_question(&mut app, &mut cx).as_deref(), Some(question));
        let seen = orders::round_in_order(&mut app, &mut cx, order, 1);
        assert_eq!(tree_counts(&app).get("Hole 1"), Some(&(4, 5)), "{order:?}: {seen:?}");
        for (status, _) in seen { assert_eq!(status, question, "{order:?}"); }
    }
}

/// N-163: New's question to discard unsaved changes is a question like Delete's. While it
/// stands, at every take of a failure arriving in every order, the bar reads the question's
/// words alone and the tree marks the failed row; the second New still discards; another
/// command ends the question, and its receipt says the health.
#[test]
fn new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order() {
    let new = Command::Discard(crate::state::Discard::New);
    let question = "This document has unsaved changes. Click New again to discard them";
    let mut faults = Vec::new();
    let mut cells = 0;
    for answered in [true, false] {
        for order in orders::orders(1) {
            let label = format!("{} by {order:?}", if answered { "answered by New" } else { "ended by Hide" });
            let (mut cx, mut app) = bracket();
            app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
            app.s.gate_release(Answer::History);
            app.s.gate_hold_all();
            type_size(&mut app, &mut cx, CHAMFER, "15");
            if app.command(&mut cx, new) { faults.push(format!("{label}: the first New discarded")); continue; }
            cells += 1;
            let mut seen = orders::round_in_order(&mut app, &mut cx, order, 1);
            seen.extend(round(&mut app, &mut cx));
            for (status, _) in &seen {
                if status != question { faults.push(format!("{label}: while the question stands the bar reads: {status}")); }
            }
            let failed = |app: &App| app.s.tree_rows().iter().any(|r| r.id == CHAMFER && r.mark == Mark::Failed);
            if !failed(&app) { faults.push(format!("{label}: the tree does not mark Chamfer 1 failed")); }
            if answered {
                if !app.command(&mut cx, new) { faults.push(format!("{label}: the failure disarmed the question")); }
                if !app.s.doc.items().is_empty() { faults.push(format!("{label}: the second New did not discard")); }
                continue;
            }
            let root = crate::combine::root_of(&app.s.doc, CHAMFER).map(|r| r.id);
            let Some(root) = root else { faults.push(format!("{label}: no part")); continue };
            app.command(&mut cx, Command::Visibility(root, false));
            // Hide is an edit: its receipt and the health of the rows its round settles on.
            settled(&mut app, &mut cx);
            let status = app.ui.label(&cx, ids!(status)).text();
            if app.s.confirm_discard.is_some() { faults.push(format!("{label}: Hide left the question armed")); }
            if !status.starts_with("Hidden ") || status.matches("Chamfer 1 failed").count() != 1 {
                faults.push(format!("{label}: the command that ends the question does not say the health: {status}"));
            }
            if app.s.doc.items().is_empty() { faults.push(format!("{label}: Hide discarded the document")); }
        }
    }
    eprintln!("new's question: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The twofail steps of review AD's finding 1, each status beside the tree (for the hand-back).
#[test]
fn twofail_steps_status_by_status() {
    let (mut cx, mut app) = twofail();
    let mut faults = Vec::new();
    let mut look = |app: &mut App, cx: &mut Cx, words: &str, step: &str| {
        settled(app, cx);
        let status = app.ui.label(cx, ids!(status)).text();
        let rows: Vec<String> = app.s.tree_rows().into_iter().filter(|r| r.name.contains(" (")).map(|r| r.name).collect();
        eprintln!("{step}: \"{status}\" {rows:?}");
        faults.extend(oracle(words, &status, &read_tree(&app.s.doc, &app.s.tree_rows())).into_iter().map(|f| format!("{step}: {f}")));
    };
    look(&mut app, &mut cx, "", "opened");
    let w = size(&mut app, &mut cx, "Box 2", 1, "20"); look(&mut app, &mut cx, &w, "Box 2 height 20");
    let w = size(&mut app, &mut cx, "Box 2", 1, "2"); look(&mut app, &mut cx, &w, "Box 2 height 2");
    let w = size(&mut app, &mut cx, "Box 1", 1, "20"); look(&mut app, &mut cx, &w, "Box 1 height 20");
    app.command(&mut cx, Command::Undo); settled(&mut app, &mut cx);
    app.command(&mut cx, Command::Undo);
    let w = receipt(&app); look(&mut app, &mut cx, &w, "Undo twice");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// What one edit of a 30-row part costs the window's thread (N-137 point 8): walks of the
/// document by the marks (the tree's and the health's) and parts' sentences made, from the
/// edit to its settled status.
#[test]
fn the_cost_of_one_edit_of_a_thirty_row_part() {
    use crate::combine::{tree::MARKS, TAKES};
    use crate::health::SENTENCES;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    let part = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_shape(part, solid_model::Shape::Box { width: 300., height: 10., depth: 300. });
    app.s.doc.set_position(part, [0.; 3]);
    // 28 holes on the top and one whose entry is off the part: 30 rows, one failing.
    let mut last = part;
    for i in 0..28 {
        let at = [-135. + 10. * i as f64, 5., 0.];
        last = app.s.doc.hole(last, 2., None, solid_engine::FacePick { point: at, normal: [0., 1., 0.] }).unwrap();
    }
    app.s.doc.hole(last, 2., None, solid_engine::FacePick { point: [1000., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    let rows = app.s.tree_rows().len();
    let count = |cell: &'static std::thread::LocalKey<std::cell::Cell<usize>>| cell.with(std::cell::Cell::get);
    // Only the window's own work is counted: the harness's reads of the tree are left out.
    let (mut marks, mut sentences, mut takes) = (0, 0, 0);
    let mut counted = |app: &mut App, cx: &mut Cx, work: &mut dyn FnMut(&mut App, &mut Cx)| {
        let before = [count(&MARKS), count(&SENTENCES), count(&TAKES)];
        work(app, cx);
        marks += count(&MARKS) - before[0];
        sentences += count(&SENTENCES) - before[1];
        takes += count(&TAKES) - before[2];
    };
    let mut words = String::new();
    counted(&mut app, &mut cx, &mut |app, cx| words = size(app, cx, "Box 1", 1, "12"));
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !super::quiet(&mut app) {
        let before = combine::TAKES.get();
        counted(&mut app, &mut cx, &mut |app, cx| app.take_built(cx));
        assert!(std::time::Instant::now() < end, "the round did not end");
        if TAKES.get() == before && !super::quiet(&mut app) {
            crate::tests::worker_notice::wait(end, format_args!("the thirty-row part to finish building"));
        }
    }
    let status = app.ui.label(&cx, ids!(status)).text();
    eprintln!("cost of one edit of a {rows}-row part, the window's own work: {marks} walks of the marks, {sentences} parts' sentences made, {takes} takes that changed the window; \"{status}\"");
    assert!(status.starts_with(&words) && status.contains("Hole 29"), "{status}");
}

/// N-137 point 7: "Nothing of X is shown" is reached by a part whose last row failed with no
/// body before it and nothing waiting for it: an Intersect of two bodies that do not meet.
#[test]
fn nothing_of_a_part_is_shown_when_no_row_of_it_built() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    let a = app.s.doc.add(ShapeKind::Box);
    let far = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_position(far, [1000., 0., 0.]);
    app.s.doc.combine(solid_model::CombineMode::Intersect, &[a, far]).unwrap();
    app.status(&mut cx, "Intersected");
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    let status = app.ui.label(&cx, ids!(status)).text();
    let faults = oracle("Intersected", &status, &read_tree(&app.s.doc, &app.s.tree_rows()));
    assert!(faults.is_empty(), "{faults:?}");
    assert!(status.contains("Intersect 1 failed") && status.ends_with("Nothing of Part 1 is shown"), "{status}");
}
