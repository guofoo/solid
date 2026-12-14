//! approx1 (decisions N-302, N-303): one document, two routes, two answers, and the repair.
//!
//! The document: the designer's link of by-hand session 13 (`by-hand-13-c-link.solid`) with the
//! Fillet 1 review AS added in the window (its stored pick, as saved in `s7-fillet.solid`), on
//! Mirror 1. At radius 4 it is exact, 19598.262 mm3. At 5.5 the exact build refuses it: "The
//! face of Extrude 1 is 5 mm wide beside Extrude 1 edge (Line 2 / top), which this fillet runs on
//! to from the edge picked. A 5.5 mm fillet needs 5.5 mm."
//!
//! Route A: open at 4, select Fillet 1, type 5.5, Save. Route B: that saved file opened fresh.
//! Before the repair route A showed a triangle body of the refused recipe (about 19000 mm3, no
//! failure): the preview of the repair view's second request, taken after the final answer for
//! the same recipe. The rule (N-303): once the engine has answered a recipe finally, no preview
//! of that recipe is taken (`BuildList::takes_preview`, read at both doors by which a display
//! answer becomes a body).
use super::*;
use crate::answer_gate::{Answer, AnswerGate};

mod table;

const LINK4: &str = include_str!("../../../../crates/model/tests/seed_off/by-hand-13-c-link.solid");
/// Fillet 1 as review AS's window wrote it (`s7-fillet.solid`, item 8), at radius 4.
const FILLET: &str = r#"{"id": 8, "name": "Fillet 1", "pick_names": [{"faces": [{"item": 2, "role": "side", "curve": 1}, {"item": 2, "role": "top", "parents": [{"item": 2, "role": "outline 1", "arity": 0}]}], "description": "Extrude 1 edge (Line 1 / top)", "curve_labels": ["Line 1", null]}], "fillet": {"source": 7, "radius": 4.0, "edges": [[35.0, 10.0, -8.332589209825245e-16]]}, "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true}"#;
const ROOT: ItemId = 8;
/// The window's words for the refusal (since `smalls2` the edge the narrow face is beside is
/// named; N-261).
const REFUSED: &str = "The face of Extrude 1 is 5 mm wide beside Extrude 1 edge (Line 2 / top), which this fillet runs on to from the edge picked. A 5.5 mm fillet needs 5.5 mm.";
/// The display worker's own words for it, held until the part's history names the edge.
const REFUSED_UNNAMED: &str = "The face of Extrude 1 is 5 mm wide beside an edge this fillet runs on to from the edge picked. A 5.5 mm fillet needs 5.5 mm.";

/// The link with Fillet 1 at radius 4, as review AS's file holds it.
fn link_text() -> String {
    let end = LINK4.rfind(']').unwrap();
    format!("{},\n{}\n{}", LINK4[..end].trim_end(), FILLET, &LINK4[end..]).replace("\"next_id\": 8", "\"next_id\": 9")
}

/// What the window holds for Fillet 1's part, in one line.
fn held(app: &App) -> String {
    let body = match app.s.bodies.get(&ROOT) {
        None => "no body".to_string(),
        Some(b) => format!("{} {}{:.3}", if b.current { "current" } else { "kept" }, if b.mesh.exact { "exact " } else { "approximate " }, b.mesh.volume),
    };
    let mut pending: Vec<_> = app.s.root_builds.pending.iter().copied().collect();
    pending.sort();
    format!("{body}; failure {:?}; pending {pending:?}; panel {:?}", app.s.failures.get(&ROOT).map(|e| e.message.as_str()),
        app.s.measure(app.s.doc.item(ROOT).unwrap()))
}

fn opened(path: &std::path::Path, gate: bool) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    if gate { app.s.gate = Some(AnswerGate::holding_all()); }
    app.open_from(&mut cx, path.to_owned());
    crate::tests::wait_for_file(&mut cx, &mut app);
    (cx, app)
}

