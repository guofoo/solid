use solid_engine::*;
use std::time::Instant;
use Constraint::*;

fn near(a: P2, b: P2) {
    for (v, w) in a.into_iter().zip(b) {
        assert!((v - w).abs() < 1e-5, "{a:?} vs {b:?}");
    }
}
fn line(a: u32, b: u32) -> Curve {
    Curve::Line { a, b }
}
fn rectangle() -> SketchGeometry {
    SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [59., 0.4]), (2, [61., 39.]), (3, [-0.5, 41.])],
        curves: vec![(10, line(0, 1)), (11, line(1, 2)), (12, line(2, 3)), (13, line(3, 0))],
        constraints: vec![
            (20, Fix(0)),
            (21, Horizontal(10)),
            (22, Vertical(13)),
            (23, Parallel(10, 12)),
            (24, Parallel(13, 11)),
            (25, Length(10, 60.)),
            (26, Length(11, 40.)),
        ],
    }
}

fn solve(g: &mut SketchGeometry, drag: Option<(PointId, P2)>, freedom: usize, operation: &str) -> Solved {
    let t = Instant::now();
    let s = solve_sketch(g, drag).unwrap();
    println!("{operation} {:?}", t.elapsed());
    assert_eq!(s.freedom, freedom);
    assert_eq!(s.state, if freedom == 0 { SketchState::Full } else { SketchState::Under });
    if freedom == 0 {
        assert!(s.free_points.is_empty());
    }
    g.apply_solution(&s);
    s
}
fn check_points(g: &SketchGeometry, expected: &[P2]) {
    assert_eq!(g.points.len(), expected.len());
    for ((_, p), q) in g.points.iter().zip(expected) {
        near(*p, *q);
    }
}
fn wide() -> SketchGeometry {
    let mut g = rectangle();
    solve(&mut g, None, 0, "rectangle");
    check_points(&g, &[[0., 0.], [60., 0.], [60., 40.], [0., 40.]]);
    g.constraints[5].1 = Length(10, 80.);
    solve(&mut g, None, 0, "width");
    check_points(&g, &[[0., 0.], [80., 0.], [80., 40.], [0., 40.]]);
    g
}
#[test]
fn changing_the_width_of_the_fixed_rectangle_moves_its_right_side() {
    wide();
}
fn rounded() -> SketchGeometry {
    let mut g = wide();
    g.points.push((4, [14., 16.]));
    g.curves.push((14, Curve::Circle { center: 4, radius: 4.5 }));
    g.constraints.extend([(27, Radius(14, 5.)), (28, DistanceToLine(4, 13, 15.)), (29, DistanceToLine(4, 10, 15.))]);
    let s = solve(&mut g, None, 0, "circle");
    near(g.points[4].1, [15., 15.]);
    near([s.radii[0].1, 0.], [5., 0.]);
    g.points[3].1 = [7., 40.];
    g.points.extend([(5, [0., 33.]), (6, [7., 33.])]);
    g.curves[3].1 = line(5, 0);
    g.curves.push((15, Curve::Arc { center: 6, start: 3, end: 5, clockwise: false }));
    g.constraints.extend([(30, Radius(15, 8.)), (31, Tangent(12, 15)), (32, Tangent(15, 13))]);
    let s = solve(&mut g, None, 0, "tangent arc");
    near([s.radii[0].1, s.radii[1].1], [5., 8.]);
    check_points(&g, &[[0., 0.], [80., 0.], [80., 40.], [8., 40.], [15., 15.], [0., 32.], [8., 32.]]);
    g
}
#[test]
fn the_hole_stays_fifteen_from_both_sides_and_the_fillet_meets_both_tangencies() {
    rounded();
}
fn dragged() -> SketchGeometry {
    let mut g = rounded();
    g.constraints.retain(|(id, _)| *id != 26);
    let s = solve(&mut g, None, 1, "remove height");
    assert_eq!(s.free_points, vec![2, 3, 5, 6]);
    let s = solve(&mut g, Some((2, [80., 55.])), 1, "drag");
    check_points(&g, &[[0., 0.], [80., 0.], [80., 55.], [8., 55.], [15., 15.], [0., 47.], [8., 47.]]);
    near([s.radii[0].1, s.radii[1].1], [5., 8.]);
    g
}
#[test]
fn removing_height_allows_only_the_top_to_follow_the_drag() {
    dragged();
}
#[test]
fn a_conflicting_width_names_both_dimensions_and_leaves_the_input_alone() {
    let mut g = dragged();
    g.constraints.push((99, Length(10, 70.)));
    let before = g.clone();
    let t = Instant::now();
    let e = solve_sketch(&g, None).unwrap_err();
    println!("conflict {:?}", t.elapsed());
    assert!(e.failing.contains(&25) && e.failing.contains(&99), "{e:?}");
    assert_eq!(g, before);
}
#[test]
fn solving_a_solution_again_preserves_its_pose_and_reports_redundant_dimensions() {
    let mut g = wide();
    g.constraints.push((44, Length(10, 80.)));
    let before = g.clone();
    let s = solve(&mut g, None, 0, "repeat");
    assert_eq!(s.redundant, vec![44]);
    assert_eq!(g, before);
}
#[test]
fn a_refused_repeat_names_the_dimension_it_repeats_and_not_itself() {
    // The top side of the 80 x 40 rectangle is already 80: parallel to the bottom (Length 25)
    // between two vertical sides. The refusal names 25, never the refused 44.
    let mut g = wide();
    g.constraints.push((44, Length(12, 80.)));
    let before = g.clone();
    let e = g.solve_edit(None, 44).unwrap_err();
    assert_eq!(e.message, "The driving dimension is redundant.");
    assert_eq!(e.failing, vec![25]);
    assert_eq!(g, before);
    // The left side's two ends are 40 apart through the right side's Length 26.
    let mut g = wide();
    g.constraints.push((46, Distance(0, 3, 40.)));
    let e = g.solve_edit(None, 46).unwrap_err();
    assert_eq!(e.failing, vec![26], "{e:?}");
}
#[test]
fn equal_length_and_perpendicular_follow_a_directed_angle_in_degrees() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [20., 0.]), (2, [14., 6.])],
        curves: vec![(0, line(0, 1)), (1, line(0, 2))],
        constraints: vec![(0, Fix(0)), (1, Fix(1)), (2, Angle(0, 1, 30.))],
    };
    solve(&mut g, None, 1, "angle");
    let [x, y] = g.points[2].1;
    near([y.atan2(x).to_degrees(), 0.], [30., 0.]);
    g.constraints.push((3, Equal(0, 1)));
    solve(&mut g, None, 0, "equal");
    near(g.points[2].1, [10. * 3f64.sqrt(), 10.]);
    g.points.push((3, [-8., 18.]));
    g.curves.push((2, line(0, 3)));
    g.constraints.extend([(4, Perpendicular(1, 2)), (5, Length(2, 20.))]);
    solve(&mut g, None, 0, "perpendicular");
    near(g.points[3].1, [-10., 10. * 3f64.sqrt()]);
}
fn chain_seed(i: u32, end: u32) -> P2 {
    let j = i + end;
    let k = 2 * i + end;
    let perturb = |key: u32| (f64::from(key % 17) - 8.) * 0.025;
    [10. * f64::from(j.div_ceil(2)) + perturb(k * 7), 10. * f64::from(j / 2) + perturb(k * 11)]
}

