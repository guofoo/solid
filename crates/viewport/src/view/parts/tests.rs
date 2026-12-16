use super::*;

#[path = "scan_tests.rs"]
mod scan_tests;

fn cube() -> MeshData {
    let positions = vec![
        [-10., -10., 10.],
        [10., -10., 10.],
        [10., 10., 10.],
        [-10., 10., 10.],
        [-10., -10., -10.],
        [10., -10., -10.],
        [10., 10., -10.],
        [-10., 10., -10.],
    ];
    let sides = [
        [0, 1, 2, 3],
        [5, 4, 7, 6],
        [1, 5, 6, 2],
        [4, 0, 3, 7],
        [3, 2, 6, 7],
        [4, 5, 1, 0],
    ];
    let indices = sides
        .into_iter()
        .flat_map(|[a, b, c, d]| [a, b, c, a, c, d])
        .collect();
    let ends = [
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 0],
        [4, 5],
        [5, 6],
        [6, 7],
        [7, 4],
        [0, 4],
        [1, 5],
        [2, 6],
        [3, 7],
    ];
    MeshData {
        edges: ends.map(|[a, b]| [positions[a], positions[b]]).to_vec(),
        positions,
        indices,
        normals: vec![[0., 0., 1.]; 8],
        min: [-10.; 3],
        max: [10.; 3],
        edge_of: (0..12).collect(),
        face_of: (0..6).flat_map(|i| [i, i]).collect(),
    }
}

fn cube_grid(columns: u32, rows: u32) -> MeshData {
    let unit = cube();
    let mut mesh = MeshData {
        min: unit.min,
        max: [40. * (columns - 1) as f32 + 10., 40. * (rows - 1) as f32 + 10., 10.],
        ..Default::default()
    };
    for y in 0..rows {
        for x in 0..columns {
            let at = |[u, v, w]: [f32; 3]| [u + 40. * x as f32, v + 40. * y as f32, w];
            let point = mesh.positions.len() as u32;
            let copy = y * columns + x;
            mesh.positions.extend(unit.positions.iter().copied().map(at));
            mesh.normals.extend(&unit.normals);
            mesh.indices.extend(unit.indices.iter().map(|&i| point + i));
            mesh.edges.extend(unit.edges.iter().map(|line| line.map(at)));
            mesh.face_of.extend(unit.face_of.iter().map(|&i| copy * 6 + i));
            mesh.edge_of.extend(unit.edge_of.iter().map(|&i| copy * 12 + i));
        }
    }
    mesh
}

fn scene() -> State {
    let mut s = State::default();
    s.rect.pos = dvec2(71., 13.);
    s.rect.size = dvec2(800., 600.);
    s.camera.target = [0.; 3];
    s.camera.distance = 100.;
    s.camera.align_parallel_scale(s.camera.target);
    s.camera.set_standard(StandardView::Front);
    show(&mut s, 1, cube(), IDENTITY);
    s
}

fn show(s: &mut State, id: u64, mesh: MeshData, matrix: M34) {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let render = Arc::new(replacement::PreparedMesh::new(&mesh).upload(&mut cx));
    s.shown.push(Shown {
        body: SceneBody {
            id,
            matrix,
            mesh: Arc::new(mesh),
            color: [0; 3],
        },
        render,
    });
}

fn repack(shown: &mut Shown) {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    shown.render = Arc::new(replacement::PreparedMesh::new(&shown.body.mesh).upload(&mut cx));
}

fn window(s: &State, p: V3) -> Vec2d {
    let [x, y] = s.to_window(p).unwrap();
    dvec2(x, y)
}

fn hit(s: &State, at: Vec2d) -> Option<Part> {
    s.pointer_target(at).1.map(|h| h.part)
}

#[test]
fn a_selected_body_cannot_start_a_ground_drag_at_the_horizon() {
    let mut s = scene();
    s.tool = Tool::Move;
    s.selection = vec![1];
    let at = window(&s, [0., 0., 10.]) - dvec2(0., 0.000_000_5);
    let (o, d) = s.ray_at(at);
    assert_eq!(s.pick(o, d).map(|(id, _)| id), Some(1));
    assert!(matches!(s.drag_from_press(at, Some(1), None, false), Drag::None));

    let above = window(&s, [0., 4., 10.]);
    assert!(matches!(s.drag_from_press(above, Some(1), None, false), Drag::None));
    s.camera.orbit(0., 40.);
    let above = window(&s, [0., 4., 10.]);
    assert!(matches!(s.drag_from_press(above, Some(1), None, false), Drag::MovePlane { .. }));

    // At the horizon a perspective ray away from the centre can still reach the plane.
    s.camera.set_standard(StandardView::Front);
    s.camera.toggle_perspective();
    let above = window(&s, [0., 4., 10.]);
    assert!(matches!(s.drag_from_press(above, Some(1), None, false), Drag::MovePlane { .. }));
}

