//! Review AO. The act that ends the chain owns the receipt, even when a tool follows.
use super::*;
use solid_model::{DrawRelation, LooseCurve, SketchPoint};

#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    JoinReturn, JoinClick, Escape, ClickLast, Double, ClickClose, ReturnClose, TypedClose,
    ClickPoint, ReturnPoint, Finish, Coincident, Sweep, Rib, Hole,
}

impl End {
    const ALL: [Self; 15] = {
        use End::*;
        [JoinReturn, JoinClick, Escape, ClickLast, Double, ClickClose, ReturnClose, TypedClose,
            ClickPoint, ReturnPoint, Finish, Coincident, Sweep, Rib, Hole]
    };
}

fn enter(cx: &mut Cx, app: &mut App, size: &str, by_click: bool) {
    let pointer = [-41., -27.];
    hover(cx, app, pointer);
    type_in(cx, app, size);
    if by_click { press(cx, app, pointer, false); }
    else { return_in_field(cx, app, size); }
}

fn hold(doc: &mut Document, id: ItemId, start: P2, keep: Keep) {
    if keep == Keep::Both { return; }
    let a = doc.sketch_add_point(id, start, &[]).unwrap();
    let c = match keep {
        Keep::Neither => Constraint::Fix(a),
        Keep::Length => {
            let p = doc.sketch_add_point(id, [start[0], start[1] - 15.], &[]).unwrap();
            doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
            Constraint::VerticalPoints(a, p)
        }
        Keep::Angle => {
            // The start can move tangentially, with no change of length at this pose.
            // A centre at the target would turn the join into a click on an existing point.
            let center = [start[0] - 30., start[1] - 20.];
            let radius = 1300_f64.sqrt();
            let circle = doc.sketch_add_curve(id, LooseCurve::Circle { center: SketchPoint::At(center), radius }).unwrap();
            let p = doc.sketch_geometry(id).unwrap().curves[0].1.center().unwrap();
            doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
            doc.sketch_constrain(id, Constraint::Diameter(circle, 2. * radius)).unwrap();
            Constraint::PointOn(a, circle)
        }
        Keep::Both => unreachable!(),
    };
    doc.sketch_constrain(id, c).unwrap();
}

