//! What the settled status says does not depend on which answer the window took first
//! (refreshflake, ruling C1). A round's answers are the display worker's bodies, the nested
//! worker's bodies and a failed part's history; each is held at the window (`answer_gate`) and
//! let through by kind, in every order the round allows, and the status and the tree the round
//! settles on are compared. At the end of a round every row the tree marks "(failed)" is named by
//! the notice after the edit's receipt (or counted in its "and N other features"), once.
//!
//! The first case is the one a busy machine found (review AA, 2026-12-05): rolled back above a
//! Chamfer that then fails, the history of the shown body answered before the nested worker's
//! answer for the Chamfer, and nothing named it.
use super::*;
use crate::answer_gate::{Answer, AnswerGate, ANSWERS};
use Answer::{Display, History, Nested};

/// Batches of answers, each let through for one take of the window, in turn; then the rest as
/// it comes. A history is asked for only when a failed body has been taken, so it comes after
/// the display worker's answer; within one take the window reads the display worker's bodies,
/// then a history, then the nested worker's bodies.
type Order = &'static [&'static [Answer]];
pub(super) const ORDERS: [Order; 5] = [
    &[&[Display], &[Nested], &[History]],
    &[&[Display], &[History], &[Nested]],
    &[&[Nested], &[Display], &[History]],
    &[&[Display, Nested], &[History]],
    &[&[Display], &[Nested, History]],
];

/// The round after an edit, its answers taken in `order`: every sample the window showed.
pub(super) fn round_in_order(app: &mut App, cx: &mut Cx, order: Order) -> Vec<(String, Vec<String>)> {
    match app.s.gate.as_mut() {
        Some(_) => app.s.gate_hold_all(),
        None => app.s.gate = Some(AnswerGate::holding_all()),
    }
    let mut seen: Vec<(String, Vec<String>)> = Vec::new();
    for batch in order {
        for &answer in *batch {
            let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
            while app.s.gate_has_all(answer) == Some(false) {
                assert!(std::time::Instant::now() < end, "waiting for every {answer:?} answer of the round in {order:?}: {seen:#?}");
                std::thread::yield_now();
            }
            app.s.gate_release(answer);
        }
        app.take_built(cx);
        app.s.gate_hold_all();
        let rows: Vec<_> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
        seen.push((app.ui.label(cx, ids!(status)).text(), rows));
    }
    for answer in ANSWERS { app.s.gate_release(answer); }
    seen.extend(round(app, cx));
    seen
}

/// The settled status names every failed row of the tree once, after the receipt.
fn named_once(receipt: &str, status: &str, rows: &[String]) -> Result<(), String> {
    let Some(notice) = status.strip_prefix(receipt) else { return Err(format!("the status does not begin with the receipt \"{receipt}\": {status}")) };
    let failed: Vec<_> = rows.iter().filter_map(|r| r.split_once(" (failed").map(|(name, _)| name)).collect();
    let unnamed = failed.iter().filter(|name| !notice.contains(*name)).count();
    let counted = notice.split_once(" other features").and_then(|(head, _)| head.rsplit(' ').next()?.parse::<usize>().ok()).unwrap_or(0);
    if unnamed > counted { return Err(format!("{unnamed} failed rows of {failed:?} are not named: {status}")); }
    if let Some(twice) = failed.iter().find(|name| notice.matches(*name).count() > 1) {
        return Err(format!("{twice} is named twice: {status}"));
    }
    if failed.is_empty() { return Err(format!("no row reads failed: {rows:?}")); }
    Ok(())
}

/// Each order from a fresh window: the same settled status and tree, which names every failed
/// row once; and no sample blames a row that does not fail.
fn every_order(case: &str, receipt: &str, start: fn() -> (Cx, App), edit: fn(&mut App, &mut Cx), failing: &[&str]) {
    let mut faults = Vec::new();
    let mut settled: Vec<(Order, (String, Vec<String>))> = Vec::new();
    for order in ORDERS {
        let (mut cx, mut app) = start();
        edit(&mut app, &mut cx);
        let seen = round_in_order(&mut app, &mut cx, order);
        assert_round(&seen, failing);
        let (status, rows) = seen.last().unwrap().clone();
        if let Err(fault) = named_once(receipt, &status, &rows) { faults.push(format!("{case}, {order:?}: {fault}")); }
        settled.push((order, (status, rows)));
    }
    let (first, first_end) = &settled[0];
    for (order, end) in &settled[1..] {
        if end != first_end { faults.push(format!("{case}: {order:?} settles on {end:?}, {first:?} on {first_end:?}")); }
    }
    assert!(faults.is_empty(), "{} faults in {} orders:\n{}", faults.len(), ORDERS.len(), faults.join("\n"));
}

