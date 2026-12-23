//! Press the visit's tools before, between and after the display worker's two answers.
//! Only the display clock changes. The input document, picks and command are the same.
use super::*;
use crate::tests::{temp_place::TempPlace, widget_tree_without_a_window};
use solid_engine::{DisplayWorker, FacePick, Outline, Segment};
use solid_model::{Axis, PatternKind, Plane3};
use std::path::Path;
use std::sync::mpsc::channel;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    All,
    Some,
    None,
}
const CUTS: [Cut; 3] = [Cut::All, Cut::Some, Cut::None];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    Hole,
    Row,
    Pattern,
    Mirror,
}
const SOURCES: [Source; 4] = [Source::Hole, Source::Row, Source::Pattern, Source::Mirror];
#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Pending,
    First,
    Final,
}
const TIMES: [When; 3] = [When::Pending, When::First, When::Final];

fn document(source: Source, cut: Cut) -> (Document, ItemId) {
    let mut d = Document::default();
    let block = d.add(ShapeKind::Box);
    d.set_shape(
        block,
        Shape::Box {
            width: 80.,
            height: 20.,
            depth: 40.,
        },
    );
    d.set_position(block, [0., 10., 0.]);
    let tool = d.add(ShapeKind::Box);
    d.rename(tool, "Pocket tool");
    d.set_shape(
        tool,
        Shape::Box {
            width: 10.,
            height: 8.,
            depth: 10.,
        },
    );
    d.set_position(tool, [0., 16., 0.]);
    let stock = d.combine(CombineMode::Cut, &[block, tool]).unwrap();
    if source == Source::Hole {
        let points = d.add_sketch(Plane::Xz);
        let xs = match cut {
            Cut::All => [-20., -10.],
            Cut::Some => [-20., 70.],
            Cut::None => [60., 70.],
        };
        for x in xs {
            d.sketch_add_point(points, [x, 0.], &[]).unwrap();
        }
        let hole = d
            .hole_at_sketch_points(stock, points, Default::default(), 4., Some(5.))
            .unwrap();
        return (d, hole);
    }
    let hole = d
        .hole(
            stock,
            4.,
            Some(5.),
            FacePick {
                point: [-20., 20., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let row = match cut {
        Cut::None => d.mirror_with_mode(hole, Plane3::Yz, 100., false, false),
        _ => d.pattern(
            hole,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: if cut == Cut::Some { 20. } else { 10. },
                count: 2,
            },
        ),
    }
    .unwrap();
    d.rename(row, "Row 5");
    if source == Source::Row {
        return (d, row);
    }
    let pattern = d
        .pattern(
            row,
            PatternKind::Linear {
                axis: Axis::Z,
                spacing: 8.,
                count: 2,
            },
        )
        .unwrap();
    if source == Source::Pattern {
        return (d, pattern);
    }
    let mirror = d
        .mirror_with_mode(pattern, Plane3::Xy, 3., true, false)
        .unwrap();
    (d, mirror)
}

fn until(cx: &mut Cx, app: &mut App, fact: &str, done: impl Fn(&App) -> bool) {
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !done(app) {
        assert!(
            std::time::Instant::now() < limit,
            "waiting for {fact}: {}",
            app.ui.label(cx, ids!(status)).text()
        );
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_event(cx, &Event::Signal);
        std::thread::yield_now();
    }
}

fn idle(app: &App) -> bool {
    !app.input_is_held()
        && app.s.pending_feature_name().is_none()
        && app.s.root_builds.pending.is_empty()
        && app.s.nested_builds.pending.is_empty()
        && app
            .s
            .history
            .request
            .as_ref()
            .is_none_or(|(revision, doc, roots)| {
                *revision != app.s.root_builds.revision
                    || *doc != app.s.doc.revision()
                    || roots.iter().all(|id| app.s.history.parts.contains_key(id))
            })
        && app.pending_face_sketch.is_none()
        && app.edge_reply.is_none()
        && app.pending_plane.is_none()
        && app.hole_creation_notice.is_none()
}

fn side(mesh: &Mesh, body: ItemId) -> PickedPart {
    let point = [40., 10., 12.];
    let normal = [1., 0., 0.];
    let face = mesh.face_at(point, normal).unwrap();
    PickedPart {
        body,
        part: Part::Face(face),
        point,
        normal,
    }
}

/// Supply the other operands of the tool. A sketch command may consume the
/// selected row implicitly as the only stock or explicitly via a sketch on its face.
fn operands(s: &mut State, row: ItemId, tool: Tool, body: &Mesh) {
    s.set_input_rows(vec![row]);
    match tool {
        Tool::Shell | Tool::Hole | Tool::Plane => s.set_input_parts(vec![side(body, row)]),
        Tool::Rib => {
            let sk = s.doc.add_sketch(Plane::Xy);
            s.doc
                .sketch_add_path(
                    sk,
                    [12., 20.],
                    &[
                        Segment::Line { to: [18., 28.] },
                        Segment::Line { to: [25., 20.] },
                    ],
                    &[],
                )
                .unwrap();
            s.set_input_rows(vec![row, sk]);
        }
        Tool::Cut | Tool::RevolveCut => {
            let sk = s.doc.add_sketch(Plane::Xy);
            s.doc
                .try_sketch_add(
                    sk,
                    Outline::Rect {
                        center: [14., 10.],
                        size: [3., 2.],
                    },
                )
                .unwrap();
            s.set_input_rows(vec![sk]);
        }
        Tool::Revolve => {
            s.pick_part(Some(side(body, row)), false);
            s.sketch_on_face().unwrap();
            let sk = s.inputs().rows()[0];
            s.doc
                .try_sketch_add(
                    sk,
                    Outline::Rect {
                        center: [3., 0.],
                        size: [2., 2.],
                    },
                )
                .unwrap();
            s.doc
                .sketch_add_curve(
                    sk,
                    solid_model::LooseCurve::Line {
                        a: solid_model::SketchPoint::At([0., -5.]),
                        b: solid_model::SketchPoint::At([0., 5.]),
                    },
                )
                .unwrap();
            s.finish_sketch();
            s.set_input_rows(vec![sk]);
        }
        Tool::UsePick => {
            let sketch = s.doc.add_sketch(Plane::Xy);
            s.set_input_rows(vec![sketch]);
        }
        Tool::Edges => {
            let chamfer = s.doc.chamfer(row, 0.5, vec![[40., 10., 20.]]).unwrap();
            s.set_input_rows(vec![chamfer]);
        }
        Tool::HoleEdges => {
            let hit = side(body, row);
            let hole = s
                .doc
                .hole(
                    row,
                    3.,
                    Some(3.),
                    FacePick {
                        point: hit.point,
                        normal: hit.normal,
                    },
                )
                .unwrap();
            s.set_input_rows(vec![hole]);
        }
        // These commands need no auxiliary geometry when invoked on this selection.
        Tool::Fillet
        | Tool::Chamfer
        | Tool::Mirror
        | Tool::Linear
        | Tool::Circular
        | Tool::Loft
        | Tool::Sweep => {}
    }
}

fn no_body(tool: Tool) -> Option<&'static str> {
    match tool {
        Tool::Loft => Some("Loft needs two or more sketches"),
        Tool::Sweep => Some("Sweep needs a profile sketch and a path sketch"),
        _ => None,
    }
}

struct Outcome {
    bytes: String,
    receipt: String,
}

fn cell(
    doc: &Document,
    row: ItemId,
    mesh: &Arc<Mesh>,
    tool: Tool,
    cut: Cut,
    when: When,
    source: Source,
    file: &Path,
) -> Outcome {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = Document::from_json(&doc.to_json()).unwrap();
    app.s.accept_body(row, Ok(mesh.clone()));
    operands(&mut app.s, row, tool, mesh);
    let bytes = app.s.doc.to_json();
    let inputs = app.s.inputs().rows().to_vec();
    let selected = app.s.doc.item(row).unwrap().name.clone();
    app.refresh_panels(&mut cx);
    let mut job = app.s.next_job().unwrap();
    if !job.bodies.iter().any(|b| b.0 == row) {
        job.bodies
            .push((row, app.s.doc.tagged_solid_of(row).unwrap()));
    }
    let (wake, signalled) = channel();
    let worker = DisplayWorker::new(move || {
        let _ = wake.send(());
    });
    worker.set_dragging(true);
    app.s.root_builds.mark_pending(&job, true);
    app.s.bodies.get_mut(&row).unwrap().current = false;
    worker.submit(job);
    if when != When::Pending {
        loop {
            if let Some((built, final_answer)) = worker.poll() {
                for (id, result) in built.bodies {
                    if final_answer {
                        app.s.root_builds.finish(id);
                    }
                    app.s.accept_body(id, result);
                }
                if when == When::First {
                    assert!(!final_answer);
                    break;
                }
                if final_answer {
                    break;
                }
                worker.set_dragging(false);
            } else {
                signalled
                    .recv_timeout(crate::worker_failures::GATE_WAIT)
                    .expect("actual worker answer");
            }
        }
    }
    if when == When::Final {
        app.s.request_failed_previews().unwrap();
        while app.s.history.request.as_ref().is_some_and(|(_, _, roots)| {
            roots.iter().any(|id| !app.s.history.parts.contains_key(id))
        }) {
            let answer = app
                .s
                .history
                .receive
                .as_ref()
                .unwrap()
                .recv_timeout(crate::worker_failures::GATE_WAIT)
                .expect("final recovered body");
            app.s.install_history(answer);
        }
    }
    app.s.worker = Some(worker);
    if tool == Tool::HoleEdges {
        app.toggle_edge_hole(&mut cx);
    } else {
        open(&mut cx, &mut app, tool);
    }
    app.s.worker.as_ref().unwrap().set_dragging(false);
    until(&mut cx, &mut app, "queued press", |app| {
        !app.input_is_held()
    });
    // Fillet and Chamfer open on a selected part and ask; Return takes every edge (smalls1 item 1).
    if matches!(tool, Tool::Fillet | Tool::Chamfer) && app.s.feature_pick.is_some() {
        app.feature_pick_key(&mut cx, KeyCode::ReturnKey);
    }
    if tool == Tool::Mirror && app.s.mirror_waiting() {
        app.mirror_chosen(&mut cx, Some(Plane3::Yz));
    }
    // Circular Pattern asks for its axis (cpaxis): the table answers Y, as Mirror's
    // question is answered with the Right plane.
    if tool == Tool::Circular && app.s.circular_waiting() {
        app.circular_chosen(&mut cx, Axis::Y);
    }
    if let Some(ask) = &app.s.revolve_ask {
        let direction = if tool == Tool::Revolve {
            "Vertical"
        } else {
            "Horizontal"
        };
        let axis = ask
            .choices
            .iter()
            .find(|c| c.0.starts_with(direction))
            .unwrap()
            .1;
        app.revolve_axis_chosen(&mut cx, axis);
    }
    if matches!(tool, Tool::UsePick | Tool::HoleEdges | Tool::Edges) {
        let input = |app: &App| match tool {
            Tool::HoleEdges => app
                .s
                .edge_hole_input(row)
                .filter(|m| m.has_reference_geometry()),
            _ => app
                .s
                .bodies
                .get(&row)
                .filter(|b| b.current && (tool != Tool::Edges || b.mesh.exact))
                .map(|b| b.mesh.clone()),
        };
        until(
            &mut cx,
            &mut app,
            "selectable input or its final answer",
            |app| input(app).is_some() || idle(app),
        );
        if let Some(mesh) = input(&app) {
            if tool == Tool::UsePick {
                app.accept_pointer_part(&mut cx, side(&mesh, row), false);
            } else {
                let points: &[[f64; 3]] = if tool == Tool::Edges {
                    &[[-40., 10., 20.]]
                } else {
                    &[[40., 10., 20.], [40., 20., 0.]]
                };
                for &point in points {
                    let hit = PickedPart {
                        body: row,
                        point,
                        normal: [0.; 3],
                        part: Part::Edge(mesh.edge_at(point).unwrap()),
                    };
                    app.accept_pointer_part(&mut cx, hit, false);
                }
                if tool == Tool::Edges {
                    app.command(&mut cx, Command::FinishEdges);
                }
            }
        }
    }
    until(&mut cx, &mut app, "command and final display", idle);
    app.take_built(&mut cx);
    let shown = app.ui.label(&cx, ids!(status)).text();
    app.s.doc.save(file).unwrap();
    let saved = Document::open(file).unwrap();
    assert_eq!(saved.items(), app.s.doc.items());
    let after = saved.to_json();
    let made = saved
        .roots()
        .into_iter()
        .find(|i| i.id > inputs.iter().copied().max().unwrap().max(row) && i.is_body());
    if let Some(why) = no_body(tool) {
        assert_eq!(bytes, after, "{tool:?} {why}");
        assert!(shown.starts_with(why), "{shown}");
    } else if cut == Cut::None && matches!(tool, Tool::Linear | Tool::Circular | Tool::Mirror) {
        assert_eq!(bytes, after);
        let refused = format!("was not made: {selected} cuts no hole.");
        assert!(shown.contains(&refused), "{shown}");
    } else if matches!(tool, Tool::UsePick | Tool::Edges | Tool::HoleEdges) {
        let edited = inputs[0];
        assert_ne!(after, bytes, "{shown}");
        match tool {
            Tool::Edges => assert_eq!(
                saved.finish_edges(edited).unwrap().points.len(),
                2,
                "{shown}"
            ),
            Tool::HoleEdges => assert!(saved.hole_edge_distances(edited).is_some(), "{shown}"),
            _ => assert_eq!(
                saved.sketch_attachment(edited).unwrap().target,
                row,
                "{shown}"
            ),
        }
        let name = &saved.item(edited).unwrap().name;
        let receipt = match tool {
            Tool::Edges => format!("{name} now has 2 edges"),
            Tool::HoleEdges => "Hole placed by its distances from two edges".to_owned(),
            _ => format!("Updated {name}."),
        };
        assert!(shown.starts_with(&receipt), "{shown}");
    } else if after != bytes {
        let id = app
            .s
            .properties_row()
            .map(|p| p.0)
            .or_else(|| made.map(|i| i.id))
            .unwrap();
        let name = &saved.item(id).unwrap().name;
        if matches!(tool, Tool::Linear | Tool::Circular | Tool::Mirror) {
            assert_eq!(saved.inputs_of(id)[0].id, row, "{shown}");
            assert!(
                shown.starts_with(&format!("{name}: ")) && shown.contains("holes cut"),
                "{shown} (build result: {:?})", app.s.failures.get(&id)
            );
        } else {
            assert!(
                shown.split(". ").next().unwrap().contains(name),
                "{name}: {shown}"
            );
        }
    } else {
        if source == Source::Row && cut == Cut::Some && tool == Tool::Chamfer {
            panic!("Chamfer on the review part made nothing: {shown}");
        }
        if matches!(tool, Tool::Chamfer | Tool::Fillet) {
            let size = if tool == Tool::Chamfer { "1 mm chamfer" } else { "2 mm fillet" };
            assert!(finish_refusal_reads(size, &shown), "{tool:?}: {shown}");
        } else {
            let reason = match tool {
                Tool::Rib => "Rib is open at its ",
                _ => panic!("{tool:?} command made nothing: {shown}"),
            };
            assert!(shown.starts_with(reason), "{tool:?}: {shown}");
        }
    }
    // Other rows may finish in another batch. Their notices follow the complete
    // command receipt and are subject to the same sentence and boundary checks.
    let receipt = app.edit_status.as_ref().map_or_else(
        || shown.clone(),
        |edit| {
            crate::tests::status::receipt(&edit.answer, &shown);
            edit.answer.clone()
        },
    );
    Outcome {
        bytes: after,
        receipt,
    }
}

/// A finish refusal has one writer (fillet2, `finish_refusal`): the exact body's width
/// beside the edge, the exact kernel's sentence, the exact kernel's bare refusal, or,
/// with none of these, the triangle model's sentence with no figure. None carries the
/// kernel's status: "Error:", "status" and a number, or a kernel type name (`::`, `_`),
/// as fillet2's `lever_fillet/words.rs` reads them.
fn finish_refusal_reads(size: &str, shown: &str) -> bool {
    let words: Vec<&str> = shown.split_whitespace().collect();
    let status = shown.contains("Error:")
        || shown.contains("::")
        || words.windows(2).any(|w| w[0] == "status" && w[1].chars().next().is_some_and(|c| c.is_ascii_digit()))
        || words.iter().any(|w| w.contains('_'));
    let width = shown.split(". ").next().unwrap_or("").ends_with(" beside this edge")
        && (shown.contains(&format!(". A {size} needs ")) || shown.contains(&format!(". Two {size}s need ")));
    !status
        && (width
            || shown.starts_with(&format!("The exact kernel reports that the {size} "))
            || shown.starts_with(&format!("The exact kernel could not make this {size}."))
            || shown.starts_with(&format!("The triangle model could not verify the {size}.")))
}

#[test]
fn a_finish_refusal_with_a_kernel_status_fails_the_timing_table() {
    let size = "2 mm fillet";
    for good in [
        "The face of Box 1 is 2 mm wide beside this edge. Two 2 mm fillets need 4 mm.",
        "The exact kernel reports that the 2 mm fillet does not fit: a face it runs onto is narrower than that (a smaller size, or more material beside the edge).",
        "The exact kernel could not make this 2 mm fillet.",
        "The triangle model could not verify the 2 mm fillet.",
    ] {
        assert!(finish_refusal_reads(size, good), "{good}");
    }
    for bad in [
        "The exact kernel reports that the 2 mm fillet cannot close the corner (Fillet Corner Error: Corner Edge Computation).",
        "The exact kernel reports that the 2 mm fillet does not fit (upstream status 1007).",
        "The exact kernel reports that the 2 mm fillet failed in BRepFilletAPI_MakeFillet.",
        "The exact kernel reports that the 2 mm fillet failed in blend::corner.",
        "The exact kernel could not make this 1 mm chamfer.",
        "A 2 mm fillet does not fit.",
    ] {
        assert!(!finish_refusal_reads(size, bad), "{bad}");
    }
}

fn source_cells(source: Source) -> (usize, Vec<String>) {
    let dir = TempPlace::new("visit-body-timing");
    let mut failures = Vec::new();
    let mut cells = 0;
    for cut in CUTS {
        let (doc, row) = document(source, cut);
        let history = doc
            .build_history(row, &mut MeshEngine::new(), &|| false)
            .unwrap();
        let mesh = history.rows[&row].mesh.as_ref().expect("visible stock");
        for tool in TOOLS {
            let mut first = None;
            for when in TIMES {
                cells += 1;
                let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let result = cell(
                        &doc,
                        row,
                        mesh,
                        tool,
                        cut,
                        when,
                        source,
                        &dir.join("part.solid"),
                    );
                    let expected =
                        first.get_or_insert_with(|| (result.bytes.clone(), result.receipt.clone()));
                    assert_eq!(
                        result.bytes, expected.0,
                        "saved document changed with timing: {:?} versus {:?}",
                        result.receipt, expected.1
                    );
                    assert_eq!(
                        result.receipt, expected.1,
                        "settled receipt changed with timing"
                    );
                }));
                if let Err(e) = answer {
                    let reason = e
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| e.downcast_ref::<&str>().copied())
                        .unwrap_or("panic");
                    failures.push(format!("{tool:?} {source:?} {cut:?} {when:?}: {reason}"));
                }
            }
        }
        eprintln!(
            "body timing {source:?} {cut:?}: {cells} cells, {} failed",
            failures.len()
        );
    }
    (cells, failures)
}

#[test]
fn every_visit_tool_on_a_measured_body_has_one_saved_outcome_and_settled_receipt() {
    let mut cells = 0;
    let mut failures = Vec::new();
    std::thread::scope(|scope| {
        let runs = SOURCES.map(|source| scope.spawn(move || source_cells(source)));
        for run in runs {
            let (count, errors) = run.join().unwrap();
            cells += count;
            failures.extend(errors);
        }
    });
    assert_eq!(
        cells,
        SOURCES.len() * CUTS.len() * TOOLS.len() * TIMES.len()
    );
    assert!(
        failures.is_empty(),
        "{} of {cells} cells failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn the_timing_table_presses_tools_on_each_measured_state() {
    let mut engine = MeshEngine::new();
    for source in SOURCES {
        for cut in CUTS {
            let (doc, row) = document(source, cut);
            let mesh = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
            let c = mesh.hole_counts.iter().find(|c| c.owner == row).unwrap();
            assert!(
                match cut {
                    Cut::All => c.cut == c.of,
                    Cut::Some => 0 < c.cut && c.cut < c.of,
                    Cut::None => c.cut == 0,
                },
                "{source:?} {cut:?} source measures {c:?}"
            );
        }
    }
}
