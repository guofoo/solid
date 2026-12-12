//! N-216. Check the saved relations and the direction of travel on both
//! sides of each joint, including after the dimensions move the outline.
use super::*;
use solid_engine::SketchGeometry;

pub(super) fn check_joints(g: &SketchGeometry, expected: &[Constraint]) {
    let got: Vec<_> = g
        .constraints
        .iter()
        .map(|&(_, c)| c)
        .filter(|c| matches!(c, Constraint::Tangent(..) | Constraint::TangentAt(..)))
        .collect();
    assert_eq!(got.len(), expected.len(), "{got:?} wanted {expected:?}");
    assert!(expected.iter().all(|c| got.contains(c)), "{got:?} wanted {expected:?}");
    assert!(g.miss() <= 1e-6, "{g:?}");
    let at = |p| g.points.iter().find(|r| r.0 == p).unwrap().1;
    let curve = |k| g.curves.iter().find(|r| r.0 == k).unwrap().1;
    let direction = |c, p| match c {
        Curve::Line { a, b } => [at(b)[0] - at(a)[0], at(b)[1] - at(a)[1]],
        Curve::Arc { center, clockwise, .. } => {
            let s = if clockwise { -1. } else { 1. };
            [s * (at(center)[1] - at(p)[1]), s * (at(p)[0] - at(center)[0])]
        }
        _ => unreachable!(),
    };
    for &joint in expected {
        let (a, b) = match joint {
            Constraint::Tangent(a, b) | Constraint::TangentAt(a, b, _) => (curve(a), curve(b)),
            _ => unreachable!(),
        };
        let p = a.ends().unwrap().1;
        assert_eq!(p, b.ends().unwrap().0);
        let (u, v) = (direction(a, p), direction(b, p));
        let turn = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        assert!(turn.abs() < 1e-6, "{joint:?} turns {turn} radians");
    }
}

pub(super) fn volume(mut doc: Document, id: ItemId, length: f64, radius: f64) {
    let body = doc.extrude(id, 10.).unwrap();
    let mesh = MeshEngine::new()
        .build_within(&doc.tagged_solid_of(body).unwrap(), crate::worker_failures::GATE_WAIT)
        .unwrap();
    assert!(mesh.exact);
    // Rectangle plus two semicircles.
    let hand = 10. * (length * 2. * radius + std::f64::consts::PI * radius * radius);
    println!("L{length} R{radius} volume {}, hand {hand}", mesh.volume);
    assert!((mesh.volume - hand).abs() < 1e-6);
}

#[test]
fn clicked_link() {
    use Constraint::*;
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [60., 0.]);
    arc(&mut cx, &mut app);
    click(&mut cx, &mut app, [60., 30.]);
    click(&mut cx, &mut app, [0., 30.]);
    arc(&mut cx, &mut app);
    let words = click(&mut cx, &mut app, [0., 0.]);
    let mut doc = saved(&mut cx, &mut app);
    let joints = [Tangent(1, 2), Tangent(2, 3), Tangent(3, 4), Tangent(4, 1)];
    check_joints(&doc.sketch_geometry(id).unwrap(), &joints);
    assert!(words.contains("4 tangent"), "{words}");
    let state = doc.sketch_state(id).unwrap();
    assert_eq!(state.freedom, 2);
    assert!(state.redundant.is_empty());
    volume(Document::from_json(&doc.to_json()).unwrap(), id, 60., 15.);
    let length = doc.sketch_constrain(id, Length(1, 60.)).unwrap();
    let radius = doc.sketch_constrain(id, Radius(2, 15.)).unwrap();
    for (dimension, mm) in [(length, 70.), (radius, 12.)] {
        doc.sketch_set_dimension(id, dimension, mm).unwrap();
        doc = Document::from_json(&doc.to_json()).unwrap();
        check_joints(&doc.sketch_geometry(id).unwrap(), &joints);
    }
    volume(doc, id, 70., 12.);
}

// Compare with the same path drawn with main's three-point arc.
fn cap(cx: &mut Cx, app: &mut App, old: bool, end: P2, through: P2) {
    if old {
        app.s.editor.as_mut().unwrap().drawing.three_point_arc();
        click(cx, app, end);
        click(cx, app, through);
    } else {
        arc(cx, app);
        click(cx, app, end);
    }
}

#[test]
fn departure_angle() {
    use Constraint::Tangent;
    for degrees in [0_f64, -4.9, 4.9, -5.1, 5.1] {
        for old in [true, false] {
            let (mut cx, mut app, id) = open();
            click(&mut cx, &mut app, [0., 0.]);
            click(&mut cx, &mut app, [30., 0.]);
            cap(&mut cx, &mut app, old, [30., 20.], [40., 10.]);
            let (s, c) = degrees.to_radians().sin_cos();
            click(&mut cx, &mut app, [30. - 20. * c, 20. + 20. * s]);
            finish(&mut cx, &mut app);
            let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
            println!("turn {degrees}, three-point {old}: {:?}", g.constraints);
            let expected = [Tangent(1, 2), Tangent(2, 3)];
            check_joints(&g, &expected[..if degrees.abs() <= 5. { 2 } else { 1 }]);
        }
    }
}

