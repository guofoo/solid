use super::*;

fn planes() -> [SketchPlane; 4] {
    let tilted = normalize([1., 2., 3.]);
    let (u, v) = plane_basis(tilted);
    [
        SketchPlane {
            origin: [0.; 3],
            u: axis(0),
            v: axis(1),
        },
        SketchPlane {
            origin: [0.; 3],
            u: axis(0),
            v: scale(axis(2), -1.),
        },
        SketchPlane {
            origin: [0.; 3],
            u: axis(2),
            v: axis(1),
        },
        SketchPlane {
            origin: [51., -72., 38.],
            u,
            v,
        },
    ]
}

fn viewport() -> State {
    let mut state = State::default();
    state.rect.pos = dvec2(231., 41.);
    state.rect.size = dvec2(838., 738.);
    state
}

fn window(s: &State, world: V3) -> Vec2d {
    let [x, y] = s.to_window(world).unwrap();
    dvec2(x, y)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} differs from {b}");
}

#[test]
fn a_pointer_round_trips_through_each_base_plane_and_a_shifted_tilted_plane() {
    for plane in planes() {
        let mut s = viewport();
        s.enter_sketch(plane);
        s.camera.orbit(19., -14.);
        s.camera.pan(12., 7., s.rect.size.y);
        let p = add(plane.origin, add(scale(plane.u, 31.25), scale(plane.v, -17.75)));
        let hit = s.sketch_hit(window(&s, p), true).unwrap();
        close(hit.point[0], 31.25);
        close(hit.point[1], -17.75);
        close(length(sub(plane.world(hit.point), p)), 0.);
    }
}

#[test]
fn entering_faces_each_base_plane_with_u_right_and_v_up_and_leaving_restores_the_camera() {
    let mut s = viewport();
    s.camera.pan(12., -41., s.rect.size.y);
    s.camera.fov_y = 44.;
    let saved = s.camera.clone();
    for plane in planes() {
        s.enter_sketch(plane);
        let (_, _, forward) = s.camera.basis();
        close(dot(forward, cross(plane.u, plane.v)), -1.);
        let center = window(&s, plane.origin);
        if plane.origin == [0.; 3] {
            let right = window(&s, add(plane.origin, plane.u));
            let up = window(&s, add(plane.origin, plane.v));
            assert!(right.x > center.x && up.y < center.y);
            close(right.y, center.y);
            close(up.x, center.x);
        }
        close(length(sub(s.camera.target, plane.origin)), 0.);
        close(
            s.camera.units_per_point(s.camera.distance, s.rect.size.y) * s.rect.size.y,
            200.,
        );
        s.camera.pan(-21., 17., s.rect.size.y);
        s.camera.zoom(0.31);
        s.camera.orbit(25., 32.);
        s.leave_sketch();
        assert_eq!(s.camera.target, saved.target);
        assert_eq!(
            (s.camera.yaw, s.camera.pitch, s.camera.distance, s.camera.fov_y),
            (saved.yaw, saved.pitch, saved.distance, saved.fov_y)
        );
        assert!(s.sketch.is_none());
    }
}

#[test]
fn the_ground_grid_and_both_full_length_axes_land_on_the_sketch_plane() {
    for plane in planes() {
        let m = plane.grid_matrix();
        for [x, y] in [[0., 0.], [300., 0.], [-300., 0.], [0., 300.], [0., -300.], [10., 50.]] {
            let expected = add(plane.origin, add(scale(plane.u, x), scale(plane.v, y)));
            close(length(sub(apply(&m, [x, 0., y]), expected)), 0.);
        }
    }
}

#[test]
fn the_nearest_point_within_eight_layout_points_beats_the_grid_even_with_alt() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    s.camera.orbit(12., 100.);
    let p = plane.world([1.3, 2.6]);
    let at = window(&s, p);
    let inside = at + dvec2(0., 7.99);
    let outside = at + dvec2(0., 8.01);
    let farther = s.sketch_hit(inside, true).unwrap().point;
    s.sketch.as_mut().unwrap().points = vec![farther, [1.3, 2.6]];
    for alt in [true, false] {
        let hit = s.sketch_hit(at + dvec2(0., 3.), alt).unwrap();
        assert_eq!((hit.snap, hit.point), (Snap::Point(1), [1.3, 2.6]));
    }
    s.sketch.as_mut().unwrap().points.truncate(1);
    assert_eq!(s.sketch_hit(at, false).unwrap().snap, Snap::Point(0));
    s.sketch.as_mut().unwrap().points = vec![[1.3, 2.6]];
    assert_eq!(s.sketch_hit(outside, false).unwrap().snap, Snap::Grid);
    s.sketch.as_mut().unwrap().points.clear();
    let grid = s.sketch_hit(at, false).unwrap();
    assert_eq!((grid.point, grid.snap), ([1., 3.], Snap::Grid));
    let raw = s.sketch_hit(at, true).unwrap();
    assert_eq!(raw.snap, Snap::Free);
    close(raw.point[0], 1.3);
    close(raw.point[1], 2.6);
}

#[test]
fn reach_spans_eight_layout_points_at_both_zoom_levels() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    for factor in [1., 0.3] {
        s.camera.zoom(factor);
        let at = window(&s, plane.world([13., -8.]));
        let hit = s.sketch_hit(at, true).unwrap();
        let edge = window(&s, plane.world([13. + hit.reach, -8.]));
        close(edge.x - at.x, 8.);
    }
}