fn click(s: &mut State, at: Vec2d) -> Vec<ViewportAction> {
    s.pointer_down(at, true, true, false);
    let mut actions = Vec::new();
    s.pointer_up(at, at, false, true, &mut |a| actions.push(a));
    actions
}

#[test]
fn the_front_edge_beats_the_face_within_six_points_on_either_side_of_the_silhouette() {
    let mut s = scene();
    s.part_picking = true;
    let edge = window(&s, [10., 2., 10.]);
    for dx in [-6., 0., 6.] {
        assert_eq!(hit(&s, edge + dvec2(dx, 0.)), Some(Part::Edge(1)));
    }
    assert_eq!(hit(&s, edge - dvec2(6.01, 0.)), Some(Part::Face(0)));
    assert_eq!(hit(&s, edge + dvec2(6.01, 0.)), None);
    let actions = click(&mut s, edge + dvec2(5., 0.));
    assert!(matches!(
        actions.as_slice(),
        [
            ViewportAction::Pick {
                id: None,
                additive: true
            },
            ViewportAction::PickPart {
                body: 1,
                part: Part::Edge(1),
                additive: true,
                ..
            }
        ]
    ));
}

#[test]
fn the_back_rim_cannot_be_picked_through_the_front_of_the_box() {
    let mut s = scene();
    s.part_picking = true;
    let rim = [10., 0., -10.];
    assert_eq!(hit(&s, window(&s, rim)), Some(Part::Edge(1)));
    s.camera.toggle_perspective();
    assert_eq!(hit(&s, window(&s, rim)), Some(Part::Face(0)));
}

#[test]
fn a_corner_view_reaches_the_visible_faces_and_shared_edge_but_not_the_hidden_corner() {
    let mut s = scene();
    s.part_picking = true;
    s.camera.set_standard(StandardView::Isometric);
    for (p, expected) in [
        ([10., 0., 0.], Part::Face(2)),
        ([0., 10., 0.], Part::Face(4)),
        ([0., 0., 10.], Part::Face(0)),
        ([10., 10., 1.], Part::Edge(10)),
    ] {
        assert_eq!(hit(&s, window(&s, p)), Some(expected));
    }
    assert!(matches!(
        hit(&s, window(&s, [-10., 0., -10.])),
        Some(Part::Face(_))
    ));
}

#[test]
fn the_nearer_body_wins_and_a_body_without_parts_still_occludes_the_one_behind_it() {
    let mut s = scene();
    s.part_picking = true;
    let mut matrix = IDENTITY;
    matrix[0][3] = 2.;
    matrix[2][3] = 25.;
    show(&mut s, 2, cube(), matrix);
    let back_edge = window(&s, [10., 0., 10.]);
    for _ in 0..2 {
        let h = s.pointer_target(back_edge).1.unwrap();
        assert_eq!((h.body, h.part), (2, Part::Face(0)));
        s.shown.reverse();
    }
    let mesh = Arc::make_mut(&mut s.shown[1].body.mesh);
    mesh.face_of.clear();
    mesh.edge_of.clear();
    repack(&mut s.shown[1]);
    s.update_hover(back_edge);
    assert_eq!(s.hover, Some(2));
    assert_eq!(hit(&s, back_edge), None);
}

#[test]
fn a_visible_piece_of_an_edge_can_be_reached_beside_a_partial_occluder() {
    let mut s = scene();
    s.part_picking = true;
    let mut matrix = IDENTITY;
    matrix[0][3] = 10.;
    matrix[1][3] = 10.;
    matrix[2][3] = 25.;
    let front = MeshData {
        face_of: vec![],
        edge_of: vec![],
        ..cube()
    };
    show(&mut s, 2, front, matrix);
    let at = window(&s, [10., 0., 10.]) - dvec2(0., 3.);
    let h = s.pointer_target(at).1.unwrap();
    assert_eq!((h.body, h.part), (1, Part::Edge(1)));
    assert!(h.point[1].abs() < 1e-6);
}