/// The designer's bracket rolled back to before Cut 1: Chamfer 1 is above the bar and the
/// body shown is Hole 1's, which stands on it.
fn rolled_back_bracket() -> (Cx, App) {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick(&mut cx, Some(CUT), false);
    app.command(&mut cx, Command::RollBack);
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

/// The bracket with Fillet 1's edges open for editing: the body before the Fillet, which holds
/// Chamfer 1, is shown as a part of its own.
fn bracket_with_edges_open() -> (Cx, App) {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick(&mut cx, Some(FILLET), false);
    app.command(&mut cx, Command::EditEdges);
    assert!(app.s.edge_edit.is_some(), "Edit Edges did not open: {}", app.ui.label(&cx, ids!(status)).text());
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

fn chamfer_too_large(app: &mut App, cx: &mut Cx) { type_size(app, cx, CHAMFER, "15"); }

/// Fillet 1 (below the bar) too large too, and Chamfer 1 (above it) typed last.
fn fillet_and_chamfer_too_large(app: &mut App, cx: &mut Cx) {
    let _ = crate::fields::apply_field(&mut app.s.doc, FILLET, Field::Size(0), "50");
    type_size(app, cx, CHAMFER, "15");
}

#[test]
fn rolled_back_above_a_feature_that_fails_names_it_in_every_order() {
    every_order("rolled back", "Size 15 mm. ", rolled_back_bracket, chamfer_too_large, &["Chamfer 1"]);
}

#[test]
fn the_part_not_rolled_back_names_its_failure_once_in_every_order() {
    every_order("not rolled back", "Size 15 mm. ", || opened(BRACKET), chamfer_too_large, &["Chamfer 1"]);
}

#[test]
fn an_input_shown_as_a_part_of_its_own_names_a_failure_under_it_once_in_every_order() {
    // The typed size is not this tool's row: the tool's own line stands where its receipt
    // would, and the failure follows nothing.
    every_order("edges open", "", bracket_with_edges_open, |app, cx| {
        chamfer_too_large(app, cx);
        assert!(app.s.edge_edit.is_some(), "the edit closed Edit Edges");
    }, &["Chamfer 1"]);
}

#[test]
fn two_failures_one_above_and_one_below_the_bar_in_every_order() {
    every_order("two, rolled back", "Size 15 mm. ", rolled_back_bracket, fillet_and_chamfer_too_large, &["Chamfer 1", "Fillet 1"]);
}

/// The first solid that cannot build (`a_first_solid...`): opened so, and broken by an edit.
#[test]
fn a_first_solid_that_cannot_build_in_every_order() {
    let mut settled: Vec<(Order, (String, Vec<String>))> = Vec::new();
    for order in ORDERS {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(&bracket_without_its_first_profile()).unwrap();
        app.s.worker = Some(display_worker());
        app.document_changed(&mut cx);
        let seen = round_in_order(&mut app, &mut cx, order);
        assert_one_failure_and_its_waiters(&seen);
        let (mut cx, mut app) = opened(BRACKET);
        break_first_profile(&mut app, &mut cx);
        let seen = round_in_order(&mut app, &mut cx, order);
        assert_one_failure_and_its_waiters(&seen);
        settled.push((order, seen.last().unwrap().clone()));
    }
    for (order, end) in &settled[1..] {
        assert_eq!(end, &settled[0].1, "{order:?} and {:?} settle differently", settled[0].0);
    }
}

/// A separate boss on the broken first solid's face, or on a plane on it: the status's count of
/// waiting rows is the tree's at every moment, in every order.
#[test]
fn the_status_counts_the_waiting_rows_in_every_order() {
    for on_plane in [false, true] {
        let mut settled: Vec<(Order, (String, Vec<String>))> = Vec::new();
        for order in ORDERS {
            let (mut cx, mut app) = bracket_with_a_satellite(on_plane);
            break_first_profile(&mut app, &mut cx);
            let seen = round_in_order(&mut app, &mut cx, order);
            assert_counts_agree(&seen);
            settled.push((order, seen.last().unwrap().clone()));
        }
        for (order, end) in &settled[1..] {
            assert_eq!(end, &settled[0].1, "{on_plane}: {order:?} and {:?} settle differently", settled[0].0);
        }
    }
}