fn check_chain(shared: bool) {
    let mut g = SketchGeometry::default();
    g.points.push((0, [0., 0.]));
    g.constraints.push((0, Fix(0)));
    let mut previous = 0;
    for i in 0..200 {
        let mut a = previous;
        if !shared && i > 0 {
            a = g.points.len() as u32;
            g.points.push((a, chain_seed(i, 0)));
            g.constraints.push((3 * i + 3, Coincident(previous, a)));
        }
        let b = g.points.len() as u32;
        g.points.push((b, chain_seed(i, 1)));
        g.curves.push((i, line(a, b)));
        if i % 2 == 0 {
            g.constraints.extend([(3 * i + 1, Horizontal(i)), (3 * i + 2, Length(i, 10.))]);
        } else {
            g.constraints.push((3 * i + 1, Vertical(i)));
        }
        previous = b;
    }
    let label = if shared { "200 shared lines" } else { "200 lines with coincidences" };
    solve(&mut g, None, 100, label);
    let mut last = [0., 0.];
    for &(i, curve) in &g.curves {
        let (a, b) = curve.ends().unwrap();
        let start = g.points[a as usize].1;
        let end = g.points[b as usize].1;
        near(start, last);
        if i % 2 == 0 {
            near(end, [start[0] + 10., start[1]]);
        } else {
            near(end, [start[0], end[1]]);
        }
        last = end;
    }
}
#[test]
fn two_hundred_lines_share_their_joints_and_keep_one_hundred_degrees_of_freedom() {
    check_chain(true);
}
#[test]
fn separate_endpoints_joined_by_editable_coincidences_solve_the_same_chain() {
    check_chain(false);
}
#[test]
fn invalid_references_kinds_and_dimensions_identify_the_bad_constraint() {
    let mut g = rectangle();
    g.curves.push((14, Curve::Circle { center: 0, radius: 5. }));
    for (c, why) in [
        (Fix(99), "point"),
        (Coincident(0, 99), "point"),
        (PointOn(0, 99), "curve"),
        (Horizontal(14), "line"),
        (Vertical(14), "line"),
        (Parallel(10, 14), "line"),
        (Perpendicular(14, 10), "line"),
        (Tangent(10, 11), "round"),
        (Equal(10, 14), "same"),
        (Length(14, 2.), "line"),
        (DistanceToLine(0, 14, 1.), "line"),
        (Radius(10, 5.), "round"),
        (Angle(14, 10, 1.), "line"),
        (Length(10, -1.), "positive"),
        (Distance(0, 1, -1.), "negative"),
        (DistanceToLine(0, 11, -1.), "negative"),
        (Radius(14, 0.), "positive"),
        (Angle(10, 11, f64::NAN), "finite"),
    ] {
        g.constraints.push((99, c));
        let e = solve_sketch(&g, None).unwrap_err();
        assert_eq!(e.failing, [99]);
        assert!(e.message.to_lowercase().contains(why), "{c:?}: {e:?}");
        g.constraints.pop();
    }
    assert!(solve_sketch(&g, Some((99, [0., 0.]))).is_err());
    assert!(solve_sketch(&g, Some((0, [f64::INFINITY, 0.]))).is_err());
    g.points[0].1[0] = f64::NAN;
    assert!(solve_sketch(&g, None).is_err());
}
#[test]
fn only_ordered_closed_curves_form_a_profile_and_loose_curves_still_draw() {
    let mut g = SketchGeometry::default();
    g.points = vec![(0, [0., 0.]), (1, [60., 0.]), (2, [60., 20.]), (3, [20., 20.]), (4, [20., 40.]), (5, [0., 40.])];
    g.curves = (0..6).map(|i| (i, line(i, (i + 1) % 6))).collect();
    g.curves.extend([(7, Curve::Circle { center: 3, radius: 3. }), (8, line(0, 3))]);
    let area = |ids: &[u32]| sketch_mesh(&Profile { outlines: vec![g.outline(ids).unwrap()] }, Plane::Xy).unwrap().area;
    near([area(&[0, 1, 2, 3, 4, 5]), area(&[7])], [1600., 9. * std::f64::consts::PI]);
    assert_eq!(g.curve_segments(8).unwrap(), [[[0., 0.], [20., 20.]]]);
    assert!(g.outline(&[8]).is_err() && g.outline(&[0, 2, 1, 3, 4, 5]).is_err());
    let mut g = rectangle();
    solve(&mut g, None, 0, "rectangle profile");
    near(
        [sketch_mesh(&Profile { outlines: vec![g.outline(&[10, 11, 12, 13]).unwrap()] }, Plane::Xy).unwrap().area, 0.],
        [2400., 0.],
    );
}
#[test]
fn a_slot_in_either_direction_has_the_same_area_as_its_through_point_extrusion() {
    use std::f64::consts::PI;
    for clockwise in [true, false] {
        let y = if clockwise { 2. } else { -2. };
        let g = SketchGeometry {
            origin: None,
            points: vec![(0, [0., y]), (1, [10., y]), (2, [10., -y]), (3, [0., -y]), (4, [10., 0.]), (5, [0., 0.])],
            curves: vec![
                (0, line(0, 1)),
                (1, Curve::Arc { center: 4, start: 1, end: 2, clockwise }),
                (2, line(2, 3)),
                (3, Curve::Arc { center: 5, start: 3, end: 0, clockwise }),
            ],
            constraints: vec![],
        };
        let old = Outline::Path {
            start: [0., y],
            segments: vec![
                Segment::Line { to: [10., y] },
                Segment::Arc { through: [12., 0.], to: [10., -y] },
                Segment::Line { to: [0., -y] },
                Segment::Arc { through: [-2., 0.], to: [0., y] },
            ],
        };
        let mut volumes = vec![];
        for outline in [g.outline(&[0, 1, 2, 3]).unwrap(), old] {
            let profile = Profile { outlines: vec![outline] };
            near([sketch_mesh(&profile, Plane::Xy).unwrap().area, 0.], [40. + 4. * PI, 0.]);
            volumes.push(
                MeshEngine::new()
                    .build(&Solid::Extrude { profile, plane: Plane::Xy, height: 3., both: false })
                    .unwrap()
                    .volume,
            );
        }
        near([volumes[0], 0.], [volumes[1], 0.]);
        assert!(g.curve_segments(1).unwrap().len() > 2);
    }
}

