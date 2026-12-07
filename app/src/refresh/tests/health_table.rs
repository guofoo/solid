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
//! of the kinds of answer and settle on one string.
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

fn read_tree(rows: &[crate::object_list::ObjectRow]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for row in rows {
        if row.heading { parts.push(Part { name: row.name.clone(), rows: Vec::new(), visible: row.visible }); continue; }
        let text = row.name.as_str();
        let (name, shown) = if let Some((name, rest)) = text.split_once(" (waiting for ") {
            (name, Shown::Waiting(rest.trim_end_matches(')').to_owned()))
        } else if let Some((name, _)) = text.split_once(" (failed") { (name, Shown::Failed) }
        else if let Some(name) = text.strip_suffix(" (suppressed)") { (name, Shown::Suppressed) }
        else if let Some(name) = text.strip_suffix(" (rolled back)") { (name, Shown::RolledBack) }
        else if let Some(name) = text.strip_suffix(" (checking)") { (name, Shown::Checking) }
        else { (text.split(" (").next().unwrap(), Shown::Plain) };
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
    let (mut cx, mut app) = (doc.start)();
    settled(&mut app, &mut cx);
    let words = edit(&mut app, &mut cx, doc, edit_kind)?;
    let words = if matches!(after, Then::Nothing) { words } else {
        settled(&mut app, &mut cx);
        then(&mut app, &mut cx, after, words)?
    };
    settled(&mut app, &mut cx);
    let status = app.ui.label(&cx, ids!(status)).text();
    let rows = app.s.tree_rows();
    let mut faults = oracle(&words, &status, &read_tree(&rows));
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
}

fn every_order(named: &Named) -> Vec<String> {
    let mut faults = Vec::new();
    let mut settled_on: Vec<(Order, String)> = Vec::new();
    for order in orders::orders(1) {
        let (mut cx, mut app) = (named.start)();
        settled(&mut app, &mut cx);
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
            let name = row.name.split(" (").next().unwrap_or_default().to_owned();
            if left.contains(&format!("{name} failed")) && !row.name.contains("(failed") {
                faults.push(format!("{}, {order:?}: before any answer the status says {name} failed and the tree shows \"{}\": {left}", named.name, row.name));
            }
        }
        let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| orders::round_in_order(&mut app, &mut cx, order, 1)));
        if taken.is_err() { faults.push(format!("{}, {order:?}: the round panicked", named.name)); continue; }
        settled(&mut app, &mut cx);
        let status = app.ui.label(&cx, ids!(status)).text();
        let rows = app.s.tree_rows();
        for fault in oracle(&words, &status, &read_tree(&rows)).into_iter().chain(shown_body(&app, &status)) {
            faults.push(format!("{}, {order:?}: {fault}", named.name));
        }
        for has in named.has {
            if status.matches(has).count() != 1 { faults.push(format!("{}, {order:?}: \"{has}\" is not said once: {status}", named.name)); }
        }
        for not in named.not {
            if status.contains(not) { faults.push(format!("{}, {order:?}: \"{not}\" is said: {status}", named.name)); }
        }
        eprintln!("ORDER {}, {order:?}: {status}", named.name);
        settled_on.push((order, status));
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
fn plate_with_four_holes() -> (Cx, App) {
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
    app.s.doc.hole_at_sketch_points(plate, sketch, solid_model::HoleSpec::default(), 4., None).unwrap();
    app.document_changed(&mut cx);
    settled(&mut app, &mut cx);
    (cx, app)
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
        has: &["Fillet 1 failed"], not: &["Fillet 2"] },
    Named { name: "finding 2: Hole 1 suppressed beside the failing Fillet 1", start: twofail_box2_high_then_hole_off, edit: hole_off,
        has: &["Every other feature of Part 1 that is not suppressed is built"], not: &["Every other feature of Part 1 is built"] },
    Named { name: "finding 3: an edit that writes nothing clears the failure", start: bracket_chamfer_fails, edit: chamfer_repaired_unsaid,
        has: &[], not: &["failed"] },
    Named { name: "finding 4: two parts failing alike, both said", start: alike_start, edit: both_boxes_fail,
        has: &["Fillet 2 failed", "Fillet 3 failed"], not: &[] },
];

