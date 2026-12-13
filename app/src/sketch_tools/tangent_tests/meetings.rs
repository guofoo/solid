//! The same close and joined size rules when one side is a tangent arc.
use super::super::relations::PROBES;
use super::*;
use crate::features::SketchCommand;
use crate::Command;
use solid_engine::SketchGeometry;

fn enter(cx: &mut Cx, app: &mut App, text: &str) {
    type_in(cx, app, text);
    return_in_field(cx, app, text);
}

fn close(cx: &mut Cx, app: &mut App, by_return: bool) -> String {
    hover(cx, app, [0., 0.]);
    PROBES.set(0);
    if by_return {
        app.sketch_key(cx, KeyCode::ReturnKey, false);
    } else {
        press(cx, app, [0., 0.], false);
    }
    if app.dimension_edit.is_some() {
        settle(cx, app);
        PROBES.set(drawing(app).worker_probes);
    }
    status(cx, app)
}

fn link_corners(g: &SketchGeometry) {
    let at = |p| g.points.iter().find(|r| r.0 == p).unwrap().1;
    let corners = [[0., 0.], [60., 0.], [60., 30.], [0., 30.], [0., 0.]];
    for (i, pair) in corners.windows(2).enumerate() {
        let (a, b) = g.curves[i].1.ends().unwrap();
        assert!(
            near(at(a), pair[0], 0.0005) && near(at(b), pair[1], 0.0005),
            "{i} {g:?}"
        );
    }
}

#[test]
fn arc_close() {
    for sized in [false, true] {
        for by_return in [false, true] {
            let (mut cx, mut app, id) = open();
            click(&mut cx, &mut app, [0., 0.]);
            for to in [[60., 0.], [0., 30.]] {
                if sized {
                    line(&mut cx, &mut app, to);
                } else {
                    click(&mut cx, &mut app, to);
                }
                arc(&mut cx, &mut app);
                if to[0] == 60. {
                    click(&mut cx, &mut app, [60., 30.]);
                }
            }
            let receipt = close(&mut cx, &mut app, by_return);
            let doc = saved(&mut cx, &mut app);
            let g = doc.sketch_geometry(id).unwrap();
            link_corners(&g);
            assert_eq!(PROBES.get(), 0);
            let summary = if sized {
                "2 tangent, 2 length dimension"
            } else {
                "4 tangent"
            };
            assert_eq!(receipt,format!("Arc radius 15 mm, joined and tangent to Line 2. Outline added: 2 horizontal, {summary}, 1 coincident with the origin"));
            let mut joints = vec![Constraint::Tangent(1, 2), Constraint::Tangent(3, 4)];
            if !sized {
                joints.extend([Constraint::Tangent(2, 3), Constraint::Tangent(4, 1)]);
            }
            joints::check_joints(&g, &joints);
            for k in [1, 3] {
                assert_eq!(
                    g.constraints.iter().any(|(_, c)| *c == Constraint::Length(k, 60.)),
                    sized
                );
                assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Horizontal(k)));
            }
            if !sized && by_return {
                joints::volume(doc, id, 60., 15.);
            }
        }
    }
}

#[test]
fn arc_trade() {
    use Constraint::*;
    // An arc onto the first corner has no closing direction to trade.
    // Replace only that cap with a vertical line. The previous arc's end
    // slides on x=60, so the line back to x=0 must already be 60 mm.
    for by_return in [false, true] {
        for extra in [0, 28, 29] {
            let (mut cx, mut app, id) = open();
            let doc = &mut app.s.doc;
            let tip = doc.sketch_add_point(id, [60., 30.], &[]).unwrap();
            let fixed = doc.sketch_add_point(id, [60., 50.], &[]).unwrap();
            doc.sketch_constrain(id, Fix(fixed)).unwrap();
            doc.sketch_constrain(id, VerticalPoints(tip, fixed)).unwrap();
            for k in 0..extra {
                let p = doc.sketch_add_point(id, [100. + 5. * k as f64, 30.], &[]).unwrap();
                doc.sketch_constrain(id, HorizontalPoints(tip, p)).unwrap();
            }
            app.update_snap_points(&mut cx);
            click(&mut cx, &mut app, [0., 0.]);
            enter(&mut cx, &mut app, "60 0");
            arc(&mut cx, &mut app);
            click(&mut cx, &mut app, [60., 30.]);
            enter(&mut cx, &mut app, "60 180");
            let before = app.s.doc.sketch_geometry(id).unwrap();
            let receipt = close(&mut cx, &mut app, by_return);
            let probes = PROBES.get();
            let doc = saved(&mut cx, &mut app);
            let g = doc.sketch_geometry(id).unwrap();
            link_corners(&g);
            for (k, p) in before.points {
                let at = g.points.iter().find(|r| r.0 == k).unwrap().1;
                assert!(near(p, at, 0.0005));
            }
            let free = &doc.sketch_state(id).unwrap().free_points;
            println!("Return {by_return}, {} free, {probes} probes. {receipt}", free.len());
            assert!(free.contains(&g.curves[1].1.center().unwrap()));
            assert_eq!(free.len(), 4 + extra);
            let within = free.len() <= 32;
            assert_eq!(probes, if within { 2 * free.len() } else { 0 });
            let has = |c| g.constraints.iter().any(|(_, k)| *k == c);
            assert!(has(Length(1, 60.)) && has(Tangent(1, 2)));
            assert_eq!(has(Length(3, 60.)), !within);
            assert_eq!(has(Vertical(4)), within);
            assert!(
                receipt.ends_with(if within {
                    "The length of Line 2, 60 mm, follows from the close and was not added"
                } else {
                    "The closing side is less than 0.001 mm off vertical and was not squared"
                }),
                "{receipt}"
            );
        }
    }
}

