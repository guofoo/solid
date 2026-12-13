//! N-188: the window's command, hover, click, receipt and saved sketch.
use super::stay_tests::*;
use super::*;
use crate::App;
use makepad_widgets::{Cx, KeyCode};
use solid_engine::{Constraint, Curve, MeshEngine};
use solid_model::{Document, ItemId};
use solid_viewport::Snap;

fn arc(cx: &mut Cx, app: &mut App) -> String {
    assert!(app.sketch_key(cx, KeyCode::KeyA, false));
    status(cx, app)
}

fn saved(cx: &mut Cx, app: &mut App) -> Document {
    let place = crate::tests::temp_place::TempPlace::new("tangent-arc");
    let path = place.join("chain.solid");
    app.s.path = Some(path.clone());
    assert!(app.command(cx, crate::Command::Save));
    crate::tests::wait_for_file(cx, app);
    Document::open(&path).unwrap()
}

fn cell(u: P2, along: f64, across: f64, snap: bool) {
    let (mut cx, mut app, id) = open();
    let joint = [120., 140.];
    let start = [joint[0] - 32. * u[0], joint[1] - 32. * u[1]];
    let end = [joint[0] + along * u[0] - across * u[1], joint[1] + along * u[1] + across * u[0]];
    let existing = snap.then(|| app.s.doc.sketch_add_point(id, end, &[]).unwrap());
    let how = if snap { Snap::Point(0) } else { Snap::Grid };
    click(&mut cx, &mut app, start);
    click(&mut cx, &mut app, joint);
    let before = arc(&mut cx, &mut app);
    let cue = hover_as(&mut cx, &mut app, end, how);
    let receipt = press_as(&mut cx, &mut app, end, how, false);
    assert!(in_progress(&app));
    finish(&mut cx, &mut app);
    let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
    let at = |p| g.points.iter().find(|r| r.0 == p).unwrap().1;
    let (line, Curve::Line { a, b }) = g.curves[0] else { panic!() };
    assert!(near(at(a), start, 1e-7) && near(at(b), joint, 1e-7));
    let want = "Arc tangent to Line 1: click its end";
    if across == 0. {
        assert_eq!(g.curves.len(), 1);
        assert!(!g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Tangent(..))));
        assert!(cue.contains(if along > 0. { "straight ahead" } else { "directly behind" }), "{cue}");
        assert_eq!(receipt, cue);
    } else {
        assert_eq!(g.curves.len(), 2, "{before}, {cue}, {receipt}");
        let (curve, Curve::Arc { center, start, end: e, clockwise }) = g.curves[1] else { panic!() };
        // Equal distances to (0,0) and (x,y) from (0,r) give 2yr = x² + y².
        let r = (along * along + across * across) / (2. * across);
        let expected = [joint[0] - r * u[1], joint[1] + r * u[0]];
        assert!(near(at(center), expected, 1e-7) && near(at(e), end, 1e-7), "{g:?}");
        assert!((distance(at(center), at(start)) - r.abs()).abs() < 1e-7);
        assert_eq!(clockwise, r < 0.);
        assert_eq!(start, b);
        if let Some(p) = existing {
            assert_eq!(e, p);
        }
        assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Tangent(line, curve)));
        assert!(cue.starts_with(want), "{cue}");
        if snap {
            assert!(cue.contains("Point 1"), "{cue}");
        }
        let mm = crate::fields::show_number(r.abs());
        assert!(receipt.starts_with(&format!("Arc radius {mm} mm, joined and tangent to Line 1")), "{receipt}");
    }
    assert_eq!(before, want);
}

#[test]
fn clicked_and_snapped_ends_in_every_direction() {
    let mut cells = 0;
    for degrees in [0_f64, 45., 90., 135., 180., 225., 270., 315., 17., 123.] {
        let (s, c) = degrees.to_radians().sin_cos();
        for (x, y) in [(12., 9.), (-12., 9.), (-12., -9.), (12., -9.), (0., 20.), (0., -20.), (12., 0.), (-12., 0.)] {
            for snap in [false, true] {
                cell([c, s], x, y, snap);
                cells += 1;
            }
        }
    }
    println!("{cells} tangent arc cells");
    assert_eq!(cells, 160);
}