const NOTICES: [Named; 3] = [
    Named { name: "N-139 1: Hole 1 switched on under Mirror 1 and Mirror 2", start: enclosure_hole_off, edit: hole_on,
        has: &["Mirror 1: 2 of 2 holes cut", "Mirror 2: 4 of 4 holes cut"], not: &[] },
    Named { name: "N-139 2: a Chamfer typed beside a Hole of four", start: bracket, edit: chamfer_beside_four_holes,
        has: &[], not: &["holes cut"] },
    Named { name: "N-139 3: a point added to the sketch a Hole reads", start: plate_with_four_holes, edit: fifth_point,
        has: &["Hole 1: 5 of 5 holes cut"], not: &[] },
];

#[test]
fn the_reviewers_findings_in_every_order() { run_named(&FINDINGS); }

#[test]
fn a_notice_is_said_when_the_edit_changed_it_in_every_order() { run_named(&NOTICES); }

/// The counts the tree shows ("Mirror 1 (2 of 2 cut)"), by row: what the tree says of a row's
/// notice.
fn tree_counts(app: &App) -> HashMap<String, String> {
    app.s.tree_rows().into_iter().filter(|r| !r.heading).filter_map(|r| {
        let (name, rest) = r.name.split_once(" (")?;
        let count = rest.trim_end_matches(')').rsplit(", ").next()?.strip_suffix(" cut")?.to_owned();
        Some((name.to_owned(), count))
    }).collect()
}

