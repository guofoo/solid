use super::*;

fn cut(s: &mut State, point: V3, normal: V3) {
    s.change_section(
        &mut Cx::new(Box::new(|_, _| {})),
        Some(Section { point, normal }),
    );
}

#[test]
fn the_shader_and_picker_keep_the_same_half_of_a_translated_rotated_body() {
    let matrix = [[0., 0., 1., 15.], [0., 1., 0., 8.], [-1., 0., 0., 4.]];
    let plane = Section {
        point: [17., 0., 0.],
        normal: [3., 0., 0.],
    }
    .local(&matrix);
    assert_eq!(plane.uniform(), vec4(0., 0., 1., -2.));
    for (z, expected) in [(1., -1.), (2., 0.), (4., 2.)] {
        assert_eq!(plane.distance([3., -5., z]), expected);
    }
}

#[test]
fn a_cap_reports_only_its_body_and_hides_the_far_rim_even_within_edge_reach() {
    let mut s = scene();
    s.part_picking = true;
    cut(&mut s, [0.; 3], axis(2));
    for p in [[0.; 3], [10., 2., -10.]] {
        let at = window(&s, p);
        for mode in [Display::ShadedEdges, Display::Shaded, Display::Wireframe] {
            s.display = mode;
            s.update_hover(at);
            assert_eq!((s.hover, s.hover_part), (Some(1), None));
            assert!(matches!(
                click(&mut s, at).as_slice(),
                [ViewportAction::Pick { id: Some(1), .. }]
            ));
        }
    }
}

#[test]
fn measuring_offers_a_cap_point_in_the_body_frame_and_keeps_original_face_identity() {
    let mut s = scene();
    s.part_picking = true;
    s.surface_picking = true;
    let mut m = IDENTITY;
    m[2][3] = 4.;
    s.shown[0].body.matrix = m;
    let shown = Section { point: [0., 0., 1.], normal: axis(2) };
    let requested = Section { point: [0., 0., 3.], ..shown };
    cut(&mut s, shown.point, shown.normal);
    let (release, held) = std::sync::mpsc::channel::<()>();
    s.section_worker.get_or_insert_with(section::SectionWorker::new).prepare(move || { let _ = held.recv(); });
    s.queue_section_offset(requested);
    let at = window(&s, [2., 3., 1.]);
    let actions = click(&mut s, at);
    let [
        ViewportAction::Pick { id: Some(1), .. },
        ViewportAction::PickSurface { body: 1, point, cap: Some(cap) },
    ] = actions.as_slice() else { panic!("{actions:?}") };
    assert_eq!(*cap, shown);
    assert!(length(sub(*point, [2., 3., -3.])) < 1e-9, "{point:?}");
    drop(release);
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let start = std::time::Instant::now();
    while !s.receive_section(&mut cx) {
        assert!(start.elapsed() < crate::GATE_WAIT, "new offset was never published");
        std::thread::yield_now();
    }
    assert!(matches!(click(&mut s, at).as_slice(),
        [ViewportAction::Pick { .. }, ViewportAction::PickSurface { cap: Some(cap), .. }] if *cap == requested));
    s.change_section(&mut Cx::new(Box::new(|_, _| {})), None);
    assert!(matches!(
        click(&mut s, at).as_slice(),
        [ViewportAction::Pick { id: Some(1), .. }, ViewportAction::PickPart { part: Part::Face(0), .. }]
    ));
}

#[test]
fn a_wholly_removed_box_reveals_the_kept_box_behind_it_and_then_empty_space() {
    let mut s = scene();
    s.part_picking = true;
    let mut m = IDENTITY;
    m[2][3] = -30.;
    show(&mut s, 2, cube(), m);
    cut(&mut s, [0., 0., -15.], axis(2));
    let at = window(&s, [2., 3., 0.]);
    let (id, part) = s.pointer_target(at);
    assert_eq!((id, part.map(|p| p.part)), (Some(2), Some(Part::Face(0))));
    s.shown.pop();
    assert_eq!(s.pointer_target(at).0, None);
    assert_eq!(hit(&s, at), None);
}