#[test]
fn an_edge_on_or_backward_ray_reports_neither_a_hover_nor_a_click() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    for target in [[0., 0., 0.], [0., 0., 500.]] {
        s.camera.target = target;
        s.camera.set_standard(if target[2] == 0. {
            StandardView::Right
        } else {
            StandardView::Back
        });
        let at = window(&s, target);
        assert!(s.sketch_hover(at, false).is_none());
        s.pointer_down(at, true, false, false);
        s.pointer_up(at, at, false, true, &mut |_| panic!("a miss emitted an action"));
    }
}

#[test]
fn a_primary_sketch_click_reports_the_hover_point_and_shift_and_other_buttons_do_not_click() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    let at = window(&s, plane.world([10.4, 20.6]));
    let Some(ViewportAction::SketchHover { point, snap, reach }) = s.sketch_hover(at, false) else {
        panic!("missing hover")
    };
    assert_eq!((point, snap), ([10., 21.], Snap::Grid));
    let mut actions = Vec::new();
    for (primary, pan) in [(true, false), (false, false), (false, true)] {
        s.pointer_down(at, primary, true, pan);
        s.pointer_up(at, at, false, true, &mut |a| actions.push(a));
    }
    assert!(
        matches!(actions.as_slice(), [ViewportAction::SketchClick {point: p, snap: Snap::Grid, reach: r, additive: true, double: false, ..},
            ViewportAction::Context { at: menu, body: None, hit: None }] if *p == point && *r == reach && *menu == at)
    );
}

#[test]
fn a_sketch_drag_only_navigates_and_move_and_rotate_handles_cannot_be_grabbed() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    for (tool, handle) in [(Tool::Move, Handle::Arrow(0)), (Tool::Rotate, Handle::Ring(2))] {
        s.tool = tool;
        let size = s.handle_size(plane.origin);
        let at = window(&s, scale(axis(0), size));
        assert!(!s.handle_visible(handle, plane.origin, size));
        assert_eq!(s.handle_at_pivot(at, plane.origin), None);
        for (shift, message) in [(false, "Orbited view"), (true, "Panned view")] {
            s.pointer_down(at, true, shift, false);
            let mut actions = Vec::new();
            s.pointer_up(at, at + dvec2(9., 5.), false, true, &mut |a| actions.push(a));
            assert!(matches!(actions.as_slice(), [ViewportAction::Navigated(m)] if *m == message));
        }
    }
}

#[test]
fn an_ordinary_click_still_reports_a_pick() {
    let mut s = viewport();
    let at = window(&s, s.camera.target);
    s.pointer_down(at, true, true, false);
    let mut actions = Vec::new();
    s.pointer_up(at, at, false, true, &mut |a| actions.push(a));
    assert!(matches!(
        actions.as_slice(),
        [ViewportAction::Pick {
            id: None,
            additive: true
        }]
    ));
}

fn sketch(look: SketchLook) -> SceneSketch {
    let mut matrix = IDENTITY;
    matrix[0][3] = 50.;
    SceneSketch {
        id: 1,
        points: Arc::default(),
        lines: Arc::new(vec![[[1.; 3], [2.; 3]]]),
        fill_positions: Arc::new(vec![[3.; 3], [4.; 3], [5.; 3]]),
        fill_indices: Arc::new(vec![0, 1, 2]),
        matrix,
        look,
    }
}

#[test]
fn fit_uses_placed_active_geometry_only_when_empty_and_entry_frames_it_with_bodies() {
    let active = sketch(SketchLook::Active);
    let idle = sketch(SketchLook::Idle);
    let preview = sketch(SketchLook::Preview);
    let body = [0.; 3];
    assert_eq!(
        framing_bounds([body].into_iter(), [&active].into_iter(), false),
        Some((body, body))
    );
    assert_eq!(
        framing_bounds([body].into_iter(), [&active].into_iter(), true),
        Some((body, [55., 5., 5.]))
    );
    assert_eq!(
        framing_bounds([].into_iter(), [&active].into_iter(), false),
        Some(([51., 1., 1.], [55., 5., 5.]))
    );
    assert_eq!(
        framing_bounds([].into_iter(), [&idle, &preview].into_iter(), true),
        None
    );
}

#[test]
fn only_a_changed_geometry_arc_invalidates_its_buffer() {
    let a = sketch(SketchLook::Active);
    let mut b = a.clone();
    b.look = SketchLook::Idle;
    b.matrix = IDENTITY;
    b.id += 1;
    assert!(a.same_lines(&b) && a.same_fill(&b));
    b.lines = Arc::new((*b.lines).clone());
    assert!(!a.same_lines(&b) && a.same_fill(&b));
    b.lines = a.lines.clone();
    b.fill_positions = Arc::new((*b.fill_positions).clone());
    assert!(a.same_lines(&b) && !a.same_fill(&b));
    b.fill_positions = a.fill_positions.clone();
    b.fill_indices = Arc::new((*b.fill_indices).clone());
    assert!(!a.same_fill(&b));
}

#[test]
fn the_active_outline_is_wider_and_more_opaque_and_preview_has_no_fill() {
    let (_, idle_width, idle_alpha) = SketchLook::Idle.style();
    let (_, active_width, active_alpha) = SketchLook::Active.style();
    let (_, preview_width, preview_alpha) = SketchLook::Preview.style();
    assert!(active_width > idle_width);
    // The picked outline is drawn over the active one: narrower, the active line showed at its sides.
    assert!(preview_width > active_width);
    assert!(0. < idle_alpha && idle_alpha < active_alpha && active_alpha < 1.);
    assert_eq!(preview_alpha, 0.);
}

