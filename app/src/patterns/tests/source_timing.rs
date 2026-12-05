//! Release the display worker's answers separately while the command uses its own worker.
use super::*;
use std::sync::mpsc::channel;

#[derive(Clone, Copy, Debug)]
enum Cut { All, Some, None }

fn pocket(cut: Cut) -> (Document, ItemId) {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0., 10., 0.]);
    let tool = doc.add(ShapeKind::Box);
    doc.rename(tool, "Pocket tool");
    doc.set_shape(tool, Shape::Box { width: 10., height: 8., depth: 10. });
    doc.set_position(tool, [0., 16., 0.]);
    let pocket = doc.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let hole = doc.hole(pocket, 4., Some(5.), solid_engine::FacePick {
        point: [-20.,20.,0.], normal: [0.,1.,0.],
    }).unwrap();
    let row = match cut {
        Cut::None => doc.mirror_with_mode(hole, Plane3::Yz, 100., false, false),
        _ => doc.pattern(hole, PatternKind::Linear { axis: Axis::X,
            spacing: if matches!(cut, Cut::All) { 10. } else { 20. }, count: 2 }),
    }.unwrap();
    doc.rename(row, "Row 5");
    (doc, row)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Press { Pending, First, Final }

fn press(tool: PatternTool, cut: Cut, when: Press, file: &std::path::Path) -> (String, String, bool) {
    let mut s = State::default();
    let (doc, row) = pocket(cut);
    s.doc = doc;
    s.set_input_rows(vec![row]);
    let original = s.doc.to_json();
    let job = s.next_job().unwrap();
    let (wake, signalled) = channel();
    let worker = solid_engine::DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.set_dragging(true);
    worker.submit(job);
    let answer = || loop {
        if let Some(answer) = worker.poll() { break answer; }
        signalled.recv_timeout(crate::worker_failures::GATE_WAIT).expect("display worker answer");
    };
    // The refiner waits for the preview to be consumed and the hold to be released.
    if when != Press::Pending {
        let (preview, is_final) = answer();
        assert!(!is_final);
        for (id, result) in preview.bodies { s.accept_body(id, result); }
    }
    if when == Press::Final {
        worker.set_dragging(false);
        loop {
            let (built, is_final) = answer();
            for (id, result) in built.bodies {
                if is_final { s.root_builds.finish(id); }
                s.accept_body(id, result);
            }
            if is_final { break; }
        }
        s.request_failed_previews().unwrap();
        if s.failures.contains_key(&row) {
            let history = s.history.receive.as_ref().unwrap()
                .recv_timeout(crate::worker_failures::GATE_WAIT).expect("settled feature history");
            s.install_history(history);
        }
    }
    let started = s.start_pattern_on(tool, (tool == PatternTool::Mirror).then_some(Plane3::Yz));
    let status = finish_pattern(&mut s, started);
    s.doc.save(file).unwrap();
    let saved = Document::open(file).unwrap();
    let made = saved.parent_of(row).is_some_and(|id| saved.roots()[0].id == id
        && saved.item(id).unwrap().name.starts_with(tool.label()));
    let correct = if matches!(cut, Cut::None) {
        saved.to_json() == original && status.starts_with(&format!("{} was not made: Row 5 cuts no hole.", tool.label()))
            && status.ends_with("The mirrored copy lands off the part and removes nothing: check the pattern's spacing, count or plane")
    } else {
        let count = match (tool, cut) {
            (PatternTool::Linear, _) => "5 of 6",
            (PatternTool::Circular, Cut::All) => "12 of 12",
            (PatternTool::Circular, _) => "6 of 12",
            (PatternTool::Mirror, Cut::All) => "4 of 4",
            (PatternTool::Mirror, _) => "2 of 4",
        };
        made && status.starts_with(&format!("{} 1: Row 5 repeated", tool.label()))
            && status.contains(&format!("{count} holes cut"))
    };
    (saved.to_json(), status, correct)
}

