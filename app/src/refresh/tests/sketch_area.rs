//! N-322. A selected sketch can have its file pose, or even the last answer for
//! the same sketch on a different part, while the new projection is in flight.
use super::*;
use crate::answer_gate::{Answer, AnswerGate, ANSWERS};
use crate::combine::MeasureState;
use solid_engine::{Constraint, Engine, Outline, Plane, ProjectedCurve};
use solid_model::{CombineMode, FixedFace};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case { Mixed, BothLong, BothSplit, Unmoved, Plain, Fixed, Conflict, Face }
use Case::*;
const CASES: [Case; 8] = [Mixed, BothLong, BothSplit, Unmoved, Plain, Fixed, Conflict, Face];

#[derive(Clone, Copy, Debug)]
enum Change { Open, Edit, Undo, Redo }
use Change::*;
const CHANGES: [Change; 4] = [Open, Edit, Undo, Redo];

struct Part {
    doc: Document,
    source: ItemId,
    sketch: ItemId,
    body: ItemId,
}

fn rect(width: f64, height: f64) -> Outline {
    Outline::Rect { center: [0.; 2], size: [width, height] }
}

fn make(case: Case) -> Part {
    let mut d = Document::new();
    let (source, sketch) = match case {
        Fixed => {
            // The square-to-round Loft has a triangle cap, like the sample funnel.
            let base = d.add_sketch(Plane::Xy);
            d.sketch_add(base, rect(20., 20.)).unwrap();
            let top = d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap();
            d.sketch_add(top, Outline::Circle { center: [0.; 2], radius: 6. }).unwrap();
            let loft = d.loft(&[base, top]).unwrap();
            assert!(!MeshEngine::new().build(&d.tagged_solid_of(loft).unwrap()).unwrap().exact);
            let sk = d.add_face_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3], Some((FixedFace::Triangles, loft))).unwrap();
            d.sketch_add(sk, rect(8., 6.)).unwrap();
            (loft, sk)
        }
        Conflict | Face => {
            let stock = d.add(ShapeKind::Box);
            d.set_shape(stock, plate(80.));
            let mesh = MeshEngine::new().build(&d.tagged_solid_of(stock).unwrap()).unwrap();
            let face = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
            let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
            let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let edges = mesh.project_edges(&name, frame).unwrap();
            let sk = d.add_sketch(plane);
            d.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
            if case == Face {
                let rim: Vec<_> = edges.into_iter().filter(|e| e.boundary).collect();
                d.convert_edges(sk, &rim, false).unwrap();
            } else {
                // A fixed corner at x=20 must stay 20 from the right edge at x=40.
                // At width 60 that edge is at x=30 and the solve has to fail.
                d.sketch_add(sk, Outline::Rect { center: [26., 6.], size: [12.; 2] }).unwrap();
                let right = edges.into_iter().find(|e| e.boundary && matches!(e.curve,
                    Some(ProjectedCurve::Line {a,b}) if a[0] == 40. && b[0] == 40.)).unwrap();
                let line = d.convert_edges(sk, &[right], true).unwrap()[0];
                d.sketch_constrain(sk, Constraint::DistanceToLine(1, line, 20.)).unwrap();
                d.sketch_constrain(sk, Constraint::Fix(1)).unwrap();
            }
            (stock, sk)
        }
        _ => projected(&mut d, case),
    };
    let body = d.extrude(sketch, 3.).unwrap();
    match case {
        Mixed | BothLong => {
            move_circle(&mut d, source, 1, [0., 0.]);
            move_circle(&mut d, source, 2, if case == Mixed { [10., 20.] } else { [-16., 0.] });
        }
        BothSplit => {
            move_circle(&mut d, source, 1, [10., -20.]);
            move_circle(&mut d, source, 2, [-16., 20.]);
        }
        Conflict => { d.set_shape(source, plate(60.)); }
        _ => {}
    }
    Part { doc: Document::from_json(&d.to_json()).unwrap(), source, sketch, body }
}

fn plate(width: f64) -> Shape { Shape::Box { width, height: 10., depth: 60. } }

fn move_circle(d: &mut Document, sk: ItemId, point: u32, to: [f64; 2]) {
    d.sketch_move_point(sk, point, to).unwrap();
}

// The three review parts. An r5 notch at (0,-20) leaves 5..50 on the right.
// At (10,-20) the nearer piece of the formerly whole edge runs from -50 to 5.
fn projected(d: &mut Document, case: Case) -> (ItemId, ItemId) {
    let base = d.add_sketch(Plane::Xy);
    d.sketch_add(base, rect(100., 40.)).unwrap();
    let block = d.extrude(base, 20.).unwrap();
    let holes = d.add_sketch(Plane::Xy);
    let centres = match case {
        Mixed => [[0., -20.], [10., 9.]],
        BothLong => [[0., -20.], [-16., 20.]],
        _ => [[10., 0.], [-16., 0.]],
    };
    for center in centres { d.sketch_add(holes, Outline::Circle { center, radius: 5. }).unwrap(); }
    let tool = d.extrude(holes, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let sk = d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap();
    let short = matches!(case, Mixed | BothLong);
    let outline = if short { Outline::Rect { center: [-27.5, 0.], size: [45., 12.] } } else { rect(100., 12.) };
    d.sketch_add(sk, outline).unwrap();
    if case != Plain {
        let query = d.sketch_projection_query(sk, &[cut], &Default::default(), &Default::default()).unwrap();
        let mesh = MeshEngine::new().build(&query).unwrap();
        let edge = |y: f64, from: f64| mesh.sketch_edges.iter().find(|e| e.unique
            && e.name.faces.iter().any(|f| f.role == "top")
            && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if
                (a[1]-y).abs() < 1e-5 && (b[1]-y).abs() < 1e-5 &&
                (a[0].min(b[0])-from).abs() < 1e-5 && (a[0].max(b[0])-50.).abs() < 1e-5)).unwrap().clone();
        let front = edge(-20., if short { 5. } else { -50. });
        let rear = edge(20., if case == BothLong { -11. } else { -50. });
        let lines = d.convert_edges(sk, &[front, rear], true).unwrap();
        d.sketch_constrain_many(sk, &[Constraint::Equal(1, lines[0]), Constraint::Length(2, 12.)]).unwrap();
    }
    (holes, sk)
}

