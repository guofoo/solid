//! Real documents that lose each kind of pick (N-166, review AJ's F1): every row of five parts
//! that takes a pick, with its pick lost, and three rows deleted alone ("Delete ... only"). Each
//! row that then fails for a pick it has lost is selected: its words and its panel tell the
//! repair "Press Use Pick, then click ..." (or Replace Reference) and the button is shown, as
//! `main` offered them. Before N-166 a lost reference the engine made as a failure of no kind
//! lost both.
use crate::*;
use solid_model::Document;

const C_ON: &str = include_str!("../../../crates/model/tests/seed_off/review_ab/C-on.solid");
const CLAMP: &str = include_str!("../edge_edit/clamp.solid");
const PLATE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid");
const KNOB: &str = include_str!("../../../crates/model/tests/digits/knob.solid");

fn by_name(app: &App, name: &str) -> ItemId {
    app.s.doc.items().iter().find(|i| i.name == name).unwrap().id
}

/// Replies from the workers until nothing is building or being checked.
fn settle(cx: &mut Cx, app: &mut App, what: &str) {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        app.take_built(cx);
        let rows = app.s.tree_rows();
        let quiet = app.s.root_builds.pending.is_empty() && app.s.nested_builds.pending.is_empty()
            && !rows.iter().any(|r| r.name.contains("(checking)") || r.build_note.is_some());
        if quiet { return; }
        assert!(std::time::Instant::now() < until, "{what}: waiting for the build to settle: {:?}",
            rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>());
        std::thread::yield_now();
    }
}

const SHEAVE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid");

/// What the row's pick is, for the rows a repair's new pick replaces.
fn row_kind(app: &App, id: ItemId) -> Option<&'static str> {
    use solid_model::{Kind, PatternKind, PlaneSupport};
    let item = app.s.doc.item(id)?;
    Some(if let Some(plane) = item.reference_plane() {
        match plane.support { PlaneSupport::Base(_) => return None, PlaneSupport::Midway(_) => "plane midway", _ => "plane on a face" }
    } else if crate::features::sketch(&app.s.doc, id).is_some() {
        if app.s.doc.sketch_attachment(id).is_some() || item.is_fixed_face_sketch() { "sketch on a face" } else { return None }
    } else {
        match item.kind {
            Kind::Pattern { pattern: PatternKind::Circular { .. } | PatternKind::CircularPick { .. }, .. } => "circular pattern",
            Kind::Hole { .. } if app.s.doc.cylinder_hole(id).is_some() => "hole on a round face",
            Kind::Hole { .. } => "hole",
            Kind::Fillet { .. } => "fillet",
            Kind::Chamfer { .. } => "chamfer",
            Kind::Shell { .. } => "shell",
            _ => return None,
        }
    })
}

fn opened(text: &str) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(text).unwrap();
    app.s.worker = Some(crate::replies::display_worker());
    app.document_changed(&mut cx);
    (cx, app)
}

/// The row selected: its words, its panel's note and whether the button shows.
fn said(cx: &mut Cx, app: &mut App, row: ItemId, label: &str) -> (Option<solid_engine::BuildError>, String, String, bool) {
    app.command(cx, Command::Pick(Some(row), false));
    settle(cx, app, label);
    (app.s.failures.get(&row).cloned(), app.s.failure_text(row).unwrap_or_default(),
        app.ui.label(cx, ids!(selection_note)).text(), app.ui.widget(cx, ids!(use_pick)).visible())
}

/// The repair a row that lost its pick tells, in its words and its panel, with the button shown.
fn tells_repair(words: &str, note: &str, button: bool) -> bool {
    let order = |text: &str| text.contains("Press Use Pick, then click") || text.contains("Press Replace Reference, then click");
    order(words) && order(note) && button
}

