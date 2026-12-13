//! N-262. Return through the window's dispatcher, including the worker's
//! snapshot and the edit it actually publishes.
use super::*;
use crate::sketch_tools::stay_tests::{open, settle, status};
use crate::{features::SketchCommand, App, Command};
use makepad_widgets::{Cx, KeyCode};

#[derive(Clone, Copy, Debug)]
enum Case {
    Middle,
    Outline,
    Ninety,
    Equal,
    Boundary(usize),
    Large,
}

fn background(case: Case) -> (Cx, App, ItemId, Step) {
    let (cx, mut app, id) = open();
    let doc = &mut app.s.doc;
    let mut first = Step::P([-70., -30.]);
    let n = match case {
        Case::Outline => 36,
        Case::Middle | Case::Equal | Case::Ninety => 63,
        Case::Boundary(n) => n,
        Case::Large => 0,
    };
    for i in 0..n {
        let x = 200. + 9. * (i % 9) as f64;
        let y = 60. + 9. * (i / 9) as f64;
        let c = doc
            .sketch_add_curve(
                id,
                LooseCurve::Arc {
                    center: SketchPoint::At([x, y]),
                    start: SketchPoint::At([x + 3., y]),
                    end: SketchPoint::At([x, y + 3.]),
                    clockwise: false,
                },
            )
            .unwrap();
        if i == n / 2 {
            let h = 3. / 2_f64.sqrt();
            first = Step::Tied([x + h, y + h], SketchTie::Curve(c));
        }
    }
    match case {
        Case::Equal => {
            for c in 51..=58 {
                doc.sketch_constrain(id, Constraint::Equal(32, c)).unwrap();
            }
        }
        Case::Outline | Case::Ninety => {
            let h = 3. / 2_f64.sqrt();
            let [x, y] = if matches!(case, Case::Ninety) {
                [236. + h, 87. + h]
            } else {
                [251.5, 75.]
            };
            let contact = if matches!(case, Case::Ninety) { 1 } else { 14 };
            let mut prev = doc.sketch_add_point(id, [x, y], &[]).unwrap();
            for i in 1..=27 {
                let p = [x - i as f64, y - 0.5 * (i % 2) as f64];
                let next = doc.sketch_add_point(id, p, &[]).unwrap();
                doc.sketch_add_curve(
                    id,
                    LooseCurve::Line {
                        a: SketchPoint::Existing(prev),
                        b: SketchPoint::Existing(next),
                    },
                )
                .unwrap();
                if i == contact {
                    first = Step::Tied(p, SketchTie::Point(next));
                }
                prev = next;
            }
        }
        Case::Large => {
            let path: Vec<_> = (1..=64)
                .map(|i| Segment::Line {
                    to: [i as f64, 65.],
                })
                .collect();
            doc.sketch_add_path(id, [0., 65.], &path, &[]).unwrap();
        }
        _ => {}
    }
    let other = doc.add_sketch(Plane::Xy);
    (cx, app, other, first)
}

fn rectangle(case: Case) -> (Cx, App, ItemId, Effect) {
    let (mut cx, mut app, other, first) = background(case);
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    d.set_reach(8. / 3.29, false);
    for s in [
        first,
        Step::TypedAngle(30., 0.),
        Step::TypedAngle(40., 90.),
        Step::TypedAngle(30., 180.),
    ] {
        assert_eq!(step(d, s), Effect::Preview);
    }
    d.hover(*d.corners.last().unwrap());
    let effect = d.close();
    app.document_changed(&mut cx);
    (cx, app, other, effect)
}

fn same_edit(case: Case) {
    let run = |here| {
        let (mut cx, mut app, _, effect) = rectangle(case);
        crate::dimension_edit::DRAW_HERE.set(here);
        let before = solid_engine::solver_work::calls();
        app.drawing_effect(&mut cx, effect);
        let calls = solid_engine::solver_work::calls() - before;
        crate::dimension_edit::DRAW_HERE.set(false);
        if !here {
            assert_eq!(calls, 0, "unexpected window solves");
            assert_eq!(status(&cx, &app), "Solving sketch");
        }
        settle(&mut cx, &mut app);
        let receipt = status(&cx, &app);
        assert!(
            receipt.ends_with("follows from the close and was not added"),
            "{receipt}"
        );
        (receipt, app.s.doc.save_snapshot().into_document().to_json())
    };
    let reference = run(true);
    assert_eq!(run(false), reference);
}