#[test]
fn the_snap_cross_stays_centered_and_screen_sized_and_changes_colour_at_a_point() {
    let mut s = viewport();
    let plane = planes()[3];
    s.enter_sketch(plane);
    let point = [12.7, -4.3];
    for factor in [1., 0.45] {
        s.camera.orbit(17., -12.);
        s.camera.zoom(factor);
        let center = window(&s, plane.world(point));
        let m = s.cross_matrix(plane.world(point));
        let horizontal = window(&s, apply(&m, [1., 0., 0.]));
        let vertical = window(&s, apply(&m, [0., 1., 0.]));
        close(horizontal.x - center.x, 5.);
        close(horizontal.y, center.y);
        close(vertical.y - center.y, -5.);
        close(vertical.x, center.x);
    }
    assert_eq!(cross_color(Snap::Grid), cross_color(Snap::Free));
    assert_ne!(cross_color(Snap::Grid), cross_color(Snap::Point(0)));
}

#[test]
fn sketch_axes_use_the_full_x_and_z_grid_lines_in_x_and_y_colours() {
    assert_eq!(grid_axes(true), &[(0, 0), (2, 1)]);
    assert_eq!(grid_axes(false), &[(0, 0), (1, 1), (2, 2)]);
}

#[test]
fn an_oblique_reach_includes_the_longer_of_the_eight_point_screen_offsets() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    s.camera.orbit(0., -95.);
    let at = window(&s, plane.world([20., 9.]));
    let raw = s.sketch_hit(at, true).unwrap();
    let offsets = [dvec2(8., 0.), dvec2(-8., 0.), dvec2(0., 8.), dvec2(0., -8.)];
    let span = offsets
        .into_iter()
        .map(|offset| {
            let p = s.sketch_hit(at + offset, true).unwrap().point;
            (p[0] - raw.point[0]).hypot(p[1] - raw.point[1])
        })
        .fold(0., f64::max);
    close(raw.reach, span);
}

#[test]
fn the_active_plane_and_preview_remain_visible_through_the_body_being_edited() {
    // Normalized Metal depth of a plane behind the front face of its extrusion.
    let face = 0.9;
    let plane = 0.98;
    let active = plane * SketchLook::Active.depth_factor(true);
    let preview = plane * SketchLook::Preview.depth_factor(true);
    assert!(preview < active && active < face);
    assert_eq!(SketchLook::Idle.depth_factor(true), 1.);
    assert_eq!(SketchLook::Active.depth_factor(false), 1.);
}

#[test]
fn labels_on_three_base_planes_and_a_tilted_plane_follow_the_camera() {
    for plane in planes() {
        let mut s = viewport();
        s.enter_sketch(plane);
        let at = plane.world([11., -17.]);
        for _ in 0..2 {
            let center = s.label_center(at).expect("label centre inside the view");
            // The independent inverse mapping must land on the original point in the plane.
            let p = plane.intersect(s.ray_at(center)).unwrap();
            close(p[0], 11.);
            close(p[1], -17.);
            s.camera.orbit(17., 12.);
            s.camera.pan(-25., 6., s.rect.size.y);
            s.camera.zoom(0.7);
        }
    }
}

#[test]
fn labels_behind_the_eye_or_beyond_the_view_are_omitted() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    assert!(s.label_center(plane.origin).is_some());
    for point in [
        [0., 0., 9999.],
        [1e4, 0., 0.],
        [0., -1e4, 0.],
        [0., 0., -1e6],
    ] {
        assert!(s.label_center(point).is_none(), "{point:?}");
    }
}

#[test]
fn a_plate_centres_and_pads_the_measured_text() {
    let plate = labels::plate_rect(dvec2(100., 90.), dvec2(26., 12.));
    assert_eq!(plate, rect(84., 82., 32., 16.));
}

#[test]
fn a_primary_click_emits_only_the_topmost_label_and_respects_the_plate_edges() {
    for sketching in [false, true] {
        let mut s = viewport();
        s.part_picking = true;
        s.label_picking = true;
        if sketching {
            s.enter_sketch(planes()[0]);
        }
        let at = window(&s, s.camera.target);
        s.label_plates = vec![
            (11, labels::plate_rect(at, dvec2(50., 12.))),
            (22, labels::plate_rect(at, dvec2(20., 12.))),
        ];
        for (dx, id) in [(0., 22), (23., 11)] {
            let pos = at + dvec2(dx, 0.);
            s.pointer_down(pos, true, true, false);
            let mut actions = vec![];
            s.pointer_up(pos, pos, false, true, &mut |a| actions.push(a));
            assert!(
                matches!(actions.as_slice(), [ViewportAction::LabelClick {id: hit, additive: true, plane_hit}] if *hit == id && plane_hit.is_some() == sketching)
            );
        }
        assert!(s.label_at(at + dvec2(29., 0.)).is_none());
        s.pointer_down(at, false, false, false);
        s.pointer_up(at, at, false, true, &mut |a| {
            assert!(!matches!(a, ViewportAction::LabelClick { .. }))
        });
    }
}

#[test]
fn placed_points_draw_one_five_point_square_each_at_both_zooms() {
    let mut s = viewport();
    let mut sk = sketch(SketchLook::Active);
    assert_eq!(s.point_squares(&sk).count(), 0);
    sk.points = Arc::new(vec![[2., 7., -6.], [-9., 3., 8.]]);
    for zoom in [1., 0.7] {
        s.camera.zoom(zoom);
        let squares: Vec<_> = s.point_squares(&sk).collect();
        assert_eq!(squares.len(), 2);
        for (m, p) in squares.iter().zip(sk.points.iter()) {
            let center = window(&s, apply(&sk.matrix, p.map(f64::from)));
            for x in [-0.5, 0.5] {
                for y in [-0.5, 0.5] {
                    let corner = window(&s, apply(m, [x, y, 0.]));
                    close(corner.x, center.x + 5. * x);
                    close(corner.y, center.y - 5. * y);
                }
            }
        }
    }
}

