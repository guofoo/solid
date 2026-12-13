//! N-264. A second act while a failure is being checked must not
//! inherit a sentence about a repeat that was already idle.
use super::*;
use crate::answer_gate::{Answer, AnswerGate, ANSWERS};

fn mark(c: &Cell, id: ItemId) -> Mark {
    c.app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == id).unwrap().mark
}

fn silent(c: &Cell) {
    let bar = c.app.ui.label(&c.cx, ids!(status)).text();
    assert!(!bar.contains("nothing while"), "already idle: {bar}");
}

/// Narrow the stock past the Hole. Hold the history that would restore
/// the Mirror's idle mark until the next act has been made.
pub(super) fn narrow(c: &mut Cell, redo: bool) {
    let [hole, pattern, mirror] = c.rows;
    let stock = c.app.s.doc.inputs_of(hole)[0].id;
    assert_eq!(mark(c, mirror), Mark::Idle(pattern));
    c.app.s.gate = Some(AnswerGate::holding_all());
    // Undo the restoration of the original width, leaving a real Redo
    // available as a second act. AT's five cells use the direct width edit.
    if redo {
        c.run(Command::Undo);
    } else {
        type_size(&mut c.app, &mut c.cx, stock, "7");
    }
    silent(c);
    c.app.s.gate_release(Answer::Display);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while mark(c, mirror) != Mark::Checking {
        health_table::notices::take(&mut c.app, &mut c.cx);
        silent(c);
        assert!(std::time::Instant::now() < end, "waiting for Mirror {mirror} to read (checking)");
        std::thread::yield_now();
    }
    c.app.s.gate_hold_all();
    assert!(idle(&c.app.s.doc, c.app.s.rollback).contains(&(mirror, pattern)),
        "checking must not remove the Mirror from the model expectation");
}

pub(super) fn release(c: &mut Cell) {
    for answer in ANSWERS { c.app.s.gate_release(answer); }
}

fn across_check(second: impl FnOnce(&mut Cell)) {
    let (mut doc, rows @ [_, pattern, mirror]) = chain();
    assert!(doc.set_suppressed(pattern, true));
    let (cx, app) = opened(&doc.to_json());
    let mut c = Cell { cx, app, rows };
    c.pick(mirror);
    c.settle();
    narrow(&mut c, false);
    second(&mut c);
    silent(&c);
    release(&mut c);
    for (status, _) in round(&mut c.app, &mut c.cx) {
        assert!(!status.contains("nothing while"), "already idle: {status}");
    }
    assert_eq!(mark(&c, mirror), Mark::Idle(pattern));
}

#[test]
fn control_during_check() { across_check(|_| {}); }

#[test]
fn fit_during_check() { across_check(|c| c.run(Command::Fit)); }

#[test]
fn select_during_check() { across_check(|c| c.pick(c.rows[0])); }

#[test]
fn rename_during_check() {
    across_check(|c| {
        let words = crate::fields::apply_field(&mut c.app.s.doc, c.rows[0], Field::Name, "Bore");
        c.app.status(&mut c.cx, &words);
        c.app.document_changed(&mut c.cx);
    });
}

#[test]
fn undo_during_check() { across_check(|c| c.run(Command::Undo)); }