fn line(cx: &mut Cx, app: &mut App, toward: P2) {
    hover(cx, app, toward);
    type_in(cx, app, "60");
    return_in_field(cx, app, "60");
}

#[test]
fn two_typed_sides_and_two_clicks_for_the_caps_build_the_link() {
    for by_return in [false, true] {
        let (mut cx, mut app, id) = open();
        click(&mut cx, &mut app, [0., 0.]);
        line(&mut cx, &mut app, [60., 0.]);
        arc(&mut cx, &mut app);
        click(&mut cx, &mut app, [60., 30.]);
        line(&mut cx, &mut app, [0., 30.]);
        assert_eq!(arc(&mut cx, &mut app), "Arc tangent to Line 2: click its end");
        assert!(hover(&mut cx, &mut app, [0., 0.]).contains("close the outline"));
        if by_return {
            app.sketch_key(&mut cx, KeyCode::ReturnKey, false);
        } else {
            press(&mut cx, &mut app, [0., 0.], false);
        }
        let words = status(&cx, &app);
        assert!(words.contains("joined and tangent to Line 2") && words.contains("2 tangent"), "{words}");
        let mut doc = saved(&mut cx, &mut app);
        let g = doc.sketch_geometry(id).unwrap();
        assert_eq!(doc.profile_of(id).unwrap().outlines.len(), 1);
        assert_eq!(g.curves.len(), 4);
        for i in 0..4 {
            assert_eq!(g.curves[i].1.ends().unwrap().1, g.curves[(i + 1) % 4].1.ends().unwrap().0);
        }
        for i in [0, 2] {
            assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Tangent(g.curves[i].0, g.curves[i + 1].0)));
            assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Length(g.curves[i].0, 60.)));
        }
        let body = doc.extrude(id, 10.).unwrap();
        let mesh = MeshEngine::new()
            .build_within(&doc.tagged_solid_of(body).unwrap(), crate::worker_failures::GATE_WAIT)
            .unwrap();
        assert!(mesh.exact);
        let hand = 10. * (60. * 30. + std::f64::consts::PI * 15_f64.powi(2));
        println!("Return {by_return}, volume {}, hand {hand}", mesh.volume);
        assert!((mesh.volume - hand).abs() < 1e-6);
        undo_chain(&mut app, id);
    }
}

fn undo_chain(app: &mut App, id: ItemId) {
    assert!(app.s.doc.undo());
    let g = app.s.doc.sketch_geometry(id).unwrap();
    assert!(g.curves.is_empty() && g.constraints.is_empty());
}

#[test]
fn repeat_arc_at_a_shared_end_then_continue_with_a_line() {
    for y in [8., 10., 12., 30.] {
        let (mut cx, mut app, id) = open();
        click(&mut cx, &mut app, [0., 0.]);
        click(&mut cx, &mut app, [30., 0.]);
        arc(&mut cx, &mut app);
        click(&mut cx, &mut app, [30., 20.]);
        app.sketch_key(&mut cx, KeyCode::Backspace, false);
        assert!(drawing(&app).arc_armed());
        click(&mut cx, &mut app, [30., 20.]);
        assert_eq!(arc(&mut cx, &mut app), "Arc tangent to Arc 1: click its end");
        let msg = click(&mut cx, &mut app, [20., y]);
        assert!(msg.contains("joined and tangent to Arc 1"), "{msg}");
        click(&mut cx, &mut app, [7., 45.]);
        finish(&mut cx, &mut app);
        let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
        let [(l, Curve::Line { b, .. }), (a, Curve::Arc { start, end, .. }), (c, Curve::Arc { start: joint, end: far, center, .. }), (_, Curve::Line { a: next, .. })] =
            g.curves[..]
        else {
            panic!("{} {g:?}", status(&cx, &app))
        };
        assert_eq!((b, end, far), (start, joint, next));
        assert!(g.constraints.iter().any(|(_, k)| *k == Constraint::Tangent(l, a)));
        assert!(g.constraints.iter().any(|(_, k)| *k == Constraint::TangentAt(a, c, joint)));
        let at = |p| g.points.iter().find(|r| r.0 == p).unwrap().1;
        let r = (100. + (y - 20.).powi(2)) / (2. * (y - 20.));
        assert!(near(at(center), [30., 20. + r], 1e-7));
        assert!(near(at(far), [20., y], 1e-7));
        undo_chain(&mut app, id);
    }
}

