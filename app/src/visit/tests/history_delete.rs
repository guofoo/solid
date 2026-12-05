//! Start from the real preselection, create the feature, and walk both sides of its undo step.
use super::*;
use solid_engine::{Outline, Segment};
use solid_model::{CombineMode, RevolveAxis};

fn creations() -> Vec<Command> {
    let mut commands = vec![Command::Plane, Command::Duplicate];
    commands.extend([CombineMode::Union, CombineMode::Cut, CombineMode::Intersect].map(Command::Combine));
    commands.extend([Finish::SketchOnFace, Finish::Hole, Finish::Fillet, Finish::Chamfer, Finish::Shell].map(Command::Finish));
    commands.extend([PatternTool::Linear, PatternTool::Circular, PatternTool::Mirror].map(Command::Pattern));
    commands.extend([Feature::Extrude, Feature::Revolve, Feature::Cut, Feature::RevolveCut]
        .map(|f| Command::Sketch(SketchCommand::Feature(f))));
    commands.extend([sections::Sections::Rib, sections::Sections::Sweep, sections::Sections::Loft]
        .map(|s| Command::Sketch(SketchCommand::Sections(s))));
    commands
}

fn circle(doc: &mut Document, plane: Plane, at: [f64; 2]) -> ItemId {
    let sk = doc.add_sketch(plane);
    doc.sketch_add(sk, Outline::Circle {center: at, radius: 2.}).unwrap();
    sk
}

fn prepare(cx: &mut Cx, app: &mut App, command: Command, joined: bool) {
    let doc = &mut app.s.doc;
    let body = doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let inputs = match command {
        Command::Combine(_) => {
            let tool = doc.add(ShapeKind::Box);
            doc.set_position(tool, [5., 0., 0.]);
            vec![body, tool]
        }
        Command::Sketch(SketchCommand::Feature(f)) => {
            let sk = circle(doc, if f.turns() { Plane::Xy } else { Plane::Xz }, [5., 0.]);
            if joined { doc.set_position(sk, [0.,10.,0.]); }
            if joined || matches!(f, Feature::Cut | Feature::RevolveCut) { vec![sk, body] } else { vec![sk] }
        }
        Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)) => {
            let sk = doc.add_sketch(Plane::Xy);
            let corners = [[60.,0.], [60.,6.], [6.,6.], [6.,60.], [0.,60.], [0.,0.]];
            doc.sketch_add_path(sk, [0.;2], &corners.map(|to| Segment::Line {to}), &[]).unwrap();
            let stock = doc.extrude(sk, 80.).unwrap();
            doc.set_extrude(stock, 80., true);
            let path = doc.add_sketch(Plane::Xy);
            doc.sketch_add_path(path, [6.,36.], &[Segment::Line {to:[36.,6.]}], &[]).unwrap();
            vec![stock, path]
        }
        Command::Sketch(SketchCommand::Sections(sections::Sections::Loft)) => {
            let lo = circle(doc, Plane::Xz, [0.;2]);
            let hi = circle(doc, Plane::Xz, [0.;2]);
            doc.set_position(hi, [0., 10., 0.]);
            vec![lo, hi]
        }
        Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)) => {
            let sk = circle(doc, Plane::Yz, [0.;2]);
            let path = doc.add_sketch(Plane::Xy);
            doc.sketch_add_path(path, [0.;2], &[Segment::Line {to:[20.,0.]}], &[]).unwrap();
            vec![sk, path]
        }
        Command::Plane | Command::Finish(_) => vec![],
        _ => vec![body],
    };
    app.s.accept_body(body, Ok(mesh.clone()));
    app.refresh_panels(cx);
    for (n, id) in inputs.iter().enumerate() { app.pick_tree_row(cx, *id, false, n > 0, false); }
    if inputs.is_empty() {
        let hit = if matches!(command, Command::Finish(Finish::Fillet | Finish::Chamfer)) {
            PickedPart { body, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.;3] }
        } else {
            let i = mesh.face_info.iter().position(|f| f.normal == Some([0.,1.,0.])).unwrap();
            PickedPart { body, part: Part::Face(i as u32), point: mesh.face_info[i].middle, normal: [0.,1.,0.] }
        };
        app.accept_pointer_part(cx, hit, false);
    }
}

fn walk(command: Command, joined: bool, redo: bool, last: End) -> Result<(), String> {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    prepare(&mut cx, &mut app, command, joined);
    let before = (saved(&mut app), shown_selection(&cx, &app));
    app.command(&mut cx, command);
    if app.s.revolve_waiting() { app.revolve_axis_chosen(&mut cx, RevolveAxis::Vertical); }
    if app.s.circular_waiting() { app.circular_chosen(&mut cx, solid_model::Axis::Y); }
    if app.s.mirror_waiting() { app.mirror_chosen(&mut cx, Some(solid_engine::Plane3::Yz)); }
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_feature_name().is_some() || app.pending_plane.is_some() || app.pending_face_sketch.is_some() {
        assert!(std::time::Instant::now() < until, "waiting for {command:?}");
        app.handle_event(&mut cx, &Event::Signal);
        std::thread::yield_now();
    }
    if let Some(editor) = &app.s.editor {
        // Finishing an empty sketch removes it. Draw a point, finish, then undo the point.
        app.s.doc.sketch_add_point(editor.id, [3., 3.], &[]).unwrap();
        app.document_changed(&mut cx);
        app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
        app.command(&mut cx, Command::Undo);
    }
    let made = (saved(&mut app), shown_selection(&cx, &app));
    if made.0 == before.0 || made.1.is_empty() { return Err(format!("nothing made: {}", app.ui.label(&cx, ids!(status)).text())); }
    let mut description = app.s.doc.undo_description().unwrap();
    app.command(&mut cx, Command::Undo);
    if redo {
        description = app.s.doc.redo_description().unwrap();
        app.command(&mut cx, Command::Redo);
    }
    let (document, rows) = if redo { made } else { before };
    let status = app.ui.label(&cx, ids!(status)).text();
    let verb = if redo { "Redo" } else { "Undo" };
    let restored = saved(&mut app);
    let expected_items = Document::from_json(std::str::from_utf8(&document).unwrap()).unwrap();
    // Undo keeps the allocation high-water mark. Compare every restored item, then the full saved deletion.
    if status != format!("{verb} {description}. {}", app.s.selection_status()) ||
        shown_selection(&cx, &app) != rows || app.s.doc.items() != expected_items.items() {
        return Err(format!("after {verb}: {status}, lit {:?}, expected {rows:?}", shown_selection(&cx, &app)));
    }
    agree(&cx, &app)?;
    let wanted = agreement::delete_lit(std::str::from_utf8(&restored).unwrap(), &rows, last);
    end(&mut cx, &mut app, last)?;
    if saved(&mut app) != wanted { return Err("Delete changed the wrong saved rows".into()); }
    Ok(())
}

#[test]
fn undo_and_redo_of_each_creation_name_exactly_what_the_next_delete_can_remove() {
    let mut failures = Vec::new();
    let mut cells = 0;
    for (command, joined) in creations().into_iter().map(|c| (c, false))
        .chain([(Command::Sketch(SketchCommand::Feature(Feature::Extrude)), true)]) {
        for redo in [false, true] {
            for last in [End::Delete, End::DeletePart] {
                cells += 1;
                if let Err(reason) = walk(command, joined, redo, last) {
                    failures.push(format!("{command:?}/joined={joined}/redo={redo}/{last:?}: {reason}"));
                }
            }
        }
    }
    eprintln!("creation history table: {cells} cells");
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}
