use super::*;

#[test]
fn a_dirty_close_requires_two_requests() {
    let mut pending = None;
    assert!(!may_discard(&mut pending, Some(Discard::Close), true));
    assert!(may_discard(&mut pending, Some(Discard::Close), true));
    assert!(pending.is_none());
    assert!(may_discard(&mut pending, Some(Discard::Close), false));
}

#[test]
fn only_the_immediately_repeated_discard_is_confirmed() {
    let mut pending = None;
    for cmd in [Discard::New, Discard::Open, Discard::Close] {
        assert!(!may_discard(&mut pending, Some(cmd), true));
    }
    assert!(may_discard(&mut pending, None, true)); // Another command, even if it fails.
    assert!(!may_discard(&mut pending, Some(Discard::Close), true));
    assert!(may_discard(&mut pending, Some(Discard::Close), true));
}

#[test]
fn document_commands_wait_until_the_drag_group_is_released() {
    let mut s = State::default();
    s.doc.add(ShapeKind::Box);
    assert!(s.command_allowed(Command::Undo));
    s.drag_begin();
    for cmd in [
        Command::Undo, Command::Redo, Command::Delete, Command::Duplicate, Command::SelectAll,
        Command::Pick(None, false), Command::Tool(s.tool), Command::Discard(Discard::New),
        Command::Discard(Discard::Open), Command::Discard(Discard::Close), Command::Save, Command::SaveAs,
    ] {
        assert!(!s.command_allowed(cmd), "{cmd:?} during drag");
    }
    let other = if s.tool == Tool::Move { Tool::Rotate } else { Tool::Move };
    assert!(s.command_allowed(Command::Tool(other)), "switching tool ends the current press");
    assert!(s.confirm_discard.is_none());
    s.doc.end_group();
    s.drag = None;
    assert!(s.command_allowed(Command::Undo));
}

#[test]
fn a_reused_body_id_cannot_accept_an_older_jobs_result() {
    let s = State { root_builds: combine::BuildList { revision: 7, ..Default::default() }, ..State::default() };
    let finished = |revision| solid_engine::Built { revision, bodies: vec![(1, Err(solid_engine::BuildError::new("bad body")))] };
    assert!(s.current_result(finished(6)).is_none());
    assert_eq!(s.current_result(finished(7)).unwrap().bodies[0].0, 1);
}

#[test]
fn hiding_a_selected_body_excludes_it_from_the_selection_and_select_all() {
    let mut s = State::default();
    let a = s.doc.add(ShapeKind::Box);
    let b = s.doc.add(ShapeKind::Sphere);
    s.select_all();
    assert_eq!(s.inputs().rows(), [a, b]);
    s.doc.set_visible(a, false);
    s.retain_visible_selection();
    assert_eq!(s.inputs().rows(), [b]);
    s.select_all();
    assert_eq!(s.inputs().rows(), [b]);
}

#[test]
fn returning_a_turn_to_its_start_preserves_the_exact_placement_and_redo() {
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    s.doc.set_rotation(id, [0.0, 0.0, 360.0]);
    s.doc.rename(id, "Next");
    s.doc.undo();
    let item = s.doc.item(id).unwrap().clone();
    s.drag = Some(vec![DragStart { id, position: item.position, rotation: item.rotation }]);
    s.doc.begin_group();
    s.rotate_drag(0, 35.0);
    s.rotate_drag(0, 0.0);
    s.doc.end_group();
    assert_eq!(s.doc.item(id), Some(&item));
    assert!(s.doc.redo());
    assert_eq!(s.doc.item(id).unwrap().name, "Next");
}

#[test]
fn a_cut_far_from_its_origin_turns_about_the_same_built_bounds_as_its_view_handles() {
    use solid_engine::Engine;
    let mut s = State::default();
    let a = s.doc.add(ShapeKind::Box);
    let b = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_position(a, [100., 0., 0.]);
    s.doc.set_position(b, [100., 0., 0.]);
    let cut = s.doc.combine(CombineMode::Cut, &[a, b]).unwrap();
    s.doc.set_position(cut, [10., 0., 0.]);
    s.accept_body(cut, MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()));
    s.set_input_rows(vec![cut]);
    let scene = SceneBody {
        id: cut,
        mesh: s.bodies[&cut].view.clone(),
        matrix: solid_engine::placement_matrix([10., 0., 0.], [0.; 3]),
        color: [0; 3],
    };
    let view = solid_viewport::view::selection_pivot([&scene].into_iter());
    assert_eq!(view, Some([110., 0., 0.]));
    assert_eq!(s.selection_pivot(), view);
    s.drag_begin();
    for turn in [35., 90., 180.] {
        s.rotate_drag(1, turn);
    }
    let p = s.doc.item(cut).unwrap().position;
    assert!((p[0] - 210.).abs() < 1e-8 && p[1].abs() < 1e-8 && p[2].abs() < 1e-8);
}