fn earlier_join(cx: &mut Cx, app: &mut App) {
    let start = [40., 45.];
    click(cx, app, start);
    for text in ["30 0", "20 90"] { enter(cx, app, text, false); }
    finish(cx, app);
    line_tool(cx, app);
    click(cx, app, start);
    enter(cx, app, "36.0555 33.69", false);
    let receipt = status(cx, app);
    assert!(receipt.contains("The length and angle follow from the join"), "{receipt}");
    assert_eq!(receipt.matches("not added").count(), 1, "{receipt}");
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Run { Here, Worker, EarlierJoin }

fn large_path(doc: &mut Document, id: ItemId) {
    let path: Vec<_> = (1..=64).map(|i| Segment::Line { to: [i as f64, 65.] }).collect();
    doc.sketch_add_path(id, [0., 65.], &path, &[]).unwrap();
}

fn receipt_cell(target: Target, keep: Keep, act: End, square: bool, run: Run) {
    let (mut cx, mut app, id) = open();
    let at = target.make(&mut app, id);
    let start = [at[0] - 30., at[1] - 20.];
    hold(&mut app.s.doc, id, start, keep);
    let other = [at[0] - 25., at[1] + 15.];
    match act {
        End::JoinReturn | End::JoinClick => {
            // A sketch point tied there ends the line at once.
            let tie = if target == Target::Origin { DrawRelation::Origin(0) } else {
                let on = app.s.on_curve_at(at, at, REACH, Snap::Grid).unwrap();
                app.s.part_snaps(&on)[0].draw_relation(&mut app.s.doc, id, 0).unwrap()
            };
            app.s.doc.sketch_add_point(id, at, &[tie]).unwrap();
        }
        End::ClickPoint | End::ReturnPoint | End::Hole => {
            app.s.doc.sketch_add_point(id, other, &[]).unwrap();
        }
        _ => {}
    }
    match run {
        Run::Here => {}
        Run::Worker => large_path(&mut app.s.doc, id),
        Run::EarlierJoin => earlier_join(&mut cx, &mut app),
    }
    let first = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut cx, &mut app, start);
    enter(&mut cx, &mut app, "36.0555 33.69", act == End::JoinClick);
    let worker = run == Run::Worker;
    assert_eq!(app.input_is_held(), worker);
    // Send commands while the worker still owns the join. Replay must
    // commit the draft returned by that worker, with its own receipt.
    let command = matches!(act, End::Finish | End::Coincident | End::Sweep | End::Rib | End::Hole);
    if !worker || !command {
        settle(&mut cx, &mut app);
        assert!(status(&cx, &app).contains("Joined at"), "{}", status(&cx, &app));
    }
    match act {
        End::JoinReturn | End::JoinClick => {}
        End::Escape => { app.sketch_key(&mut cx, KeyCode::Escape, false); }
        End::ClickLast => { click(&mut cx, &mut app, at); }
        End::Double => { press(&mut cx, &mut app, [-41., -27.], true); }
        End::ClickClose | End::ReturnClose => {
            if square { enter(&mut cx, &mut app, "30 180", false); }
            else { click(&mut cx, &mut app, other); }
            if act == End::ClickClose { click(&mut cx, &mut app, start); }
            else { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); }
        }
        End::TypedClose => {
            click(&mut cx, &mut app, [start[0], start[1] + 12.]);
            enter(&mut cx, &mut app, "12 270", false);
        }
        End::ClickPoint => { click(&mut cx, &mut app, other); }
        End::ReturnPoint => { enter(&mut cx, &mut app, "29.1547594742265 149.03624346792648", false); }
        _ => tool_exit(&mut cx, &mut app, act),
    }
    assert_eq!(app.input_is_held(), worker && !matches!(act, End::JoinReturn | End::JoinClick));
    settle(&mut cx, &mut app);
    let receipt = status(&cx, &app);
    assert!(!in_progress(&app), "{receipt}");
    let doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap();
    let closed = matches!(act, End::ClickClose | End::ReturnClose | End::TypedClose);
    assert_eq!(sk.outlines.len(), usize::from(run == Run::EarlierJoin) + usize::from(closed), "{receipt} {g:?}");
    let (line, _) = g.curves.iter().skip(first).find(|(k, c)| !sk.is_construction(*k) && c.ends().is_some()).expect("joined side");
    let length = g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Length(k, _) if k == line));
    let angle = g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Angle(_, k, _) if k == line));
    let expected = if square && keep == Keep::Both { Keep::Length } else { keep };
    let (sizes, words) = match expected {
        Keep::Both => ((true, true), ""),
        Keep::Length => ((true, false), "The angle follows from the join and was not added"),
        Keep::Angle => ((false, true), "The length follows from the join and was not added"),
        Keep::Neither => ((false, false), "The length and angle follow from the join and were not added"),
    };
    assert_eq!((length, angle), sizes, "{receipt} {g:?}");
    assert!(receipt.contains(words), "{receipt}");
    assert_eq!(receipt.matches("not added").count(), usize::from(!words.is_empty()), "{receipt}");
}