#[test]
fn a_ray_through_a_sectioned_shell_hits_the_kept_inner_wall_or_the_wall_thickness() {
    let mut s = scene();
    s.part_picking = true;
    let mesh = Arc::make_mut(&mut s.shown[0].body.mesh);
    let inner = cube();
    mesh.positions
        .extend(inner.positions.iter().map(|v| v.map(|c| c * 0.7)));
    for tri in inner.indices.chunks_exact(3) {
        mesh.indices.extend([8 + tri[2], 8 + tri[1], 8 + tri[0]]);
    }
    mesh.face_of.extend(inner.face_of.iter().map(|id| id + 6));
    repack(&mut s.shown[0]);
    cut(&mut s, [0.; 3], axis(2));
    let h = s.pointer_target(window(&s, [1., 2., -7.])).1.unwrap();
    assert_eq!(h.part, Part::Face(7));
    assert!((h.point[2] + 7.).abs() < 1e-10);
    let at = window(&s, [8.5, 0., 0.]);
    assert!(matches!(
        click(&mut s, at).as_slice(),
        [ViewportAction::Pick { id: Some(1), .. }]
    ));
}

#[test]
fn edge_reach_stops_at_the_plane_and_a_cut_away_edge_is_never_offered() {
    let mut s = scene();
    s.part_picking = true;
    cut(&mut s, [0.; 3], axis(0));
    assert_eq!(hit(&s, window(&s, [10., 2., 10.])), None);
    let edge = window(&s, [0., 10., 10.]);
    let h = s.pointer_target(edge + dvec2(3., 0.)).1.unwrap();
    assert_eq!(h.part, Part::Edge(2));
    assert!(h.point[0].abs() < 1e-8);
    assert_eq!(hit(&s, edge + dvec2(7., 0.)), None);
}

#[test]
fn a_removed_piece_of_an_occluding_triangle_reveals_the_edge_behind_it() {
    let mut s = scene();
    s.part_picking = true;
    // Oblique plane removes the near box across the ray to the back box's edge.
    let mut m = IDENTITY;
    m[0][3] = 7.;
    m[2][3] = 25.;
    show(&mut s, 2, cube(), m);
    let at = window(&s, [10., 0., 10.]);
    assert_eq!(s.pointer_target(at).1.unwrap().body, 2);
    cut(&mut s, [10., 0., 10.5], [1., 0., 1.]);
    let h = s.pointer_target(at).1.unwrap();
    assert_eq!((h.body, h.part), (1, Part::Edge(1)));
}

#[test]
fn each_display_mode_draws_its_faces_outlines_and_body_colours() {
    let mut s = scene();
    s.shown[0].body.color = [255, 128, 0];
    assert_eq!(s.display, Display::ShadedEdges);
    for (display, fill, outlines, silhouette) in [
        (Display::ShadedEdges, true, true, false),
        (Display::Shaded, true, false, false),
        (Display::Wireframe, false, true, true),
    ] {
        s.display = display;
        let draw = s.body_draw(&s.shown[0].body, &s.body_style(1));
        assert_eq!((draw.fill, draw.outlines, draw.silhouette), (fill, outlines, silhouette));
        assert_eq!(draw.cap, vec4(0.42, 128. / 255. * 0.42, 0., 1.));
        if display == Display::Wireframe {
            assert_eq!(draw.edge, vec4(0.55, 128. / 255. * 0.55, 0., 1.));
            s.hover = Some(1);
            assert_ne!(
                draw.edge,
                s.body_draw(&s.shown[0].body, &s.body_style(1)).edge
            );
            s.selection.push(1);
            assert_ne!(
                draw.edge,
                s.body_draw(&s.shown[0].body, &s.body_style(1)).edge
            );
        } else {
            assert_eq!(draw.edge, s.body_style(1).edge);
        }
    }
}

#[test]
fn changing_or_clearing_the_section_preserves_framing_and_restores_the_original_pick() {
    let mut s = scene();
    s.part_picking = true;
    s.fit_scene(false);
    let before = (s.camera.target, s.camera.distance, s.camera.basis());
    cut(&mut s, [0., 0., -20.], axis(2));
    s.fit_scene(false);
    assert_eq!(
        (s.camera.target, s.camera.distance, s.camera.basis()),
        before
    );
    let at = window(&s, [0.; 3]);
    assert_eq!(s.pointer_target(at).0, None);
    s.change_section(&mut Cx::new(Box::new(|_, _| {})), None);
    assert_eq!(hit(&s, at), Some(Part::Face(0)));
}