#[test]
fn a_click_reports_the_face_or_edge_point_in_the_translated_rotated_mesh_frame() {
    let mut s = scene();
    let matrix = [[0., 0., 1., 15.], [0., 1., 0., 8.], [-1., 0., 0., 4.]];
    s.shown[0].body.matrix = matrix;
    s.camera.target = origin(&matrix);
    s.camera.set_standard(StandardView::Isometric);
    s.part_picking = true;
    for (p, expected, n) in [
        ([-10., 2., -1.], Part::Face(3), [-1., 0., 0.]),
        ([3.25, 10., 10.], Part::Edge(2), [0.; 3]),
    ] {
        let at = window(&s, apply(&matrix, p));
        let actions = click(&mut s, at);
        let [ViewportAction::Pick {
            id: Some(1),
            additive: true,
        }, ViewportAction::PickPart {
            body: 1,
            part,
            point,
            normal,
            additive: true,
        }] = actions.as_slice()
        else {
            panic!("{actions:?}")
        };
        assert_eq!((*part, *normal), (expected, n));
        assert!(length(sub(*point, p)) < 1e-8, "{point:?}");
    }
}

#[test]
fn hover_and_picked_geometry_use_every_mapped_triangle_or_segment_and_skip_missing_indices() {
    let mut s = scene();
    s.part_picking = true;
    let body = &mut s.shown[0].body;
    let mesh = Arc::make_mut(&mut body.mesh);
    mesh.edge_of[2] = 1;
    let parts = picking::Picking::new(mesh);
    assert_eq!(
        part_geometry(mesh, &parts, Part::Face(0)),
        Some(PartGeometry::Face(vec![[0, 1, 2], [0, 2, 3]]))
    );
    assert_eq!(
        part_geometry(mesh, &parts, Part::Edge(1)),
        Some(PartGeometry::Edge(vec![mesh.edges[1], mesh.edges[2]]))
    );
    assert_eq!(part_geometry(mesh, &parts, Part::Edge(70)), None);
    assert_eq!(part_geometry(mesh, &parts, Part::Face(70)), None);
    s.picked_parts = vec![(1, Part::Edge(1)), (1, Part::Edge(1)), (2, Part::Face(0))];
    s.update_hover(window(&s, [1., 2., 10.]));
    assert_eq!(s.hover, None);
    let mut req = s.overlay_requests();
    assert_eq!(req.len(), 2);
    assert!(req.contains(&(1, Part::Face(0), false)));
    assert!(req.contains(&(1, Part::Edge(1), true)));
    s.update_hover(window(&s, [10., 2., 10.]));
    req = s.overlay_requests();
    assert_eq!(req, vec![(1, Part::Edge(1), true)]);
    s.shown.clear();
    assert!(s.overlay_requests().is_empty());
    show(&mut s, 2, cube(), IDENTITY);
    assert_eq!(s.overlay_requests(), vec![(2, Part::Face(0), true)]);
}

#[test]
fn only_select_with_part_picking_enabled_outside_a_sketch_draws_or_reports_parts() {
    let mut s = scene();
    let at = window(&s, [1., 2., 10.]);
    s.picked_parts = vec![(1, Part::Face(2))];
    for (enabled, tool, sketch) in [
        (true, Tool::Select, false),
        (false, Tool::Select, false),
        (true, Tool::Move, false),
        (true, Tool::Rotate, false),
        (true, Tool::Select, true),
    ] {
        if sketch {
            s.enter_sketch(SketchPlane {
                origin: [0.; 3],
                u: axis(0),
                v: axis(1),
            });
        }
        s.part_picking = enabled;
        s.tool = tool;
        let active = enabled && tool == Tool::Select && !sketch;
        s.update_hover(at);
        assert_eq!(s.hover_part.is_some(), active);
        assert_eq!(!s.overlay_requests().is_empty(), active);
        let actions = click(&mut s, at);
        assert_eq!(
            actions
                .iter()
                .any(|a| matches!(a, ViewportAction::PickPart { .. })),
            active
        );
    }
    assert_eq!(s.picked_parts, vec![(1, Part::Face(2))]);
}