#[test]
fn a_fix_that_still_removes_one_direction_is_not_redundant() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [3., 0.])],
        curves: vec![(0, line(0, 1))],
        constraints: vec![(0, Fix(0)), (1, Horizontal(0)), (2, Fix(1))],
    };
    let s = solve(&mut g, None, 0, "partial fix");
    assert!(s.redundant.is_empty(), "{:?}", s.redundant);
    g.constraints.push((3, Fix(1)));
    assert_eq!(solve(&mut g, None, 0, "duplicate fix").redundant, [3]);
}
#[test]
fn a_zero_point_distance_holds_both_coordinates_together() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [5., 2.])],
        curves: vec![],
        constraints: vec![(0, Fix(0)), (1, Distance(0, 1, 0.))],
    };
    solve(&mut g, None, 0, "zero distance");
    near(g.points[1].1, [0., 0.]);
}
#[test]
fn point_on_an_arc_is_on_its_circle_as_point_on_a_line_is_on_the_line_extended() {
    // Review I, finding 3 (N-095): the relation a click on an arc promises holds. Like a
    // point on a line (on the line extended), a point on an arc is on its whole circle.
    let g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [1., 0.]), (2, [0., 1.]), (3, [-1., 0.])],
        curves: vec![(0, Curve::Arc { center: 0, start: 1, end: 2, clockwise: false })],
        constraints: vec![(7, PointOn(3, 0))],
    };
    let solved = solve_sketch(&g, Some((3, [-2., 0.5]))).unwrap();
    let at = |id| solved.points.iter().find(|(k, _)| *k == id).unwrap().1;
    let (c, p, s) = (at(0), at(3), at(1));
    let radius = |q: [f64; 2]| (q[0] - c[0]).hypot(q[1] - c[1]);
    assert!((radius(p) - radius(s)).abs() < 1e-9, "{p:?} off the arc's circle");
}
#[test]
fn a_semicircle_closed_by_its_diameter_extrudes_with_two_distinct_endpoints() {
    let g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [5., 0.]), (2, [-5., 0.])],
        curves: vec![(0, Curve::Arc { center: 0, start: 1, end: 2, clockwise: false }), (1, line(2, 1))],
        constraints: vec![],
    };
    let profile = Profile { outlines: vec![g.outline(&[0, 1]).unwrap()] };
    let expected = 12.5 * std::f64::consts::PI;
    near([sketch_mesh(&profile, Plane::Xy).unwrap().area, 0.], [expected, 0.]);
    let v =
        MeshEngine::new().build(&Solid::Extrude { profile, plane: Plane::Xy, height: 1., both: false }).unwrap().volume;
    assert!((v - expected).abs() < expected * 0.01);
}
#[test]
fn rounded_geometry_solved_again_preserves_every_coordinate_and_fixed_anchors() {
    let mut g = rounded();
    assert_eq!(g.points[0].1, [0., 0.]);
    let before = g.clone();
    solve(&mut g, None, 0, "rounded repeat");
    assert_eq!(g, before);
}

