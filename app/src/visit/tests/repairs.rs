use super::*;

#[test]
fn a_repair_tells_its_order_and_a_single_reference_finishes_at_the_click() {
    let (mut cx, mut app, f) = fixture();
    // Failed, the sketch tells its repair (N-166: a failure whose kind is not known keeps it).
    app.s.record_failure(f.points, solid_engine::BuildError::new("Points: the face is gone."));
    app.pick_tree_row(&mut cx, f.points, false, false, false);
    let note = app.ui.label(&cx, ids!(selection_note)).text();
    assert!(note.contains("Press Use Pick, then click the new flat face"), "{note}");
    assert!(app.ui.widget(&cx, ids!(use_pick)).visible());
    // Healthy, it offers no repair in its panel (smalls1 item 9), and Use Pick stays the command
    // that moves it onto a face (N-166, the v0.15 demo).
    app.s.failures.remove(&f.points);
    app.pick_tree_row(&mut cx, f.points, false, false, false);
    let note = app.ui.label(&cx, ids!(selection_note)).text();
    assert!(!note.contains("Press Use Pick"), "{note}");
    assert!(app.ui.widget(&cx, ids!(use_pick)).visible());
    let before = app.s.selected_value();
    app.command(&mut cx, Command::UsePick);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Click the new flat face");
    app.accept_pointer_part(&mut cx, side_face(&f), false);
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.pending_face_sketch.is_some() {
        assert!(std::time::Instant::now() < until, "waiting for the sketch attachment");
        app.handle_event(&mut cx, &Event::Signal);
        std::thread::yield_now();
    }
    assert!(app.s.visit.is_none());
    assert_eq!(app.s.selected_value(), before);
    let document = Document::from_json(std::str::from_utf8(&saved(&mut app)).unwrap()).unwrap();
    assert_eq!(document.sketch_attachment(f.points).unwrap().target, f.body);
}

#[test]
fn counts_and_lengths_name_the_recipient_of_the_click() {
    let (mut cx, mut app, f) = fixture();
    let bytes = saved(&mut app);
    for purpose in ["Selected", "Picked"] {
        if purpose == "Picked" { app.command(&mut cx, Command::Pick(None, false)); open(&mut cx, &mut app, Tool::Fillet); }
        app.accept_pointer_part(&mut cx, edge(&f), false);
        let note = app.ui.label(&cx, ids!(selection_note)).text();
        assert!(note.starts_with(&format!("{purpose}: 1 edge, ")) && note.ends_with(" mm in all"), "{note}");
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with(purpose));
        assert_eq!(saved(&mut app), bytes);
        agree(&cx, &app).unwrap();
    }
}

#[derive(Clone, Copy, Debug)]
enum Repair { Hole, Radial, Sketch, FixedSketch, Plane, Fillet, Chamfer, Shell, Midway }

fn reference(mesh: &Mesh, body: ItemId, part: Part) -> PickedPart {
    match part {
        Part::Edge(i) => PickedPart { body, part, point: mesh.edge_info[i as usize].middle, normal: [0.;3] },
        Part::Face(i) => {
            let face = &mesh.face_info[i as usize];
            PickedPart { body, part, point: face.middle, normal: face.normal.unwrap_or([1.,0.,0.]) }
        }
    }
}