#[test]
fn defined_geometry_is_dark_and_active_sized_and_guides_are_thin_grey_and_unfilled() {
    let (_, active_width, active_alpha) = SketchLook::Active.style();
    let (ink, width, alpha) = SketchLook::Defined.style();
    assert!(ink.x.max(ink.y).max(ink.z) < 0.2 && ink.w == 1.);
    assert_eq!((width, alpha), (active_width, active_alpha));
    let (grey, thin, fill) = SketchLook::Guide.style();
    assert!(grey.x > 0.45 && grey.x < 0.8 && grey.x == grey.y && grey.y == grey.z);
    assert!(0. < thin && thin < active_width);
    assert_eq!(fill, 0.);
    let (construction, stroke, _) = SketchLook::Construction.style();
    assert!(construction.x < grey.x && construction.x == construction.y && construction.y == construction.z);
    assert!(stroke > thin);
    assert!(SketchLook::Construction.depth_factor(true) < SketchLook::Guide.depth_factor(true));
    for look in [SketchLook::Construction, SketchLook::PickedConstruction] {
        assert!(look.dash_period() > 0.);
    }
    assert_eq!(SketchLook::Guide.dash_period(), 0.);
    assert_eq!(SketchLook::PickedConstruction.style().0, SketchLook::Preview.style().0);
}

fn point_drag_scene() -> (State, Vec2d) {
    let mut s = viewport();
    s.enter_sketch(planes()[0]);
    s.sketch.as_mut().unwrap().points = vec![[1.3, 2.6], [23., 11.]];
    let at = window(&s, planes()[0].world([1.3, 2.6]));
    (s, at)
}

#[test]
fn dragging_a_point_begins_once_skips_itself_snaps_to_others_and_ends_without_orbiting() {
    let (mut s, at) = point_drag_scene();
    s.point_dragging = true;
    let cam = s.camera.clone();
    let other = window(&s, planes()[0].world([23., 11.]));
    let mut actions = vec![];
    let mut emit = |a| actions.push(a);
    s.pointer_down(at, true, false, false);
    let first = at + dvec2(5., 0.);
    let raw = planes()[0].intersect(s.ray_at(first)).unwrap();
    s.pointer_move(at, first, true, &mut emit);
    s.pointer_move(at, first, false, &mut emit);
    s.pointer_move(at, other, true, &mut emit);
    s.pointer_up(at, other, true, true, &mut emit);
    assert!(
        matches!(actions.as_slice(), [
        ViewportAction::SketchDragBegin {index: 0},
        ViewportAction::SketchDrag {point: a, snap: Snap::Free, reach},
        ViewportAction::SketchDrag {point: b, snap: Snap::Grid, ..},
        ViewportAction::SketchDrag {point: [23., 11.], snap: Snap::Point(1), ..},
        ViewportAction::SketchDragEnd
    ] if *a == raw && *b == raw.map(f64::round) && *reach > 0.),
        "{actions:?}"
    );
    assert_eq!(
        (
            s.camera.target,
            s.camera.yaw,
            s.camera.pitch,
            s.camera.distance
        ),
        (cam.target, cam.yaw, cam.pitch, cam.distance)
    );
}

#[test]
fn a_drag_orbits_if_point_dragging_is_off_the_press_misses_or_the_button_is_middle() {
    for (enabled, primary, offset) in [(false, true, 0.), (true, true, 8.01), (true, false, 0.)] {
        let (mut s, at) = point_drag_scene();
        assert!(!s.point_dragging);
        s.point_dragging = enabled;
        let start = at + dvec2(offset, 0.);
        let yaw = s.camera.yaw;
        s.pointer_down(start, primary, false, false);
        let mut actions = vec![];
        s.pointer_up(start, start + dvec2(9., 2.), false, true, &mut |a| {
            actions.push(a)
        });
        assert!(matches!(
            actions.as_slice(),
            [ViewportAction::Navigated("Orbited view")]
        ));
        assert_ne!(s.camera.yaw, yaw);
    }
}

#[test]
fn releasing_a_draggable_point_below_threshold_is_still_a_sketch_click() {
    let (mut s, at) = point_drag_scene();
    s.point_dragging = true;
    s.pointer_down(at, true, true, false);
    let mut actions = vec![];
    s.pointer_up(at, at + dvec2(2., 1.), false, true, &mut |a| {
        actions.push(a)
    });
    assert!(matches!(
        actions.as_slice(),
        [ViewportAction::SketchClick {
            point: [1.3, 2.6],
            snap: Snap::Point(0),
            additive: true,
            ..
        }]
    ));
}

#[test]
fn escape_restores_the_original_point_even_after_a_refresh_and_swallows_the_release() {
    let (mut s, at) = point_drag_scene();
    s.point_dragging = true;
    let start = at + dvec2(7.99, 0.);
    let end = start + dvec2(12., 0.);
    s.pointer_down(start, true, false, false);
    let mut actions = vec![];
    s.pointer_move(start, end, false, &mut |a| actions.push(a));
    assert!(matches!(
        actions.first(),
        Some(ViewportAction::SketchDragBegin { index: 0 })
    ));
    s.sketch.as_mut().unwrap().points[0] = [2., 3.];
    actions.clear();
    s.cancel_point_drag(&mut |a| actions.push(a));
    s.pointer_up(start, end, false, true, &mut |a| actions.push(a));
    assert!(matches!(
        actions.as_slice(),
        [
            ViewportAction::SketchDrag {
                point: [1.3, 2.6],
                snap: Snap::Free,
                ..
            },
            ViewportAction::SketchDragEnd
        ]
    ));
}

