use solid_engine::*;
use std::f64::consts::PI;

#[test]
fn a_distance_to_the_centre_of_a_round_support_is_already_fixed_by_the_rim() {
    let geometry = || SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (2, [20., 0.]), (3, [0., 8.])],
        curves: vec![(1, Curve::Circle { center: 1, radius: 20. })],
        constraints: vec![(1, Constraint::PointOn(2, 1))],
    };
    let mut held = geometry();
    held.constraints.push((2, Constraint::Distance(2, 1, 20.)));
    hold_external(&mut held, &[1]);
    assert!(held.solve_edit(None, 2).unwrap_err().message.contains("redundant"));

    let mut other_centre = geometry();
    other_centre.constraints.push((2, Constraint::Distance(2, 3, 20.0_f64.hypot(8.))));
    hold_external(&mut other_centre, &[1]);
    assert!(other_centre.solve_edit(None, 2).is_ok());

    let mut free = geometry();
    free.constraints.push((2, Constraint::Distance(2, 1, 20.)));
    assert!(free.solve_edit(None, 2).is_ok());
}

const PLANES: [Plane; 3] = [Plane::Xy, Plane::Xz, Plane::Yz];

fn profile(outline: Outline) -> Profile {
    Profile { outlines: vec![outline] }
}
fn rect() -> Outline {
    Outline::Rect { center: [5., 7.], size: [4., 6.] }
}
fn path(points: &[P2]) -> Outline {
    Outline::Path { start: points[0], segments: points[1..].iter().map(|&to| Segment::Line { to }).collect() }
}
fn extrude(profile: Profile, plane: Plane, height: f64, both: bool) -> Solid {
    Solid::Extrude { profile, plane, height, both }
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} differs from {expected}");
}
fn volume(mesh: &Mesh, expected: f64) {
    near(mesh.volume, expected, expected * 0.01);
}
fn dot(a: P3, b: P3) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn extent(points: &[[f32; 3]], axis: P3, min: f64, max: f64, tolerance: f64) {
    let coordinates = points.iter().map(|p| dot(p.map(f64::from), axis));
    near(coordinates.clone().fold(f64::INFINITY, f64::min), min, tolerance);
    near(coordinates.fold(f64::NEG_INFINITY, f64::max), max, tolerance);
}

#[test]
fn each_plane_has_the_documented_right_handed_unit_frame() {
    let x = [1., 0., 0.];
    let y = [0., 1., 0.];
    let z = [0., 0., 1.];
    let expected = [(x, y, z), (x, z.map(|x| -x), y), (z.map(|x| -x), y, x)];
    for (plane, frame) in PLANES.into_iter().zip(expected) {
        assert_eq!(plane_axes(plane), frame);
    }
}

fn right_plane_rectangle() -> Profile {
    profile(Outline::Rect { center: [10., 5.], size: [20., 10.] })
}

#[test]
fn right_plane_extrusion_rises_towards_positive_x() {
    for (both, xmin, xmax) in [(false, 0., 5.), (true, -2.5, 2.5)] {
        let solid = extrude(right_plane_rectangle(), Plane::Yz, 5., both);
        let mesh = MeshEngine::new().build(&solid).unwrap();
        extent(&mesh.positions, [1., 0., 0.], xmin, xmax, 1e-6);
        extent(&mesh.positions, [0., 1., 0.], 0., 10., 1e-6);
        extent(&mesh.positions, [0., 0., 1.], -20., 0., 1e-6);
    }
}

#[test]
fn right_plane_lines_and_fill_cover_the_extrusion_base() {
    let mesh = sketch_mesh(&right_plane_rectangle(), Plane::Yz).unwrap();
    let lines: Vec<_> = mesh.lines.iter().flatten().copied().collect();
    let fill: Vec<_> = mesh.fill_indices.iter().map(|&i| mesh.fill_positions[i as usize]).collect();
    for points in [lines, fill] {
        extent(&points, [1., 0., 0.], 0., 0., 1e-6);
        extent(&points, [0., 1., 0.], 0., 10., 1e-6);
        extent(&points, [0., 0., 1.], -20., 0., 1e-6);
        for y in [0., 10.] {
            for z in [0., -20.] {
                assert!(points.contains(&[0., y, z]));
            }
        }
    }
}