#[test]
fn a_legacy_mesh_keeps_body_hover_and_sends_only_the_original_pick() {
    let mut s = scene();
    s.part_picking = true;
    let at = window(&s, [1., 2., 10.]);
    s.update_hover(at);
    assert_eq!(s.hover_part, Some((1, Part::Face(0))));
    let mesh = Arc::make_mut(&mut s.shown[0].body.mesh);
    mesh.face_of.clear();
    mesh.edge_of.clear();
    repack(&mut s.shown[0]);
    s.update_hover(at);
    assert_eq!((s.hover, s.hover_part), (Some(1), None));
    assert!(matches!(
        click(&mut s, at).as_slice(),
        [ViewportAction::Pick {
            id: Some(1),
            additive: true
        }]
    ));
}

#[test]
fn resizing_the_viewport_past_a_stationary_pointer_clears_the_part_hover() {
    let mut s = scene();
    s.part_picking = true;
    s.rect.size = dvec2(40., 200.);
    let at = s.rect.pos + dvec2(1., 100.);
    s.update_hover(at);
    assert!(s.hover_part.is_some());
    s.rect.pos.x += 2.;
    s.update_hover(at);
    assert!(s.hover_part.is_none());
}

#[test]
fn a_face_outline_is_the_sides_its_triangles_do_not_share() {
    let s = scene();
    let mesh = &s.shown[0].body.mesh;
    let outline = face_outline(mesh, &[[0, 1, 2], [0, 2, 3]]);
    assert_eq!(outline.len(), 4);
    let diagonal = [mesh.positions[0], mesh.positions[2]];
    assert!(outline.iter().all(|&[a, b]| [a, b] != diagonal && [b, a] != diagonal));
    assert_eq!(face_outline(mesh, &[[0, 1, 2]]).len(), 3);
}

#[test]
fn picked_faces_are_more_opaque_and_picked_edges_are_wider_and_nearer_than_hover() {
    let (hover, hover_width, hover_scale) = overlay_style(false);
    let (picked, picked_width, picked_scale) = overlay_style(true);
    assert!(0. < hover.w && hover.w < picked.w && picked.w < 1.);
    assert!(picked.x > picked.y && picked.y > picked.z);
    assert!(2. < hover_width && hover_width < picked_width);
    assert!(0. < picked_scale && picked_scale < hover_scale && hover_scale < OUTLINE_DEPTH);
}

#[test]
fn the_edge_projection_matches_the_camera_even_in_a_narrow_viewport() {
    let mut s = scene();
    s.shown.clear();
    let mesh = MeshData {
        edges: vec![[[-1., 0., 10.], [1., 0., 10.]]],
        edge_of: vec![42],
        min: [-1., 0., 10.],
        max: [1., 0., 10.],
        ..Default::default()
    };
    show(&mut s, 1, mesh, IDENTITY);
    s.rect.size = dvec2(3., 600.);
    s.part_picking = true;
    let point = [0.14, 0., 10.];
    let h = s.pointer_target(window(&s, point)).1.unwrap();
    assert_eq!(h.part, Part::Edge(42));
    assert!(length(sub(h.point, point)) < 1e-10);
}

#[test]
fn leaving_sketch_rechecks_the_pointer_and_restores_the_apps_picked_parts() {
    let mut s = scene();
    assert!(!s.parts_active());
    s.part_picking = true;
    s.picked_parts = vec![(1, Part::Face(0))];
    let at = window(&s, [10., 2., 10.]);
    s.update_hover(at);
    s.enter_sketch(SketchPlane {
        origin: [0.; 3],
        u: axis(0),
        v: axis(1),
    });
    assert!(s.overlay_requests().is_empty());
    s.sketch_hover(at + dvec2(1., 0.), false);
    s.leave_sketch();
    assert!(s.refresh_hover);
    s.update_hover(s.hover_pointer.unwrap());
    assert_eq!(s.hover_part, Some((1, Part::Edge(1))));
    assert_eq!(
        s.overlay_requests(),
        vec![(1, Part::Edge(1), false), (1, Part::Face(0), true)]
    );
}