/// Every answer let through as it comes, one at a time, and what the window holds after each
/// display answer; until the round is over.
fn taken_one_by_one(app: &mut App, cx: &mut Cx, what: &str) -> Vec<String> {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    let mut seen = vec![held(app)];
    loop {
        let waiting = app.s.gate_waiting();
        if let Some(&kind) = waiting.first() {
            app.s.gate_release_some(kind, 1);
            app.take_built(cx);
            app.s.gate_hold_all();
            if kind == Answer::Display { seen.push(held(app)); }
            continue;
        }
        // What the gate does not hold (a replacement of a body already drawn) is taken too.
        app.take_built(cx);
        if quiet(app) { return seen; }
        assert!(std::time::Instant::now() < end, "{what}: the round did not end: {seen:#?}");
        crate::tests::worker_notice::wait(end, format_args!("an answer in {what}: {seen:#?}"));
    }
}

/// Both routes in the window's own state, through its own Open and Save: the same line.
#[test]
fn the_link_typed_to_5_5_and_the_same_file_opened_show_the_same_failure() {
    let place = crate::tests::temp_place::TempPlace::new("approx1-routes");
    let path = place.join("link.solid");
    std::fs::write(&path, link_text()).unwrap();
    // Route A.
    let (mut cx, mut app) = opened(&path, false);
    round(&mut app, &mut cx);
    assert!(held(&app).starts_with("current exact 19598.262; failure None"), "{}", held(&app));
    app.pick(&mut cx, Some(ROOT), false);
    let message = crate::fields::apply_field(&mut app.s.doc, ROOT, Field::Size(0), "5.5");
    assert_eq!(message, "Radius 5.5 mm");
    app.status(&mut cx, &message);
    app.document_changed(&mut cx);
    round(&mut app, &mut cx);
    let a = held(&app);
    app.save_to(&mut cx, path.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    assert!(std::fs::read_to_string(&path).unwrap().contains("\"radius\": 5.5"));
    drop((cx, app));
    // Route B: the same bytes, a fresh window.
    let (mut cx, mut app) = opened(&path, false);
    round(&mut app, &mut cx);
    let b = held(&app);
    // Fillet 1 failed, the part before it shown exact, by both routes.
    assert_eq!(b, format!("current exact 20318.584; failure Some({REFUSED:?}); pending []; panel \"94 x 10 x 24 mm, volume 20318.584 mm3\""));
    assert_eq!(a, b, "the rule: what the window shows after an edit is what it shows when the saved file is opened");
}

/// Where the routes parted, answer by answer. The display worker's final answer for the typed
/// 5.5 is the failure; the window takes it and asks again with the repair input beside the part.
/// The preview of that second request (the triangle body, which the worker can make only because
/// it still holds the names the exact body at 4 resolved) used to be taken as the part's body
/// and so drop the failure. It is not taken now: the part's recipe was answered finally. The
/// failure stands through every answer after it.
#[test]
fn the_typed_route_takes_no_preview_after_its_final_failure() {
    let place = crate::tests::temp_place::TempPlace::new("approx1-steps");
    let path = place.join("link.solid");
    std::fs::write(&path, link_text()).unwrap();
    let (mut cx, mut app) = opened(&path, true);
    taken_one_by_one(&mut app, &mut cx, "open at 4");
    app.pick(&mut cx, Some(ROOT), false);
    taken_one_by_one(&mut app, &mut cx, "pick");
    let message = crate::fields::apply_field(&mut app.s.doc, ROOT, Field::Size(0), "5.5");
    app.status(&mut cx, &message);
    app.document_changed(&mut cx);
    let typed = taken_one_by_one(&mut app, &mut cx, "typed 5.5");
    let failed = typed.iter().position(|s| s.contains(&format!("failure Some({REFUSED_UNNAMED:?}); pending [7, 8]")))
        .unwrap_or_else(|| panic!("the final failure, with the repair input asked for: {typed:#?}"));
    assert!(typed.len() > failed + 1, "the repair view's request is answered: {typed:#?}");
    // Before the repair the next display answer read "current approximate 19126.400; failure
    // None": the preview taken. Now nothing after the final answer is taken as the part's body:
    // the body from before it stays kept (not current) and the failure stands.
    assert!(typed[failed..].iter().all(|s| s.starts_with("kept ") && s.contains(&format!("failure Some({REFUSED_UNNAMED:?})"))),
        "the failure stands through every display answer after it: {typed:#?}");
    // The rest (the history and its repair preview) let through: the line of the opened file.
    app.s.gate = None;
    round(&mut app, &mut cx);
    let line = format!("current exact 20318.584; failure Some({REFUSED:?}); pending []; panel \"94 x 10 x 24 mm, volume 20318.584 mm3\"");
    assert_eq!(held(&app), line);
    drop((cx, app));
    // The same document opened: the preview of the part fails (no names to stand on yet), so
    // no answer drops the failure.
    let path55 = place.join("link55.solid");
    let mut doc = Document::from_json(&link_text()).unwrap();
    doc.set_fillet(ROOT, 5.5);
    std::fs::write(&path55, doc.to_json()).unwrap();
    let (mut cx, mut app) = opened(&path55, true);
    let open = taken_one_by_one(&mut app, &mut cx, "open at 5.5");
    assert!(open.iter().all(|s| !s.contains("approximate")), "no triangle body of the part on opening: {open:#?}");
    app.s.gate = None;
    round(&mut app, &mut cx);
    assert_eq!(held(&app), line);
}

/// The record of every cell (`approx1/cells.txt`, written by a run with `APPROX1_TABLE` set to a
/// folder): the figures each document shows. The tests assert the rule and not the record: every
/// cell equals its document's Open cell. The Open cell itself is held against the record, so
/// that the figures are held too; a document added to `CASES` needs its Open line only.
const CELLS: &str = include_str!("approx1/cells.txt");

fn recorded_open(name: &str) -> &'static str {
    let open = format!("{name} | Open | ");
    let line = CELLS.lines().find(|l| l.starts_with(&open)).unwrap_or_else(|| panic!("{name}: no Open line in the record"));
    &line[open.len()..]
}