#[test]
fn an_oblique_cap_lies_on_the_plane_faces_outward_and_has_the_box_section_area() {
    let mesh = cube();
    let normal = normalize([1., 0., 1.]);
    let plane = Section {
        point: [0.; 3],
        normal,
    }
    .local(&IDENTITY);
    let mut area = 0.;
    for [a, b, c] in section::cap_triangles(&mesh, plane) {
        for p in [a, b, c] {
            assert!(dot(p, normal).abs() < 1e-10);
        }
        let twice_area = dot(cross(sub(b, a), sub(c, a)), normal);
        assert!(twice_area > 0.);
        area += twice_area / 2.;
    }
    assert!((area - 400. * 2f64.sqrt()).abs() < 1e-8);
    let tangent = Section {
        point: [0., 0., 10.],
        normal: axis(2),
    }
    .local(&IDENTITY);
    assert!(section::cap_triangles(&mesh, tangent).is_empty());
}

#[test]
fn a_body_inside_the_section_cannot_draw_or_pick_in_front_of_the_cap() {
    let mut s = scene();
    s.part_picking = true;
    let mut mesh = cube();
    mesh.positions
        .iter_mut()
        .for_each(|p| *p = p.map(|v| v * 0.2));
    mesh.edges
        .iter_mut()
        .flatten()
        .for_each(|p| *p = p.map(|v| v * 0.2));
    mesh.min = [-2.; 3];
    mesh.max = [2.; 3];
    let mut m = IDENTITY;
    m[2][3] = -4.;
    show(&mut s, 2, mesh, m);
    cut(&mut s, [0.; 3], axis(2));
    let at = window(&s, [2., 0., -2.]);
    assert!(matches!(
        click(&mut s, at).as_slice(),
        [ViewportAction::Pick { id: Some(1), .. }]
    ));
    assert!(s.edge_at(at).is_none());
}

#[test]
fn hovering_a_white_body_changes_its_wire_and_its_unlit_cap() {
    let mut s = scene();
    s.display = Display::Wireframe;
    s.shown[0].body.color = [255; 3];
    let ordinary = s.body_draw(&s.shown[0].body, &s.body_style(1));
    s.hover = Some(1);
    let hovered = s.body_draw(&s.shown[0].body, &s.body_style(1));
    assert_ne!(ordinary.edge, hovered.edge);
    assert_ne!(ordinary.cap, hovered.cap);
}

#[test]
fn a_face_on_the_section_plane_keeps_its_identity_under_oblique_rays() {
    let mut s = scene();
    s.part_picking = true;
    s.camera.set_standard(StandardView::Isometric);
    cut(&mut s, [0., 0., 10.], axis(2));
    for x in -7..8 {
        for y in -7..8 {
            let at = window(&s, [x as f64, y as f64, 10.]);
            assert_eq!(hit(&s, at), Some(Part::Face(0)), "at {x}, {y}");
        }
    }
}

#[test]
fn a_section_leaves_hover_on_an_unmapped_kept_face_as_it_was() {
    let mut s = scene();
    s.part_picking = true;
    // This mesh supplies only edge IDs. Away from an edge, Select shows no part hover.
    Arc::make_mut(&mut s.shown[0].body.mesh).face_of.clear();
    let at = window(&s, [0., 0., 10.]);
    s.update_hover(at);
    assert_eq!((s.hover, s.hover_part), (None, None));
    cut(&mut s, [5., 0., 0.], axis(0));
    s.update_hover(at);
    assert_eq!((s.hover, s.hover_part), (None, None));
    assert_eq!(s.pointer_target(at).0, Some(1));
}