#[test]
fn every_body_kind_turns_about_its_built_middle_and_sketches_have_no_handle() {
    use solid_engine::{Engine, FacePick, Outline, Segment};
    use solid_model::{Axis, PatternKind, Plane3};
    let mut s = State::default();
    let doc = &mut s.doc;
    let mut roots = Vec::new();
    let box_at = |doc: &mut Document| {
        let b = doc.add(ShapeKind::Box);
        doc.set_position(b, [70., 0., 0.]);
        b
    };
    roots.push(box_at(doc));
    for kind in [ShapeKind::Cylinder, ShapeKind::Sphere, ShapeKind::Cone, ShapeKind::Torus] {
        roots.push(doc.add(kind));
    }
    let a = box_at(doc);
    let b = doc.add(ShapeKind::Sphere);
    roots.push(doc.combine(CombineMode::Union, &[a, b]).unwrap());
    let top = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
    let a = box_at(doc);
    roots.push(doc.fillet(a, 1., vec![]).unwrap());
    let a = box_at(doc);
    roots.push(doc.chamfer(a, 1., vec![]).unwrap());
    let a = box_at(doc);
    roots.push(doc.shell(a, 2., Some(top)).unwrap());
    let a = box_at(doc);
    roots.push(doc.hole(a, 4., None, top).unwrap());
    for pattern in [
        PatternKind::Linear { axis: Axis::X, spacing: 50., count: 3 },
        PatternKind::Circular { axis: Axis::Y, center: [5.; 3], angle: 120., count: 3 },
    ] {
        let a = box_at(doc);
        roots.push(doc.pattern(a, pattern).unwrap());
    }
    let a = box_at(doc);
    roots.push(doc.mirror(a, Plane3::Yz, 5., true).unwrap());
    let profile = |doc: &mut Document, plane, center| {
        let sk = doc.add_sketch(plane);
        doc.sketch_add(sk, Outline::Circle { center, radius: 2. }).unwrap();
        sk
    };
    let sk = profile(doc, Plane::Xy, [9., 3.]);
    roots.push(doc.extrude(sk, 6.).unwrap());
    let sk = profile(doc, Plane::Xy, [9., 3.]);
    roots.push(doc.revolve(sk, 180.).unwrap());
    let sk = profile(doc, Plane::Yz, [0.; 2]);
    let rail = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(rail, [0.; 2], &[Segment::Line { to: [12., 0.] }], &[]).unwrap();
    roots.push(doc.sweep(sk, rail).unwrap());
    let a = profile(doc, Plane::Xy, [9., 3.]);
    let b = profile(doc, Plane::Xy, [9., 3.]);
    doc.set_position(b, [0., 0., 12.]);
    roots.push(doc.loft(&[a, b]).unwrap());
    let sketch = doc.add_sketch(Plane::Xy);
    s.set_input_rows(vec![sketch]);
    assert_eq!(s.selection_pivot(), None);
    let mut engine = MeshEngine::new();
    for id in roots {
        let mesh = engine.build(&s.doc.solid_of(id).unwrap()).unwrap();
        let middle = std::array::from_fn(|i| (f64::from(mesh.min[i]) + f64::from(mesh.max[i])) / 2.);
        s.accept_body(id, Ok(mesh));
        s.set_input_rows(vec![id]);
        let matrix = s.doc.world_matrix(id);
        let expected = solid_viewport::math::apply(&matrix, middle);
        assert_eq!(s.selection_pivot(), Some(expected));
        s.drag_begin();
        s.rotate_drag(1, 90.);
        let after = solid_viewport::math::apply(&s.doc.world_matrix(id), middle);
        assert!((0..3).all(|i| (after[i] - expected[i]).abs() < 1e-8));
        s.doc.end_group();
        s.drag = None;
    }
}

#[test]
fn only_drawn_selected_bodies_turn_about_the_drawn_pivot() {
    use solid_engine::Engine;
    let mut s = State::default();
    let visible = s.doc.add(ShapeKind::Box);
    let hidden = s.doc.add(ShapeKind::Box);
    let unbuilt = s.doc.add(ShapeKind::Sphere);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&s.doc.solid_of(visible).unwrap()).unwrap();
    for id in [visible, hidden] {
        s.bodies.insert(id, BuiltBody { current: true, view: Arc::new(view_mesh(&mesh)), mesh: mesh.clone() });
    }
    s.set_input_rows(vec![visible, hidden, unbuilt]);
    s.doc.set_visible(hidden, false);
    let originals = s.doc.items().to_vec();
    s.drag_begin();
    s.rotate_drag(1, 180.0);
    s.doc.end_group();
    assert_eq!(s.doc.item(visible).unwrap().position, originals[0].position);
    assert_ne!(s.doc.item(visible).unwrap().rotation, originals[0].rotation);
    assert_eq!(s.doc.items()[1..], originals[1..]);
}

#[test]
fn selection_colour_and_visibility_report_the_object_affected() {
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Sphere);
    s.select_all();
    assert_eq!(s.selection_status(), "Selected Sphere 1");
    assert_eq!(s.set_colour(id, [0, 16, 255]), "Recoloured Sphere 1 to #0010FF");
    assert_eq!(s.doc.item(id).unwrap().color, [0, 16, 255]);
    assert_eq!(s.set_visible(id, false), "Hidden Part 1");
    assert_eq!(s.selection_status(), "Nothing selected");
    assert_eq!(s.set_visible(id, true), "Shown Part 1");
}

#[cfg(test)]
#[test]
fn a_new_session_is_ready_to_pick_a_face() {
    let s = State::default();
    assert_eq!(s.tool, Tool::Select);
    assert!(s.part_picking());
}

#[cfg(test)]
#[test]
fn only_the_same_discard_can_confirm_and_only_the_face_picker_keeps_its_canvas_click() {
    use Interaction::*;
    let mut s = State::default();
    for kind in [Discard::New, Discard::Open, Discard::Quit, Discard::Close] {
        for input in [Canvas, FaceButton, Key, Escape, Command, Request(Discard::New),
            Request(Discard::Open), Request(Discard::Quit), Request(Discard::Close)] {
            s.confirm_discard = Some(kind);
            s.section.picking_face = true;
            s.begin_interaction(input);
            assert_eq!(s.confirm_discard.is_some(), input == Request(kind));
            assert_eq!(s.section.picking_face, matches!(input, Canvas | FaceButton | Key));
        }
    }
}