#[test]
fn without_a_side_arc_still_needs_three_points() {
    let (mut cx, mut app, id) = open();
    assert!(arc(&mut cx, &mut app).contains("three-point"));
    click(&mut cx, &mut app, [30., 0.]);
    assert!(click(&mut cx, &mut app, [30., 20.]).contains("point on the arc"));
    click(&mut cx, &mut app, [45., 10.]);
    finish(&mut cx, &mut app);
    let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
    let arcs: Vec<_> = g
        .curves
        .iter()
        .filter_map(|(_, c)| match *c {
            Curve::Arc { center, .. } => Some(center),
            _ => None,
        })
        .collect();
    assert_eq!(arcs.len(), 1, "{g:?}");
    let at = g.points.iter().find(|r| r.0 == arcs[0]).unwrap().1;
    assert!(near(at, [30. + 25. / 6., 10.], 1e-7));
    assert!(!g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Tangent(..))));
}

#[test]
fn snapped_end_continues_and_the_next_chain_names_the_new_side() {
    let (mut cx, mut app, id) = open();
    let p = app.s.doc.sketch_add_point(id, [40., 30.], &[]).unwrap();
    click(&mut cx, &mut app, [10., 10.]);
    click(&mut cx, &mut app, [40., 10.]);
    arc(&mut cx, &mut app);
    assert!(!hover_as(&mut cx, &mut app, [40., 30.], Snap::Point(0)).contains("line ends"));
    press_as(&mut cx, &mut app, [40., 30.], Snap::Point(0), false);
    click(&mut cx, &mut app, [10., 30.]);
    finish(&mut cx, &mut app);
    let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
    assert_eq!(g.curves.len(), 3);
    assert_eq!(g.curves[1].1.ends().unwrap().1, p);
    assert_eq!(g.curves[2].1.ends().unwrap().0, p);
    click(&mut cx, &mut app, [10., 60.]);
    click(&mut cx, &mut app, [30., 60.]);
    assert_eq!(arc(&mut cx, &mut app), "Arc tangent to Line 3: click its end");
    click(&mut cx, &mut app, [40., 70.]);
    assert_eq!(arc(&mut cx, &mut app), "Arc tangent to Arc 2: click its end");
}

#[test]
fn no_arc_preview_and_a_refusal_keeps_the_chain_for_a_retry() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [10., 10.]);
    click(&mut cx, &mut app, [30., 10.]);
    arc(&mut cx, &mut app);
    let sides = drawing(&app).preview().outlines;
    assert!(!sides.is_empty());
    for p in [[30., 10.], [10., 10.], [50., 10.]] {
        let cue = hover(&mut cx, &mut app, p);
        assert!(cue.contains("No "), "{cue}");
        assert_eq!(press(&mut cx, &mut app, p, false), cue);
        assert!(drawing(&app).tangent_armed());
    }
    hover(&mut cx, &mut app, [30., 30.]);
    assert_eq!(drawing(&app).preview().outlines, sides);
    press(&mut cx, &mut app, [30., 30.], false);
    finish(&mut cx, &mut app);
    let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Tangent(1, 2)));
}

mod joints;
mod meetings;
mod sweep;