fn change_edge(d: &mut Document, case: Case, source: ItemId) {
    match case {
        Mixed | BothLong => move_circle(d, source, 1, [0., -20.]),
        BothSplit => move_circle(d, source, 1, [10., 0.]),
        Unmoved | Plain => move_circle(d, source, 1, [10., -20.]),
        Fixed => d.set_position(source, [10., 0., 0.]),
        Conflict => { d.set_shape(source, plate(80.)); }
        Face => { d.set_shape(source, plate(60.)); }
    }
}

fn area(case: Case, change: Change) -> Option<u32> {
    let edited = matches!(change, Edit | Redo);
    Some(match case {
        Mixed | BothLong if edited => 45 * 12, // 540
        BothSplit if !edited => 55 * 12,       // 660
        Unmoved if edited => 55 * 12,
        Mixed | BothLong | BothSplit | Unmoved | Plain => 100 * 12, // 1200
        Fixed => 8 * 6,
        Conflict if !edited => return None,
        Conflict => 12 * 12,
        Face => if edited { 60 * 60 } else { 80 * 60 },
    })
}

#[test]
fn the_selected_sketch_measures_only_the_pose_used_by_extrude() {
    let mut faults = vec![];
    for case in CASES {
        let Part { doc, source, sketch, body } = make(case);
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = doc;
        app.s.worker = Some(display_worker());
        app.s.gate = Some(AnswerGate::holding_all());
        for change in CHANGES {
            app.s.gate_hold_all();
            match change {
                Open => {}
                Edit => change_edge(&mut app.s.doc, case, source),
                Undo => assert!(app.s.doc.undo()),
                Redo => assert!(app.s.doc.redo()),
            }
            app.document_changed(&mut cx);
            let referenced = !matches!(case, Plain | Fixed);
            assert_eq!(app.s.nested_builds.pending.contains(&sketch), referenced, "{case:?} {change:?}");
            let expected = area(case, change);
            if matches!((case, change), (Mixed, Open)) {
                // The reviewer's order. Take Extrude 3 before selecting Sketch 3.
                app.pick(&mut cx, Some(body), false);
                app.s.gate_release(Answer::Display);
                let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
                while app.s.root_builds.pending.contains(&body) {
                    app.take_built(&mut cx);
                    if app.s.root_builds.pending.contains(&body) {
                        crate::tests::worker_notice::wait(end, format_args!("Extrude 3 before Sketch 3"));
                    }
                }
                assert!((app.s.bodies[&body].mesh.volume - 3600.).abs() < 1e-4);
            }
            if matches!(change, Open) { app.pick(&mut cx, Some(sketch), false); }
            if matches!((case, change), (Mixed, Open)) {
                // The other writer of sketch_readout is the editor's fill.
                // Populate this very revision and row before the solve.
                app.s.edit_sketch();
                app.refresh_edited_sketch(&mut cx);
                app.s.finish_sketch();
                assert_eq!(*app.s.sketch_readout.borrow(), Some((app.s.doc.revision(), sketch,
                    "1 closed outline, area 540 mm2".into())));
                app.refresh_measure(&mut cx);
            }
            for before in [true, false] {
                if !before {
                    for answer in ANSWERS { app.s.gate_release(answer); }
                    round(&mut app, &mut cx);
                    if let Some(area) = expected {
                        let built = &app.s.bodies[&body];
                        assert!(built.current && built.mesh.exact && (built.mesh.volume / 3. - f64::from(area)).abs() < 1e-4,
                            "{case:?} {change:?} volume {} for area {area}", built.mesh.volume);
                    } else {
                        assert!(app.s.build_failure(body).is_some());
                    }
                }
                assert_eq!(app.s.props_item, Some(sketch));
                let item = app.s.doc.item(sketch).unwrap();
                let readout = app.s.measure_readout(item);
                let words = app.s.measure(item);
                let ok = if before && referenced {
                    matches!(readout.state, MeasureState::Updating) && readout.numbers.is_none() && words == "updating..."
                } else if let Some(area) = expected {
                    matches!(readout.state, MeasureState::Ready) && words == format!("1 closed outline, area {area} mm2")
                } else {
                    matches!(readout.state, MeasureState::Failed(_)) && readout.numbers.is_none() && words.contains("conflict")
                };
                let when = if before { "before" } else { "after" };
                let label = app.ui.label(&cx, ids!(measure)).text();
                let status = app.ui.label(&cx, ids!(build_state)).text();
                if !ok || label != words || before && referenced && status != "updating..." {
                    faults.push(format!("{case:?} {change:?} {when}: {words} (label {label}, status {status})"));
                }
            }
        }
    }
    eprintln!("{} cells, {} faults", CASES.len()*CHANGES.len()*2, faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