#[test]
fn fit_includes_defined_points_of_the_active_sketch_and_ignores_guides() {
    let mut defined = sketch(SketchLook::Defined);
    defined.points = Arc::new(vec![[22., 30., 40.]]);
    let mut guide = sketch(SketchLook::Guide);
    guide.matrix[0][3] = 30000.;
    assert_eq!(
        framing_bounds([].into_iter(), [&defined, &guide].into_iter(), true),
        Some(([51., 1., 1.], [72., 30., 40.]))
    );
}

#[test]
fn dimensions_use_normal_dark_text_relations_are_smaller_and_picked_text_is_orange() {
    let (ink, scale) = LabelLook::Dimension.style();
    assert!(ink.x.max(ink.y).max(ink.z) < 0.3 && scale == 1.);
    let (quiet, smaller) = LabelLook::Relation.style();
    assert!(quiet.x > ink.x && quiet.x < 0.65 && smaller < scale && smaller > 0.);
    assert_eq!(LabelLook::Picked.style(), (vec4(1., 0.30, 0.025, 1.), 1.));
}

#[test]
fn the_release_supplies_a_final_position_or_changed_alt_before_ending_the_drag() {
    for change_alt in [false, true] {
        let (mut s, start) = point_drag_scene();
        s.point_dragging = true;
        let moved = start + dvec2(17., 0.);
        let end = if change_alt {
            moved
        } else {
            moved + dvec2(9., 3.)
        };
        s.pointer_down(start, true, false, false);
        s.pointer_move(start, moved, false, &mut |_| {});
        let expected = s.sketch_hit(end, change_alt).unwrap();
        let mut actions = vec![];
        s.pointer_up(start, end, change_alt, true, &mut |a| actions.push(a));
        assert!(
            matches!(actions.as_slice(), [ViewportAction::SketchDrag {point, snap, reach},
            ViewportAction::SketchDragEnd] if *point == expected.point && *snap == expected.snap && *reach == expected.reach)
        );
    }
}

#[test]
fn a_pick_can_measure_reach_from_the_pointer_before_grid_or_foreign_point_snapping() {
    let (mut s, _) = point_drag_scene();
    for target in [[1.4, 2.7], [13.4, 16.7]] {
        let at = window(&s, planes()[0].world(target));
        s.pointer_down(at, true, false, false);
        let mut clicks = vec![];
        s.pointer_up(at, at, false, true, &mut |action| clicks.push(action));
        assert!(matches!(&clicks[..],[ViewportAction::SketchClick{point,..}] if *point!=target));
        let p = s.unsnapped_sketch_pointer().unwrap();
        close(p[0], target[0]);
        close(p[1], target[1]);
    }
}

#[test]
fn free_placement_with_alt_reports_the_raw_click_even_inside_a_point_snap() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    let p = [1.3, 2.6];
    let mouse = window(&s, plane.world(p)) + dvec2(3., 0.);
    let raw = s.sketch_hit(mouse, true).unwrap().point;
    s.sketch.as_mut().unwrap().points = vec![p];
    s.free_placement = true;
    assert_eq!(s.sketch_hit(mouse, false).unwrap().snap, Snap::Point(0));
    let free = s.sketch_hit(mouse, true).unwrap();
    assert_eq!((free.snap, free.point), (Snap::Free, raw));
    s.pointer_down(mouse, true, false, false);
    let mut actions = vec![];
    s.pointer_up(mouse, mouse, true, true, &mut |a| actions.push(a));
    assert!(actions.iter().any(|a| matches!(a, ViewportAction::SketchClick { point, snap: Snap::Free, .. } if *point == raw)));
}

#[test]
fn a_sketch_click_over_a_label_is_a_drawing_click_by_default() {
    let mut s = viewport();
    s.enter_sketch(planes()[0]);
    let at = window(&s, s.camera.target);
    s.label_plates = vec![(11, labels::plate_rect(at, dvec2(50., 12.)))];
    s.pointer_down(at, true, false, false);
    let mut actions = Vec::new();
    s.pointer_up(at, at, false, true, &mut |a| actions.push(a));
    assert!(matches!(actions.as_slice(), [ViewportAction::SketchClick { .. }]));
}

#[test]
fn fit_frames_finished_sketches_in_an_empty_scene() {
    let idle = sketch(SketchLook::Idle);
    assert_eq!(framing_bounds([].into_iter(), [&idle].into_iter(), false),
        Some(([51., 1., 1.], [55., 5., 5.])));
}

#[test]
fn fit_in_a_bodyless_scene_includes_a_finished_centreline_drawn_as_a_guide() {
    let mut guide = sketch(SketchLook::Guide);
    guide.fill_indices = Arc::default();
    guide.fill_positions = Arc::default();
    assert_eq!(framing_bounds([].into_iter(), [&guide].into_iter(), false),
        Some(([51., 1., 1.], [52., 2., 2.])));
}