#[test]
fn right_plane_revolve_starts_at_negative_z_and_turns_towards_negative_x() {
    for angle in [45_f64, 90.] {
        let turn = Solid::Revolve { profile: profile(rect()), plane: Plane::Yz, angle };
        let mesh = MeshEngine::new().build(&turn).unwrap();
        let (sin, cos) = angle.to_radians().sin_cos();
        for radius in [3., 7.] {
            for y in [4., 10.] {
                for corner in [[0., y, -radius], [-radius * sin, y, -radius * cos]] {
                    let at_corner = |p: &[f32; 3]| (0..3).all(|i| (f64::from(p[i]) - corner[i]).abs() < 1e-5);
                    assert!(mesh.positions.iter().any(at_corner), "missing corner {corner:?} for a {angle} degree turn");
                }
            }
        }
    }
}

#[test]
fn rectangles_circles_and_paths_extrude_in_each_planes_frame() {
    let triangle = path(&[[3., 4.], [7., 4.], [3., 10.]]);
    for plane in PLANES {
        let (u, v, n) = plane_axes(plane);
        for (outline, area, vlo, vhi) in [
            (rect(), 24., 4., 10.),
            (Outline::Circle { center: [5., 7.], radius: 2. }, 4. * PI, 5., 9.),
            (triangle.clone(), 12., 4., 10.),
        ] {
            for (height, both, low, high) in
                [(8., false, 0., 8.), (-8., false, -8., 0.), (8., true, -4., 4.), (-8., true, -4., 4.)]
            {
                let mesh = MeshEngine::new().build(&extrude(profile(outline.clone()), plane, height, both)).unwrap();
                volume(&mesh, area * 8.);
                extent(&mesh.positions, u, 3., 7., 0.02);
                extent(&mesh.positions, v, vlo, vhi, 0.02);
                extent(&mesh.positions, n, low, high, 1e-5);
            }
        }
    }
}

#[test]
fn nested_outlines_take_a_hole_out_of_both_the_fill_and_the_solid() {
    let profile = Profile { outlines: vec![rect(), Outline::Circle { center: [5., 7.], radius: 1. }] };
    for plane in PLANES {
        let mesh = sketch_mesh(&profile, plane).unwrap();
        near(mesh.area, 24. - PI, 1e-10);
        let (u, v, n) = plane_axes(plane);
        let mut area = 0.;
        for t in mesh.fill_indices.chunks_exact(3) {
            let p = |i: usize| mesh.fill_positions[t[i] as usize].map(f64::from);
            let ab = std::array::from_fn(|i| p(1)[i] - p(0)[i]);
            let ac = std::array::from_fn(|i| p(2)[i] - p(0)[i]);
            let twice = dot(ab, u) * dot(ac, v) - dot(ab, v) * dot(ac, u);
            assert!(twice > 0.);
            area += 0.5 * twice;
        }
        near(area, mesh.area, mesh.area * 0.01);
        assert!(mesh.lines.len() > 12);
        for p in mesh.lines.iter().flatten().chain(&mesh.fill_positions) {
            near(dot(p.map(f64::from), n), 0., 1e-8);
        }
        volume(&MeshEngine::new().build(&extrude(profile.clone(), plane, 3., false)).unwrap(), (24. - PI) * 3.);
    }
}

#[test]
fn an_arc_bulges_toward_its_through_point() {
    let straight = path(&[[0., 0.], [4., 0.], [4., 4.], [0., 4.]]);
    let mut round = straight.clone();
    if let Outline::Path { segments, .. } = &mut round {
        segments[1] = Segment::Arc { through: [6., 2.], to: [4., 4.] };
    }
    let area = sketch_mesh(&profile(straight), Plane::Xy).unwrap().area;
    let rounded = profile(round);
    near(sketch_mesh(&rounded, Plane::Xy).unwrap().area, area + 2. * PI, 1e-10);
    volume(&MeshEngine::new().build(&extrude(rounded, Plane::Xy, 1., false)).unwrap(), area + 2. * PI);
}

#[test]
fn a_full_and_a_quarter_turn_revolve_about_each_planes_v_axis() {
    for plane in PLANES {
        let (u, v, n) = plane_axes(plane);
        for angle in [90., 360.] {
            let mesh = MeshEngine::new().build(&Solid::Revolve { profile: profile(rect()), plane, angle }).unwrap();
            volume(&mesh, PI * (49. - 9.) * 6. * angle / 360.);
            extent(&mesh.positions, v, 4., 10., 1e-5);
            extent(&mesh.positions, u, if angle == 90. { 0. } else { -7. }, 7., 0.04);
            extent(&mesh.positions, n, -7., if angle == 90. { 0. } else { 7. }, 0.04);
        }
    }
}

