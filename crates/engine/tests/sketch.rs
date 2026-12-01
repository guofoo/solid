use solid_engine::*;
use std::f64::consts::PI;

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
        (profile(Outline::Circle { center: [0.; 2], radius: -1. }), "radius"),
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