#[test]
fn alt_drag_in_pick_passes_a_nearby_point_without_snapping() {
    let (mut s, start) = point_drag_scene();
    s.point_dragging = true;
    s.free_placement = true;
    s.pointer_down(start, true, false, false);
    let near = window(&s, planes()[0].world([23., 11.])) + dvec2(2., 0.);
    assert_eq!(s.sketch_hit(near, false).unwrap().snap, Snap::Point(1));
    let mut actions = vec![];
    s.pointer_move(start, near, true, &mut |action| actions.push(action));
    assert!(matches!(actions.as_slice(), [ViewportAction::SketchDragBegin { index: 0 },
        ViewportAction::SketchDrag { snap: Snap::Free, point, .. }] if *point != [23., 11.]), "{actions:?}");
    assert!(matches!(s.sketch_hit(near, true).unwrap().snap, Snap::Free));
}

#[test]
fn an_active_sketch_ignores_late_body_framing_after_its_first_layout() {
    let mut s = viewport();
    s.enter_sketch(planes()[0]);
    s.fit_pending = true;
    assert!(!s.should_frame_layout(true, true));
    s.fit_sketch_on_layout = true;
    assert!(s.should_frame_layout(false, false));
    s.leave_sketch();
    assert!(s.should_frame_layout(true, true));
}

#[test]
fn entering_a_sketch_keeps_its_plane_in_place_and_aligns_points_above_and_below_it() {
    let mut s = viewport();
    let plane = planes()[1];
    let mut cx = Cx::new(Box::new(|_, _| {}));
    s.shown.push(Shown {
        body: SceneBody {
            id: 1, color: [0; 3], matrix: IDENTITY,
            mesh: Arc::new(MeshData { min: [-40., -10., -30.], max: [50., 4., 30.], ..Default::default() }),
        },
        render: Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx)),
    });
    s.enter_sketch(plane);
    let p = plane.world([20., -9.]);
    let at = window(&s, p);
    let (right, up, forward) = s.camera.basis();
    let from_eye = sub(p, s.camera.eye());
    let height = dot(from_eye, forward) * (s.camera.fov_y.to_radians() * 0.5).tan();
    let ndc = [dot(from_eye, right) / (height * s.aspect()), dot(from_eye, up) / height];
    assert_eq!([at.x, at.y], s.window_xy(ndc));
    close((window(&s, add(p, [0., -4., 0.])) - at).length(), 0.);
    close((window(&s, add(p, [0., 4., 0.])) - at).length(), 0.);
}

#[test]
fn orbit_keeps_parallel_rays_and_finishing_restores_the_model_projection() {
    let mut s = viewport();
    s.model_camera_mut().toggle_perspective();
    let at = s.rect.pos + s.rect.size * 0.5;
    s.enter_sketch(planes()[1]);
    s.camera.orbit(25., -37.);
    let (first_origin, first_direction) = s.ray_at(at);
    let (second_origin, second_direction) = s.ray_at(at + dvec2(48., 18.));
    assert_ne!(first_origin, second_origin);
    assert_eq!(first_direction, second_direction);
    s.leave_sketch();
    let (first_origin, first_direction) = s.ray_at(at);
    let (second_origin, second_direction) = s.ray_at(at + dvec2(48., 18.));
    assert_eq!(first_origin, second_origin);
    assert_ne!(first_direction, second_direction);
    s.enter_sketch(planes()[1]);
    assert!(!s.model_camera_mut().toggle_perspective());
    assert!(!s.camera.perspective());
    s.leave_sketch();
    assert!(!s.camera.perspective());
}

#[test]
fn zooming_into_an_offset_face_sketch_keeps_its_plane_in_front_of_the_pointer_ray() {
    let mut s = viewport();
    let mut plane = planes()[0];
    plane.origin[2] = 50.;
    s.enter_sketch(plane);
    s.camera.target[2] = 0.;
    s.camera.align_parallel_scale(plane.origin);
    let center = window(&s, plane.origin);
    s.camera.zoom(0.01);
    assert!(s.sketch_plane_hit(center).is_some());
    assert_eq!(window(&s, plane.origin), center);
}

#[test]
fn sketch_wheel_keeps_an_off_centre_point_under_the_pointer_at_any_view_angle() {
    for orbit in [false, true] {
        let mut state = viewport();
        let mut plane = planes()[0];
        plane.origin[2] = 50.;
        state.enter_sketch(plane);
        if orbit { state.camera.orbit(21., -36.); }
        let position = plane.world([24., 15.]);
        let cursor = window(&state, position);
        for factor in [0.4, 2., 0.25, 1.5] {
            state.zoom_at_pointer(factor, cursor);
            assert!((window(&state, position) - cursor).length() < 1e-7);
            let (point, _) = state.sketch_plane_hit(cursor).unwrap();
            assert!((point[0] - 24.).hypot(point[1] - 15.) < 1e-7);
        }
    }
}

#[test]
fn sketch_pick_preserves_the_release_cursor_and_works_even_when_the_plane_is_edge_on() {
    let mut s = viewport();
    s.enter_sketch(planes()[0]);
    s.point_dragging = true;
    s.label_picking = true;
    let at = window(&s, s.sketch.as_ref().unwrap().plane.origin);
    for view in [StandardView::Front, StandardView::Top] {
        s.camera.set_standard(view);
        s.pointer_down(at, true, false, false);
        let mut actions = vec![];
        s.pointer_up(at, at, true, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::SketchPick { at: p, label: None, additive: false, .. }] if *p == [at.x, at.y]));
        assert_eq!(s.sketch.as_ref().unwrap().pointer, Some((at, true)));
    }
}