#[test]
fn arc_join() {
    for fixed in [false, true] {
        let (mut cx, mut app, id) = open();
        for p in [[30., 20.], [10., 20.]] {
            let k = app.s.doc.sketch_add_point(id, p, &[]).unwrap();
            if fixed {
                app.s.doc.sketch_constrain(id, Constraint::Fix(k)).unwrap();
            }
        }
        app.update_snap_points(&mut cx);
        click(&mut cx, &mut app, [0., 0.]);
        click(&mut cx, &mut app, [30., 0.]);
        arc(&mut cx, &mut app);
        click(&mut cx, &mut app, [30., 20.]);
        enter(&mut cx, &mut app, "20 180");
        let receipt = status(&cx, &app);
        let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
        assert!(!in_progress(&app));
        assert!(
            receipt.starts_with("Joined at (10, 20). Segment 20 mm at 180 degrees."),
            "{receipt}"
        );
        assert_eq!(receipt.matches("not added").count(), usize::from(fixed));
        assert_eq!(
            receipt.ends_with("The length and horizontal direction follow from the join and were not added"),
            fixed
        );
        assert_eq!(g.curves[1].1.ends().unwrap().1, 1);
        assert_eq!(g.curves[2].1.ends(), Some((1, 2)));
        let has = |c| g.constraints.iter().any(|(_, k)| *k == c);
        assert!(has(Constraint::Tangent(1, 2)));
        assert_eq!(has(Constraint::Length(3, 20.)), !fixed);
        assert_eq!(has(Constraint::Horizontal(3)), !fixed);
    }
}

#[test]
fn arc_exit() {
    use crate::sections::Sections;
    for command in [
        Some(Command::Finish(crate::finish::Finish::Hole)),
        Some(Command::Sketch(SketchCommand::Sections(Sections::Rib))),
        Some(Command::Sketch(SketchCommand::Sections(Sections::Sweep))),
        Some(Command::Sketch(SketchCommand::Constrain(
            crate::dimensions::Command::Coincident,
        ))),
        None,
    ] {
        let (mut cx, mut app, id) = open();
        // A different omission on a previous chain must never leak into this act.
        for at in [[40., 50.], [60., 50.]] {
            let p = app.s.doc.sketch_add_point(id, at, &[]).unwrap();
            app.s.doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
        }
        app.update_snap_points(&mut cx);
        click(&mut cx, &mut app, [40., 50.]);
        enter(&mut cx, &mut app, "20 0");
        assert!(status(&cx, &app).contains("horizontal direction follow from the join"));
        line_tool(&mut cx, &mut app);
        let start = [-30., -20.];
        let p = app.s.doc.sketch_add_point(id, start, &[]).unwrap();
        app.s.doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
        app.s.doc.sketch_add_point(id, [-50., 15.], &[]).unwrap();
        app.update_snap_points(&mut cx);
        click(&mut cx, &mut app, start);
        enter(&mut cx, &mut app, "36.0555 33.69");
        let joined = status(&cx, &app);
        arc(&mut cx, &mut app);
        let made = click(&mut cx, &mut app, [0., 20.]);
        if let Some(c) = command {
            app.command(&mut cx, c);
        } else {
            app.sketch_key(&mut cx, KeyCode::Escape, false);
        }
        let receipt = status(&cx, &app);
        let doc = Document::from_json(&app.s.doc.to_json()).unwrap();
        let g = doc.sketch_geometry(id).unwrap();
        assert!(joined.starts_with("Joined at (0, 0)"), "{joined}");
        assert!(made.ends_with("joined and tangent to Line 2"), "{made}");
        assert!(!joined.contains("not added") && !made.contains("not added"));
        assert_eq!(receipt.matches("not added").count(), 1, "{receipt}");
        assert!(
            receipt.ends_with("The length and angle follow from the join and were not added"),
            "{receipt}"
        );
        assert!(!receipt.contains("Arc radius"));
        assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Tangent(2, 3)));
        assert!(!g
            .constraints
            .iter()
            .any(|(_, c)| matches!(c, Constraint::Length(2, _) | Constraint::Angle(_, 2, _))));
    }
}