#[test]
fn invalid_profiles_and_feature_parameters_explain_the_problem() {
    let crossing = path(&[[0., 0.], [3., 3.], [0., 3.], [3., 0.]]);
    for (profile, why) in [
        (Profile::default(), "empty"),
        (profile(Outline::Rect { center: [0.; 2], size: [0., 2.] }), "width and height greater than zero"),
        (profile(Outline::Rect { center: [0.; 2], size: [-1., 2.] }), "width and height greater than zero"),
        (profile(Outline::Circle { center: [0.; 2], radius: -1. }), "The circle is too small to draw"),
        (profile(path(&[[0., 0.], [1., 1.], [0., 0.]])), "three"),
        (profile(path(&[[0., 0.], [1., 1.], [f64::NAN, 2.]])), "valid numbers"),
        (profile(crossing), "crosses itself"),
    ] {
        for solid in
            [extrude(profile.clone(), Plane::Xy, 1., false), Solid::Revolve { profile, plane: Plane::Xy, angle: 90. }]
        {
            let err = MeshEngine::new().build(&solid).unwrap_err().message;
            assert!(err.contains(why), "{err}");
        }
    }
    for height in [0., f64::NAN, f64::INFINITY] {
        assert!(MeshEngine::new()
            .build(&extrude(profile(rect()), Plane::Xy, height, false))
            .unwrap_err()
            .message
            .contains("height"));
    }
    for angle in [0., -1., 361., f64::NAN] {
        assert!(MeshEngine::new()
            .build(&Solid::Revolve { profile: profile(rect()), plane: Plane::Xy, angle })
            .unwrap_err()
            .message
            .contains("angle"));
    }
    // An arc whose endpoints and through point are positive can still cross the axis.
    let arc = Outline::Path {
        start: [1., 0.],
        segments: vec![Segment::Arc { through: [0.2, 0.4], to: [1., 2.4] }, Segment::Line { to: [3., 1.] }],
    };
    for outline in [arc, Outline::Circle { center: [0.99999, 0.], radius: 1. }, path(&[[2., 0.], [-1., 1.], [2., 3.]])]
    {
        for plane in PLANES {
            let err = MeshEngine::new()
                .build(&Solid::Revolve { profile: profile(outline.clone()), plane, angle: 360. })
                .unwrap_err();
            assert_eq!(err.message, "The outline must lie on one side of the axis it turns about (the sketch's vertical axis)");
        }
    }
}

#[test]
fn an_unfinished_or_crossing_path_keeps_its_lines_without_a_fill() {
    for (outline, lines) in [(path(&[[1., 1.], [2., 3.]]), 1), (path(&[[0., 0.], [2., 2.], [0., 2.], [2., 0.]]), 4)] {
        let mesh = sketch_mesh(&profile(outline), Plane::Xy).unwrap();
        assert_eq!(mesh.lines.len(), lines);
        assert!(mesh.fill_indices.is_empty() && mesh.fill_positions.is_empty());
        assert_eq!(mesh.area, 0.);
    }
    let mixed = Profile { outlines: vec![rect(), path(&[[0., 0.], [1., 1.]])] };
    let mesh = sketch_mesh(&mixed, Plane::Xy).unwrap();
    assert_eq!(mesh.lines.len(), 5);
    assert_eq!(mesh.area, 24.);
    assert!(sketch_mesh(&Profile::default(), Plane::Xy).unwrap().lines.is_empty());
    assert!(sketch_mesh(&profile(Outline::Circle { center: [0., f64::INFINITY], radius: 0. }), Plane::Xy).is_err());
}

#[test]
fn a_degenerate_contour_beside_a_rectangle_cannot_silently_disappear_from_a_solid() {
    let profile = Profile { outlines: vec![rect(), path(&[[1., 0.], [2., 0.], [3., 0.]])] };
    for solid in
        [extrude(profile.clone(), Plane::Xy, 1., false), Solid::Revolve { profile, plane: Plane::Xy, angle: 360. }]
    {
        let error = MeshEngine::new().build(&solid).unwrap_err();
        assert!(error.message.contains("area") || error.message.contains("corners"), "{error}");
    }
}