/// Part `part` of `parts` of a case's routes: each cell read and held to the rule.
fn check(name: &str, part: usize, parts: usize) {
    let case = cases().into_iter().find(|c| c.name == name).unwrap();
    let size = case.routes.len().div_ceil(parts);
    let routes = &case.routes[part * size..(case.routes.len()).min((part + 1) * size)];
    let case = table::Case { routes, ..case };
    let built = table::rows_of(&case);
    if let Ok(dir) = std::env::var("APPROX1_TABLE") {
        std::fs::write(std::path::Path::new(&dir).join(format!("{}-{part}.txt", name.replace(' ', "-"))), built.join("\n") + "\n").unwrap();
    }
    let open = recorded_open(name);
    let differ: Vec<&String> = built.iter().zip(routes).filter(|(cell, route)| **cell != format!("{name} | {route:?} | {open}")).map(|(c, _)| c).collect();
    assert!(differ.is_empty(), "{name}: {} cells differ from the document opened ({open}):\n{}", differ.len(),
        differ.iter().map(|c| format!("  {c}")).collect::<Vec<_>>().join("\n"));
}

/// The link with Fillet 1 at radius 4, as review AS's file holds it.
fn link_case(name: &'static str, text: fn() -> String, target: &'static str) -> table::Case {
    table::Case { name, text, row: "Fillet 1", field: 0, base: "4", target, far: "11", earlier: ("Plane 1", 1, "32", "30"), routes: &table::ROUTES, inner: false }
}
/// The link with a row after Fillet 1: a 1 mm chamfer on the edge below the filleted one, with
/// the pick the window names for it.
fn link_chamfered_text() -> String {
    let mut doc = Document::from_json(&link_text()).unwrap();
    doc.chamfer(ROOT, 1.0, vec![[35.0, 0.0, 0.0]]).unwrap();
    let text = doc.to_json();
    let named = text.replacen("\"name\": \"Chamfer 1\",", &format!("\"name\": \"Chamfer 1\", \"pick_names\": [{CHAMFER_PICK}],"), 1);
    assert_ne!(named, text, "the chamfer's row in the saved text");
    let doc = Document::from_json(&named).unwrap();
    assert!(doc.items().last().unwrap().pick_names.first().is_some_and(Option::is_some), "the chamfer's pick is read back");
    named
}
/// The pick the window writes for the chamfer on the edge at (35, 0, 0) once its body is exact.
const CHAMFER_PICK: &str = r#"{"faces": [{"item": 2, "role": "bottom", "parents": [{"item": 2, "role": "outline 1", "arity": 0}]}, {"item": 2, "role": "side", "curve": 1}], "description": "Extrude 1 edge (bottom / Line 1)", "curve_labels": [null, "Line 1"]}"#;
/// The link inside another part: a Union of the filleted link and a block over its far end.
fn link_in_union_text() -> String {
    let mut doc = Document::from_json(&link_text()).unwrap();
    let block = doc.add(ShapeKind::Box);
    doc.set_position(block, [30.0, 5.0, 34.0]);
    doc.combine(CombineMode::Union, &[ROOT, block]).unwrap();
    doc.to_json()
}