#[test]
fn clicking_a_label_over_a_pickable_face_emits_only_the_label_click() {
    let mut s = scene();
    s.label_picking = true;
    s.part_picking = true;
    let at = window(&s, [0., 0., 10.]);
    assert_eq!(hit(&s, at), Some(Part::Face(0)));
    s.label_plates.push((7, labels::plate_rect(at, dvec2(20., 12.))));
    assert!(matches!(click(&mut s, at).as_slice(), [ViewportAction::LabelClick { id: 7, additive: true, .. }]));
}

#[test]
fn changing_tools_ends_a_held_move_arrow_press() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let mut view = cx.with_vm(|vm| {
        makepad_widgets::script_mod(vm);
        crate::script_mod(vm);
        let value = script_eval!(vm, { use mod.widgets.* SolidViewport{} });
        SolidViewport::script_from_value(vm, value)
    });
    view.state = scene();
    view.state.selection = vec![1];
    view.set_tool(&mut cx, Tool::Move);
    let at = window(&view.state, [view.state.handle_size([0.; 3]) * 0.8, 0., 0.]);
    view.state.pointer_down(at, true, false, false);
    assert!(matches!(view.state.drag, Drag::Pressed { handle: Some(Handle::Arrow(0)), .. }));
    view.set_tool(&mut cx, Tool::Select);
    let end = at + dvec2(20., 0.);
    let mut actions = Vec::new();
    view.state.pointer_move(at, end, false, &mut |a| actions.push(a));
    view.state.pointer_up(at, end, false, true, &mut |a| actions.push(a));
    assert!(actions.is_empty(), "{actions:?}");
}

#[path = "section_tests.rs"]
mod section_tests;

#[test]
fn consuming_a_picked_face_or_edge_clears_its_highlight_until_the_pointer_moves() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let mut view = cx.with_vm(|vm| {
        makepad_widgets::script_mod(vm);
        crate::script_mod(vm);
        let value = script_eval!(vm, { use mod.widgets.* SolidViewport{} });
        SolidViewport::script_from_value(vm,value)
    });
    for p in [[0.,0.,10.],[10.,0.,10.]] {
        view.state = scene();
        view.state.part_picking = true;
        let at = window(&view.state,p);
        view.state.update_hover(at);
        let hit = view.state.hover_part.unwrap();
        view.set_picked_parts(&mut cx,vec![hit]);
        view.set_picked_parts(&mut cx,vec![]);
        assert!(view.state.overlay_requests().is_empty(),"consumed {hit:?} is still highlighted");
        assert!(view.state.hover_pointer.is_none());
        view.state.update_hover(at);
        assert_eq!(view.state.hover_part,Some(hit));
    }
}

#[test]
fn a_reference_plane_is_picked_by_its_visible_border_with_layout_point_reach() {
    let mut s = scene();
    let mark = SceneSketch {
        id: 2, matrix: IDENTITY, look: SketchLook::ReferencePlane,
        lines: Arc::new(vec![[[-20., 0., -5.], [20., 0., -5.]]]),
        points: Arc::default(), fill_positions: Arc::default(), fill_indices: Arc::default(),
    };
    s.sketches.push(sketch::ShownSketch { sketch: mark, lines: None, fill: None });
    let outside = window(&s, [16., 0., -5.]);
    assert_eq!(s.pointer_target(outside + dvec2(0., 4.)).0, Some(2));
    assert_eq!(s.pointer_target(outside + dvec2(0., 6.)).0, None);
    let covered = window(&s, [0., 0., -5.]);
    assert_eq!(s.pointer_target(covered).0, Some(1));
    s.sketches[0].sketch.matrix[2][3] = 20.;
    assert_eq!(s.pointer_target(covered).0, Some(2));
    s.surface_picking = true;
    assert_eq!(s.pointer_target(covered).0, Some(1));
}

#[test]
fn a_right_click_targets_the_face_in_navigation_tools_while_a_right_drag_only_pans() {
    let mut s = scene();
    for tool in [Tool::Select, Tool::Move, Tool::Rotate] {
        s.tool = tool;
        let at = window(&s, [2., 3., 10.]);
        let mut events = Vec::new();
        s.pointer_down(at, false, false, true);
        s.pointer_up(at, at, false, true, &mut |e| events.push(e));
        assert!(matches!(events.as_slice(), [ViewportAction::Context { at: pos, body: Some(1), hit: Some(hit) }]
            if *pos == at && matches!(hit.part, Part::Face(_))));
        events.clear();
        s.pointer_down(at, false, false, true);
        s.pointer_up(at, at + dvec2(12., 4.), false, true, &mut |e| events.push(e));
        assert!(matches!(events.as_slice(), [ViewportAction::Navigated("Panned view")]));
    }
}