// A join at the origin can continue. Its omitted sizes must also survive
// the closing cap's receipt, which is made in the very same act.
#[test]
fn joined_cap() {
    let (mut cx, mut app, id) = open();
    let start = [-30., 0.];
    let p = app.s.doc.sketch_add_point(id, start, &[]).unwrap();
    app.s.doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
    app.update_snap_points(&mut cx);
    click(&mut cx, &mut app, start);
    enter(&mut cx, &mut app, "30 0");
    let joined = status(&cx, &app);
    arc(&mut cx, &mut app);
    click(&mut cx, &mut app, [0., 20.]);
    click(&mut cx, &mut app, [-30., 20.]);
    arc(&mut cx, &mut app);
    let receipt = click(&mut cx, &mut app, start);
    let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
    joints::check_joints(
        &g,
        &[
            Constraint::Tangent(1, 2),
            Constraint::Tangent(2, 3),
            Constraint::Tangent(3, 4),
        ],
    );
    assert!(joined.starts_with("Joined at (0, 0)") && !joined.contains("not added"));
    assert!(receipt.starts_with("Arc radius 10 mm, joined and tangent to Line 2. Outline added"));
    assert_eq!(receipt.matches("not added").count(), 1);
    assert!(receipt.ends_with("The length and horizontal direction follow from the join and were not added"));
    assert!(!g
        .constraints
        .iter()
        .any(|(_, c)| matches!(c, Constraint::Length(1, _) | Constraint::Horizontal(1))));
}

#[test]
fn escape_after_one_click_arc() {
    let (mut cx, mut app, id) = open();
    for p in [[0., 0.], [8., 0.], [8., 4.]] {
        click(&mut cx, &mut app, p);
    }
    arc(&mut cx, &mut app);
    click(&mut cx, &mut app, [15., 4.]);
    finish(&mut cx, &mut app);
    let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
    assert_eq!(g.curves.len(), 3);
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Tangent(2, 3)));
    undo_chain(&mut app, id);
}

#[test]
fn required_tangent() {
    // The line leaving the cap is inside the 5° inference band, but its
    // fixed ends prevent that second Tangent. Retrying without automatic
    // relations would also drop the first Tangent we promised.
    let (mut cx, mut app, id) = open();
    for at in [[30., 20.], [10., 21.]] {
        let p = app.s.doc.sketch_add_point(id, at, &[]).unwrap();
        app.s.doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
    }
    app.update_snap_points(&mut cx);
    click(&mut cx, &mut app, [0., 0.]);
    enter(&mut cx, &mut app, "30 0");
    arc(&mut cx, &mut app);
    let made = click(&mut cx, &mut app, [30., 20.]);
    assert!(made.ends_with("joined and tangent to Line 1"), "{made}");
    let before = app.s.doc.revision();
    let words = click(&mut cx, &mut app, [10., 21.]);
    assert!(words.contains("the constraints cannot all hold"), "{words}");
    assert_eq!(app.s.doc.revision(), before, "{words}");
    assert!(app.s.doc.sketch_geometry(id).unwrap().curves.is_empty());
    assert!(in_progress(&app));
    assert_eq!(drawing(&app).segments.len(), 3);
}

#[test]
fn arc_receipt_once() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [30., 0.]);
    arc(&mut cx, &mut app);
    let made = click(&mut cx, &mut app, [30., 20.]);
    let next = click(&mut cx, &mut app, [10., 20.]);
    assert_eq!(made, "Arc radius 10 mm, joined and tangent to Line 1");
    assert!(next.starts_with("4 corners."), "{next}");
    assert!(!next.contains("Arc radius"), "{next}");
    finish(&mut cx, &mut app);
    assert_eq!(saved(&mut cx, &mut app).sketch_geometry(id).unwrap().curves.len(), 3);
}