/// A fillet wider than its face: the designer's bracket of by-hand session 7.
fn bracket_text() -> String { include_str!("../../../../docs/notes/2026-12-03/by-hand-7/bracket.solid").into() }
/// The enclosure of by-hand session 11.
fn enclosure_text() -> String { include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/enc.solid").into() }
/// The shaft of by-hand session 13.
fn shaft_text() -> String { include_str!("../../../../crates/model/tests/seed_off/by-hand-13-a-shaft.solid").into() }
/// Two boxes, each with a fillet wider than its face, by-hand session 11.
fn twofail_text() -> String { include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/twofail.solid").into() }
/// The flange of by-hand session 13.
fn flange_text() -> String { include_str!("../../../../crates/model/tests/seed_off/by-hand-13-b-flange.solid").into() }
/// The cap of by-hand session 5.
fn cap_text() -> String { include_str!("../../../../crates/model/tests/fixtures/by-hand-5/cap.solid").into() }

/// The routes read for a document that showed the same by every route before the repair.
const AGREED: [table::Route; 4] = [table::Route::Open, table::Route::TypedNear, table::Route::UndoBack, table::Route::Redo];

/// A fillet or chamfer of a window-made part typed to just over the width its own failure
/// names (0.5 mm over, as the link is over its 5 mm face); probed by two routes.
fn width_case(name: &'static str, text: fn() -> String, row: &'static str, base: &'static str, target: &'static str) -> table::Case {
    table::Case { name, text, row, field: 0, base, target, far: base, earlier: (row, 0, base, base), routes: &table::PROBED, inner: false }
}

/// The documents. The class (a preview of a refused recipe is sent): every route. Documents that
/// agreed by every route before the repair: Open and three routes. Documents probed for the
/// class and found outside it: Open and typed from near.
fn cases() -> Vec<table::Case> {
    vec![
        link_case("link at 5.5", link_text, "5.5"),
        link_case("link at 6", link_text, "6"),
        link_case("link chamfered at 5.5", link_chamfered_text, "5.5"),
        table::Case { inner: true, ..link_case("link in a union at 5.5", link_in_union_text, "5.5") },
        table::Case { name: "bracket fillet at 50", text: bracket_text, row: "Fillet 1", field: 0, base: "3", target: "50", far: "60", earlier: ("Chamfer 1", 0, "2", "1"), routes: &AGREED, inner: false },
        table::Case { name: "enclosure shell at 20", text: enclosure_text, row: "Shell 1", field: 0, base: "3", target: "20", far: "30", earlier: ("Fillet 1", 0, "8", "6"), routes: &AGREED, inner: false },
        table::Case { name: "shaft pattern at 5", text: shaft_text, row: "Linear Pattern 1", field: 1, base: "10", target: "5", far: "2", earlier: ("Chamfer 1", 0, "2", "1"), routes: &AGREED, inner: false },
        width_case("twofail fillet 1 at 2.5", twofail_text, "Fillet 1", "3", "2.5"),
        width_case("twofail fillet 2 at 2.5", twofail_text, "Fillet 2", "3", "2.5"),
        width_case("enclosure fillet at 35.5", enclosure_text, "Fillet 1", "6", "35.5"),
        width_case("enclosure chamfer at 13", enclosure_text, "Chamfer 1", "1", "13"),
        width_case("bracket fillet at 11.2", bracket_text, "Fillet 1", "3", "11.2"),
        width_case("bracket chamfer at 10.5", bracket_text, "Chamfer 1", "1", "10.5"),
        width_case("flange fillet at 8", flange_text, "Fillet 1", "2", "8"),
        width_case("cap chamfer 2 at 8.5", cap_text, "Chamfer 2", "1", "8.5"),
    ]
}

#[test] fn table_link_at_5_5_0() { check("link at 5.5", 0, 4) }
#[test] fn table_link_at_5_5_1() { check("link at 5.5", 1, 4) }
#[test] fn table_link_at_5_5_2() { check("link at 5.5", 2, 4) }
#[test] fn table_link_at_5_5_3() { check("link at 5.5", 3, 4) }
#[test] fn table_link_at_6_0() { check("link at 6", 0, 4) }
#[test] fn table_link_at_6_1() { check("link at 6", 1, 4) }
#[test] fn table_link_at_6_2() { check("link at 6", 2, 4) }
#[test] fn table_link_at_6_3() { check("link at 6", 3, 4) }
#[test] fn table_link_chamfered_0() { check("link chamfered at 5.5", 0, 4) }
#[test] fn table_link_chamfered_1() { check("link chamfered at 5.5", 1, 4) }
#[test] fn table_link_chamfered_2() { check("link chamfered at 5.5", 2, 4) }
#[test] fn table_link_chamfered_3() { check("link chamfered at 5.5", 3, 4) }
#[test] fn table_link_in_a_union_0() { check("link in a union at 5.5", 0, 4) }
#[test] fn table_link_in_a_union_1() { check("link in a union at 5.5", 1, 4) }
#[test] fn table_link_in_a_union_2() { check("link in a union at 5.5", 2, 4) }
#[test] fn table_link_in_a_union_3() { check("link in a union at 5.5", 3, 4) }
#[test] fn table_bracket_fillet_at_50() { check("bracket fillet at 50", 0, 1) }
#[test] fn table_enclosure_shell_at_20() { check("enclosure shell at 20", 0, 1) }
#[test] fn table_shaft_pattern_at_5() { check("shaft pattern at 5", 0, 1) }
#[test] fn table_twofail_fillet_1() { check("twofail fillet 1 at 2.5", 0, 1) }
#[test] fn table_twofail_fillet_2() { check("twofail fillet 2 at 2.5", 0, 1) }
#[test] fn table_enclosure_fillet() { check("enclosure fillet at 35.5", 0, 1) }
#[test] fn table_enclosure_chamfer() { check("enclosure chamfer at 13", 0, 1) }
#[test] fn table_bracket_fillet_at_11_2() { check("bracket fillet at 11.2", 0, 1) }
#[test] fn table_bracket_chamfer() { check("bracket chamfer at 10.5", 0, 1) }
#[test] fn table_flange_fillet() { check("flange fillet at 8", 0, 1) }
#[test] fn table_cap_chamfer_2() { check("cap chamfer 2 at 8.5", 0, 1) }

/// The record's shape and the rule in it: every document of `CASES` by its routes, in order, and
/// every cell of a document equal to its Open cell. A class document is read by every route.
#[test]
fn the_record_holds_every_cell_of_every_document_and_each_equals_its_open_cell() {
    let cases = cases();
    let cells: Vec<Vec<&str>> = CELLS.lines().map(|l| l.splitn(3, " | ").collect()).collect();
    let mut at = 0;
    for case in &cases {
        for route in case.routes {
            let cell = cells.get(at).unwrap_or_else(|| panic!("{} by {route:?}: not in the record", case.name));
            assert_eq!((cell[0], cell[1]), (case.name, format!("{route:?}").as_str()), "record line {}", at + 1);
            assert_eq!(cell[2], recorded_open(case.name), "{} by {route:?}: the record breaks the rule", case.name);
            at += 1;
        }
    }
    assert_eq!(at, cells.len(), "the record holds lines of no document");
    for case in cases.iter().filter(|c| c.name.starts_with("link")) {
        assert_eq!(case.routes, &table::ROUTES[..], "{}: the class is read by every route", case.name);
    }
}

/// Where every variant of the window's commands (`Command`, and `Discard`, the file commands
/// inside it) and of its file answers (`FileResult`) stands against the table (review AY,
/// finding 2; N-313): a route of the table (which), not a route (it does not change what the
/// engine is asked to build: why), or not held yet. `routes_come_from_the_code_s_list` reads
/// `state.rs` and fails when a variant is in none of the three lists or in two.
const ROUTED: &[(&str, &[table::Route])] = {
    use table::Route::*;
    &[
        ("Command::Discard", &[Open, Reload, Recovered]),
        ("Discard::Open", &[Open]),
        ("Discard::Reload", &[Reload]),
        ("Discard::Recover", &[Recovered]),
        ("FileResult::Opened", &[Open]),
        ("FileResult::Recovered", &[Recovered]),
        ("FileResult::SaveConflict", &[Reload]),
        ("Command::Undo", &[UndoBack, Redo, DeleteUndo]),
        ("Command::Redo", &[Redo]),
        ("Command::RollBack", &[RollBackForward]),
        ("Command::RollForward", &[RollBackForward]),
        ("Command::Suppress", &[SuppressRestore]),
        ("Command::RebuildSelected", &[Rebuild]),
        ("Command::Rebuild", &[RebuildRow]),
        ("Command::Delete", &[DeleteUndo]),
        ("Command::AnswerDelete", &[DeleteUndo]),
        ("Command::Visibility", &[HideShow]),
        // Every route ends with the row picked, and a pick changes what a failed row's repair
        // view asks for.
        ("Command::Pick", &[TypedNear]),
    ]
};

/// Not a route, by group: why the engine is asked for nothing new.
const NOT_ROUTES: &[(&str, &[&str])] = &[
    ("it writes a file; the document and what is built stay", &["Command::Save", "Command::SaveAs", "Command::ExportStl",
        "Command::ExportStep", "FileResult::Saved", "FileResult::Exported", "FileResult::ExportDestination", "FileResult::NewPath"]),
    ("it ends the window", &["Discard::Close", "Discard::Quit"]),
    ("it deletes a recovery copy; the document stays", &["Discard::Backup"]),
    ("the file is open in another window; nothing is read", &["FileResult::Elsewhere"]),
    ("a way of looking: nothing is built again", &["Command::Section", "Command::Display", "Command::Fit", "Command::View",
        "Command::Perspective", "Command::Colour"]),
    ("a tool taken up or put down; nothing changes until it is used", &["Command::Tool", "Command::CancelEdges"]),
];

/// Not held yet: they change what is built, or what is asked, and are in no cell. The
/// changelog's "not checked" says the same in a designer's words, with what is not a command
/// at all (a drag in the view, a sketch's or a hole's edit).
const NOT_HELD: &[&str] = &["Discard::New", "Discard::Recent", "Discard::Import", "FileResult::Imported",
    "Command::Add", "Command::Combine", "Command::Finish", "Command::Pattern", "Command::Sketch", "Command::Plane",
    "Command::Duplicate", "Command::DeletePart", "Command::RemoveFeature", "Command::EditEdges", "Command::FinishEdges",
    "Command::TakeAwayLostEdge", "Command::UsePick", "Command::SelectAll", "Command::PickHeading", "Command::Part"];

/// The names of an enum's variants as `state.rs` declares them, comments and strings left out.
fn variants(code: &str, name: &str) -> Vec<String> {
    let start = code.find(&format!("enum {name} {{")).unwrap_or_else(|| panic!("enum {name} in state.rs")) + name.len() + 7;
    let (mut depth, mut piece, mut found) = (0i32, String::new(), Vec::new());
    for c in code[start..].chars() {
        match c {
            '(' | '{' | '[' | '<' => depth += 1,
            ')' | ']' | '>' => depth -= 1,
            '}' if depth == 0 => break,
            '}' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            found.push(std::mem::take(&mut piece));
        } else {
            piece.push(c);
        }
    }
    found.push(piece);
    found.iter().filter_map(|p| {
        let p = p.trim_start();
        let p = p.strip_prefix("#[default]").unwrap_or(p).trim_start();
        let ident: String = p.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        (!ident.is_empty()).then(|| format!("{name}::{ident}"))
    }).collect()
}

/// The places every variant is given, in the three lists.
fn placed() -> Vec<(&'static str, &'static str)> {
    let mut placed: Vec<(&str, &str)> = ROUTED.iter().map(|(v, _)| (*v, "a route")).collect();
    placed.extend(NOT_ROUTES.iter().flat_map(|(_, vs)| vs.iter().map(|v| (*v, "not a route"))));
    placed.extend(NOT_HELD.iter().map(|v| (*v, "not held yet")));
    placed
}

fn unplaced(declared: &[String], placed: &[(&str, &str)]) -> Vec<String> {
    let mut wrong = Vec::new();
    for v in declared {
        let places: Vec<&str> = placed.iter().filter(|(p, _)| p == v).map(|(_, l)| *l).collect();
        if places.len() != 1 { wrong.push(format!("{v} is in {} lists {places:?}", places.len())); }
    }
    for (p, list) in placed {
        if !declared.iter().any(|v| v == p) { wrong.push(format!("{p} ({list}) is not a variant in state.rs")); }
    }
    wrong
}

/// Every variant of `Command`, `Discard` and `FileResult` is in exactly one of the three lists,
/// and each route named is one the table reads the link by.
#[test]
fn routes_come_from_the_code_s_list() {
    let code = crate::tests::sources::code_alone(include_str!("../../state.rs"));
    let declared: Vec<String> = ["Command", "Discard", "FileResult"].iter().flat_map(|e| variants(&code, e)).collect();
    assert!(declared.len() > 50 && declared.iter().any(|v| v == "Command::Perspective") && declared.iter().any(|v| v == "FileResult::NewPath"),
        "the variants read from state.rs: {declared:?}");
    let wrong = unplaced(&declared, &placed());
    assert!(wrong.is_empty(), "every variant in exactly one list:\n{}", wrong.join("\n"));
    for (v, routes) in ROUTED {
        assert!(routes.iter().all(|r| table::ROUTES.contains(r)), "{v}: a route the table does not read");
    }
    // The guard itself: a variant left out of every list is named.
    let mut short = placed();
    short.retain(|(v, _)| *v != "Command::Rebuild");
    assert_eq!(unplaced(&declared, &short), ["Command::Rebuild is in 0 lists []"]);
}