#[test]
fn double_clicking_a_face_inspects_its_owner_and_a_double_press_drag_still_navigates() {
    let mut s = scene();
    for tool in [Tool::Select, Tool::Move, Tool::Rotate] {
        s.tool = tool;
        let at = window(&s, [2., 3., 10.]);
        let mut events = Vec::new();
        s.double_press = true;
        s.pointer_down(at, true, false, false);
        s.pointer_up(at, at, false, true, &mut |e| events.push(e));
        assert!(matches!(events.as_slice(), [ViewportAction::Inspect(hit)] if matches!(hit.part, Part::Face(_))),
            "double-click should inspect in {tool:?}");
        events.clear();
        s.pointer_down(at, true, false, false);
        s.pointer_up(at, at + dvec2(10., 6.), false, true, &mut |e| events.push(e));
        assert!(!events.iter().any(|e| matches!(e, ViewportAction::Inspect(_) | ViewportAction::Context { .. })));
    }
}

#[test]
fn a_second_tap_for_measure_or_a_requested_face_remains_a_pick() {
    let mut s = scene();
    let at = window(&s, [2., 3., 10.]);
    for measure in [true, false] {
        s.part_picking = true;
        s.surface_picking = measure;
        s.face_only_picking = !measure;
        s.double_press = true;
        s.pointer_down(at, true, false, false);
        let mut events = Vec::new();
        s.pointer_up(at, at, false, true, &mut |e| events.push(e));
        assert!(events.iter().any(|e| matches!(e, ViewportAction::PickPart { .. })));
        assert!(!events.iter().any(|e| matches!(e, ViewportAction::Inspect(_))));
    }
}

#[test]
fn a_second_tap_after_a_command_or_on_different_stock_is_an_ordinary_pick() {
    let mut s = scene();
    let at = window(&s, [2., 3., 10.]);
    let id = s.target_at(at, false).0.unwrap();
    for previous in [None, Some(id + 1), Some(id)] {
        s.last_target = previous.map(|body| drag::Target::Stock(s.tool, body, None));
        s.pointer_tap_down(at, true, false, false, true);
        let mut events = Vec::new();
        s.pointer_up(at, at, false, true, &mut |e| events.push(e));
        let inspected = events.iter().any(|e| matches!(e, ViewportAction::Inspect(_)));
        assert_eq!(inspected, previous == Some(id));
    }
}

#[test]
fn select_other_lists_front_and_back_faces_once_in_depth_order_across_bodies() {
    let mut s = scene();
    let mut behind = IDENTITY;
    behind[2][3] = -35.;
    show(&mut s, 2, cube(), behind);
    for perspective in [false,true] {
        if s.camera.perspective() != perspective { s.camera.toggle_perspective(); }
        let at = window(&s,[0.,0.,10.]); // On a shared triangle diagonal.
        for _ in 0..2 {
            let hits = s.other_parts(at);
            assert_eq!(hits.iter().map(|h|(h.body,h.part)).collect::<Vec<_>>(),
                [(1,Part::Face(0)),(1,Part::Face(1)),(2,Part::Face(0)),(2,Part::Face(1))]);
            assert_eq!(hits[1].normal,[0.,0.,-1.]);
            s.shown.reverse();
        }
    }
}

#[test]
fn wireframe_can_pick_the_hidden_vertical_edge_while_shaded_views_keep_the_front_face() {
    let mut s = scene();
    s.part_picking = true;
    s.camera.set_standard(StandardView::Isometric);
    for perspective in [false,true] {
        if s.camera.perspective() != perspective { s.camera.toggle_perspective(); }
    let at = window(&s,[-10.,0.,-10.]);
    for display in [Display::Wireframe, Display::Shaded, Display::ShadedEdges] {
        s.display = display;
        let hit = s.pointer_target(at).1.unwrap();
        if display == Display::Wireframe {
            assert_eq!(hit.part,Part::Edge(7));
            assert!((hit.point[0]+10.).abs()<1e-6 && (hit.point[2]+10.).abs()<1e-6);
        } else {
            assert!(matches!(hit.part, Part::Face(_)));
        }
        assert!(s.other_parts(at).iter().any(|h|h.part==Part::Edge(7)));
    }
    }
}

