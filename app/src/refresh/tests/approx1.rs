//! approx1, stage 1 (decision N-302): one document, two routes, two answers. Tests only; they
//! assert what is true today, the fault included, so that the repair (stage 2) changes them on
//! purpose.
//!
//! The document: the designer's link of by-hand session 13 (`by-hand-13-c-link.solid`) with the
//! Fillet 1 review AS added in the window (its stored pick, as saved in `s7-fillet.solid`), on
//! Mirror 1. At radius 4 it is exact, 19598.262 mm3. At 5.5 the exact build refuses it: "The
//! face of Extrude 1 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm."
//!
//! Route A: open at 4, select Fillet 1, type 5.5, Save. Route B: that saved file opened fresh.
use super::*;
use crate::answer_gate::{Answer, AnswerGate};

mod table;

const LINK4: &str = include_str!("../../../../crates/model/tests/seed_off/by-hand-13-c-link.solid");
/// Fillet 1 as review AS's window wrote it (`s7-fillet.solid`, item 8), at radius 4.
const FILLET: &str = r#"{"id": 8, "name": "Fillet 1", "pick_names": [{"faces": [{"item": 2, "role": "side", "curve": 1}, {"item": 2, "role": "top", "parents": [{"item": 2, "role": "outline 1", "arity": 0}]}], "description": "Extrude 1 edge (Line 1 / top)", "curve_labels": ["Line 1", null]}], "fillet": {"source": 7, "radius": 4.0, "edges": [[35.0, 10.0, -8.332589209825245e-16]]}, "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true}"#;
const ROOT: ItemId = 8;
const REFUSED: &str = "The face of Extrude 1 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm.";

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

/// Point 1: both routes reproduced in the window's own state, through its own Open and Save.
#[test]
fn the_link_typed_to_5_5_and_the_same_file_opened_show_two_different_parts() {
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
    // Today: an approximate body, about 19000 mm3, and no failure.
    assert_eq!(a, "current approximate 19126.400; failure None; pending []; panel \"about 93.989 x 10 x 24 mm, about 19000 mm3\"");
    drop((cx, app));
    // Route B: the same bytes, a fresh window.
    let (mut cx, mut app) = opened(&path, false);
    round(&mut app, &mut cx);
    let b = held(&app);
    // Today: Fillet 1 failed, the part before it shown exact.
    assert_eq!(b, format!("current exact 20318.584; failure Some({REFUSED:?}); pending []; panel \"94 x 10 x 24 mm, volume 20318.584 mm3\""));
    assert_ne!(a, b, "the rule: what the window shows after an edit is what it shows when the saved file is opened");
}

/// Point 2: where the routes part, shown answer by answer. The display worker's final answer
/// for the typed 5.5 is the failure; the window takes it, asks again with the repair input
/// beside the part, takes the preview of that second request (the triangle body, which the
/// worker can make only because it still holds the names the exact body at 4 resolved) as the
/// part's body and so drops the failure, and plans again without the part (still "finalized"
/// from the failed answer): the second request's final answer is never taken.
#[test]
fn the_typed_route_takes_a_preview_after_its_final_failure_and_never_asks_again() {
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
    let failed = typed.iter().position(|s| s.contains(&format!("failure Some({REFUSED:?}); pending [7, 8]")))
        .unwrap_or_else(|| panic!("the final failure, with the repair input asked for: {typed:#?}"));
    let after = &typed[failed + 1];
    assert!(after.starts_with("current approximate 19126.400; failure None; pending []"), "the next display answer: {typed:#?}");
    assert_eq!(typed.last(), Some(after), "nothing after it changes the part: {typed:#?}");
    assert!(app.s.root_builds.finalized.contains(&ROOT) && app.s.root_builds.pending.is_empty());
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
    assert!(open.last().unwrap().contains(&format!("failure Some({REFUSED:?})")), "{open:#?}");
}

/// Point 3: the record of every cell (`approx1/cells.txt`), one test per document.
const CELLS: &str = include_str!("approx1/cells.txt");