#[test]
fn a_command_on_a_hole_row_has_one_saved_result_at_every_display_stage() {
    let dir = crate::tests::temp_place::TempPlace::new("hole-row-source");
    let mut errors = Vec::new();
    let mut cells = 0;
    for tool in TOOLS {
        for cut in [Cut::All, Cut::Some, Cut::None] {
            let mut first = None;
            for when in [Press::Pending, Press::First, Press::Final] {
                let (doc, status, correct) = press(tool, cut, when, &dir.join("answer.solid"));
                let same = first.get_or_insert_with(|| (doc.clone(), status.clone())) == &(doc, status.clone());
                if !correct || !same { errors.push(format!("{tool:?} {cut:?} {when:?}: {status}")); }
                cells += 1;
            }
        }
    }
    assert_eq!(cells, 27);
    assert!(errors.is_empty(), "{} of {cells}:\n{}", errors.len(), errors.join("\n"));
}

#[test]
fn a_mirror_on_a_face_supported_plane_repeats_the_partial_rows_nominal_drills() {
    let mut s = State::default();
    let (doc, row) = pocket(Cut::Some);
    s.doc = doc;
    let block = s.doc.items()[0].id;
    let mut engine = MeshEngine::new();
    let stock = engine.build(&s.doc.tagged_solid_of(block).unwrap()).unwrap();
    let face = stock.face_at([40., 0., 0.], [1., 0., 0.]).unwrap();
    let (name, grid, plane) = stock.sketch_support(face as usize).unwrap();
    let support = solid_model::PlaneSupport::Face(solid_model::PlaneFace { target: block, grid, plane });
    let plane = s.doc.add_reference_plane(solid_model::ReferencePlane { support, offset: -40. }, vec![name]).unwrap();
    s.set_input_rows(vec![row, plane]);
    let started = s.start_pattern(PatternTool::Mirror);
    let status = finish_pattern(&mut s, started);
    assert!(status.contains("2 of 4 holes cut"), "{status}");
    let mirror = s.doc.parent_of(row).unwrap();
    let saved = Document::from_json(&s.doc.to_json()).unwrap();
    let mesh = engine.build(&saved.tagged_solid_of(mirror).unwrap()).unwrap();
    assert!(mesh.hole_counts.iter().any(|c| c.owner == mirror && (c.cut, c.of) == (2, 4)));
}

/// The result of the command is already in its receipt when the two checked
/// rows report. Each row's own measurement must appear exactly once.
#[test]
fn a_batch_of_checked_rows_reports_each_rows_measurement_once() {
    let mut failures = Vec::new();
    for tool in TOOLS {
        for cut in [Cut::All, Cut::Some] {
            let test = std::panic::catch_unwind(|| {
                let (mut cx, mut app) = widget_tree_without_a_window();
                let (doc, row) = pocket(cut);
                app.s.doc = doc;
                app.s.set_input_rows(vec![row]);
                let started = app.s.start_pattern_on(tool, (tool == PatternTool::Mirror).then_some(Plane3::Yz));
                let receipt = finish_pattern(&mut app.s, started);
                app.field_answer(&mut cx, &receipt);
                let outer = app.s.doc.parent_of(row).unwrap();
                let mut engine = MeshEngine::new();
                let result = engine.build(&app.s.doc.tagged_solid_of(row).unwrap());
                let failed: Vec<_> = app.s.accept_measure(row, result).into_iter().collect();
                let words = app.s.copies_cut(row).unwrap().1;
                let heading = "Row 5: ";
                app.publish_build_notices(&mut cx, vec![row, outer], failed, Vec::new(), true);
                let shown = app.ui.label(&cx, ids!(status)).text();
                let expected = format!("{receipt}. {heading}{words}");
                assert_eq!(shown, expected);

                // The source and the new row can finish on different signal events.
                app.s.last_combination_notices.clear();
                app.field_answer(&mut cx, &receipt);
                app.publish_build_notices(&mut cx, vec![outer], vec![], vec![], false);
                assert_eq!(app.ui.label(&cx, ids!(status)).text(), receipt);
                app.publish_build_notices(&mut cx, vec![row], vec![], vec![], false);
                assert_eq!(app.ui.label(&cx, ids!(status)).text(), expected);
            });
            if test.is_err() { failures.push((tool, cut)); }
        }
    }
    assert!(failures.is_empty(), "{} of 6 statuses failed: {failures:?}", failures.len());
}