fn repair(kind: Repair, button: bool) -> Result<(), String> {
    use solid_engine::FacePick;
    use solid_model::{PlaneFace, PlaneSupport, ReferencePlane};
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let doc = &mut app.s.doc;
    let body = doc.add(if matches!(kind, Repair::Radial) { ShapeKind::Cylinder } else { ShapeKind::Box });
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let face = |normal| mesh.face_info.iter().position(|f| f.normal == Some(normal)).unwrap() as u32;
    let top = reference(&mesh, body, Part::Face(face([0.,1.,0.])));
    let bottom = reference(&mesh, body, Part::Face(face([0.,-1.,0.])));
    let edge = reference(&mesh, body, Part::Edge(0));
    let top_pick = FacePick { point: top.point, normal: top.normal };
    let mut clicks = vec![top];
    let (id, multiple) = match kind {
        Repair::Hole => (doc.hole(body, 2., Some(3.), top_pick).unwrap(), false),
        Repair::Radial => {
            let side = (0..mesh.face_info.len()).find(|&i| mesh.round_face(i).is_some()).unwrap();
            let mut hit = reference(&mesh, body, Part::Face(side as u32));
            // A point on the wall, rather than the centre of the cylindrical face.
            let r = mesh.round_face(side).unwrap().diameter / 2.;
            hit.point = [r, 0., 0.];
            let anchor = mesh.cylinder_hole_pick(hit.mesh_hit()).unwrap().unwrap();
            clicks = vec![hit];
            (doc.hole_on_cylinder(body, anchor, 2.).unwrap(), false)
        }
        Repair::Sketch => (doc.add_sketch(Plane::Xy), false),
        Repair::FixedSketch => (doc.add_face_sketch_placed(Plane::Xz, [0.;3], [0.;3],
            Some((solid_model::FixedFace::Triangles,body))).unwrap(), false),
        Repair::Plane | Repair::Midway => {
            let midway = matches!(kind, Repair::Midway);
            let (support, names) = if midway {
                let saved = [top,bottom].map(|hit| {
                    let Part::Face(i) = hit.part else { unreachable!() };
                    let (name, grid, plane) = mesh.sketch_support(i as usize).unwrap();
                    (PlaneFace { target: body, grid, plane }, name)
                });
                clicks.push(bottom);
                (PlaneSupport::Midway([saved[0].0,saved[1].0]), saved.map(|(_,n)| n).to_vec())
            } else { (PlaneSupport::Base(Plane::Xy), Vec::new()) };
            (doc.add_reference_plane(ReferencePlane { support, offset: 0. }, names).unwrap(), midway)
        }
        Repair::Fillet | Repair::Chamfer => {
            clicks = vec![edge, reference(&mesh,body,Part::Edge(1))];
            let id = if matches!(kind, Repair::Fillet) { doc.fillet(body, 1., vec![edge.point]) }
                else { doc.chamfer(body, 1., vec![edge.point]) };
            (id.unwrap(), true)
        }
        Repair::Shell => { clicks.push(bottom); (doc.shell(body, 1., Some(top_pick)).unwrap(), true) }
    };
    let modifier = matches!(kind, Repair::Hole | Repair::Radial | Repair::Fillet | Repair::Chamfer | Repair::Shell);
    if modifier { doc.set_suppressed(id, true); }
    app.s.accept_body(body, Ok(mesh.clone()));
    app.refresh_panels(&mut cx);
    app.pick_tree_row(&mut cx, id, false, false, false);
    // A suppressed finish offers its new pick in the panel. A sketch or a plane that has not
    // failed offers none (smalls1 item 9) and keeps its Use Pick button (N-166); failed, it
    // tells its repair, and a failure whose kind is not known keeps it (N-166).
    let note = app.ui.label(&cx, ids!(selection_note)).text();
    if !app.ui.widget(&cx, ids!(use_pick)).visible() { return Err("no button".into()); }
    match app.s.repair_instruction(id) {
        Some(order) if modifier => if !note.contains(&order) { return Err(format!("missing order {order}")); },
        None if !modifier => if note.contains("Press Use Pick") || note.contains("Press Replace Reference") {
            return Err(format!("a repair offered: {note}"));
        },
        offered => return Err(format!("offered {offered:?}")),
    }
    if !modifier {
        app.s.record_failure(id, solid_engine::BuildError::new("The face is gone."));
        app.pick_tree_row(&mut cx, id, false, false, false);
        let note = app.ui.label(&cx, ids!(selection_note)).text();
        let order = app.s.repair_instruction(id).ok_or("failed: no repair")?;
        let failure = app.s.failure_text(id).unwrap_or_default();
        if !note.contains(&order) || !failure.contains(&order) || !app.ui.widget(&cx, ids!(use_pick)).visible() {
            return Err(format!("failed: panel {note:?}, failure {failure:?}"));
        }
        app.s.failures.remove(&id);
        app.pick_tree_row(&mut cx, id, false, false, false);
    }
    let selected = app.s.selected_value();
    let bytes = saved(&mut app);
    app.command(&mut cx, Command::UsePick);
    let input = app.s.repair_input().unwrap_or(body);
    app.s.accept_body(input, Ok(mesh));
    for (i, mut hit) in clicks.into_iter().enumerate() {
        hit.body = input;
        app.accept_pointer_part(&mut cx, hit, i != 0);
        if multiple {
            let text = app.ui.label(&cx, ids!(status)).text();
            if !text.contains("Return or Use Pick") || app.s.inputs().parts().len() != i+1 || saved(&mut app) != bytes {
                return Err(format!("pick {}: {text}", i+1));
            }
        }
    }
    if multiple {
        if button { app.command(&mut cx, Command::UsePick); }
        else { key(&mut cx, &mut app, KeyCode::ReturnKey, false); }
    }
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.pending_face_sketch.is_some() || app.pending_plane.is_some() || app.s.pending_feature_name().is_some() {
        assert!(std::time::Instant::now() < until, "waiting for {kind:?}");
        app.handle_event(&mut cx, &Event::Signal);
        std::thread::yield_now();
    }
    let after = Document::from_json(std::str::from_utf8(&saved(&mut app)).unwrap()).unwrap();
    if app.s.visit.is_some() || selected != app.s.selected_value() || after.item(id).unwrap().suppressed ||
        matches!(kind, Repair::Sketch | Repair::FixedSketch) && after.sketch_attachment(id).is_none() ||
        matches!(kind, Repair::Plane | Repair::Midway) && after.item(id).unwrap().pick_names.is_empty() {
        return Err(app.ui.label(&cx, ids!(status)).text());
    }
    Ok(())
}