#[test]
fn sketch_label_gestures_keep_the_label_and_double_click_in_the_pick_action() {
    let mut s = viewport();
    s.enter_sketch(planes()[0]);
    s.label_picking = true;
    s.point_dragging = true;
    let at = window(&s, s.sketch.as_ref().unwrap().plane.origin);
    s.label_plates.push((42, Rect { pos: at - dvec2(15., 6.), size: dvec2(30., 12.) }));
    for second in [false, true] {
        if second { s.label_plates.clear(); }
        s.pointer_tap_down(at, true, false, false, second);
        let mut actions = vec![];
        s.pointer_up(at, at, true, true, &mut |action| actions.push(action));
        assert!(matches!(actions.as_slice(), [ViewportAction::SketchPick {
            label: Some(42), double, ..
        }] if *double == second));
    }
}

/// N-393, law 5: a single click on a label is a click on that label also when a field's blur at
/// the press changed the document and the labels were cleared, or drawn again elsewhere, before
/// the release.
#[test]
fn a_click_on_a_label_keeps_the_label_it_pressed_when_the_labels_change_before_the_release() {
    let mut s = viewport();
    s.enter_sketch(planes()[0]);
    s.label_picking = true;
    s.point_dragging = true;
    let at = window(&s, s.sketch.as_ref().unwrap().plane.origin);
    let plate = Rect { pos: at - dvec2(15., 6.), size: dvec2(30., 12.) };
    for redrawn in [vec![], vec![(42, Rect { pos: plate.pos + dvec2(200., 0.), ..plate }), (7, Rect { pos: plate.pos + dvec2(0., 300.), ..plate })]] {
        s.label_plates = vec![(42, plate)];
        s.pointer_tap_down(at, true, false, false, false);
        s.label_plates = redrawn;
        let mut actions = vec![];
        s.pointer_up(at, at, true, true, &mut |action| actions.push(action));
        assert!(matches!(actions.as_slice(), [ViewportAction::SketchPick { label: Some(42), double: false, .. }]), "{actions:?}");
    }
}

#[test]
fn a_pick_waiting_behind_an_edit_keeps_its_projection_during_navigation() {
    let mut state = viewport();
    let plane = planes()[0];
    state.enter_sketch(plane);
    state.point_dragging = true;
    state.label_picking = true;
    let point = [6., 3.];
    let at = window(&state, plane.world(point));
    state.pointer_down(at, true, false, false);
    let mut actions = Vec::new();
    state.pointer_up(at, at, true, true, &mut |action| actions.push(action));
    let [ViewportAction::SketchPick { projection, at: hit, .. }] = actions.as_slice() else { panic!("expected a sketch pick"); };
    let before = state.sketch_plane_hit(at);
    state.camera.orbit(32., 25.);
    state.camera.zoom(1.6);
    assert_ne!(state.sketch_plane_hit(at), before);
    assert_eq!(projection.hit(*hit), before);
    assert_eq!(projection.project(point), Some([at.x, at.y]));
}

/// N-150: what the pointer snaps to is one rule. Asked where the pointer last was with another
/// list of points, it answers what the hover and the click answer once the view is given that
/// list; and after a click the pointer is the click's place.
#[test]
fn the_pointer_asked_with_another_list_snaps_as_the_click_would_with_it() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    let corner = [10., 20.];
    let at = window(&s, plane.world([10.4, 20.6]));
    let none = s.sketch_hover(at, false);
    assert!(matches!(none, Some(ViewportAction::SketchHover { snap: Snap::Grid, point: [10., 21.], .. })), "{none:?}");
    for alt in [false, true] {
        let asked = s.pointer_hit(&[[0., 0.], corner], alt).unwrap();
        s.sketch.as_mut().unwrap().points = vec![[0., 0.], corner];
        let given = s.sketch_hit(at, alt).unwrap();
        assert_eq!((asked.point, asked.snap, asked.reach), (given.point, given.snap, given.reach));
        s.sketch.as_mut().unwrap().points.clear();
    }
    assert_eq!(s.pointer_hit(&[corner], false).unwrap().snap, Snap::Point(0));
    // Far from the corner the same question gives the grid; the click moves the pointer.
    let far = window(&s, plane.world([40., 40.]));
    s.pointer_down(far, true, false, false);
    let mut clicks = Vec::new();
    s.pointer_up(far, far, false, true, &mut |a| clicks.push(a));
    assert!(matches!(clicks.as_slice(), [ViewportAction::SketchClick { point: [40., 40.], snap: Snap::Grid, .. }]), "{clicks:?}");
    let after = s.pointer_hit(&[corner], false).unwrap();
    assert_eq!((after.point, after.snap), ([40., 40.], Snap::Grid));
    assert_eq!(s.pointer_hit(&[[40., 40.]], false).unwrap().snap, Snap::Point(0));
}

/// Every way the view changes while a tool draws, from the code that changes it (N-153): the
/// window's draw lays it out (`draw_walk`: a resize, or a panel that moves its left edge), Fit
/// (`SolidViewport::fit`: the button and its key), a standard view (`standard_view`: the toolbar
/// and its keys), a zoom (the wheel,
/// `FingerScroll`), a turn and a pan (a drag: the primary button, or Shift, the secondary or the
/// middle one), and the sketch's plane moved under it (`update_sketch_plane`). Perspective
/// (`toggle_perspective`) is not one: in a sketch it sets the model's view for after it.
#[derive(Clone, Copy, Debug)]
enum ViewChange { Resize, LeftEdgeMoved, Fit, StandardView, Zoom, Turn, Pan, PlaneMoved }