#[test]
fn the_cut_outline_runs_round_the_cap_on_the_plane_and_is_empty_where_the_plane_misses() {
    let mesh = cube();
    let normal = normalize([1., 0., 1.]);
    let plane = Section { point: [0.; 3], normal }.local(&IDENTITY);
    let segments = section::cut_segments(&mesh, plane);
    assert!(!segments.is_empty());
    let mut perimeter = 0.;
    for [a, b] in &segments {
        assert!(dot(*a, normal).abs() < 1e-10 && dot(*b, normal).abs() < 1e-10);
        perimeter += length(sub(*b, *a));
    }
    // The cut is a 20 x 20 sqrt 2 rectangle.
    assert!((perimeter - 2. * (20. + 20. * 2f64.sqrt())).abs() < 1e-8, "{perimeter}");
    // A plane on a face or past the body cuts nothing.
    for z in [10., 12.] {
        let plane = Section { point: [0., 0., z], normal: axis(2) }.local(&IDENTITY);
        assert!(section::cut_segments(&mesh, plane).is_empty(), "at z {z}");
    }
}

#[test]
fn dragging_the_section_arrow_moves_along_the_plane_normal_without_orbiting() {
    let mut s = scene();
    s.camera.set_standard(StandardView::Isometric);
    cut(&mut s, [0.; 3], axis(2));
    let size = s.handle_size([0.; 3]);
    let at = window(&s, [0., 0., size * 0.8]);
    let finish = window(&s, [0., 0., size * 0.8 + 4.]);
    let camera = s.camera.basis();
    s.pointer_down(at, true, false, false);
    let mut actions = Vec::new();
    s.pointer_up(at, finish, false, true, &mut |action| actions.push(action));
    assert_eq!(s.camera.basis(), camera, "{actions:?}");
    assert!(matches!(actions.as_slice(), [ViewportAction::SectionMoved { by }] if (by - 4.).abs() < 1e-10));
}

#[test]
fn the_visible_object_handle_gets_the_press_where_it_covers_the_section_arrow() {
    let mut s = scene();
    s.selection = vec![1];
    s.camera.set_standard(StandardView::Isometric);
    cut(&mut s, [0.; 3], axis(2));
    let pivot = s.pivot().unwrap();
    let size = s.handle_size(pivot);
    for (tool, fraction) in [(Tool::Move, 0.95), (Tool::Rotate, 1.)] {
        s.tool = tool;
        let at = window(&s, add(pivot, scale(axis(2), size * fraction)));
        assert!(s.section_handle_at(at));
        let object = s.handle_at_pivot(at, pivot).unwrap();
        assert_eq!(s.handle_at(at), Some(object));
    }
}

#[test]
fn a_row_of_thirty_two_bores_only_splits_cap_strips_where_their_own_boundaries_change() {
    let mut mesh = MeshData { min: [-5.,-10.,-80.], max: [5.,10.,80.], ..Default::default() };
    let mut wall = |points: &[[f32; 2]]| {
        for (a,b) in points.iter().zip(points.iter().cycle().skip(1)) {
            let i = mesh.positions.len() as u32;
            mesh.positions.extend([[a[0],-10.,a[1]],[b[0],-10.,b[1]],[b[0],10.,b[1]],[a[0],10.,a[1]]]);
            mesh.indices.extend([i,i+1,i+2,i,i+2,i+3]);
        }
    };
    wall(&[[-5.,-80.],[5.,-80.],[5.,80.],[-5.,80.]]);
    for hole in 0..32 {
        let points: Vec<_> = (0..32).map(|i| {
            let angle = (i as f32 + hole as f32 / 40.) * std::f32::consts::TAU / 32.;
            [2.*angle.cos(), (5*hole) as f32 - 77.5 + 2.*angle.sin()]
        }).collect();
        wall(&points);
    }
    let plane = Section { point: [0.; 3], normal: normalize([0.04,1.,0.02]) }.local(&IDENTITY);
    let outline = section::cut_segments(&mesh, plane);
    let cap = section::cap_triangles(&mesh, plane);
    assert!(cap.len() < 4 * outline.len(), "{} triangles for {} outline segments", cap.len(), outline.len());
    let area: f64 = cap.iter().map(|&[a,b,c]| cross(sub(b,a), sub(c,a))[1].abs()*0.5).sum();
    let bore = 64.*(std::f64::consts::TAU/32.).sin();
    assert!((area - (1600. - 32.*bore)).abs() < 0.01, "{area}");
}