/// The notices in the status against the tree, after one take (N-159): a row whose count the
/// tree shows changed from `before` is said ("Mirror 1: 2 of 2 ..."), one the tree shows as
/// before is not, and no row is said that the tree shows no count for.
fn notices_against_tree(app: &App, status: &str, before: &HashMap<String, String>) -> Vec<String> {
    let mut faults = Vec::new();
    let now = tree_counts(app);
    for item in app.s.doc.items() {
        // "Name: 2 of 2 ...": a count said of the row.
        let said = status.split(&format!("{}: ", item.name)).skip(1)
            .any(|rest| matches!(rest.split_whitespace().take(3).collect::<Vec<_>>().as_slice(),
                [n, "of", m] if n.parse::<usize>().is_ok() && m.parse::<usize>().is_ok()));
        match now.get(&item.name) {
            Some(count) if before.get(&item.name) != Some(count) => {
                let (cut, of) = count.split_once(" of ").unwrap_or((count, ""));
                if !status.contains(&format!("{}: {cut} of {of} ", item.name)) {
                    faults.push(format!("the tree shows {} ({count}), changed from {:?}, and the status does not say it: {status}", item.name, before.get(&item.name)));
                }
            }
            Some(count) => if said { faults.push(format!("{}'s count ({count}) is as before the edit, and it is said: {status}", item.name)) },
            None => if said { faults.push(format!("{} is said with a count the tree does not show: {status}", item.name)) },
        }
    }
    faults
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
fn take_with_long_build(app: &mut App, cx: &mut Cx, (whole, kinds): (bool, [Answer; 3]), before: &HashMap<String, String>,
    receipt: &str, faults: &mut Vec<String>, label: &str) {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    let withheld = app.s.gate.as_ref().unwrap().withheld.clone();
    let mut next = 0;
    loop {
        let waiting = app.s.gate_waiting();
        let Some(at) = (0..3).map(|i| (next + i) % 3).find(|&i| waiting.contains(&kinds[i])) else {
            let pending: Vec<ItemId> = app.s.root_builds.pending.iter().chain(&app.s.nested_builds.pending).copied().collect();
            let history = app.s.history.request.as_ref().is_none_or(|(revision, document, roots)| *revision != app.s.root_builds.revision
                || *document != app.s.doc.revision() || roots.iter().all(|id| app.s.history.parts.contains_key(id)));
            if history && pending.iter().all(|id| withheld.contains(id)) { break; }
            app.take_built(cx);
            assert!(std::time::Instant::now() < end, "{label}: nothing came and the round is not over");
            std::thread::yield_now();
            continue;
        };
        next = at + 1;
        if whole { app.s.gate_release(kinds[at]) } else { app.s.gate_release_some(kinds[at], 1) }
        app.take_built(cx);
        app.s.gate_hold_all();
        let status = app.ui.label(cx, ids!(status)).text();
        if !status.starts_with(receipt) { faults.push(format!("{label}: the receipt \"{receipt}\" is not at the start: {status}")); }
        faults.extend(notices_against_tree(app, &status, before).into_iter().map(|f| format!("{label}: {f}")));
    }
}

/// N-159 (review AI, finding 1): a row's notice is said in the take the tree shows it, while a
/// long build the tree does not show is still pending; an edit made after that take gets only
/// its own words, then and once the long build has ended. The long build is modelled by the
/// gate: the final answers of every body but the rows that count holes stay in it.
fn notice_said_in_the_take_the_tree_shows_it(named: &Named) {
    let mut faults = Vec::new();
    // SOLID_LONG_ORDERS=n takes the first n orders only (an evidence run); every order by default.
    let orders = std::env::var("SOLID_LONG_ORDERS").ok().and_then(|n| n.parse().ok()).unwrap_or(LONG_ORDERS.len());
    {
        for order in LONG_ORDERS.into_iter().take(orders) {
            let label = format!("{}, {order:?}", named.name);
            let (mut cx, mut app) = (named.start)();
            settled(&mut app, &mut cx);
            let before = tree_counts(&app);
            app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
            app.s.gate_release(Answer::History);
            app.s.gate_hold_all();
            let counted = |item: &solid_model::Item| item.kind.repeatable() || matches!(item.kind, solid_model::Kind::Hole { .. });
            let withheld: HashSet<ItemId> = app.s.doc.items().iter().filter(|i| i.is_body() && !counted(i)).map(|i| i.id).collect();
            app.s.gate.as_mut().unwrap().withheld = withheld;
            let words = (named.edit)(&mut app, &mut cx);
            take_with_long_build(&mut app, &mut cx, order, &before, &words, &mut faults, &format!("{label}, the edit"));
            let status = app.ui.label(&cx, ids!(status)).text();
            for has in named.has {
                if status.matches(has).count() != 1 { faults.push(format!("{label}: \"{has}\" is not said once while the long build is pending: {status}")); }
            }
            // A second edit, of a row that counts nothing, before the long build ends.
            let shown = tree_counts(&app);
            let Some(row) = app.s.doc.items().iter().find(|i| i.is_body() && !counted(i)).map(|i| i.name.clone()) else { continue };
            let renamed = typed(&mut app, &mut cx, &row, Field::Name, "Renamed row");
            take_with_long_build(&mut app, &mut cx, order, &shown, &renamed, &mut faults, &format!("{label}, a later rename"));
            app.s.gate.as_mut().unwrap().withheld.clear();
            for answer in crate::answer_gate::ANSWERS { app.s.gate_release(answer); }
            settled(&mut app, &mut cx);
            let status = app.ui.label(&cx, ids!(status)).text();
            faults.extend(notices_against_tree(&app, &status, &shown).into_iter().map(|f| format!("{label}, the rename settled: {f}")));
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
            let failed = |app: &App| app.s.tree_rows().iter().any(|r| r.name.starts_with("Chamfer 1 (failed"));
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
        faults.extend(oracle(words, &status, &read_tree(&app.s.tree_rows())).into_iter().map(|f| format!("{step}: {f}")));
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
        counted(&mut app, &mut cx, &mut |app, cx| app.take_built(cx));
        assert!(std::time::Instant::now() < end, "the round did not end");
        std::thread::yield_now();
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
    let faults = oracle("Intersected", &status, &read_tree(&app.s.tree_rows()));
    assert!(faults.is_empty(), "{faults:?}");
    assert!(status.contains("Intersect 1 failed") && status.ends_with("Nothing of Part 1 is shown"), "{status}");
}