#[test]
fn the_replacement_finishes_at_one_click_or_with_either_multi_pick_submit() {
    let mut failures = Vec::new();
    for kind in [Repair::Hole, Repair::Radial, Repair::Sketch, Repair::FixedSketch, Repair::Plane,
        Repair::Fillet, Repair::Chamfer, Repair::Shell, Repair::Midway] {
        for &button in if matches!(kind, Repair::Fillet | Repair::Chamfer | Repair::Shell | Repair::Midway) {
            &[false, true][..]
        } else { &[false][..] } {
            if let Err(error) = repair(kind, button) { failures.push(format!("{kind:?}/button={button}: {error}")); }
        }
    }
    assert!(failures.is_empty(), "{} failed in 13 repair cells: {}", failures.len(), failures.join("\n"));
}

#[test]
fn the_failed_hole_reason_and_panel_offer_its_repair_before_a_click() {
    let (mut cx, mut app, f) = fixture();
    let lost = solid_engine::SurfaceName { item: 997, role: "top".into(), curve: None, parents: vec![] };
    app.s.doc.set_pick_names(f.body, vec![Some(solid_engine::PickName::new(vec![lost], "the top of Cutter".into()))]);
    let recipe = app.s.doc.tagged_solid_of(f.body).unwrap();
    let error = MeshEngine::new().build(&recipe).expect_err("the Cutter was removed");
    let notice = app.s.record_failure(f.body, error).unwrap();
    app.pick_tree_row(&mut cx, f.body, false, false, false);
    for text in [notice, app.s.failure_text(f.body).unwrap(), app.ui.label(&cx, ids!(status)).text(),
        app.ui.label(&cx, ids!(selection_note)).text()] {
        assert!(text.contains("Press Use Pick, then click the new flat face"), "{text}");
        assert!(!text.contains("then press Use Pick"), "{text}");
    }
    assert!(app.s.visit.is_none());
}