#[test]
fn dragging_keeps_the_last_complete_section_until_the_worker_publishes_the_new_plane() {
    let mut s = scene();
    let mut cx = Cx::new(Box::new(|_, _| {}));
    cut(&mut s, [0.; 3], axis(2));
    let original = s.clip_uniform(1);
    for offset in [2., 4., 6.] {
        s.queue_section_offset(Section { point: [0.,0.,offset], normal: axis(2) });
        assert_eq!(s.clip_uniform(1), original);
        assert_eq!(s.section_center.unwrap()[2], 0.);
    }
    let start = std::time::Instant::now();
    while s.section_center.unwrap()[2] != 6. {
        assert!(start.elapsed() < crate::GATE_WAIT, "final offset was never published");
        s.receive_section(&mut cx);
        std::thread::yield_now();
    }
    assert_eq!(s.clip_uniform(1).w, -6.);
    s.queue_section_offset(Section { point: [0.;3], normal: axis(2) });
    s.change_section(&mut cx, None);
    assert!(s.sections.is_empty() && s.section_scene.is_empty());
}

#[test]
fn large_sections_turn_and_drag_without_scanning_triangles_in_the_callback() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let mut s = scene();
    s.shown.clear();
    show(&mut s, 1, cube_grid(64, 16), IDENTITY);
    let on = Section { point: [0.; 3], normal: axis(0) };
    let turned = Section { point: [0., 2., 0.], normal: axis(1) };
    let dragged = Section { point: [0., 4., 0.], ..turned };
    let count = crate::view::section::CUTS.get();
    let accept = |s: &mut State, cx: &mut Cx, section: Section| {
        let deadline = std::time::Instant::now() + crate::GATE_WAIT;
        while s.sections.get(&1).map(|cut| cut.section) != Some(section) {
            assert!(std::time::Instant::now() < deadline, "waiting for {section:?} cap");
            s.receive_section(cx);
            std::thread::yield_now();
        }
        let cut = &s.sections[&1];
        assert!(Arc::ptr_eq(&cut.mesh, &s.shown[0].body.mesh));
        assert!(!cut.triangles.is_empty());
        assert!(cut.triangles.iter().flatten().all(|p| cut.plane.distance(*p).abs() < 1e-8));
    };
    s.change_section(&mut cx, Some(on));
    assert!(s.sections.is_empty());
    accept(&mut s, &mut cx, on);
    s.queue_section_offset(Section { point: [3., 0., 0.], ..on });
    s.change_section(&mut cx, Some(turned));
    assert!(s.sections.is_empty(), "the previous orientation is still pickable");
    accept(&mut s, &mut cx, turned);
    s.queue_section_offset(dragged);
    assert_eq!(s.sections[&1].section, turned);
    accept(&mut s, &mut cx, dragged);
    assert_eq!(crate::view::section::CUTS.get(), count);
}

#[test]
fn select_other_lists_only_retained_geometry_and_never_offers_a_section_cap_as_a_body_face() {
    let mut s = scene();
    cut(&mut s, [0.;3], axis(2));
    let at = window(&s,[0.,0.,0.]);
    for display in [Display::ShadedEdges,Display::Wireframe] {
        s.display = display;
        let hits = s.other_parts(at);
        assert_eq!(hits.iter().map(|h|h.part).collect::<Vec<_>>(),[Part::Face(1)]);
        assert_eq!(hits[0].point,[0.,0.,-10.]);
    }
}

#[test]
fn coincident_screen_edges_keep_their_depth_order_and_the_nearer_edge_wins_a_wireframe_click() {
    let mut s=scene();
    s.part_picking = true;
    s.display = Display::Wireframe;
    let at=window(&s,[10.,1.,10.]);
    let edges:Vec<_>=s.other_parts(at).into_iter().filter(|h| matches!(h.part,Part::Edge(_))).collect();
    assert_eq!(edges.iter().map(|h|h.part).collect::<Vec<_>>(),[Part::Edge(1),Part::Edge(5)]);
    assert_eq!(s.pointer_target(at).1.unwrap().part,edges[0].part);
    assert!(s.other_parts(window(&s,[70.,70.,0.])).is_empty());
}