fn check(case: &table::Case) {
    let built = table::rows(case);
    if let Ok(dir) = std::env::var("APPROX1_TABLE") {
        std::fs::write(std::path::Path::new(&dir).join(format!("{}.txt", case.name.replace(' ', "-"))), built.join("\n") + "\n").unwrap();
    }
    let recorded: Vec<&str> = CELLS.lines().filter(|l| l.starts_with(&format!("{} | ", case.name))).collect();
    let differ: Vec<_> = built.iter().zip(&recorded).filter(|(a, b)| a.as_str() != **b)
        .map(|(a, b)| format!("  built:    {a}\n  recorded: {b}")).collect();
    assert_eq!(built.len(), recorded.len(), "{}: {} cells built, {} recorded", case.name, built.len(), recorded.len());
    assert!(differ.is_empty(), "{}: {} cells differ:\n{}", case.name, differ.len(), differ.join("\n"));
}

fn link_case(name: &'static str, target: &'static str) -> table::Case {
    table::Case { name, text: link_text, row: "Fillet 1", field: 0, base: "4", target, far: "11", earlier: ("Plane 1", 1, "32", "30") }
}

#[test] fn table_link_at_5_5() { check(&link_case("link at 5.5", "5.5")) }
#[test] fn table_link_at_6() { check(&link_case("link at 6", "6")) }

/// A fillet wider than its face: the designer's bracket of by-hand session 7, Fillet 1 at 50.
fn bracket_text() -> String { include_str!("../../../../docs/notes/2026-12-03/by-hand-7/bracket.solid").into() }
/// A shell thicker than its wall: the enclosure of by-hand session 11, Shell 1 at 20.
fn enclosure_text() -> String { include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/enc.solid").into() }
/// A pattern whose copies meet: the shaft of by-hand session 13, its two 5 mm holes 5 mm apart.
fn shaft_text() -> String { include_str!("../../../../crates/model/tests/seed_off/by-hand-13-a-shaft.solid").into() }

#[test] fn table_bracket_fillet_at_50() {
    check(&table::Case { name: "bracket fillet at 50", text: bracket_text, row: "Fillet 1", field: 0, base: "3", target: "50", far: "60", earlier: ("Chamfer 1", 0, "2", "1") })
}
#[test] fn table_enclosure_shell_at_20() {
    check(&table::Case { name: "enclosure shell at 20", text: enclosure_text, row: "Shell 1", field: 0, base: "3", target: "20", far: "30", earlier: ("Fillet 1", 0, "8", "6") })
}
#[test] fn table_shaft_pattern_at_5() {
    check(&table::Case { name: "shaft pattern at 5", text: shaft_text, row: "Linear Pattern 1", field: 1, base: "10", target: "5", far: "2", earlier: ("Chamfer 1", 0, "2", "1") })
}

/// The record's shape: every document by every route, and the rows in which routes disagree.
#[test]
fn the_record_holds_every_cell_and_names_the_rows_that_disagree() {
    let cells: Vec<Vec<&str>> = CELLS.lines().map(|l| l.split(" | ").collect()).collect();
    let mut documents: Vec<&str> = cells.iter().map(|c| c[0]).collect();
    documents.dedup();
    assert_eq!(documents, DOCUMENTS);
    assert_eq!(cells.len(), DOCUMENTS.len() * table::ROUTES.len());
    for (i, c) in cells.iter().enumerate() {
        assert_eq!(c[1], format!("{:?}", table::ROUTES[i % table::ROUTES.len()]), "cell {i}");
    }
    let disagree: Vec<&str> = documents.iter().copied().filter(|d| {
        let mut shown: Vec<String> = cells.iter().filter(|c| c[0] == *d).map(|c| c[2..].join(" | ")).collect();
        shown.sort();
        shown.dedup();
        shown.len() > 1
    }).collect();
    assert_eq!(disagree, DISAGREE, "the rows in which two routes show the document differently");
}

const DOCUMENTS: [&str; 5] = ["link at 5.5", "link at 6", "bracket fillet at 50", "enclosure shell at 20", "shaft pattern at 5"];
/// Today (`cells.txt`, recorded 2026-12-13 at the head of `main`, 55c8e688): the link at 5.5
/// and at 6, each shown approximate (about 19000 mm3, no failure) when typed from 4, by Undo
/// back to it and by Redo, and failed over Mirror 1 (20318.584 mm3) by every other route.
const DISAGREE: [&str; 2] = ["link at 5.5", "link at 6"];