#[test]
fn a_rectangle_still_has_a_drawable_edge_while_its_second_dimension_is_zero() {
    let sketch = profile(Outline::Rect { center: [2., 5.], size: [0., 6.] });
    let mesh = sketch_mesh(&sketch, Plane::Xy).unwrap();
    assert_eq!(mesh.lines, [[[2., 2., 0.], [2., 8., 0.]]]);
    assert!(mesh.fill_indices.is_empty());
}

#[test]
fn finite_outlines_beyond_display_range_do_not_put_infinities_in_the_view() {
    let profile = Profile {
        outlines: vec![
            rect(),
            Outline::Rect { center: [1e40, 1e40], size: [1e39, 1e39] },
            path(&[[0., 0.], [1e40, 0.]]),
        ],
    };
    let mesh = sketch_mesh(&profile, Plane::Xz).unwrap();
    assert!(mesh.lines.iter().flatten().chain(&mesh.fill_positions).flatten().all(|c| c.is_finite()));
    assert_eq!(mesh.lines.len(), 4);
    assert_eq!(mesh.area, 24.);
}

#[test]
fn a_directed_slanted_axis_turns_a_ring_in_place_on_each_plane() {
    let origin = [11., -7.];
    let axis = [origin, [14., -3.]];
    let uv = |r: f64, h: f64| [11. + 0.8 * r + 0.6 * h, -7. - 0.6 * r + 0.8 * h];
    for plane in PLANES {
        let (u, v, n) = plane_axes(plane);
        for sign in [-1., 1.] {
            let outline = path(&[uv(sign * 2., 0.), uv(sign * 5., 0.), uv(sign * 5., 4.), uv(sign * 2., 4.)]);
            for angle in [90., 360.] {
                let mesh = MeshEngine::new()
                    .build(&Solid::RevolveAbout { profile: profile(outline.clone()), plane, axis, angle })
                    .unwrap();
                volume(&mesh, PI * (25. - 4.) * 4. * angle / 360.);
                if angle == 90. {
                    for h in [0., 4.] {
                        let [x, y] = uv(0., h);
                        for r in [2., 5.] {
                            let end: P3 = std::array::from_fn(|i| x * u[i] + y * v[i] - sign * r * n[i]);
                            assert!(
                                mesh.positions.iter().any(|p| (0..3).all(|i| (f64::from(p[i]) - end[i]).abs() < 1e-5)),
                                "{plane:?} {end:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn an_axis_must_be_finite_distinct_and_outside_every_outline_including_arc_extrema() {
    let axis = [[2., 0.], [2., 1.]];
    let arc = Outline::Path {
        start: [3., 0.],
        segments: vec![Segment::Arc { through: [2.2, 0.4], to: [3., 2.4] }, Segment::Line { to: [5., 1.] }],
    };
    for (axis, outlines) in [
        (axis, vec![arc]),
        (axis, vec![Outline::Circle { center: [0., 0.], radius: 1. }, rect()]),
        ([[0.; 2]; 2], vec![rect()]),
        ([[0., f64::NAN], [0., 1.]], vec![rect()]),
    ] {
        assert!(MeshEngine::new()
            .build(&Solid::RevolveAbout { profile: Profile { outlines }, plane: Plane::Xy, axis, angle: 360. })
            .is_err());
    }
    let touching = Outline::Rect { center: [4., 2.], size: [4., 4.] };
    let mesh = MeshEngine::new()
        .build(&Solid::RevolveAbout { profile: profile(touching), plane: Plane::Xy, axis, angle: 360. })
        .unwrap();
    volume(&mesh, PI * 16. * 4.);
}

fn contact_plate() -> Outline {
    Outline::Rect { center: [0.; 2], size: [10.; 2] }
}

fn contact_circle(x: f64) -> Outline {
    Outline::Circle { center: [x, 0.], radius: 2. }
}

fn check_contact_extrusion(outlines: Vec<Outline>, area: f64) {
    let p = Profile { outlines };
    p.check_buildable_outlines().unwrap();
    assert_eq!(p.overlap_reason(), None);
    let fill = sketch_mesh(&p, Plane::Xy).unwrap();
    near(fill.area, area, 1e-9);
    assert!(!fill.fill_indices.is_empty());
    let body = MeshEngine::new().build(&extrude(p, Plane::Xy, 3., false)).unwrap();
    volume(&body, 3. * area);
    // The display splits creases by normal. Weld positions and check directed
    // incidence, allowing two separate closed shells to use the contact line.
    let mut balance = std::collections::HashMap::new();
    for tri in body.indices.chunks_exact(3) {
        let point = |i: usize| body.positions[tri[i] as usize].map(|v| (v + 0.).to_bits());
        for i in 0..3 {
            let (a, b) = (point(i), point((i + 1) % 3));
            assert_ne!(a, b);
            *balance.entry((a.min(b), a.max(b))).or_insert(0_i32) += if a < b { 1 } else { -1 };
        }
    }
    assert!(balance.values().all(|&n| n == 0));
    let mut stl = Vec::new();
    write_stl(&[(&body, placement_matrix([0.; 3], [0.; 3]))], &mut stl).unwrap();
    assert_eq!(stl.len(), 84 + 50 * body.indices.len() / 3);
}

#[test]
fn two_circles_touching_side_by_side_extrude_as_two_regions() {
    check_contact_extrusion(vec![contact_circle(0.), contact_circle(4.)], 8. * PI);
}

#[test]
fn a_circle_touching_the_outside_of_a_plate_extrudes_beside_it() {
    check_contact_extrusion(vec![contact_plate(), contact_circle(7.)], 100. + 4. * PI);
}

#[test]
fn a_rectangle_corner_touching_another_rectangles_side_extrudes_beside_it() {
    let diamond = path(&[[5., 0.], [7., -2.], [9., 0.], [7., 2.]]);
    check_contact_extrusion(vec![diamond, contact_plate()], 108.);
}

#[test]
fn an_outline_touching_itself_at_a_point_extrudes_both_lobes() {
    check_contact_extrusion(vec![path(&[[0., 0.], [2., 0.], [0., 2.], [0., 0.], [0., -2.], [-2., 0.]])], 4.);
}

#[test]
fn two_rectangles_sharing_a_whole_side_explain_the_shared_side() {
    let p = Profile { outlines: vec![contact_plate(), Outline::Rect { center: [10., 0.], size: [10.; 2] }] };
    assert!(p.check_buildable_outlines().unwrap_err().message.contains("two outlines share a side"));
}

#[test]
fn a_hole_touching_the_edge_explains_the_zero_thickness_wall() {
    let p = Profile { outlines: vec![contact_plate(), contact_circle(3.)] };
    refused_contact(p, "the hole only touches the plate's edge, which would leave a wall of no thickness. move it in, or let it cross the edge");
}

fn refused_contact(p: Profile, cause: &str) {
    let error = p.check_buildable_outlines().unwrap_err();
    assert!(error.message.to_lowercase().contains(cause), "{error}");
    assert_eq!(p.overlap_reason().unwrap().to_lowercase(), cause);
    let body = extrude(p, Plane::Xy, 3., false);
    for feature in [body.clone(), Solid::Fillet { solid: Box::new(body.clone()), radius: 0.2, edges: vec![] },
                    Solid::Shell { solid: Box::new(body), thickness: 0.25, open: vec![] }] {
        assert_eq!(MeshEngine::new().build(&feature).unwrap_err(), error);
    }
}

#[test]
fn two_holes_touching_inside_one_plate_explain_the_zero_thickness_between_them() {
    refused_contact(Profile { outlines: vec![contact_circle(-2.), contact_plate(), contact_circle(2.)] }, "two holes touch");
}

#[test]
fn makepad_leaves_the_shared_wall_in_place_and_the_touching_hole_mesh_open() {
    use makepad_csg_cad as cad;
    let rect = |x| cad::Shape::Rect { center: [x, 0.], size: [10.; 2], corner: 0., chamfer: 0. };
    let circle = |x| cad::Shape::Circle { center: [x, 0.], r: 2. };
    let tolerance = cad::Tolerance { min_segments: 72, ..Default::default() };
    let shared = cad::Sketch::new(vec![rect(0.), rect(10.)]).regions(&tolerance).unwrap();
    assert_eq!(shared.len(), 2);
    let mesh = cad::extrude(&shared, 3., 0., false).unwrap();
    let internal = mesh.triangles.iter().filter(|t| t.iter().all(|&i| mesh.vertices[i as usize].x == 5.));
    assert_eq!(internal.count(), 4);

    for (shapes, hole_count) in [(vec![rect(0.), circle(3.)], 1), (vec![rect(0.), circle(-2.), circle(2.)], 2)] {
        let regions = cad::Sketch::new(shapes).regions(&tolerance).unwrap();
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].holes.len(), hole_count);
        let mesh = cad::extrude(&regions, 3., 0., false).unwrap();
        near(cad::signed_volume(&mesh), 3. * regions[0].area(), 1e-8);
        let mut incidence = std::collections::HashMap::new();
        for t in &mesh.triangles {
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                let directions = incidence.entry((a.min(b), a.max(b))).or_insert([0; 2]);
                directions[usize::from(a > b)] += 1;
            }
        }
        assert!(incidence.values().any(|e| e.iter().sum::<usize>() == 1));
    }
}

#[test]
fn two_obliquely_tangent_circles_keep_the_contact_between_regular_facet_vertices() {
    let p = Profile { outlines: [[0., 0.], [3., 4.]].map(|center| Outline::Circle { center, radius: 2.5 }).to_vec() };
    let fill = sketch_mesh(&p, Plane::Xy).unwrap();
    assert_eq!(fill.fill_positions.iter().filter(|p| **p == [1.5, 2., 0.]).count(), 2);
    let body = MeshEngine::new().build(&extrude(p, Plane::Xy, 3., false)).unwrap();
    assert!(body.positions.contains(&[1.5, 2., 3.]));
}

#[test]
fn a_corner_touching_its_own_side_divides_the_path_into_two_triangles() {
    check_contact_extrusion(vec![path(&[[0., 0.], [4., 0.], [4., 3.], [2., 0.], [0., 3.]])], 6.);
}

#[test]
fn the_warning_for_a_shared_stretch_depends_on_which_side_contains_material() {
    for (right, reason) in [(8., "two outlines share a side"), (3., "two outlines overlap")] {
        let corners = [[5., -2.], [right, -2.], [right, 2.], [5., 2.]];
        let mut reverse = corners;
        reverse.reverse();
        for points in [corners, reverse] {
            refused_contact(Profile { outlines: vec![path(&points), contact_plate()] }, reason);
        }
    }
}

#[test]
fn a_boundary_that_enters_and_leaves_only_at_vertices_still_overlaps() {
    let through_corners = path(&[[-5., -5.], [6., -6.], [5., 5.], [0., 0.]]);
    refused_contact(Profile { outlines: vec![contact_plate(), through_corners] }, "two outlines overlap");
}

#[test]
fn a_loft_cannot_drop_one_lobe_of_a_self_touching_section() {
    let p = profile(path(&[[0., 0.], [2., 0.], [0., 2.], [0., 0.], [0., -2.], [-2., 0.]]));
    let sections = [0., 5.].map(|z| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] }, profile: p.clone(),
    });
    assert!(validate_loft_sections(&sections).unwrap_err().message.contains("exactly one closed outline"));
    assert!(MeshEngine::new().build(&Solid::Loft { sections: sections.to_vec() }).unwrap_err().message.contains("exactly one closed outline"));
}

#[test]
fn a_path_with_two_round_lobes_keeps_their_curved_area_at_the_shared_point() {
    let outline = Outline::Path { start: [0., 0.], segments: vec![
        Segment::Arc { through: [1., -1.], to: [2., 0.] },
        Segment::Arc { through: [1., 1.], to: [0., 0.] },
        Segment::Arc { through: [-1., -1.], to: [-2., 0.] },
        Segment::Arc { through: [-1., 1.], to: [0., 0.] },
    ] };
    check_contact_extrusion(vec![outline], 2. * PI);
}

#[test]
fn sketch_refusals_start_with_a_capital_letter() {
    for (outlines, message) in [
        (vec![Outline::Circle { center: [0., 0.], radius: 0. }], "The circle is too small to draw"),
        (vec![path(&[[0., 0.], [1., 0.]])], "A path needs at least three different corners"),
        (vec![], "The sketch is empty"),
    ] {
        let solid = extrude(Profile { outlines }, Plane::Xy, 5., false);
        let error = MeshEngine::for_command().build(&solid).err().unwrap();
        assert_eq!(error.to_string(), message);
    }
}