#[test]
fn middle_arc_uses_worker() {
    same_edit(Case::Middle);
}
#[test]
fn outline_uses_worker() {
    same_edit(Case::Outline);
}
#[test]
fn equal_arcs_use_worker() {
    same_edit(Case::Equal);
}

#[test]
fn close_below_the_bound_answers_here() {
    let (mut cx, mut app, _, effect) = rectangle(Case::Boundary(19));
    app.drawing_effect(&mut cx, effect);
    assert!(!app.input_is_held());
    assert!(status(&cx, &app).ends_with("follows from the close and was not added"));
}

#[test]
fn held_input_follows_the_receipt() {
    for case in [Case::Boundary(20), Case::Large] {
        for act in [
            "Circle: click the centre",
            "Selected Sketch 2",
            "Pick: click an outline to edit it",
        ] {
            let (mut cx, mut app, other, effect) = rectangle(case);
            app.drawing_effect(&mut cx, effect);
            assert_eq!(status(&cx, &app), "Solving sketch");
            match act {
                "Selected Sketch 2" => app.pick_tree_row(&mut cx, other, false, false, false),
                "Circle: click the centre" => assert!(app.command(
                    &mut cx,
                    Command::Sketch(SketchCommand::Tool(SketchTool::Circle))
                )),
                _ => assert!(app.sketch_key(&mut cx, KeyCode::Escape, false)),
            }
            assert_eq!(status(&cx, &app), "Solving sketch");
            settle(&mut cx, &mut app);
            let words = status(&cx, &app);
            assert!(
                words.starts_with("Outline added")
                    && words.contains("30 mm, follows from the close and was not added. ")
                    && words.ends_with(act),
                "{act}: {words}"
            );
            let file = saved(&app.s.doc);
            let sk = crate::features::sketch(&file, 1).unwrap();
            assert_eq!(sk.outlines.len(), 1);
            assert!(!sk
                .constraints
                .iter()
                .any(|&(_, c)| c == Constraint::Length(sk.outlines[0].1[2], 30.)));
        }
    }
}

#[test]
fn typed_join_pointer_move_obeys_the_bound() {
    use crate::sketch_tools::stay_tests::{click, hover, type_in};
    for n in [0, 4, 8, 16, 24, 25, 26, 30, 64] {
        let (mut cx, mut app, id) = open();
        for i in 0..n {
            let x = 300. + 10. * i as f64;
            app.s
                .doc
                .sketch_add_curve(
                    id,
                    LooseCurve::Arc {
                        center: SketchPoint::At([x, 50.]),
                        start: SketchPoint::At([x + 3., 50.]),
                        end: SketchPoint::At([x, 53.]),
                        clockwise: false,
                    },
                )
                .unwrap();
        }
        app.s.doc.sketch_add_point(id, [-40., -30.], &[]).unwrap();
        app.document_changed(&mut cx);
        click(&mut cx, &mut app, [-70., -30.]);
        type_in(&mut cx, &mut app, "30 0");
        // First move onto a new request, then another with the same end.
        app.s.editor.as_mut().unwrap().drawing.typed_join = None;
        for x in [-50., -49.] {
            let before = solid_engine::solver_work::calls();
            hover(&mut cx, &mut app, [x, -30.]);
            let calls = solid_engine::solver_work::calls() - before;
            let d = &app.s.editor.as_ref().unwrap().drawing;
            assert!(d.join_target().is_some());
            assert_eq!(d.join_needs_worker(), n >= 26);
            assert_eq!(calls == 0, n >= 26 || x == -49.);
        }
    }
}

#[path = "chain_exit_tests.rs"]
mod exits;

#[path = "everyday_tests.rs"]
mod everyday;