#[test]
fn a_point_on_a_circle_and_two_tangent_equal_rounds_follow_a_radius_edit() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (2, [10., 0.]), (3, [0., 5.])],
        curves: vec![
            (1, Curve::Circle { center: 1, radius: 5. }),
            (2, Curve::Circle { center: 2, radius: 5. }),
            (3, line(1, 2)),
            (4, line(1, 3)),
        ],
        constraints: vec![
            (1, Fix(1)),
            (2, Horizontal(3)),
            (3, Vertical(4)),
            (4, PointOn(3, 1)),
            (5, Radius(1, 6.)),
            (6, Equal(1, 2)),
            (7, Tangent(2, 1)),
        ],
    };
    solve(&mut g, None, 0, "tangent rounds");
    near(g.points[1].1, [12., 0.]);
    near(g.points[2].1, [0., 6.]);
}

#[test]
fn committing_a_solution_by_id_tolerates_a_reordered_view_of_the_same_geometry() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (4, [12., 0.])],
        curves: vec![(2, Curve::Circle { center: 1, radius: 4. }), (7, Curve::Circle { center: 4, radius: 6. })],
        constraints: vec![(1, Radius(2, 3.)), (2, Radius(7, 7.))],
    };
    let solved = solve_sketch(&g, None).unwrap();
    g.curves.reverse();
    g.apply_solution(&solved);
    let Curve::Circle { radius, .. } = g.curves[0].1 else { panic!() };
    near([radius, 0.], [7., 0.]);
}