#[test]
fn a_point_sketch_pick_takes_priority_over_its_support_at_the_visible_point() {
    let mut s = scene();
    s.part_picking = true;
    let mark = SceneSketch {
        id: 2, matrix: IDENTITY, look: SketchLook::Idle,
        lines: Arc::new(vec![[[-5., 4., 10.], [5., 4., 10.]]]),
        points: Arc::new(vec![[0., 0., 10.]]),
        fill_positions: Arc::default(), fill_indices: Arc::default(),
    };
    s.sketches.push(sketch::ShownSketch { sketch: mark, lines: None, fill: None });
    let at_point = window(&s, [0., 0., 10.]);
    assert_eq!(s.pointer_target(at_point).0, Some(1));
    s.sketch_point_picking = true;
    assert_eq!(s.pointer_target(at_point + dvec2(0., 3.)), (Some(2), None));
    let at_line = window(&s, [0., 4., 10.]);
    assert_eq!(s.pointer_target(at_line), (Some(2), None));
    let away = window(&s, [0., -4., 10.]);
    assert!(matches!(s.pointer_target(away), (Some(1), Some(hit)) if hit.part == Part::Face(0)));
    s.sketches[0].sketch.matrix[2][3] = -2.;
    assert!(matches!(s.pointer_target(at_point), (Some(1), Some(hit)) if hit.part == Part::Face(0)));
}

#[test]
fn picking_a_half_million_triangles_tests_only_local_candidates() {
    use picking::counts::{EDGES, TRIANGLES};
    let mut s = scene();
    s.shown.clear();
    s.part_picking = true;
    let mesh = cube_grid(210, 215);
    assert!(mesh.indices.len() / 3 > 500_000);
    show(&mut s, 1, mesh, IDENTITY);
    let bounded = |s: &mut State, at, operation: fn(&mut State, Vec2d) -> Option<Part>| {
        TRIANGLES.set(0);
        EDGES.set(0);
        let hit = operation(s, at);
        assert!(TRIANGLES.get() < 128, "tested {} triangles", TRIANGLES.get());
        assert!(EDGES.get() < 128, "tested {} edges", EDGES.get());
        hit
    };
    let face = window(&s, [1., 2., 10.]);
    assert_eq!(bounded(&mut s, face, |s, at| {
        s.update_hover(at);
        s.hover_part.map(|(_, part)| part)
    }), Some(Part::Face(0)));
    let edge = window(&s, [10., 2., 10.]);
    for (at, expected) in [(face, Part::Face(0)), (edge, Part::Edge(1))] {
        assert_eq!(bounded(&mut s, at, |s, at| {
            click(s, at).into_iter().find_map(|action| match action {
                ViewportAction::PickPart { part, .. } => Some(part),
                _ => None,
            })
        }), Some(expected));
    }
    assert_eq!(bounded(&mut s, face, |s, at| {
        let parts: Vec<_> = s.other_parts(at).into_iter().map(|h| h.part).collect();
        assert_eq!(parts, [Part::Face(0), Part::Face(1)]);
        parts.last().copied()
    }), Some(Part::Face(1)));

    s.camera.set_standard(StandardView::Isometric);
    let hidden = window(&s, [-10., 0., -10.]);
    assert!(matches!(bounded(&mut s, hidden, |s, at| hit(s, at)), Some(Part::Face(_))));
    s.display = Display::Wireframe;
    assert_eq!(bounded(&mut s, hidden, |s, at| hit(s, at)), Some(Part::Edge(7)));
}