#[test]
fn joined_receipts_by_exit() {
    let mut failed = vec![];
    let mut cells = 0;
    for target in [Target::Origin, Target::Part] {
        for act in End::ALL {
            for keep in [Keep::Both, Keep::Length, Keep::Angle, Keep::Neither] {
                for square in [false, true] {
                    if square && !(act == End::ClickClose && matches!(keep, Keep::Both | Keep::Neither)) { continue; }
                    for run in [Run::Here, Run::Worker] {
                        cells += 1;
                        if std::panic::catch_unwind(|| receipt_cell(target, keep, act, square, run)).is_err() {
                            failed.push((target, act, keep, square, run));
                        }
                    }
                }
            }
        }
    }
    eprintln!("{cells} receipt cells, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}

fn tool_exit(cx: &mut Cx, app: &mut App, act: End) {
    match act {
        End::Finish => { app.command(cx, Command::Sketch(SketchCommand::Finish)); }
        End::Coincident => { app.command(cx, Command::Sketch(SketchCommand::Constrain(Coincident))); }
        End::Sweep | End::Rib => {
            let tool = if act == End::Sweep { crate::sections::Sections::Sweep } else { crate::sections::Sections::Rib };
            app.command(cx, Command::Sketch(SketchCommand::Sections(tool)));
        }
        End::Hole => { app.command(cx, Command::Finish(crate::finish::Finish::Hole)); }
        _ => unreachable!(),
    }
}

fn no_commit(act: End, undo: bool, corner: bool) {
    let (mut cx, mut app, id) = open();
    // Leave a point available so Hole reaches the chain, too.
    app.s.doc.sketch_add_point(id, [-50., 15.], &[]).unwrap();
    earlier_join(&mut cx, &mut app);
    if undo { assert!(app.command(&mut cx, Command::Undo)); }
    let before = saved(&app).sketch_geometry(id).unwrap();
    assert_eq!(before.curves.len(), if undo { 2 } else { 3 });
    let p = [20., 20.];
    if corner { click(&mut cx, &mut app, p); }
    match act {
        End::JoinClick | End::JoinReturn | End::TypedClose | End::ReturnPoint => {
            // A refused size makes no segment.
            enter(&mut cx, &mut app, "-2", act == End::JoinClick);
        }
        End::Escape => { app.sketch_key(&mut cx, KeyCode::Escape, false); }
        End::ClickLast | End::ClickClose | End::ClickPoint => { click(&mut cx, &mut app, p); }
        End::Double => { press(&mut cx, &mut app, p, true); }
        End::ReturnClose => { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); }
        _ => tool_exit(&mut cx, &mut app, act),
    }
    let receipt = status(&cx, &app);
    let after = saved(&app).sketch_geometry(id).unwrap();
    assert_eq!(after.curves, before.curves, "{receipt}");
    assert_eq!(after.constraints, before.constraints, "{receipt}");
    assert!(!receipt.contains("not added"), "{act:?} undo={undo} corner={corner} {receipt}");
}

#[test]
fn no_old_note() {
    let mut failed = Vec::new();
    let mut cells = 0;
    for act in End::ALL {
        for undo in [false, true] {
            for corner in [false, true] {
                cells += 1;
                if std::panic::catch_unwind(|| no_commit(act, undo, corner)).is_err() {
                    failed.push((act, undo, corner));
                }
            }
        }
    }
    eprintln!("{cells} no-commit cases, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn consecutive_notes() {
    for act in End::ALL {
        receipt_cell(Target::Origin, Keep::Length, act, false, Run::EarlierJoin);
    }
    eprintln!("{} consecutive joins", End::ALL.len());
}

fn legs(cx: &mut Cx, app: &mut App) {
    click(cx, app, [-60., -40.]);
    for side in ["30 0", "20 90"] { enter(cx, app, side, false); }
    finish(cx, app);
    line_tool(cx, app);
    click(cx, app, [-60., -40.]);
}

fn split_diagonal(by_click: bool) {
    let (mut cx, mut app, id) = open();
    legs(&mut cx, &mut app);
    enter(&mut cx, &mut app, "18.027756377319946 33.69006752597977", false);
    enter(&mut cx, &mut app, "18.02775 33.69", by_click);
    let receipt = status(&cx, &app);
    assert!(!in_progress(&app), "{receipt}");
    let mut doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    assert_eq!(crate::features::sketch(&doc, id).unwrap().outlines.len(), 1);
    assert_eq!(doc.sketch_state(id).unwrap().freedom, 2);
    assert!(receipt.contains("Joined at (-30, -20)") && receipt.contains("Closed outline"), "{receipt}");
    assert!(receipt.contains("length and angle") && receipt.contains("were not added"), "{receipt}");
    let sizes: Vec<_> = g.constraints.iter().filter_map(|(_, c)| match c {
        Constraint::Length(line, _) | Constraint::Angle(_, line, _) => Some(*line),
        _ => None,
    }).collect();
    assert_eq!(sizes, [1, 2, 3, 3], "{g:?}");
    for (key, value) in [(3, 35.), (4, 25.)] {
        doc.sketch_set_dimension(id, key, value).unwrap();
        let p = doc.sketch_geometry(id).unwrap().points;
        let xy = |k| crate::dimensions::lookup(&p, k).unwrap();
        assert!(near(xy(3), [xy(1)[0] + 35., xy(1)[1] + if key == 3 { 20. } else { 25. }], 1e-6));
    }
}

#[test]
fn split_return() { split_diagonal(false); }
#[test]
fn split_click() { split_diagonal(true); }

fn no_outline(by_click: bool) {
    let (mut cx, mut app, id) = open();
    // Closing this gap needs a new outline ID. The free line needs none.
    let json = app.s.doc.to_json().replace(r#""items": ["#, r#""next_outline_id": 9223372036854775806, "items": ["#);
    app.s.doc = Document::from_json(&json).unwrap();
    legs(&mut cx, &mut app);
    let size = "36.0555 33.69";
    let pointer = [-40., -30.];
    hover(&mut cx, &mut app, pointer);
    type_in(&mut cx, &mut app, size);
    let preview = cue(&cx, &app);
    let (sin, cos) = 33.69_f64.to_radians().sin_cos();
    let want = [-60. + 36.0555 * cos, -40. + 36.0555 * sin];
    assert!(!preview.status.contains("typed end joins"), "{}", preview.status);
    assert!(near(preview.end.unwrap(), want, 1e-8));
    if by_click { press(&mut cx, &mut app, pointer, false); }
    else { return_in_field(&mut cx, &mut app, size); }
    assert!(in_progress(&app) && !status(&cx, &app).contains("Joined"), "{}", status(&cx, &app));
    finish(&mut cx, &mut app);
    let doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    let (_, b) = g.curves[2].1.ends().unwrap();
    assert_ne!(b, 3);
    assert!(near(crate::dimensions::lookup(&g.points, b).unwrap(), want, 1e-6), "{g:?}");
    assert!(g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Length(3, v) if *v == 36.0555)));
    assert!(g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Angle(_, 3, v) if *v == 33.69)));
}
#[test]
fn refused_join_return() { no_outline(false); }
#[test]
fn refused_join_click() { no_outline(true); }