const VIEW_CHANGES: [ViewChange; 8] = [
    ViewChange::Resize, ViewChange::LeftEdgeMoved, ViewChange::Fit, ViewChange::StandardView,
    ViewChange::Zoom, ViewChange::Turn, ViewChange::Pan, ViewChange::PlaneMoved,
];

#[test]
fn every_change_of_the_view_under_a_still_pointer_tells_what_is_under_it_again() {
    for change in VIEW_CHANGES {
        let mut s = viewport();
        let plane = planes()[0];
        s.enter_sketch(plane);
        s.sketch.as_mut().unwrap().points = vec![[10., 20.]];
        let at = window(&s, plane.world([10.5, 20.5]));
        assert!(matches!(s.sketch_hover(at, false), Some(ViewportAction::SketchHover { snap: Snap::Point(0), .. })), "{change:?}");
        // Told once: a draw with nothing changed tells nothing.
        assert!(s.sketch_rehover().is_none(), "{change:?}");
        s.toggle_perspective();
        assert!(s.sketch_rehover().is_none(), "{change:?}: perspective is the model's");
        let mut pointer = at;
        let mut actions = Vec::new();
        match change {
            ViewChange::Resize => s.rect.size = dvec2(700., 600.),
            ViewChange::LeftEdgeMoved => s.rect.pos.x += 90.,
            ViewChange::Fit => {
                s.camera.pan(140., 90., s.rect.size.y);
                s.saw_the_view();
                s.fit_scene(false);
            }
            ViewChange::StandardView => s.camera.set_standard(crate::StandardView::Isometric),
            ViewChange::Zoom => s.zoom_at_pointer(1.4, at + dvec2(150., 90.)),
            ViewChange::Turn | ViewChange::Pan => {
                let pan = matches!(change, ViewChange::Pan);
                pointer = at + dvec2(60., 35.);
                s.pointer_down(at, !pan, false, pan);
                s.pointer_move(at, pointer, false, &mut |a| actions.push(a));
                // While pressed and dragging the release is waited for.
                assert!(s.sketch_rehover().is_none(), "{change:?}");
                s.pointer_up(at, pointer, false, true, &mut |a| actions.push(a));
            }
            ViewChange::PlaneMoved => s.sketch.as_mut().unwrap().plane.origin = [5., 3., 0.],
        }
        assert!(!actions.iter().any(|a| matches!(a, ViewportAction::SketchClick { .. })), "{change:?}: {actions:?}");
        let told = s.sketch_rehover();
        let now = s.sketch_hit(pointer, false).unwrap_or_else(|| panic!("{change:?}: the plane is not under the pointer"));
        let Some(ViewportAction::SketchHover { point, snap, reach }) = told else { panic!("{change:?}: told {told:?}") };
        assert_eq!((point, snap, reach), (now.point, now.snap, now.reach), "{change:?}");
        // Fit brings back the framing the corner was hovered in, from the pan before it; a pan
        // carries the plane with the pointer.
        if !matches!(change, ViewChange::Fit | ViewChange::Pan) {
            assert_ne!(snap, Snap::Point(0), "{change:?}: the corner is no longer under the pointer");
        }
        assert!(s.sketch_rehover().is_none(), "{change:?}: told twice");
    }
}

#[test]
fn a_click_without_a_move_does_not_tell_the_same_place_again() {
    let mut s = viewport();
    let plane = planes()[0];
    s.enter_sketch(plane);
    let at = window(&s, plane.world([10., 20.]));
    s.sketch_hover(at, false);
    s.pointer_down(at, true, false, false);
    let mut clicks = Vec::new();
    s.pointer_up(at, at, false, true, &mut |a| clicks.push(a));
    assert!(matches!(clicks.as_slice(), [ViewportAction::SketchClick { .. }]), "{clicks:?}");
    assert!(s.sketch_rehover().is_none());
    // Away from the window the pointer is not there to tell.
    s.rect.size = dvec2(700., 600.);
    s.sketch.as_mut().unwrap().pointer = None;
    assert!(s.sketch_rehover().is_none());
}

#[test]
fn two_presses_on_one_label_or_outline() {
    let mut red = vec![];
    for label in [false, true] {
        for change in ["same", "moved", "key", "enter", "return"] {
            let mut s = viewport();
            let plane = planes()[0];
            s.enter_sketch(plane);
            let at = window(&s, plane.origin);
            let click = |s: &mut State, time, label: bool, id: u64| {
                s.point_dragging = label;
                s.label_picking = label;
                s.label_plates = vec![(id, Rect { pos: at - dvec2(10., 5.), size: dvec2(20., 10.) })];
                let second = s.count_press(time, at);
                s.pointer_tap_down(at, true, false, false, second);
                let mut result = None;
                s.pointer_up(at, at, false, true, &mut |a| match a {
                    ViewportAction::SketchPick { label: Some(n), double, .. } if n == id => result = Some(double),
                    ViewportAction::SketchClick { double, .. } => result = Some(double),
                    _ => {}
                });
                result
            };
            assert_eq!(click(&mut s, 1000., if change == "key" { !label } else { label }, 42), Some(false));
            match change {
                "enter" => s.enter_sketch(plane),
                "return" => {
                    s.leave_sketch();
                    s.enter_sketch(plane);
                }
                "moved" if !label => s.camera.target = [20., 0., 0.],
                _ => {}
            }
            let second = click(&mut s, 1000.2, label, if change == "moved" { 43 } else { 42 });
            if second != Some(change == "same") {
                red.push((label, change, second));
            }
        }
    }
    eprintln!("T sketch 10, {} red", red.len());
    assert!(red.is_empty(), "{red:?}");
}