#[test]
fn the_first_large_scene_packs_on_the_worker_and_rejects_an_old_mesh() {
    use picking::counts::PREPARATIONS;
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let mut view = cx.with_vm(|vm| {
        makepad_widgets::script_mod(vm);
        crate::script_mod(vm);
        let value = script_eval!(vm, { use mod.widgets.* SolidViewport{} });
        SolidViewport::script_from_value(vm, value)
    });
    let mesh = Arc::new(cube_grid(64, 16));
    let large = SceneBody { id: 7, mesh: mesh.clone(), matrix: IDENTITY, color: [0; 3] };
    let before = PREPARATIONS.get();
    view.set_scene(&mut cx, vec![large.clone()]);
    assert!(view.state.shown.is_empty());
    view.state.prepare_scene_buffers(&mut cx);
    assert_eq!(PREPARATIONS.get(), before);
    let publish = |cx: &mut Cx, view: &mut SolidViewport| {
        let deadline = std::time::Instant::now() + crate::GATE_WAIT;
        while !view.state.take_scene_buffers(cx) {
            assert!(std::time::Instant::now() < deadline, "waiting for packed display geometry");
            std::thread::yield_now();
        }
        view.publish_scene(cx);
    };
    publish(&mut cx, &mut view);
    assert!(Arc::ptr_eq(&view.state.shown[0].body.mesh, &mesh));
    assert_eq!(PREPARATIONS.get(), before, "the window packed the large scene");
    let obsolete = SceneBody { mesh: Arc::new(cube_grid(64, 16)), ..large.clone() };
    view.set_scene(&mut cx, vec![obsolete]);
    assert!(Arc::ptr_eq(&view.state.shown[0].body.mesh, &mesh));
    view.fit(&mut cx);
    assert!(view.state.shown[0].body.wholly_inside(&view.state.camera, view.state.aspect()));
    // A newer edit can supply the same body's new generation during preparation.
    view.set_scene(&mut cx, vec![large]);
    publish(&mut cx, &mut view);
    assert!(Arc::ptr_eq(&view.state.shown[0].body.mesh, &mesh));
    assert_eq!(PREPARATIONS.get(), before);

    let replacement = Arc::new(cube_grid(64, 16));
    view.set_scene(&mut cx, vec![SceneBody { id: 7, mesh: replacement.clone(), matrix: IDENTITY, color: [1; 3] }]);
    assert!(Arc::ptr_eq(&view.state.shown[0].body.mesh, &mesh));
    publish(&mut cx, &mut view);
    assert!(Arc::ptr_eq(&view.state.shown[0].body.mesh, &replacement));
    view.set_scene(&mut cx, Vec::new());
    assert!(view.state.shown.is_empty());
    assert_eq!(PREPARATIONS.get(), before);
}

#[test]
fn highlighting_a_large_face_finishes_without_walking_its_triangles_in_draw() {
    use picking::counts::OVERLAY_MEMBERS;
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let mut s = scene();
    s.shown.clear();
    s.part_picking = true;
    let mut mesh = cube_grid(64, 16);
    mesh.face_of.fill(0);
    show(&mut s, 1, mesh, IDENTITY);
    s.hover_part = Some((1, Part::Face(0)));
    s.overlays_dirty = true;
    let count = OVERLAY_MEMBERS.get();
    s.sync_overlays(&mut cx);
    assert!(s.overlays[0].pending);
    assert_eq!(OVERLAY_MEMBERS.get(), count);
    let deadline = std::time::Instant::now() + crate::GATE_WAIT;
    while !s.receive_overlays(&mut cx) {
        assert!(std::time::Instant::now() < deadline, "waiting for the highlighted face");
        std::thread::yield_now();
    }
    assert!(s.overlays[0].geometry.is_some());
    assert_eq!(OVERLAY_MEMBERS.get(), count);
}

#[test]
fn two_presses_inspect_only_the_same_face() {
    let mut red = vec![];
    for change in ["same", "face", "body", "key", "return"] {
        let mut s = scene();
        s.part_picking = true;
        let at = window(&s, [2., 3., 10.]);
        let click = |s: &mut State, time| {
            let second = s.count_press(time, at);
            s.pointer_tap_down(at, true, false, false, second);
            let mut inspected = false;
            s.pointer_up(at, at, false, true, &mut |a| inspected |= matches!(a, ViewportAction::Inspect(_)));
            inspected
        };
        assert!(!click(&mut s, 1000.));
        match change {
            "same" => {}
            "face" => s.camera.set_standard(StandardView::Back),
            "body" => s.shown[0].body.id = 2,
            "key" => s.tool = Tool::Move,
            "return" => {
                s.enter_sketch(SketchPlane { origin: [0.; 3], u: axis(0), v: axis(1) });
                s.leave_sketch();
            }
            _ => unreachable!(),
        }
        if click(&mut s, 1000.2) != (change == "same") {
            red.push(change);
        }
    }
    eprintln!("T inspect 5, {} red", red.len());
    assert!(red.is_empty(), "{red:?}");
}