fn settle(cx: &mut Cx, app: &mut App) {
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.input_is_held() {
        assert!(std::time::Instant::now() < deadline, "waiting for the join worker");
        app.handle_signal(cx);
        app.replay_deferred_input(cx);
        std::thread::yield_now();
    }
}

/// A field can hold the Hole press before the command starts. Picking its
/// dimension already chose Pick and ended Line. If Line is still drawing,
/// Hole commits it and closes the editor before checking fields again.
#[test]
fn hole_and_dimension_blur() {
    use crate::fields::Field;
    for blur in [false, true] {
        let (mut cx, mut app, id) = open();
        let doc = &mut app.s.doc;
        let circle = doc.sketch_add_curve(id, LooseCurve::Circle {
            center: SketchPoint::At([30., 40.]), radius: 1.,
        }).unwrap();
        let dim = doc.sketch_constrain(id, Constraint::Diameter(circle, 2.)).unwrap();
        let start = [-30., -20.];
        hold(doc, id, start, Keep::Neither);
        doc.sketch_add_point(id, [-55., -40.], &[]).unwrap();
        large_path(doc, id);
        let before = doc.sketch_geometry(id).unwrap();
        click(&mut cx, &mut app, start);
        enter(&mut cx, &mut app, "36.0555 33.69", false);
        settle(&mut cx, &mut app);
        assert!(in_progress(&app) && status(&cx, &app).starts_with("Joined at (0, 0)"));

        let dimension = |app: &App| app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(dim)).map(|v| v.0);
        assert!(dimension(&app).is_none());
        let input = if blur {
            app.pick_label(&mut cx, dim.into(), false, None);
            assert!(!in_progress(&app));
            let field = app.ui.text_input(&cx, &[dimension(&app).unwrap()]);
            field.set_text(&mut cx, "2.5");
            Some(field.widget_uid())
        } else { None };
        let hole = app.ui.button(&cx, ids!(sketch_hole));
        let actions = cx.capture_actions(|cx| {
            if let Some(uid) = input { cx.widget_action(uid, TextInputAction::KeyFocusLost); }
            cx.widget_action(hole.widget_uid(), ButtonAction::Clicked(Default::default()));
        });
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.input_is_held(), blur);
        if blur {
            assert!(app.s.editor.is_some());
            assert!(matches!(app.dimension_edit.as_ref().and_then(|edit| edit.submitted.as_ref()),
                Some((owner, Field::Dimension(key), value)) if *owner == id && *key == dim && value == "2.5"));
            settle(&mut cx, &mut app);
        }
        assert!(app.s.editor.is_none());
        assert!(!app.s.shown_fields.iter().any(|(_, field, _)| matches!(field,
            Field::Dimension(_) | Field::RoundMeasure(_) | Field::Driving(..) | Field::ExtrusionEnd)));
        let receipt = status(&cx, &app);
        assert!(receipt.starts_with("Select the sketch and the part to drill"), "{receipt}");
        let note = "The length and angle follow from the join and were not added";
        assert_eq!(receipt.matches(note).count(), usize::from(!blur), "{receipt}");
        let g = saved(&app).sketch_geometry(id).unwrap();
        assert!(g.constraints.contains(&(dim, Constraint::Diameter(circle, if blur { 2.5 } else { 2. }))));
        assert_eq!(g.curves.len(), before.curves.len() + usize::from(!blur));
        if !blur {
            let (a, b) = g.curves.last().unwrap().1.ends().unwrap();
            assert_eq!(crate::dimensions::lookup(&g.points, a), Some(start));
            assert_eq!(crate::dimensions::lookup(&g.points, b), Some([0., 0.]));
            assert!(!g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Length(..) | Constraint::Angle(..))));
        }
    }
}

