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
        matches!(actions.as_slice(), [ViewportAction::SketchClick {point: p, snap: Snap::Grid, reach: r, additive: true}] if *p == point && *r == reach)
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