#[test]
fn an_arc_solution_can_be_reconstructed_from_its_points_without_a_second_edit() {
    // Arc radii are implicit in the document. The platform stores an independent radius unknown.
    for i in 1..80 {
        let v = f64::from(i);
        let mut g = SketchGeometry {
            origin: None,
            points: vec![(1, [0., 0.]), (2, [2.3 + v / 2., 3.8]), (3, [0.5, 2.1 + v])],
            curves: vec![(1, Curve::Arc { center: 1, start: 2, end: 3, clockwise: false })],
            constraints: vec![(1, Fix(1)), (2, Radius(1, 1.1 + v))],
        };
        let first = solve_sketch(&g, None).unwrap();
        g.apply_solution(&first);
        let second = solve_sketch(&g, None).unwrap();
        assert_eq!(second.points, first.points, "arc {i}");
        assert_eq!(second.radii, first.radii, "arc {i}");
    }
}

#[test]
fn drawn_arcs_hit_their_shared_vertices_and_circles_close_exactly() {
    let g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [0., 3.]), (2, [-3., 0.])],
        curves: vec![
            (0, Curve::Arc { center: 0, start: 1, end: 2, clockwise: true }),
            (1, Curve::Circle { center: 0, radius: 3. }),
        ],
        constraints: vec![],
    };
    let arc = g.curve_segments(0).unwrap();
    assert_eq!(arc[0][0], [0., 3.]);
    assert_eq!(arc.last().unwrap()[1], [-3., 0.]);
    let circle = g.curve_segments(1).unwrap();
    assert_eq!(circle[0][0], circle.last().unwrap()[1]);
}