#[test]
fn worker_join() {
    for origin in [false, true] {
        for refused in [false, true] {
            if origin && refused { continue; }
            let (mut cx, mut app, id) = open();
            if refused {
                let json = app.s.doc.to_json().replace(r#""items": ["#, r#""next_outline_id": 9223372036854775806, "items": ["#);
                app.s.doc = Document::from_json(&json).unwrap();
            }
            if origin { click(&mut cx, &mut app, [-30., -20.]); }
            else { legs(&mut cx, &mut app); }
            large_path(&mut app.s.doc, id);
            let before = app.s.doc.revision();
            let size = "36.0555 33.69";
            type_in(&mut cx, &mut app, size);
            assert!(cue(&cx, &app).status.contains("Will try to join"));
            return_in_field(&mut cx, &mut app, size);
            assert!(app.input_is_held());
            settle(&mut cx, &mut app);
            let receipt = status(&cx, &app);
            assert_eq!(receipt.contains("Joined at"), !refused, "{receipt}");
            assert_eq!(in_progress(&app), origin || refused, "{receipt}");
            assert_eq!(before == app.s.doc.revision(), origin || refused);
            if in_progress(&app) {
                app.sketch_key(&mut cx, KeyCode::Escape, false);
                settle(&mut cx, &mut app);
            }
            let doc = saved(&app);
            assert_eq!(crate::features::sketch(&doc, id).unwrap().outlines.len(), usize::from(!origin && !refused));
            let g = doc.sketch_geometry(id).unwrap();
            let xy = |p| crate::dimensions::lookup(&g.points, p).unwrap();
            let end = if origin { [0., 0.] } else { [-30., -20.] };
            let start = [end[0] - 30., end[1] - 20.];
            let (sin, cos) = 33.69_f64.to_radians().sin_cos();
            let want = if refused { [start[0] + 36.0555 * cos, start[1] + 36.0555 * sin] } else { end };
            assert!(g.curves.iter().any(|(_, c)| c.ends().is_some_and(|(a,b)|
                near(xy(a), start, 1e-6) && near(xy(b), want, 1e-6) ||
                near(xy(b), start, 1e-6) && near(xy(a), want, 1e-6)
            )), "{receipt}");
        }
    }
}

#[test]
fn join_limit() {
    for gap in [0.0005, 0.0005001] {
        let (mut cx, mut app, id) = open();
        // Leave exactly this gap perpendicular to the typed side, without
        // subtracting coordinates that would round the boundary down.
        click(&mut cx, &mut app, [-10., gap]);
        enter(&mut cx, &mut app, "10 0", false);
        finish(&mut cx, &mut app);
        let receipt = status(&cx, &app);
        assert_eq!(receipt.contains("Joined at"), gap <= 0.0005, "{gap} {receipt}");
        let g = saved(&app).sketch_geometry(id).unwrap();
        assert_eq!(g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Coincident(..))), gap <= 0.0005);
    }
}

#[path = "joined_close_tests.rs"]
mod close;

#[path = "joined_corner_tests.rs"]
mod corners;