/// Every row of five real parts that takes a pick a repair replaces, with its first pick lost
/// (its faces' owner a row that is no longer in the part, as after a delete): the engine's
/// failure, whatever its kind, keeps the repair `main` offered (N-166).
#[test]
fn a_row_that_loses_its_pick_tells_its_repair_and_shows_the_button() {
    let (mut wrong, mut kinds, mut cells) = (Vec::new(), std::collections::BTreeSet::new(), 0);
    for (document, text) in [("C-on", C_ON), ("clamp", CLAMP), ("knob", KNOB), ("sheave", SHEAVE), ("plate", PLATE)] {
        let (_, probe) = opened(text);
        let rows: Vec<_> = probe.s.doc.items().iter().filter(|i| i.pick_names.iter().any(Option::is_some)).map(|i| i.id).collect();
        let gone = probe.s.doc.items().iter().map(|i| i.id).max().unwrap() + 1000;
        for row in rows {
            let (mut cx, mut app) = opened(text);
            let Some(kind) = row_kind(&app, row) else { continue };
            let name = app.s.doc.item(row).unwrap().name.clone();
            let mut names = app.s.doc.item(row).unwrap().pick_names.clone();
            let first = names.iter_mut().flatten().next().unwrap();
            for face in &mut first.faces { face.item = gone; }
            app.s.doc.set_pick_names(row, names);
            app.document_changed(&mut cx);
            let label = format!("{document}, {name} ({kind}) loses its first pick");
            settle(&mut cx, &mut app, &label);
            let (error, words, note, button) = said(&mut cx, &mut app, row, &label);
            cells += 1;
            if error.is_none() || !tells_repair(&words, &note, button) {
                wrong.push(format!("{label}: failed {}, words {words:?}, note {note:?}, button {button}", error.is_some()));
            } else { kinds.insert(kind); }
        }
    }
    let wanted = ["chamfer", "fillet", "hole", "hole on a round face", "plane midway", "shell", "sketch on a face"];
    assert!(wrong.is_empty(), "{} of {cells} rows wrong:\n{}", wrong.len(), wrong.join("\n"));
    assert!(wanted.iter().all(|k| kinds.contains(k)), "kinds that told their repair: {kinds:?}");
    println!("{cells} rows, kinds {kinds:?}");
}

/// Review AJ's case and two more: a row deleted alone, and each row that then fails for a pick it
/// lost tells its repair with the button shown; a sketch's lost curve is repaired in the sketch.
#[test]
fn a_row_deleted_alone_leaves_each_lost_pick_its_repair() {
    let cases: [(&str, &str, &str, &[(&str, &str)]); 3] = [
        ("C-on", C_ON, "Shell 1", &[
            ("Sketch 2", "Sketch 2: the inner face of Shell 1 (removed) is gone. Pick a flat face. Press Use Pick, then click the new flat face"),
            ("Hole 1", "Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement. Press Use Pick, then click the new flat face"),
        ]),
        ("clamp", CLAMP, "Cut 1", &[("Chamfer 1", "Chamfer 1: edge at Extrude 1 Line 1 / Extrude 2 (removed) Circle 1 is gone. \
            The saved pick needs a replacement. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick")]),
        ("plate", PLATE, "Union 1", &[("Sketch 4", "Sketch 4: Extrude 2 (removed) edge (Circle 1 / top) is gone. \
            Press Edit Sketch, click the lost curve, then press Delete to remove it")]),
    ];
    let mut wrong = Vec::new();
    for (document, text, deleted, rows) in cases {
        let (mut cx, mut app) = opened(text);
        let id = by_name(&app, deleted);
        app.s.doc.delete_rows(&[id], &Default::default()).unwrap();
        app.document_changed(&mut cx);
        let label = format!("{document}, Delete {deleted} only");
        settle(&mut cx, &mut app, &label);
        for (name, expected) in rows {
            let row = by_name(&app, name);
            let (error, words, note, button) = said(&mut cx, &mut app, row, &label);
            let curve = error.as_ref().is_some_and(|e| e.is_lost_curve());
            let right = words == *expected && if curve { !note.contains("Press Use Pick") } else { tells_repair(&words, &note, button) };
            if !right { wrong.push(format!("{label}: {name}: words {words:?}, note {note:?}, button {button}")); }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