#[test]
fn finite_coordinates_whose_extent_overflows_cannot_report_a_converged_length() {
    let g = SketchGeometry {
        origin: None,
        points: vec![(0, [-1e308, 0.]), (1, [1e308, 0.])],
        curves: vec![(5, line(0, 1))],
        constraints: vec![(1, Fix(0)), (2, Fix(1)), (3, Length(5, 5.))],
    };
    assert!(solve_sketch(&g, None).is_err());
}

#[test]
fn dragging_the_end_of_a_loose_curve_cannot_commit_geometry_that_fails_to_reopen() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [1., 0.])],
        curves: vec![(0, line(0, 1))],
        constraints: vec![(0, Fix(0))],
    };
    let before = g.clone();
    if let Ok(drag) = solve_sketch(&g, Some((1, [0., 0.]))) {
        g.apply_solution(&drag);
        let again = solve_sketch(&g, None).expect("a committed drag must still be a valid sketch");
        assert_eq!(again.points, g.points);
    } else {
        assert_eq!(g, before);
    }
}

#[test]
fn committing_geometry_solves_the_whole_edit_or_keeps_every_seed_on_conflict() {
    let mut g = wide();
    // Includes redundant point rows: a geometry-only commit doesn't need redundancy diagnostics.
    g.constraints.push((400, Fix(0)));
    let mut expected = g.clone();
    let solved = solve_sketch(&g, None).unwrap();
    expected.apply_solution(&solved);
    g.solve_in_place(None).unwrap();
    assert_eq!(g, expected);
    g.constraints.push((401, Length(10, 50.)));
    let before = g.clone();
    let e = g.solve_in_place(None).unwrap_err();
    assert!(e.failing.contains(&401));
    assert_eq!(g, before);
}

#[test]
fn a_distant_point_cannot_certify_an_unsatisfied_local_length() {
    for far in [1e7, 1e12] {
        let g = SketchGeometry {
            origin: None,
            points: vec![(1, [0., 0.]), (2, [10., 0.]), (3, [far, 0.])],
            curves: vec![(1, line(1, 2))],
            constraints: vec![(1, Length(1, 20.0))],
        };
        if let Ok(s) = solve_sketch(&g, None) {
            assert!(far <= 1e8, "out-of-range seed accepted");
            let (a, b) = (s.points[0].1, s.points[1].1);
            assert!(((b[0] - a[0]).hypot(b[1] - a[1]) - 20.0).abs() <= 1e-6);
        }
    }
    let g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [1., 0.]), (2, [1e8, 0.])],
        curves: vec![(0, line(0, 1))],
        constraints: vec![(0, Length(0, 1.0001))],
    };
    if let Ok(s) = solve_sketch(&g, None) {
        let (a, b) = (s.points[0].1, s.points[1].1);
        assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - 1.0001).abs() <= 1e-6);
    }
    assert!(solve_sketch(&g, Some((0, [1e12, 0.]))).is_err());
}
#[test]
fn a_shared_corner_angle_uses_outgoing_rays_for_every_line_direction() {
    let r = 29f64.to_radians();
    for left in [line(0, 1), line(1, 0)] {
        for right in [line(0, 2), line(2, 0)] {
            for sign in [-1., 1.] {
                let g = SketchGeometry {
                    origin: None,
                    points: vec![(0, [0., 0.]), (1, [2., 0.]), (2, [r.cos(), sign * r.sin()])],
                    curves: vec![(1, left), (2, right)],
                    constraints: vec![(1, Fix(0)), (2, Fix(1)), (3, Fix(2)), (4, Angle(1, 2, 29.))],
                };
                assert_eq!(solve_sketch(&g, None).unwrap().points, g.points);
            }
        }
    }
}
#[test]
fn free_radii_distinguish_fixed_centres_from_fixed_rounds() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (2, [2., 0.]), (3, [0., 2.])],
        curves: vec![
            (7, Curve::Circle { center: 1, radius: 5. }),
            (9, Curve::Arc { center: 1, start: 2, end: 3, clockwise: false }),
        ],
        constraints: vec![(1, Fix(1))],
    };
    assert_eq!(solve_sketch(&g, None).unwrap().free_radii, [7, 9]);
    g.constraints.extend([(2, Radius(7, 5.)), (3, Fix(2))]);
    assert!(solve_sketch(&g, None).unwrap().free_radii.is_empty());
}