#[test]
fn consecutive_arcs() {
    use Constraint::*;
    for old in [true, false] {
        let (mut cx, mut app, id) = open();
        click(&mut cx, &mut app, [0., 0.]);
        click(&mut cx, &mut app, [30., 0.]);
        cap(&mut cx, &mut app, old, [30., 20.], [40., 10.]);
        cap(&mut cx, &mut app, old, [30., 40.], [20., 30.]);
        click(&mut cx, &mut app, [50., 40.]);
        finish(&mut cx, &mut app);
        let g = saved(&mut cx, &mut app).sketch_geometry(id).unwrap();
        let joint = g.curves[1].1.ends().unwrap().1;
        let mut expected = vec![Tangent(1, 2), Tangent(3, 4)];
        if !old {
            expected.push(TangentAt(2, 3, joint));
        }
        check_joints(&g, &expected);
    }
}

fn near_line_cell(degrees: f64, length: f64, off: f64, sized: bool) -> bool {
    use Constraint::*;
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    let (s, c) = degrees.to_radians().sin_cos();
    let p = [length * c, length * s];
    if sized {
        hover(&mut cx, &mut app, p);
        let text = if degrees == 37. {
            format!("{length} 37")
        } else {
            length.to_string()
        };
        type_in(&mut cx, &mut app, &text);
        return_in_field(&mut cx, &mut app, &text);
    } else {
        click(&mut cx, &mut app, p);
    }
    let from = drawing(&app).last_corner().unwrap();
    arc(&mut cx, &mut app);
    let end = [from[0] + 20. * c - off * s, from[1] + 20. * s + off * c];
    let cue = hover(&mut cx, &mut app, end);
    let receipt = press(&mut cx, &mut app, end, false);
    let refused = drawing(&app).tangent_armed();
    println!("{degrees}° length {length} off {off}: {receipt}");
    finish(&mut cx, &mut app);
    let doc = saved(&mut cx, &mut app);
    let g = doc.sketch_geometry(id).unwrap();
    let has = |r| g.constraints.iter().any(|&(_, k)| k == r);
    assert!(has(Fix(g.origin.unwrap())) && has(Coincident(1, g.origin.unwrap())));
    if sized {
        assert!(has(Length(1, length)), "{g:?}");
    }
    if degrees == 37. {
        assert!(
            g.constraints.iter().any(|(_, k)| matches!(k, Angle(_, 1, 37.))),
            "{g:?}"
        );
    } else {
        assert!(has(if degrees == 0. { Horizontal(1) } else { Vertical(1) }), "{g:?}");
    }
    if refused {
        assert_eq!(cue, "No tangent arc here. Choose an end farther from the tangent line");
        assert_eq!(receipt, cue);
        check_joints(&g, &[]);
        assert!(!g.curves.iter().any(|(_, c)| matches!(c, Curve::Arc { .. })));
    } else {
        assert!(cue.starts_with("Arc tangent to Line 1: click its end"), "{cue}");
        assert!(receipt.contains("joined and tangent to Line 1"), "{receipt}");
        check_joints(&g, &[Tangent(1, 2)]);
        assert_eq!(doc.sketch_state(id).unwrap().freedom, if sized { 2 } else { 3 });
    }
    !refused
}

#[test]
fn near_line() {
    let mut cells = 0;
    for angle in [0., 90., 37.] {
        for sign in [-1., 1.] {
            for d in [0.001, 0.0003, 0.0001, 0.00003, 0.00001, 0.000001] {
                let kept = near_line_cell(angle, 30., sign * d, angle == 37.);
                if angle != 37. {
                    assert_eq!(kept, d >= 0.0003);
                }
                cells += 1;
            }
        }
    }
    println!("{cells} near-line cells");
    assert_eq!(cells, 36);
}

#[test]
fn direction_limit_scales_with_side() {
    // Bracket the loss measured in the direction trial for a 20 mm run.
    // N-228: with the prediction disabled AP found that this end keeps
    // the rows (but has an extra freedom). This is the cue's conservative
    // limit, not the nearest end the build can store.
    assert!(!near_line_cell(37., 30., 0.001, true));
    assert!(near_line_cell(37., 30., 0.01, true));
    for length in [3., 30., 300.] {
        for (sized, low, high) in [(false, 0.000210, 0.000211), (true, 0.000250, 0.000251)] {
            assert!(!near_line_cell(0., length, low * 30. / length, sized));
            assert!(near_line_cell(0., length, high * 30. / length, sized));
        }
    }
}