#[test]
fn the_angle_tool_measures_an_interior_corner_or_a_directed_turn_between_separate_lines() {
    let g = SketchGeometry {
        origin: None,
        points: vec![(1, [1., 0.]), (2, [0., 0.]), (3, [1., 1.]), (4, [4., 5.]), (5, [4., 6.])],
        curves: vec![(1, line(1, 2)), (2, line(2, 3)), (3, line(4, 5))],
        constraints: vec![],
    };
    assert_eq!(g.line_angle(1, 2).unwrap(), 45.);
    assert_eq!(g.line_angle(1, 3).unwrap(), 270.);
    let mut fixed = g.clone();
    fixed.constraints = g.points.iter().map(|(p, _)| (*p, Fix(*p))).collect();
    fixed.constraints.push((7, Angle(1, 3, 270.)));
    assert_eq!(solve_sketch(&fixed, None).unwrap().points, g.points);
}

#[test]
fn a_short_level_or_upright_line_meets_the_angular_tolerance_even_in_a_large_sketch() {
    for (end, rel) in [([0.0001, 0.0000001], Horizontal(1)), ([0.0000001, 0.0001], Vertical(1))] {
        let g = SketchGeometry {
            origin: None,
            points: vec![(1, [0., 0.]), (2, end), (3, [1e8, 0.])],
            curves: vec![(1, line(1, 2))],
            constraints: vec![(1, rel)],
        };
        if let Ok(s) = solve_sketch(&g, None) {
            let (a, b) = (s.points[0].1, s.points[1].1);
            let (x, y) = ((a[0] - b[0]).abs(), (a[1] - b[1]).abs());
            let angle = if matches!(rel, Horizontal(_)) { y.atan2(x) } else { x.atan2(y) };
            assert!(angle.to_degrees() <= 1e-6);
        }
    }
}

#[test]
fn a_small_length_edit_next_to_a_distant_point_reaches_the_requested_size() {
    let g = SketchGeometry {
        origin: None,
        points: vec![(0, [0., 0.]), (1, [10., 0.]), (2, [1e8, 0.])],
        curves: vec![(1, line(0, 1))],
        constraints: vec![(1, Fix(0)), (2, Horizontal(1)), (3, Length(1, 10.001))],
    };
    let s = solve_sketch(&g, None).unwrap();
    assert!((s.points[1].1[0] - 10.001).abs() <= 1e-6);
}

#[test]
fn antipodal_distance_constrains_real_circular_motion() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (2, [-5., 0.]), (3, [5., 0.])],
        curves: vec![(1, Curve::Circle { center: 1, radius: 5. })],
        constraints: vec![(1, Fix(1)), (2, Radius(1, 5.)), (3, Fix(2)), (4, PointOn(3, 1))],
    };
    let mut movable = g.clone();
    movable.points[2].1 = [3., 4.];
    movable.solve_in_place(None).unwrap();
    g.constraints.push((5, Distance(2, 3, 10.)));
    g.solve_edit(None, 5).unwrap();
    g.constraints.push((6, Distance(2, 3, 10.)));
    assert!(g.solve_edit(None, 6).unwrap_err().message.contains("redundant"));
}

#[test]
fn tangent_extremum_of_a_distance_to_a_line_still_constrains_motion() {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![(1, [0., 0.]), (2, [-5., -5.]), (3, [5., -5.]), (4, [0., 5.])],
        curves: vec![(1, Curve::Circle { center: 1, radius: 5. }), (2, line(2, 3))],
        constraints: vec![(1, Fix(1)), (2, Fix(2)), (3, Fix(3)), (4, Radius(1, 5.)),
            (5, PointOn(4, 1)), (6, DistanceToLine(4, 2, 10.))],
    };
    g.solve_edit(None, 6).unwrap();
}
